//! Application settings stored in the `app_settings` table.
//!
//! Values are read from the database on every request that needs them, so a
//! runtime change takes effect immediately without a restart. The admin UI
//! writes through the whitelisted endpoint below, which validates each key.

use std::collections::HashMap;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde_json::json;

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

use super::{query_ip, query_ua, require_admin, require_super_admin};

pub const KEY_APP_NAME: &str = "app_name";
pub const KEY_APP_LOGO: &str = "app_logo";
pub const KEY_REGISTRATION_ENABLED: &str = "registration_enabled";
pub const KEY_MAINTENANCE_MODE: &str = "maintenance_mode";
pub const KEY_MAX_UPLOAD_MB: &str = "max_upload_mb";
pub const KEY_DEFAULT_QUOTA_BYTES: &str = "default_quota_bytes";
pub const KEY_ALLOWED_EXTENSIONS: &str = "allowed_extensions";
pub const KEY_MAX_STORAGE_QUOTA_BYTES: &str = "max_storage_quota_bytes";
pub const KEY_SESSION_TTL_HOURS: &str = "session_ttl_hours";
pub const KEY_MAX_LOGIN_ATTEMPTS: &str = "max_login_attempts";
pub const KEY_PASSWORD_MIN_LENGTH: &str = "password_min_length";
pub const KEY_TWOFA_POLICY: &str = "twofa_policy";
pub const KEY_DEFAULT_USER_ROLE: &str = "default_user_role";
pub const KEY_PUBLIC_SHARING_ENABLED: &str = "public_sharing_enabled";
pub const KEY_MAX_SHARE_EXPIRATION_DAYS: &str = "max_share_expiration_days";
pub const KEY_TIMEZONE: &str = "timezone";

pub const SETTING_KEYS: [&str; 16] = [
    KEY_APP_NAME,
    KEY_APP_LOGO,
    KEY_REGISTRATION_ENABLED,
    KEY_MAINTENANCE_MODE,
    KEY_MAX_UPLOAD_MB,
    KEY_DEFAULT_QUOTA_BYTES,
    KEY_ALLOWED_EXTENSIONS,
    KEY_MAX_STORAGE_QUOTA_BYTES,
    KEY_SESSION_TTL_HOURS,
    KEY_MAX_LOGIN_ATTEMPTS,
    KEY_PASSWORD_MIN_LENGTH,
    KEY_TWOFA_POLICY,
    KEY_DEFAULT_USER_ROLE,
    KEY_PUBLIC_SHARING_ENABLED,
    KEY_MAX_SHARE_EXPIRATION_DAYS,
    KEY_TIMEZONE,
];

pub async fn list(pool: &sqlx::SqlitePool) -> Result<HashMap<String, String>, sqlx::Error> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM app_settings")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

pub async fn get(pool: &sqlx::SqlitePool, key: &str) -> String {
    sqlx::query_scalar::<_, String>("SELECT value FROM app_settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub async fn get_i64(pool: &sqlx::SqlitePool, key: &str, default: i64) -> i64 {
    get(pool, key).await.parse::<i64>().unwrap_or(default)
}

pub async fn get_bool(pool: &sqlx::SqlitePool, key: &str) -> bool {
    get(pool, key).await == "1"
}

/// Free quota bytes for a user, or None when the quota is unlimited (-1).
pub async fn quota_available(
    pool: &sqlx::SqlitePool,
    user_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let row: Option<(i64, i64)> =
        sqlx::query_as("SELECT quota_bytes, quota_used FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    let Some((quota, used)) = row else {
        return Ok(Some(0));
    };
    if quota < 0 {
        return Ok(None);
    }
    Ok(Some((quota - used).max(0)))
}

/// Validate a settings update before it touches the database. Returns a
/// human-readable reason when a key or value is rejected.
pub fn validate_update(map: &HashMap<String, String>) -> Result<(), String> {
    for (k, v) in map {
        if !SETTING_KEYS.contains(&k.as_str()) {
            return Err(format!("unknown setting key {k}"));
        }
        let ok = match k.as_str() {
            KEY_APP_NAME => !v.trim().is_empty() && v.len() <= 60,
            KEY_APP_LOGO => v.len() <= 200,
            KEY_REGISTRATION_ENABLED | KEY_MAINTENANCE_MODE | KEY_PUBLIC_SHARING_ENABLED => {
                matches!(v.as_str(), "0" | "1")
            }
            KEY_MAX_UPLOAD_MB
            | KEY_SESSION_TTL_HOURS
            | KEY_MAX_LOGIN_ATTEMPTS
            | KEY_MAX_SHARE_EXPIRATION_DAYS => v.parse::<i64>().map(|n| n >= 1).unwrap_or(false),
            KEY_PASSWORD_MIN_LENGTH => v
                .parse::<i64>()
                .map(|n| (6..=128).contains(&n))
                .unwrap_or(false),
            KEY_DEFAULT_QUOTA_BYTES | KEY_MAX_STORAGE_QUOTA_BYTES => {
                v.parse::<i64>().map(|n| n >= 0).unwrap_or(false)
            }
            KEY_ALLOWED_EXTENSIONS => {
                let parts: Vec<&str> = v
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .collect();
                parts.len() <= 100 && parts.iter().all(|p| p.len() <= 16 && !p.contains(' '))
            }
            KEY_TWOFA_POLICY => matches!(v.as_str(), "optional" | "required" | "disabled"),
            KEY_DEFAULT_USER_ROLE => matches!(v.as_str(), "user" | "admin"),
            KEY_TIMEZONE => !v.trim().is_empty() && v.len() <= 64,
            _ => false,
        };
        if !ok {
            return Err(format!("invalid value for setting {k}"));
        }
    }
    Ok(())
}

pub async fn apply(
    pool: &sqlx::SqlitePool,
    map: &HashMap<String, String>,
) -> Result<(), sqlx::Error> {
    let now = Utc::now().timestamp();
    for (k, v) in map {
        sqlx::query(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?, ?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(k)
        .bind(v)
        .bind(now)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn get_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let _ = require_admin(&state, &headers).await?;
    let settings = list(&state.pool).await?;
    Ok(Json(json!({ "settings": settings })).into_response())
}

#[derive(serde::Deserialize)]
pub struct UpdateBody {
    settings: HashMap<String, String>,
}

pub async fn update_endpoint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdateBody>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    validate_update(&body.settings).map_err(ApiError::bad_request)?;
    apply(&state.pool, &body.settings).await?;
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_SETTINGS_CHANGED,
        Some("settings"),
        None,
        None,
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "keys": body.settings.keys().collect::<Vec<_>>() })),
    )
    .await?;
    let settings = list(&state.pool).await?;
    Ok(Json(json!({ "settings": settings })).into_response())
}
