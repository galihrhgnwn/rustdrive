//! Admin user management: list, detail, edit, quota, reset password, sessions,
//! suspension, activation and deletion.

use argon2::password_hash::{PasswordHasher, SaltString};
use argon2::Argon2;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;

use crate::auth::{valid_email, valid_username};
use crate::error::{ApiError, ApiResult};
use crate::http_util::check_csrf;
use crate::state::AppState;

use super::audit::{
    self, ACTION_ACCOUNT_ACTIVATED, ACTION_ACCOUNT_DELETED, ACTION_ACCOUNT_SUSPENDED,
    ACTION_ADMIN_ACTION, ACTION_PASSWORD_RESET, ACTION_ROLE_CHANGED, ACTION_SESSION_REVOKED,
};
use super::settings::{get_i64 as setting_i64, KEY_PASSWORD_MIN_LENGTH};
use super::{query_ip, query_ua, require_admin, require_super_admin, ROLE_ADMIN, ROLE_SUPER_ADMIN};

#[derive(sqlx::FromRow)]
struct UserRow {
    id: i64,
    username: String,
    email: String,
    role: String,
    status: String,
    quota_bytes: i64,
    quota_used: i64,
    created_at: i64,
    last_login_at: Option<i64>,
    last_activity_at: Option<i64>,
    avatar: Option<String>,
    must_change_password: i64,
    twofa_enabled: i64,
    file_count: i64,
    folder_count: i64,
}

fn iso(ts: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(ts, 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default()
}

fn user_row_json(u: &UserRow) -> serde_json::Value {
    json!({
        "id": u.id,
        "username": u.username,
        "email": u.email,
        "role": u.role,
        "status": u.status,
        "quota_bytes": u.quota_bytes,
        "quota_used": u.quota_used,
        "created_at": iso(u.created_at),
        "last_login_at": u.last_login_at.map(iso),
        "last_activity_at": u.last_activity_at.map(iso),
        "avatar": u.avatar,
        "must_change_password": u.must_change_password != 0,
        "twofa_enabled": u.twofa_enabled != 0,
        "file_count": u.file_count,
        "folder_count": u.folder_count,
    })
}

async fn fetch_user_row(state: &AppState, id: i64) -> ApiResult<UserRow> {
    let sql = "SELECT u.id, u.username, u.email, u.role, u.status, u.quota_bytes, u.quota_used, \
         u.created_at, u.last_login_at, u.last_activity_at, u.avatar, u.must_change_password, u.twofa_enabled, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='file' AND n.deleted_at IS NULL) AS file_count, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='folder' AND n.deleted_at IS NULL) AS folder_count \
         FROM users u WHERE u.id = ?";
    sqlx::query_as::<_, UserRow>(sql)
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("user not found"))
}

async fn audit_events_for_user(
    state: &AppState,
    user_id: i64,
    limit: i64,
) -> ApiResult<Vec<serde_json::Value>> {
    let rows: Vec<super::audit_logs::AuditRow> = sqlx::query_as(
        "SELECT id, actor_user_id, actor_name, action, target_type, target_id, target_name, status, ip, user_agent, metadata, created_at \
         FROM audit_logs WHERE actor_user_id = ? ORDER BY created_at DESC, id DESC LIMIT ?",
    )
    .bind(user_id)
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows
        .iter()
        .map(super::audit_logs::AuditRow::to_json)
        .collect())
}

async fn sessions_for_user(state: &AppState, user_id: i64) -> ApiResult<serde_json::Value> {
    let rows = super::sessions::select_sessions(state, Some(user_id)).await?;
    let now = chrono::Utc::now().timestamp();
    let items: Vec<_> = rows
        .iter()
        .map(|r| super::sessions::session_json(r, now))
        .collect();
    Ok(json!({ "items": items, "total": items.len() }))
}

#[derive(Deserialize, Default)]
pub struct ListParams {
    search: Option<String>,
    role: Option<String>,
    status: Option<String>,
    sort: Option<String>,
    order: Option<String>,
    page: Option<u32>,
    per_page: Option<u32>,
}

fn build_filters(p: &ListParams) -> (String, Vec<String>) {
    let mut clauses = Vec::new();
    let mut binds = Vec::new();
    if let Some(search) = p
        .search
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        clauses.push("(u.username LIKE ? OR u.email LIKE ?)".to_string());
        binds.push(format!("%{search}%"));
        binds.push(format!("%{search}%"));
    }
    if let Some(role) = p.role.as_ref().filter(|s| !s.is_empty()) {
        clauses.push("u.role = ?".to_string());
        binds.push(role.clone());
    }
    if let Some(status) = p.status.as_ref().filter(|s| !s.is_empty()) {
        clauses.push("u.status = ?".to_string());
        binds.push(status.clone());
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", clauses.join(" AND "))
    };
    (where_sql, binds)
}

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<ListParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let (where_sql, binds) = build_filters(&params);
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);

    let total: i64 = {
        let sql = format!("SELECT COUNT(*) FROM users u{where_sql}");
        let mut q = sqlx::query_scalar::<_, i64>(&sql);
        for b in &binds {
            q = q.bind(b);
        }
        q.fetch_one(&state.pool).await?
    };

    let sort_col = match params.sort.as_deref() {
        Some("storage_usage") => "u.quota_used",
        Some("username") => "u.username",
        _ => "u.created_at",
    };
    let order = if params.order.as_deref() == Some("asc") {
        "ASC"
    } else {
        "DESC"
    };
    let offset = (page - 1) * per_page;
    let sql = format!(
        "SELECT u.id, u.username, u.email, u.role, u.status, u.quota_bytes, u.quota_used, \
         u.created_at, u.last_login_at, u.last_activity_at, u.avatar, u.must_change_password, u.twofa_enabled, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='file' AND n.deleted_at IS NULL) AS file_count, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='folder' AND n.deleted_at IS NULL) AS folder_count \
         FROM users u{where_sql} ORDER BY {sort_col} {order}, u.id DESC LIMIT {per_page} OFFSET {offset}"
    );
    let mut q = sqlx::query_as::<_, UserRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    let rows: Vec<UserRow> = q.fetch_all(&state.pool).await?;
    let items: Vec<_> = rows.iter().map(user_row_json).collect();
    Ok(
        Json(json!({ "items": items, "total": total, "page": page, "per_page": per_page }))
            .into_response(),
    )
}

pub async fn detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let row = fetch_user_row(&state, id).await?;
    let activities = audit_events_for_user(&state, id, 20).await?;
    let sessions = sessions_for_user(&state, id).await?;
    let shares = super::shared::shares_for_user(&state, id).await?;
    let largest: Vec<(i64, String, i64, Option<String>, i64)> = sqlx::query_as(
        "SELECT id, name, size_bytes, mime_type, created_at FROM nodes \
         WHERE user_id = ? AND kind='file' AND deleted_at IS NULL ORDER BY size_bytes DESC LIMIT 5",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let largest_files: Vec<_> = largest
        .iter()
        .map(|(fid, name, size, mime, created)| {
            json!({
                "id": fid,
                "name": name,
                "size_bytes": size,
                "mime_type": mime,
                "created_at": iso(*created),
            })
        })
        .collect();
    Ok(Json(json!({
        "user": user_row_json(&row),
        "activities": activities,
        "sessions": sessions,
        "shares": shares,
        "largest_files": largest_files,
    }))
    .into_response())
}

#[derive(Deserialize)]
pub struct EditBody {
    username: Option<String>,
    email: Option<String>,
    role: Option<String>,
}

pub async fn edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<EditBody>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = fetch_user_row(&state, id).await?;

    if id == session.user.id && body.role.is_some() {
        return Err(ApiError::bad_request("cannot change your own role"));
    }

    let mut username = row.username.clone();
    let mut email = row.email.clone();
    if let Some(name) = body
        .username
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        if !valid_username(name) {
            return Err(ApiError::bad_request("invalid username"));
        }
        let clash: Option<i64> =
            sqlx::query_scalar("SELECT id FROM users WHERE username = ? AND id != ?")
                .bind(name)
                .bind(id)
                .fetch_optional(&state.pool)
                .await?;
        if clash.is_some() {
            return Err(ApiError::conflict(
                "username_taken",
                "username already taken",
            ));
        }
        username = name.to_string();
    }
    if let Some(e) = body
        .email
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        if !valid_email(e) {
            return Err(ApiError::bad_request("invalid email"));
        }
        let clash: Option<i64> =
            sqlx::query_scalar("SELECT id FROM users WHERE email = ? AND id != ?")
                .bind(e)
                .bind(id)
                .fetch_optional(&state.pool)
                .await?;
        if clash.is_some() {
            return Err(ApiError::conflict("email_taken", "email already taken"));
        }
        email = e.to_string();
    }

    let mut role = row.role.clone();
    if let Some(r) = body.role.as_deref() {
        if !matches!(r, "user" | "admin" | "super_admin") {
            return Err(ApiError::bad_request("invalid role"));
        }
        if r != role {
            if role == ROLE_SUPER_ADMIN {
                let admins = super::setup::count_super_admins(&state.pool).await?;
                if admins <= 1 {
                    return Err(ApiError::bad_request(
                        "cannot demote the last super administrator",
                    ));
                }
            }
            role = r.to_string();
            audit::record(
                &state,
                Some(session.user.id),
                Some(&session.user.username),
                ACTION_ROLE_CHANGED,
                Some("user"),
                Some(&id.to_string()),
                Some(&username),
                "success",
                query_ip(&headers).as_deref(),
                query_ua(&headers).as_deref(),
                Some(json!({ "from": row.role, "to": role })),
            )
            .await?;
        }
    }

    sqlx::query("UPDATE users SET username = ?, email = ?, role = ? WHERE id = ?")
        .bind(&username)
        .bind(&email)
        .bind(&role)
        .bind(id)
        .execute(&state.pool)
        .await?;
    let row = fetch_user_row(&state, id).await?;
    Ok(Json(json!({ "user": user_row_json(&row) })).into_response())
}

#[derive(Deserialize)]
pub struct ResetPasswordBody {
    new_password: String,
    must_change: Option<bool>,
}

pub async fn reset_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<ResetPasswordBody>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = fetch_user_row(&state, id).await?;
    let min_len = setting_i64(&state.pool, KEY_PASSWORD_MIN_LENGTH, 8).await as usize;
    if body.new_password.len() < min_len || body.new_password.len() > 128 {
        return Err(ApiError::bad_request(format!(
            "password must be at least {min_len} characters"
        )));
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(body.new_password.as_bytes(), &salt)
        .map_err(ApiError::internal)?;
    let must = if body.must_change.unwrap_or(false) {
        1
    } else {
        0
    };
    sqlx::query("UPDATE users SET password_hash = ?, must_change_password = ? WHERE id = ?")
        .bind(hash.to_string())
        .bind(must)
        .bind(id)
        .execute(&state.pool)
        .await?;
    let affected = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?
        .rows_affected();
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_PASSWORD_RESET,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "sessions_revoked": affected, "must_change": must != 0 })),
    )
    .await?;
    Ok(
        Json(json!({ "ok": true, "sessions_revoked": affected, "must_change": must != 0 }))
            .into_response(),
    )
}

pub async fn force_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = fetch_user_row(&state, id).await?;
    let affected = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?
        .rows_affected();
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_SESSION_REVOKED,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "sessions_revoked": affected })),
    )
    .await?;
    Ok(Json(json!({ "revoked": affected })).into_response())
}

pub async fn suspend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = fetch_user_row(&state, id).await?;
    if id == session.user.id {
        return Err(ApiError::bad_request("cannot suspend your own account"));
    }
    if row.role == ROLE_SUPER_ADMIN {
        return Err(ApiError::bad_request(
            "cannot suspend a super administrator",
        ));
    }
    sqlx::query("UPDATE users SET status = 'suspended' WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;
    let affected = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?
        .rows_affected();
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_ACCOUNT_SUSPENDED,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "sessions_revoked": affected })),
    )
    .await?;
    Ok(Json(json!({ "ok": true, "sessions_revoked": affected })).into_response())
}

pub async fn activate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = fetch_user_row(&state, id).await?;
    sqlx::query("UPDATE users SET status = 'active' WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_ACCOUNT_ACTIVATED,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok(Json(json!({ "ok": true })).into_response())
}

pub async fn delete_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    if id == session.user.id {
        return Err(ApiError::bad_request("cannot delete your own account"));
    }
    let row = fetch_user_row(&state, id).await?;
    if row.role == ROLE_SUPER_ADMIN || row.role == ROLE_ADMIN {
        return Err(ApiError::bad_request(
            "administrator accounts cannot be deleted",
        ));
    }
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await?;
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_ACCOUNT_DELETED,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "legacy_blobs_preserved": true })),
    )
    .await?;
    Ok(Json(json!({ "deleted": true })).into_response())
}

#[derive(Deserialize)]
pub struct QuotaBody {
    quota_bytes: i64,
}

pub async fn set_quota(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<QuotaBody>,
) -> ApiResult<Response> {
    let session = require_super_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    if body.quota_bytes < -1 {
        return Err(ApiError::bad_request(
            "quota must be -1 (unlimited) or a non-negative byte count",
        ));
    }
    let row = fetch_user_row(&state, id).await?;
    sqlx::query("UPDATE users SET quota_bytes = ? WHERE id = ?")
        .bind(body.quota_bytes)
        .bind(id)
        .execute(&state.pool)
        .await?;
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_ADMIN_ACTION,
        Some("user"),
        Some(&id.to_string()),
        Some(&row.username),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "action": "set_quota", "quota_bytes": body.quota_bytes })),
    )
    .await?;
    Ok(Json(json!({ "ok": true, "quota_bytes": body.quota_bytes })).into_response())
}
