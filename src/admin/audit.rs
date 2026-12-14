//! Append-only audit logging.
//!
//! Every important action in the application writes a row into `audit_logs`.
//! There is deliberately no update or delete path for these rows, so a
//! recorded event is permanent. All reading happens through the admin API,
//! which only ever filters and pages over existing rows.

use crate::state::AppState;
use serde_json::Value;

/// Insert one audit record. Callers that only want best-effort logging may
/// ignore the returned error; the write itself is a plain INSERT.
pub async fn record(
    state: &AppState,
    actor_user_id: Option<i64>,
    actor_name: Option<&str>,
    action: &str,
    target_type: Option<&str>,
    target_id: Option<&str>,
    target_name: Option<&str>,
    status: &str,
    ip: Option<&str>,
    user_agent: Option<&str>,
    metadata: Option<Value>,
) -> Result<(), sqlx::Error> {
    let now = chrono::Utc::now().timestamp();
    sqlx::query(
        "INSERT INTO audit_logs \
         (actor_user_id, actor_name, action, target_type, target_id, target_name, status, ip, user_agent, metadata, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(actor_user_id)
    .bind(actor_name)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(target_name)
    .bind(status)
    .bind(ip)
    .bind(user_agent)
    .bind(metadata.map(|v| v.to_string()))
    .bind(now)
    .execute(&state.pool)
    .await?;
    Ok(())
}

// Common action labels, defined once so every caller stays consistent.
pub const ACTION_LOGIN: &str = "login";
pub const ACTION_LOGIN_FAILED: &str = "login_failed";
pub const ACTION_LOGOUT: &str = "logout";
pub const ACTION_PASSWORD_CHANGED: &str = "password_changed";
pub const ACTION_PASSWORD_RESET: &str = "password_reset";
pub const ACTION_ROLE_CHANGED: &str = "role_changed";
pub const ACTION_ACCOUNT_SUSPENDED: &str = "account_suspended";
pub const ACTION_ACCOUNT_ACTIVATED: &str = "account_activated";
pub const ACTION_ACCOUNT_DELETED: &str = "account_deleted";
pub const ACTION_FILE_UPLOAD: &str = "file_upload";
pub const ACTION_FILE_DOWNLOAD: &str = "file_download";
pub const ACTION_FILE_DELETE: &str = "file_delete";
pub const ACTION_SHARE_CREATED: &str = "share_created";
pub const ACTION_SHARE_REVOKED: &str = "share_revoked";
pub const ACTION_ADMIN_ACTION: &str = "admin_action";
pub const ACTION_SETTINGS_CHANGED: &str = "settings_changed";
pub const ACTION_SESSION_REVOKED: &str = "session_revoked";
pub const ACTION_TWOFA_ENABLED: &str = "twofa_enabled";
pub const ACTION_TWOFA_DISABLED: &str = "twofa_disabled";
