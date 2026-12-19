// Account management: profile picture, password, username and email changes.
// Every mutation requires an authenticated session plus a valid CSRF token.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{Multipart, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;

use crate::auth::{hex_sha256, random_hex, valid_email, valid_username, SESSION_COOKIE};
use crate::error::{ApiError, ApiResult};
use crate::http_util::{check_csrf, parse_cookies, require_auth};
use crate::models::{User, UserDto};
use crate::state::AppState;

/// Avatar upload cap. The client always sends a compressed WebP square, so a
/// small cap is plenty and keeps the DB-adjacent blob storage light.
const AVATAR_MAX_BYTES: usize = 5 * 1024 * 1024;

/// Content-based validation: a WebP file starts with the RIFF header followed
/// by the "WEBP" magic. Extensions are never trusted.
fn is_webp(buf: &[u8]) -> bool {
    buf.len() >= 12 && &buf[0..4] == b"RIFF" && &buf[8..12] == b"WEBP"
}

pub async fn upload_avatar(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;

    let mut field = multipart
        .next_field()
        .await?
        .ok_or_else(|| ApiError::bad_request("missing file field"))?;
    let mut bytes = Vec::new();
    while let Some(chunk) = field.chunk().await? {
        if bytes.len() + chunk.len() > AVATAR_MAX_BYTES {
            return Err(ApiError::bad_request("avatar exceeds maximum allowed size"));
        }
        bytes.extend_from_slice(&chunk);
    }
    if !is_webp(&bytes) {
        return Err(ApiError::bad_request("avatar must be a WebP image"));
    }

    let stored = format!("{}.webp", random_hex(16));
    let tmp_path = state.data_dir.join("tmp").join(&stored);
    tokio::fs::write(&tmp_path, &bytes).await?;
    let final_path = state.avatar_path(&stored);
    tokio::fs::rename(&tmp_path, &final_path).await?;

    let prev: Option<Option<String>> = sqlx::query_scalar("SELECT avatar FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_optional(&state.pool)
        .await?;
    let prev = prev.flatten();

    sqlx::query("UPDATE users SET avatar = ? WHERE id = ?")
        .bind(&stored)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;

    if let Some(old) = prev {
        let _ = tokio::fs::remove_file(state.avatar_path(&old)).await;
    }

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    let dto: UserDto = user.into();
    Ok(Json(json!({ "user": dto })).into_response())
}

pub async fn get_avatar(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let name: Option<Option<String>> = sqlx::query_scalar("SELECT avatar FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_optional(&state.pool)
        .await?;
    let name = name
        .flatten()
        .ok_or_else(|| ApiError::not_found("avatar not set"))?;
    let body = tokio::fs::read(state.avatar_path(&name)).await?;
    let mut resp = Response::new(axum::body::Body::from(body));
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, "image/webp".parse().unwrap());
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        "private, max-age=31536000, immutable".parse().unwrap(),
    );
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    Ok(resp)
}

#[derive(Deserialize)]
pub struct PasswordBody {
    current_password: String,
    new_password: String,
}

pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PasswordBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;

    let min_len = crate::admin::settings::get_i64(
        &state.pool,
        crate::admin::settings::KEY_PASSWORD_MIN_LENGTH,
        8,
    )
    .await as usize;
    if body.new_password.len() < min_len || body.new_password.len() > 128 {
        return Err(ApiError::bad_request(format!(
            "new password must be {min_len}-128 characters"
        )));
    }

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    // A forced password change (set by an administrator) skips verification of
    // the current password so the user can comply with the reset.
    if user.must_change_password == 0 {
        let parsed =
            PasswordHash::new(&user.password_hash).map_err(|_| ApiError::unauthorized())?;
        if Argon2::default()
            .verify_password(body.current_password.as_bytes(), &parsed)
            .is_err()
        {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_current_password",
                "current password is incorrect",
            ));
        }
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.new_password.as_bytes(), &salt)?
        .to_string();
    sqlx::query("UPDATE users SET password_hash = ?, must_change_password = 0 WHERE id = ?")
        .bind(&hash)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;

    // Invalidate every other session so a stolen session cannot survive a
    // password change; keep the current one intact.
    if let Some(raw) = parse_cookies(&headers).get(SESSION_COOKIE) {
        let token_hash = hex_sha256(raw);
        sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
            .bind(session.user.id)
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }

    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_PASSWORD_CHANGED,
        Some("user"),
        Some(&session.user.id.to_string()),
        Some(&session.user.username),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

#[derive(Deserialize)]
pub struct UsernameBody {
    username: String,
}

pub async fn change_username(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UsernameBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;

    let username = body.username.trim();
    if !valid_username(username) {
        return Err(ApiError::bad_request(
            "username must be 3-32 characters (letters, digits, _, -, .)",
        ));
    }
    let taken: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE username = ? AND id != ? LIMIT 1")
            .bind(username)
            .bind(session.user.id)
            .fetch_optional(&state.pool)
            .await?;
    if taken.is_some() {
        return Err(ApiError::conflict(
            "username_taken",
            "username already taken",
        ));
    }

    sqlx::query("UPDATE users SET username = ? WHERE id = ?")
        .bind(username)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "user": UserDto::from(user) })).into_response())
}

#[derive(Deserialize)]
pub struct EmailBody {
    email: String,
}

pub async fn change_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<EmailBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;

    let email = body.email.trim();
    if !valid_email(email) {
        return Err(ApiError::bad_request("invalid email address"));
    }
    let taken: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE email = ? AND id != ? LIMIT 1")
            .bind(email)
            .bind(session.user.id)
            .fetch_optional(&state.pool)
            .await?;
    if taken.is_some() {
        return Err(ApiError::conflict(
            "email_taken",
            "email already registered",
        ));
    }

    sqlx::query("UPDATE users SET email = ? WHERE id = ?")
        .bind(email)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "user": UserDto::from(user) })).into_response())
}

#[derive(Deserialize)]
pub struct TwoFACodeBody {
    code: String,
}

/// RFC 4648 Base32 encoding (no padding) for TOTP secrets.
fn base32_encode(bytes: &[u8]) -> String {
    const ALPHA: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for &b in bytes {
        buffer = (buffer << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            out.push(ALPHA[((buffer >> (bits - 5)) & 31) as usize] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        out.push(ALPHA[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn otp_secret() -> String {
    let hex = crate::auth::random_hex(20);
    let raw: Vec<u8> = (0..20)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    base32_encode(&raw)
}

fn otpauth_uri(username: &str, secret: &str) -> String {
    fn enc(s: &str) -> String {
        s.replace('%', "%25")
            .replace(':', "%3A")
            .replace('/', "%2F")
            .replace('?', "%3F")
            .replace('=', "%3D")
            .replace('&', "%26")
            .replace(' ', "%20")
            .replace('@', "%40")
    }
    format!(
        "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm=SHA1&digits=6&period=30",
        enc("RustDrive"),
        enc(username),
        secret,
        enc("RustDrive")
    )
}

pub async fn twofa_secret(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let cur: Option<String> = sqlx::query_scalar("SELECT twofa_secret FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    let secret = match cur {
        Some(s) if !s.is_empty() => s,
        _ => {
            let s = otp_secret();
            sqlx::query("UPDATE users SET twofa_secret = ? WHERE id = ?")
                .bind(&s)
                .bind(session.user.id)
                .execute(&state.pool)
                .await?;
            s
        }
    };
    Ok(Json(json!({
        "secret": secret,
        "url": otpauth_uri(&session.user.username, &secret),
        "enabled": session.user.twofa_enabled,
    }))
    .into_response())
}

pub async fn twofa_enable(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<TwoFACodeBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let secret: Option<String> = sqlx::query_scalar("SELECT twofa_secret FROM users WHERE id = ?")
        .bind(session.user.id)
        .fetch_one(&state.pool)
        .await?;
    let secret = secret.unwrap_or_default();
    if !crate::auth::verify_totp(&secret, &body.code) {
        return Err(ApiError::bad_request("invalid authenticator code"));
    }
    sqlx::query("UPDATE users SET twofa_enabled = 1 WHERE id = ?")
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(session.user.username.as_str()),
        crate::admin::audit::ACTION_TWOFA_ENABLED,
        Some("user"),
        Some(&session.user.id.to_string()),
        Some(session.user.username.as_str()),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })).into_response())
}

pub async fn twofa_disable(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    sqlx::query("UPDATE users SET twofa_enabled = 0, twofa_secret = NULL WHERE id = ?")
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(session.user.username.as_str()),
        crate::admin::audit::ACTION_TWOFA_DISABLED,
        Some("user"),
        Some(&session.user.id.to_string()),
        Some(session.user.username.as_str()),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })).into_response())
}
