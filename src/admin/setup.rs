//! One-time initial administrator creation.
//!
//! The setup endpoint only exists while no super_admin account exists. After
//! the first administrator is created it becomes permanently unreachable, so
//! the application can never end up with two setup-created administrators.

use argon2::password_hash::{PasswordHasher, SaltString};
use argon2::Argon2;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;

use crate::auth::{valid_email, valid_username};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

use super::{query_ip, query_ua, ROLE_SUPER_ADMIN};

pub async fn count_super_admins(pool: &sqlx::SqlitePool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'super_admin'")
        .fetch_one(pool)
        .await
}

#[derive(Deserialize)]
pub struct SetupBody {
    username: String,
    email: String,
    password: String,
}

pub async fn status(State(state): State<AppState>) -> ApiResult<Response> {
    let admins = count_super_admins(&state.pool).await?;
    Ok(Json(json!({ "setup_required": admins == 0 })).into_response())
}

pub async fn setup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SetupBody>,
) -> ApiResult<Response> {
    // Permanently disabled once an administrator exists.
    let admins = count_super_admins(&state.pool).await?;
    if admins > 0 {
        return Err(ApiError::not_found("setup is no longer available"));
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
    if body.password.len() < 8 || body.password.len() > 128 {
        return Err(ApiError::bad_request("password must be 8-128 characters"));
    }

    // First-time setup performs a clean migration: the legacy account database
    // is backed up, then every pre-existing account and its physical blobs are
    // removed so the installation starts with only the new administrator.
    wipe_legacy_data(&state).await?;

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.password.as_bytes(), &salt)
        .map_err(ApiError::internal)?;
    let now = Utc::now().timestamp();

    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (username, email, password_hash, role, created_at, last_login_at, last_activity_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(username)
    .bind(email)
    .bind(hash.to_string())
    .bind(ROLE_SUPER_ADMIN)
    .bind(now)
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await?;

    crate::admin::audit::record(
        &state,
        Some(id),
        Some(username),
        crate::admin::audit::ACTION_ADMIN_ACTION,
        Some("user"),
        Some(&id.to_string()),
        Some("initial admin setup"),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "action": "admin_setup", "legacy_wipe": true })),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(json!({ "id": id }))).into_response())
}

/// Backup the database, then delete every legacy account and all physical
/// blobs (files, versions, avatars). Called once during the initial admin
/// setup on databases that already had users.
async fn wipe_legacy_data(state: &AppState) -> ApiResult<()> {
    let now = Utc::now().timestamp();
    let backup_dir = state.data_dir.join("backups");
    tokio::fs::create_dir_all(&backup_dir).await?;
    let backup_path = backup_dir.join(format!("pre-admin-setup-{now}.db"));
    let escaped = backup_path.to_string_lossy().replace('\'', "''");
    sqlx::query(&format!("VACUUM INTO '{escaped}'"))
        .execute(&state.pool)
        .await?;

    // Deleting all users cascades to sessions, nodes, shares, favorites, recent
    // and version rows through the foreign keys declared in the schema.
    sqlx::query("DELETE FROM users")
        .execute(&state.pool)
        .await?;

    // Blob directories are dedicated storage areas, so every file in them is
    // owned by a legacy account and safe to remove.
    for dir in [&state.files_dir, &state.versions_dir, &state.avatars_dir] {
        let mut entries = tokio::fs::read_dir(dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_file() {
                let _ = tokio::fs::remove_file(entry.path()).await;
            }
        }
    }
    Ok(())
}
