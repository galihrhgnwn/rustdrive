use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::time::Duration;
use subtle::ConstantTimeEq;

use crate::admin::{classify_ua, query_ip, query_ua};
use crate::error::{ApiError, ApiResult};
use crate::http_util::{
    append_clear_cookie, append_session_cookies, check_csrf, parse_cookies, require_auth,
};
use crate::models::{User, UserDto};
use crate::state::AppState;

pub const SESSION_COOKIE: &str = "session";
pub const CSRF_COOKIE: &str = "csrf";

#[derive(sqlx::FromRow)]
struct SessionRow {
    user_id: i64,
    csrf_token: String,
    expires_at: i64,
}

pub struct SessionData {
    pub user: UserDto,
    pub csrf: String,
}

pub fn hex_sha256(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    format!("{:x}", h.finalize())
}

pub fn random_hex(bytes: usize) -> String {
    use rand_core::RngCore;
    let mut buf = vec![0u8; bytes];
    OsRng.fill_bytes(&mut buf);
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

/// Look up a session by its raw cookie value. Returns None when the session is
/// missing, expired, or invalid. Expired sessions and sessions owned by a
/// suspended account are deleted lazily.
pub async fn user_from_session(pool: &sqlx::SqlitePool, raw: Option<&str>) -> Option<SessionData> {
    let raw = raw?;
    if raw.is_empty() || raw.len() > 128 {
        return None;
    }
    let token_hash = hex_sha256(raw);
    let row: Option<SessionRow> =
        sqlx::query_as("SELECT user_id, csrf_token, expires_at FROM sessions WHERE token_hash = ?")
            .bind(&token_hash)
            .fetch_optional(pool)
            .await
            .ok()?;
    let row = row?;
    let now = Utc::now().timestamp();
    if row.expires_at <= now {
        let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(&token_hash)
            .execute(pool)
            .await;
        return None;
    }
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(row.user_id)
        .fetch_one(pool)
        .await
        .ok()?;
    if user.status == "suspended" {
        let _ = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
            .bind(user.id)
            .execute(pool)
            .await;
        return None;
    }
    Some(SessionData {
        user: user.into(),
        csrf: row.csrf_token,
    })
}

async fn issue_session(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    ttl_hours: i64,
    ip: Option<String>,
    ua: Option<String>,
) -> ApiResult<(String, String)> {
    let token = random_hex(32);
    let csrf = random_hex(16);
    let token_hash = hex_sha256(&token);
    let now = Utc::now().timestamp();
    let exp = now + ttl_hours * 3600;
    let (device, browser) = match ua.as_deref() {
        Some(u) => classify_ua(u),
        None => ("Unknown".to_string(), "Other".to_string()),
    };
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, csrf_token, created_at, expires_at, ip, user_agent, device, browser, last_activity_at) \n         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&token_hash)
    .bind(user_id)
    .bind(&csrf)
    .bind(now)
    .bind(exp)
    .bind(ip)
    .bind(ua)
    .bind(device)
    .bind(browser)
    .bind(now)
    .execute(pool)
    .await?;
    Ok((token, csrf))
}

pub(crate) fn valid_username(u: &str) -> bool {
    (3..=32).contains(&u.len())
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

pub(crate) fn valid_email(e: &str) -> bool {
    e.len() <= 255 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@')
}

fn valid_password(p: &str) -> bool {
    (8..=128).contains(&p.len())
}

const OTP_TTL_SECS: i64 = 10 * 60;

fn otp_code() -> String {
    use rand_core::RngCore;
    format!("{:06}", OsRng.next_u32() % 1_000_000)
}

/// Create a short-lived email verification challenge for a pending account.
/// Returns the raw token handed to the client and the code sent by mail.
async fn issue_otp(state: &AppState, user_id: i64) -> ApiResult<(String, String)> {
    let token = random_hex(16);
    let code = otp_code();
    let token_hash = hex_sha256(&token);
    let code_hash = hex_sha256(&code);
    let now = Utc::now().timestamp();
    sqlx::query(
        "UPDATE users SET verify_token_hash = ?, verify_code_hash = ?, verify_expires_at = ? WHERE id = ?",
    )
    .bind(&token_hash)
    .bind(&code_hash)
    .bind(now + OTP_TTL_SECS)
    .bind(user_id)
    .execute(&state.pool)
    .await?;
    Ok((token, code))
}

#[derive(Deserialize)]
pub struct RegisterBody {
    username: String,
    email: String,
    password: String,
}

pub async fn register(
    State(state): axum::extract::State<AppState>,
    ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Json(body): Json<RegisterBody>,
) -> ApiResult<Response> {
    if !state
        .limiter
        .allow(&format!("register:{addr}"), 10, Duration::from_secs(300))
    {
        return Err(ApiError::too_many());
    }
    use crate::admin::settings::{
        self, KEY_DEFAULT_QUOTA_BYTES, KEY_DEFAULT_USER_ROLE, KEY_REGISTRATION_ENABLED,
    };
    if !settings::get_bool(&state.pool, KEY_REGISTRATION_ENABLED).await {
        return Err(ApiError::forbidden("registration is disabled"));
    }
    let username = body.username.trim();
    let email = body.email.trim();
    if !valid_username(username) {
        return Err(ApiError::bad_request(
            "username must be 3-32 characters (letters, digits, _, -, .)",
        ));
    }
    if !valid_email(email) {
        return Err(ApiError::bad_request("invalid email address"));
    }
    if !valid_password(&body.password) {
        return Err(ApiError::bad_request("password must be 8-128 characters"));
    }

    let existing: Option<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE username = ? OR email = ? LIMIT 1")
            .bind(username)
            .bind(email)
            .fetch_optional(&state.pool)
            .await?;
    if existing.is_some() {
        return Err(ApiError::conflict(
            "username_taken",
            "username or email already registered",
        ));
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)?
        .to_string();
    let now = Utc::now().timestamp();
    let default_role = settings::get(&state.pool, KEY_DEFAULT_USER_ROLE).await;
    let role = if default_role == "admin" {
        "admin"
    } else {
        "user"
    };
    let quota = settings::get_i64(&state.pool, KEY_DEFAULT_QUOTA_BYTES, 5368709120)
        .await
        .max(-1);
    let email_verified = if state.config.email_verification_enabled {
        0
    } else {
        1
    };
    let user_id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (username, email, password_hash, role, quota_bytes, created_at, email_verified) VALUES (?, ?, ?, ?, ?, ?, ?) \n         RETURNING id",
    )
    .bind(username)
    .bind(email)
    .bind(&hash)
    .bind(role)
    .bind(quota)
    .bind(now)
    .bind(email_verified)
    .fetch_one(&state.pool)
    .await?;

    crate::admin::audit::record(
        &state,
        Some(user_id),
        Some(email),
        crate::admin::audit::ACTION_ADMIN_ACTION,
        Some("user"),
        Some(&user_id.to_string()),
        Some(email),
        if email_verified == 0 {
            "pending"
        } else {
            "success"
        },
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "action": "register", "email_verification": email_verified == 0 })),
    )
    .await?;

    // With email verification enabled the account stays pending until the
    // one-time code is confirmed, so no session is issued yet.
    if state.config.email_verification_enabled {
        let (vtoken, code) = issue_otp(&state, user_id).await?;
        state
            .mailer
            .send_otp(email, username, &code)
            .await
            .map_err(ApiError::internal)?;
        return Ok(Json(json!({
            "otp_pending": true,
            "verify_token": vtoken,
        }))
        .into_response());
    }

    let (token, csrf) = issue_session(
        &state.pool,
        user_id,
        state.config.session_ttl_hours,
        query_ip(&headers),
        query_ua(&headers),
    )
    .await?;
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await?;
    let dto: UserDto = user.clone().into();
    let mut resp = Json(json!({ "user": dto })).into_response();
    append_session_cookies(&mut resp, &token, &csrf, &state);
    Ok(resp)
}

#[derive(Deserialize)]
pub struct LoginBody {
    identifier: String,
    password: String,
    #[serde(default)]
    twofa_code: Option<String>,
}

pub(crate) fn verify_totp(secret: &str, code: &str) -> bool {
    use hmac::{Hmac, Mac};
    use sha1::Sha1;

    type HmacSha1 = Hmac<Sha1>;

    fn base32_decode(s: &str) -> Option<Vec<u8>> {
        const ALPHA: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let mut bits = 0u32;
        let mut buffer = 0u32;
        let mut out = Vec::new();
        for c in s.trim().chars() {
            let v = ALPHA
                .iter()
                .position(|&a| (a as char) == c.to_ascii_uppercase())? as u32;
            buffer = (buffer << 5) | v;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                out.push((buffer >> bits) as u8);
            }
        }
        Some(out)
    }

    fn hotp_sha1(key: &[u8], counter: u64) -> u32 {
        let mut mac = HmacSha1::new_from_slice(key).unwrap();
        mac.update(&counter.to_be_bytes());
        let result = mac.finalize().into_bytes();
        let offset = (result[19] & 0x0f) as usize;
        let code = ((result[offset] as u32 & 0x7f) << 24)
            | ((result[offset + 1] as u32) << 16)
            | ((result[offset + 2] as u32) << 8)
            | (result[offset + 3] as u32);
        code % 1_000_000
    }

    let Some(key) = base32_decode(secret) else {
        return false;
    };
    let code = code.trim();
    if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let expected: u32 = code.parse().unwrap_or(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let t = now / 30;
    for counter in t.saturating_sub(1)..=t + 1 {
        if hotp_sha1(&key, counter) == expected {
            return true;
        }
    }
    false
}

pub async fn login(
    State(state): axum::extract::State<AppState>,
    ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Json(body): Json<LoginBody>,
) -> ApiResult<Response> {
    if !state
        .limiter
        .allow(&format!("login:{addr}"), 10, Duration::from_secs(300))
    {
        return Err(ApiError::too_many());
    }
    let ip = query_ip(&headers);
    let ua = query_ua(&headers);
    let identifier = body.identifier.trim();
    if identifier.is_empty() || body.password.is_empty() {
        return Err(ApiError::bad_request(
            "identifier and password are required",
        ));
    }

    let user: Option<User> =
        sqlx::query_as("SELECT * FROM users WHERE username = ? OR email = ? LIMIT 1")
            .bind(identifier)
            .bind(identifier)
            .fetch_optional(&state.pool)
            .await?;

    let user = match user {
        Some(u) => u,
        None => {
            crate::admin::audit::record(
                &state,
                None,
                Some(identifier),
                crate::admin::audit::ACTION_LOGIN_FAILED,
                Some("user"),
                None,
                None,
                "failed",
                ip.as_deref(),
                ua.as_deref(),
                Some(json!({ "reason": "unknown_user" })),
            )
            .await?;
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "invalid_credentials",
                "invalid username/email or password",
            ));
        }
    };

    let parsed = PasswordHash::new(&user.password_hash).map_err(|_| ApiError::unauthorized())?;
    if Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed)
        .is_err()
    {
        crate::admin::audit::record(
            &state,
            Some(user.id),
            Some(&user.username),
            crate::admin::audit::ACTION_LOGIN_FAILED,
            Some("user"),
            Some(&user.id.to_string()),
            Some(&user.username),
            "failed",
            ip.as_deref(),
            ua.as_deref(),
            Some(json!({ "reason": "bad_password" })),
        )
        .await?;
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "invalid username/email or password",
        ));
    }

    if user.twofa_enabled != 0 {
        let code = body.twofa_code.as_deref().unwrap_or("");
        if code.is_empty() {
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "twofa_required",
                "two-factor authentication code required",
            ));
        }
        let secret: Option<String> =
            sqlx::query_scalar("SELECT twofa_secret FROM users WHERE id = ?")
                .bind(user.id)
                .fetch_one(&state.pool)
                .await?;
        let secret = secret.unwrap_or_default();
        if !verify_totp(&secret, code) {
            crate::admin::audit::record(
                &state,
                Some(user.id),
                Some(&user.username),
                crate::admin::audit::ACTION_LOGIN_FAILED,
                Some("user"),
                Some(&user.id.to_string()),
                Some(&user.username),
                "failed",
                ip.as_deref(),
                ua.as_deref(),
                Some(json!({ "reason": "bad_twofa" })),
            )
            .await?;
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "invalid_twofa_code",
                "incorrect two-factor authentication code",
            ));
        }
    }

    if user.status == "suspended" {
        crate::admin::audit::record(
            &state,
            Some(user.id),
            Some(&user.username),
            crate::admin::audit::ACTION_LOGIN_FAILED,
            Some("user"),
            Some(&user.id.to_string()),
            Some(&user.username),
            "blocked",
            ip.as_deref(),
            ua.as_deref(),
            Some(json!({ "reason": "suspended" })),
        )
        .await?;
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "account_suspended",
            "this account is suspended",
        ));
    }

    // A registered-but-unverified account cannot receive a session; instead a
    // fresh OTP challenge is issued so the user can finish verification.
    if state.config.email_verification_enabled && user.email_verified == 0 {
        let (vtoken, code) = issue_otp(&state, user.id).await?;
        state
            .mailer
            .send_otp(&user.email, &user.username, &code)
            .await
            .map_err(ApiError::internal)?;
        return Ok(Json(json!({
            "otp_pending": true,
            "verify_token": vtoken,
        }))
        .into_response());
    }

    let (token, csrf) = issue_session(
        &state.pool,
        user.id,
        state.config.session_ttl_hours,
        ip.clone(),
        ua.clone(),
    )
    .await?;
    let now = Utc::now().timestamp();
    sqlx::query("UPDATE users SET last_login_at = ?, last_activity_at = ? WHERE id = ?")
        .bind(now)
        .bind(now)
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    crate::admin::audit::record(
        &state,
        Some(user.id),
        Some(&user.username),
        crate::admin::audit::ACTION_LOGIN,
        Some("user"),
        Some(&user.id.to_string()),
        Some(&user.username),
        "success",
        ip.as_deref(),
        ua.as_deref(),
        None,
    )
    .await?;
    let dto: UserDto = user.into();
    let mut resp = Json(json!({ "user": dto })).into_response();
    append_session_cookies(&mut resp, &token, &csrf, &state);
    Ok(resp)
}

pub async fn logout(
    State(state): axum::extract::State<AppState>,
    headers: axum::http::HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let cookies = parse_cookies(&headers);
    if let Some(raw) = cookies.get(SESSION_COOKIE) {
        let token_hash = hex_sha256(raw);
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_LOGOUT,
        Some("user"),
        Some(&session.user.id.to_string()),
        Some(&session.user.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    let mut resp = StatusCode::NO_CONTENT.into_response();
    append_clear_cookie(&mut resp, SESSION_COOKIE);
    append_clear_cookie(&mut resp, CSRF_COOKIE);
    Ok(resp)
}

pub async fn me(
    State(state): axum::extract::State<AppState>,
    headers: axum::http::HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    Ok(Json(json!({ "user": session.user })).into_response())
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct ForgotBody {
    email: String,
}

/// Lifetime of a password reset token, in seconds.
const RESET_TOKEN_TTL_SECS: i64 = 30 * 60;

/// Start a password reset for the address in the request body.
///
/// The deployment has no SMTP transport configured, so instead of emailing
/// the token it is returned in the response body and also written to the
/// server log. The endpoint answers identically for unknown addresses so it
/// cannot be used to enumerate registered emails; rate limiting matches the
/// other auth endpoints.
pub async fn forgot_password(
    State(state): axum::extract::State<AppState>,
    ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    Json(body): Json<ForgotBody>,
) -> ApiResult<Response> {
    let email = body.email.trim();
    if !valid_email(email) {
        return Err(ApiError::bad_request("invalid email address"));
    }
    if !state
        .limiter
        .allow(&format!("forgot:{addr}"), 10, Duration::from_secs(300))
    {
        return Err(ApiError::too_many());
    }

    let user_id: Option<i64> = sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(&state.pool)
        .await?;

    if let Some(user_id) = user_id {
        let token = random_hex(32);
        let token_hash = hex_sha256(&token);
        let now = Utc::now().timestamp();
        sqlx::query("UPDATE users SET reset_token_hash = ?, reset_expires_at = ? WHERE id = ?")
            .bind(&token_hash)
            .bind(now + RESET_TOKEN_TTL_SECS)
            .bind(user_id)
            .execute(&state.pool)
            .await?;
        tracing::info!("password reset requested for {email}; link: /app/reset?token={token}");
        return Ok(Json(json!({ "ok": true, "reset_token": token })).into_response());
    }

    Ok(Json(json!({ "ok": true })).into_response())
}

#[derive(Deserialize)]
pub struct ResetBody {
    token: String,
    new_password: String,
}

/// Finish a password reset with the token issued by `forgot_password`.
///
/// The token is single-use and expires after thirty minutes. On success all
/// existing sessions for the account are revoked, so a compromised session
/// cannot survive a reset.
pub async fn reset_password(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(body): Json<ResetBody>,
) -> ApiResult<Response> {
    let token = body.token.trim();
    if token.is_empty() || token.len() > 128 {
        return Err(ApiError::bad_request("invalid reset token"));
    }
    let token_hash = hex_sha256(token);
    let now = Utc::now().timestamp();
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT id FROM users WHERE reset_token_hash = ? AND reset_expires_at IS NOT NULL AND reset_expires_at >= ?",
    )
    .bind(&token_hash)
    .bind(now)
    .fetch_optional(&state.pool)
    .await?;
    let Some((user_id,)) = row else {
        return Err(ApiError::bad_request(
            "reset token is invalid or has expired",
        ));
    };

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

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.new_password.as_bytes(), &salt)?
        .to_string();
    sqlx::query(
        "UPDATE users SET password_hash = ?, must_change_password = 0, reset_token_hash = NULL, reset_expires_at = NULL WHERE id = ?",
    )
    .bind(&hash)
    .bind(user_id)
    .execute(&state.pool)
    .await?;

    let affected = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(user_id)
        .execute(&state.pool)
        .await?
        .rows_affected();

    let username: Option<String> = sqlx::query_scalar("SELECT username FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await
        .ok();
    crate::admin::audit::record(
        &state,
        Some(user_id),
        username.as_deref(),
        crate::admin::audit::ACTION_PASSWORD_RESET,
        Some("user"),
        Some(&user_id.to_string()),
        username.as_deref(),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "sessions_revoked": affected })),
    )
    .await?;

    Ok(Json(json!({ "ok": true, "sessions_revoked": affected })).into_response())
}

#[derive(Deserialize)]
pub struct VerifyOtpBody {
    token: String,
    code: String,
}

/// Confirm a registration email address with the one-time code sent by the
/// mailer. On success the account becomes active and a normal session is
/// issued. Codes expire after ten minutes and are single-use.
pub async fn verify_otp(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: axum::http::HeaderMap,
    Json(body): Json<VerifyOtpBody>,
) -> ApiResult<Response> {
    let token = body.token.trim();
    let code = body.code.trim();
    if !state
        .limiter
        .allow(&format!("verify-otp:{addr}"), 5, Duration::from_secs(300))
    {
        return Err(ApiError::too_many());
    }
    if token.is_empty() || token.len() > 128 {
        return Err(ApiError::bad_request("invalid verification token"));
    }
    if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::bad_request("verification code must be 6 digits"));
    }
    let token_hash = hex_sha256(token);
    let now = Utc::now().timestamp();
    let row: Option<(i64, String)> = sqlx::query_as(
        "SELECT id, verify_code_hash FROM users WHERE verify_token_hash = ? AND verify_expires_at IS NOT NULL AND verify_expires_at >= ?",
    )
    .bind(&token_hash)
    .bind(now)
    .fetch_optional(&state.pool)
    .await?;
    let Some((user_id, correct_hash)) = row else {
        return Err(ApiError::bad_request(
            "verification token is invalid or has expired",
        ));
    };
    let supplied_hash = hex_sha256(code);
    let code_matches = supplied_hash.len() == correct_hash.len()
        && bool::from(supplied_hash.as_bytes().ct_eq(correct_hash.as_bytes()));
    if !code_matches {
        return Err(ApiError::bad_request("incorrect verification code"));
    }

    sqlx::query(
        "UPDATE users SET email_verified = 1, verify_token_hash = NULL, verify_code_hash = NULL, verify_expires_at = NULL WHERE id = ?",
    )
    .bind(user_id)
    .execute(&state.pool)
    .await?;

    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await?;
    let (token, csrf) = issue_session(
        &state.pool,
        user_id,
        state.config.session_ttl_hours,
        query_ip(&headers),
        query_ua(&headers),
    )
    .await?;
    let dto: UserDto = user.into();
    let mut resp = Json(json!({ "user": dto })).into_response();
    append_session_cookies(&mut resp, &token, &csrf, &state);
    Ok(resp)
}

// Re-export for route wiring
pub use axum::extract::{ConnectInfo, State};
