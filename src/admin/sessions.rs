//! Session monitoring: live presence, heartbeat, individual and bulk revocation.

use axum::extract::{ConnectInfo, Path, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde_json::json;
use std::net::SocketAddr;

use crate::auth::hex_sha256;
use crate::error::{ApiError, ApiResult};
use crate::http_util::{check_csrf, parse_cookies, require_auth};
use crate::state::AppState;

use super::audit::{self, ACTION_SESSION_REVOKED};
use super::{query_ip, query_ua, require_admin};

#[derive(sqlx::FromRow)]
pub struct SessionRow {
    pub token_hash: String,
    pub user_id: i64,
    pub created_at: i64,
    pub expires_at: i64,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub device: Option<String>,
    pub browser: Option<String>,
    pub last_activity_at: Option<i64>,
    pub username: String,
    pub role: String,
    pub status: String,
}

/// Human-readable presence based on the last heartbeat. Online means the user
/// was active within the last minute, idle within 15 minutes, everything else
/// is offline (or the session expired).
pub fn presence_status(row: &SessionRow, now: i64) -> &'static str {
    if row.expires_at <= now {
        return "offline";
    }
    match row.last_activity_at {
        Some(t) if now - t <= 60 => "online",
        Some(t) if now - t <= 900 => "idle",
        _ => "offline",
    }
}

pub fn session_json(row: &SessionRow, now: i64) -> serde_json::Value {
    let iso = |ts: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(ts, 0)
            .map(|d| d.to_rfc3339())
            .unwrap_or_default()
    };
    json!({
        "token_hash": row.token_hash,
        "user_id": row.user_id,
        "username": row.username,
        "role": row.role,
        "user_status": row.status,
        "created_at": iso(row.created_at),
        "expires_at": iso(row.expires_at),
        "last_activity_at": row.last_activity_at.map(iso),
        "ip": row.ip,
        "device": row.device,
        "browser": row.browser,
        "presence": presence_status(row, now),
    })
}

pub async fn select_sessions(state: &AppState, user_id: Option<i64>) -> ApiResult<Vec<SessionRow>> {
    if let Some(uid) = user_id {
        sqlx::query_as::<_, SessionRow>(
            "SELECT s.token_hash, s.user_id, s.created_at, s.expires_at, s.ip, s.user_agent, s.device, s.browser, s.last_activity_at, u.username, u.role, u.status \
             FROM sessions s JOIN users u ON u.id = s.user_id WHERE s.user_id = ? ORDER BY s.last_activity_at DESC",
        )
        .bind(uid)
        .fetch_all(&state.pool)
        .await
        .map_err(Into::into)
    } else {
        sqlx::query_as::<_, SessionRow>(
            "SELECT s.token_hash, s.user_id, s.created_at, s.expires_at, s.ip, s.user_agent, s.device, s.browser, s.last_activity_at, u.username, u.role, u.status \
             FROM sessions s JOIN users u ON u.id = s.user_id ORDER BY s.last_activity_at DESC",
        )
        .fetch_all(&state.pool)
        .await
        .map_err(Into::into)
    }
}

/// Heartbeat used by both app and admin frontends. Updates the session and the
/// user row so presence tracking reflects real activity.
pub async fn heartbeat(
    State(state): State<AppState>,
    headers: HeaderMap,
    ConnectInfo(_addr): ConnectInfo<SocketAddr>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let now = Utc::now().timestamp();
    let cookies = parse_cookies(&headers);
    if let Some(raw) = cookies.get(crate::auth::SESSION_COOKIE) {
        let token_hash = hex_sha256(raw);
        sqlx::query("UPDATE sessions SET last_activity_at = ? WHERE token_hash = ?")
            .bind(now)
            .bind(&token_hash)
            .execute(&state.pool)
            .await?;
    }
    sqlx::query("UPDATE users SET last_activity_at = ? WHERE id = ?")
        .bind(now)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })).into_response())
}

pub async fn list(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let rows = select_sessions(&state, None).await?;
    let now = Utc::now().timestamp();
    let mut online = 0u32;
    let mut idle = 0u32;
    let items: Vec<_> = rows
        .iter()
        .map(|r| {
            let p = presence_status(r, now);
            match p {
                "online" => online += 1,
                "idle" => idle += 1,
                _ => {}
            }
            session_json(r, now)
        })
        .collect();
    Ok(Json(json!({
        "total": items.len(),
        "online": online,
        "idle": idle,
        "offline": items.len().saturating_sub((online + idle) as usize),
        "items": items,
    }))
    .into_response())
}

pub async fn user_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let rows = select_sessions(&state, Some(id)).await?;
    let now = Utc::now().timestamp();
    let items: Vec<_> = rows.iter().map(|r| session_json(r, now)).collect();
    Ok(Json(json!({ "items": items, "total": items.len() })).into_response())
}

pub async fn revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(hash): Path<String>,
) -> ApiResult<Response> {
    let session = require_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let res = sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
        .bind(&hash)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(ApiError::not_found("session not found"));
    }
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_SESSION_REVOKED,
        Some("session"),
        Some(&hash),
        None,
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok(Json(json!({ "revoked": true })).into_response())
}
