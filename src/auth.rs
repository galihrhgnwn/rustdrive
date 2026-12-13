use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use chrono::Utc;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::time::Duration;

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
/// missing, expired, or invalid. Expired sessions are deleted lazily.
pub async fn user_from_session(pool: &sqlx::SqlitePool, raw: Option<&str>) -> Option<SessionData> {
    let raw = raw?;
    if raw.is_empty() || raw.len() > 128 {
        return None;
    }
    let token_hash = hex_sha256(raw);
    let row: Option<SessionRow> = sqlx::query_as(
        "SELECT user_id, csrf_token, expires_at FROM sessions WHERE token_hash = ?",
    )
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
    Some(SessionData {
        user: user.into(),
        csrf: row.csrf_token,
    })
}

async fn issue_session(pool: &sqlx::SqlitePool, user_id: i64, ttl_hours: i64) -> ApiResult<(String, String)> {
    let token = random_hex(32);
    let csrf = random_hex(16);
    let token_hash = hex_sha256(&token);
    let now = Utc::now().timestamp();
    let exp = now + ttl_hours * 3600;
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, csrf_token, created_at, expires_at) \n         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&token_hash)
    .bind(user_id)
    .bind(&csrf)
    .bind(now)
    .bind(exp)
    .execute(pool)
    .await?;
    Ok((token, csrf))
}

pub(crate) fn valid_username(u: &str) -> bool {
    (3..=32).contains(&u.len())
        && u
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

pub(crate) fn valid_email(e: &str) -> bool {
    e.len() <= 255 && e.contains('@') && !e.starts_with('@') && !e.ends_with('@')
}

fn valid_password(p: &str) -> bool {
    (8..=128).contains(&p.len())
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
    Json(body): Json<RegisterBody>,
) -> ApiResult<Response> {
    if !state.limiter.allow(&format!("register:{addr}"), 10, Duration::from_secs(300)) {
        return Err(ApiError::too_many());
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

    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM users WHERE username = ? OR email = ? LIMIT 1",
    )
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
    let user_id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (username, email, password_hash, created_at) VALUES (?, ?, ?, ?) \n         RETURNING id",
    )
    .bind(username)
    .bind(email)
    .bind(&hash)
    .bind(now)
    .fetch_one(&state.pool)
    .await?;

    let (token, csrf) = issue_session(&state.pool, user_id, state.config.session_ttl_hours).await?;
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&state.pool)
        .await?;
    let dto: UserDto = user.into();
    let mut resp = Json(json!({ "user": dto })).into_response();
    append_session_cookies(&mut resp, &token, &csrf, &state);
    Ok(resp)
}

#[derive(Deserialize)]
pub struct LoginBody {
    identifier: String,
    password: String,
}

pub async fn login(
    State(state): axum::extract::State<AppState>,
    ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    Json(body): Json<LoginBody>,
) -> ApiResult<Response> {
    if !state.limiter.allow(&format!("login:{addr}"), 10, Duration::from_secs(300)) {
        return Err(ApiError::too_many());
    }
    let identifier = body.identifier.trim();
    if identifier.is_empty() || body.password.is_empty() {
        return Err(ApiError::bad_request("identifier and password are required"));
    }

    let user: Option<User> = sqlx::query_as(
        "SELECT * FROM users WHERE username = ? OR email = ? LIMIT 1",
    )
    .bind(identifier)
    .bind(identifier)
    .fetch_optional(&state.pool)
    .await?;

    let user = match user {
        Some(u) => u,
        None => return Err(ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", "invalid username/email or password")),
    };

    let parsed = PasswordHash::new(&user.password_hash).map_err(|_| ApiError::unauthorized())?;
    if Argon2::default()
        .verify_password(body.password.as_bytes(), &parsed)
        .is_err()
    {
        return Err(ApiError::new(StatusCode::UNAUTHORIZED, "invalid_credentials", "invalid username/email or password"));
    }

    let (token, csrf) = issue_session(&state.pool, user.id, state.config.session_ttl_hours).await?;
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

/// Placeholder endpoint for password recovery. Email transmission is not
/// implemented yet, so this always responds 501 with a clear message.
pub async fn forgot_password(Json(_body): Json<ForgotBody>) -> ApiResult<Response> {
    Err(ApiError::not_implemented("password recovery is not implemented yet"))
}

// Re-export for route wiring
pub use axum::extract::{ConnectInfo, State};
