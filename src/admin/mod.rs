//! Admin panel: RBAC middleware, request metadata helpers and module wiring.
//!
//! Authorization is enforced here and in every admin endpoint through
//! [`require_admin`] and [`require_super_admin`]. Roles live on the user row
//! in the database and are never derived from a username or email.

pub mod audit;
pub mod audit_logs;
pub mod dashboard;
pub mod sessions;
pub mod settings;
pub mod setup;
pub mod shared;
pub mod storage;
pub mod system;
pub mod users;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::error::{ApiError, ApiResult};
use crate::http_util::{require_auth, AuthSession};
use crate::models::UserDto;
use crate::state::AppState;

pub const ROLE_SUPER_ADMIN: &str = "super_admin";
pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_USER: &str = "user";

pub fn is_admin(user: &UserDto) -> bool {
    user.role == ROLE_SUPER_ADMIN || user.role == ROLE_ADMIN
}

/// Middleware that blocks all traffic except the admin area, login and static
/// assets while maintenance mode is enabled in the application settings.
/// Administrators are always allowed through.
pub async fn maintenance_layer(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if !settings::get_bool(&state.pool, settings::KEY_MAINTENANCE_MODE).await {
        return next.run(req).await;
    }
    let path = req.uri().path().to_string();
    let allow = path.starts_with("/admin")
        || path.starts_with("/static")
        || path.starts_with("/api/admin")
        || path.starts_with("/api/auth/login")
        || path.starts_with("/api/auth/logout")
        || path.starts_with("/api/auth/me");
    if allow {
        return next.run(req).await;
    }
    if let Ok(session) = require_auth(&state, req.headers()).await {
        if is_admin(&session.user) {
            return next.run(req).await;
        }
    }
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(serde_json::json!({
            "error": "maintenance mode is enabled",
            "code": "maintenance"
        })),
    )
        .into_response()
}

/// Middleware that blocks normal file and API operations for users who were
/// told to change their password at next login. Only the password change,
/// session teardown and admin endpoints remain reachable.
pub async fn must_change_password_layer(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    if let Ok(session) = require_auth(&state, req.headers()).await {
        if session.user.must_change_password {
            let path = req.uri().path();
            let allow = path.starts_with("/app")
                || path.starts_with("/api/me")
                || path.starts_with("/api/auth/logout")
                || path.starts_with("/api/admin")
                || path.starts_with("/admin")
                || path.starts_with("/static");
            if !allow {
                return (
                    StatusCode::FORBIDDEN,
                    Json(serde_json::json!({
                        "error": "You must change your password before continuing",
                        "code": "must_change_password"
                    })),
                )
                    .into_response();
            }
        }
    }
    next.run(req).await
}

/// Require any administrator role (super_admin or admin).
pub async fn require_admin(state: &AppState, headers: &HeaderMap) -> ApiResult<AuthSession> {
    let session = require_auth(state, headers).await?;
    if !is_admin(&session.user) {
        return Err(ApiError::forbidden("administrator privileges required"));
    }
    Ok(session)
}

/// Require the super_admin role for security-critical operations.
pub async fn require_super_admin(state: &AppState, headers: &HeaderMap) -> ApiResult<AuthSession> {
    let session = require_auth(state, headers).await?;
    if session.user.role != ROLE_SUPER_ADMIN {
        return Err(ApiError::forbidden(
            "super administrator privileges required",
        ));
    }
    Ok(session)
}

/// Best-effort client IP from reverse proxy headers. Caddy sets
/// X-Forwarded-For automatically for proxied requests.
pub fn query_ip(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        })
}

pub fn query_ua(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .filter(|s| !s.is_empty())
}

/// Basic device and browser classification from a user-agent string.
pub fn classify_ua(ua: &str) -> (String, String) {
    let lower = ua.to_lowercase();
    let device = if lower.contains("android") {
        "Android"
    } else if lower.contains("iphone") || lower.contains("ipad") || lower.contains("ios") {
        "iOS"
    } else if lower.contains("windows") {
        "Windows"
    } else if lower.contains("mac os") || lower.contains("macintosh") {
        "macOS"
    } else if lower.contains("linux") {
        "Linux"
    } else {
        "Unknown"
    };
    let browser = if lower.contains("firefox") {
        "Firefox"
    } else if lower.contains("edg/") {
        "Edge"
    } else if lower.contains("chrome") && !lower.contains("chromium") {
        "Chrome"
    } else if lower.contains("chromium") {
        "Chromium"
    } else if lower.contains("safari") {
        "Safari"
    } else {
        "Other"
    };
    (device.to_string(), browser.to_string())
}

/// Full admin router. Each handler enforces its own role requirement so the
/// permission model stays explicit and auditable.
pub fn router() -> axum::Router<AppState> {
    use axum::routing::{delete, get, patch, post, put};
    use axum::Router;

    Router::new()
        .route("/setup", post(setup::setup))
        .route("/setup/status", get(setup::status))
        .route("/heartbeat", post(sessions::heartbeat))
        .route("/dashboard", get(dashboard::overview))
        .route("/users", get(users::list))
        .route("/users/{id}", get(users::detail))
        .route("/users/{id}", patch(users::edit))
        .route("/users/{id}", delete(users::delete_user))
        .route("/users/{id}/reset-password", post(users::reset_password))
        .route("/users/{id}/logout", post(users::force_logout))
        .route("/users/{id}/suspend", post(users::suspend))
        .route("/users/{id}/activate", post(users::activate))
        .route("/users/{id}/quota", put(users::set_quota))
        .route("/users/{id}/sessions", get(sessions::user_sessions))
        .route("/sessions", get(sessions::list))
        .route("/sessions/{hash}", delete(sessions::revoke))
        .route("/storage", get(storage::overview))
        .route("/storage/orphans", get(storage::orphans))
        .route("/storage/files/{id}", get(storage::inspect_file))
        .route("/shared", get(shared::list))
        .route("/shared/{token}", delete(shared::revoke))
        .route("/audit-logs", get(audit_logs::list))
        .route("/audit-logs/export.csv", get(audit_logs::export_csv))
        .route("/system", get(system::health))
        .route("/system/metrics", get(system::metrics))
        .route("/security", get(system::security_overview))
        .route(
            "/security/revoke-suspicious",
            post(system::revoke_suspicious),
        )
        .route("/notifications", get(system::notifications))
        .route("/settings", get(settings::get_endpoint))
        .route("/settings", put(settings::update_endpoint))
}
