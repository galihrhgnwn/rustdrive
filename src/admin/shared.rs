//! Admin shared links management: list all shares across users with filters,
//! plus revocation by an administrator.

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::error::{ApiError, ApiResult};
use crate::http_util::check_csrf;
use crate::state::AppState;

use super::audit::{self, ACTION_SHARE_REVOKED};
use super::{query_ip, query_ua, require_admin};

#[derive(Deserialize, Default)]
pub struct SharedParams {
    search: Option<String>,
    owner: Option<String>,
    status: Option<String>,
    page: Option<u32>,
    per_page: Option<u32>,
}

#[derive(sqlx::FromRow)]
struct ShareRow {
    id: i64,
    token: String,
    node_id: i64,
    file_name: String,
    owner_name: String,
    created_at: i64,
    expires_at: Option<i64>,
    download_count: i64,
    max_downloads: Option<i64>,
    has_password: i64,
    allow_download: i64,
}

fn iso(ts: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(ts, 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default()
}

pub async fn shares_for_user(state: &AppState, user_id: i64) -> ApiResult<Vec<serde_json::Value>> {
    let rows: Vec<ShareRow> = sqlx::query_as(
        "SELECT sh.id, sh.token, sh.node_id, n.name AS file_name, u.username AS owner_name, \
         sh.created_at, sh.expires_at, sh.download_count, sh.max_downloads, \
         CASE WHEN sh.password_hash IS NULL THEN 0 ELSE 1 END AS has_password, sh.allow_download \
         FROM shares sh JOIN nodes n ON n.id = sh.node_id JOIN users u ON u.id = n.user_id \
         WHERE n.user_id = ? ORDER BY sh.created_at DESC",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;
    let now = chrono::Utc::now().timestamp();
    Ok(rows
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "token": r.token,
                "url": format!("/s/{}", r.token),
                "file_name": r.file_name,
                "owner": r.owner_name,
                "created_at": iso(r.created_at),
                "expires_at": r.expires_at.map(iso),
                "download_count": r.download_count,
                "max_downloads": r.max_downloads,
                "has_password": r.has_password != 0,
                "allow_download": r.allow_download != 0,
                "status": if r.expires_at.map(|e| e <= now).unwrap_or(false) { "expired" } else { "active" },
            })
        })
        .collect())
}

pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<SharedParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let mut where_sql = String::new();
    let mut binds: Vec<String> = Vec::new();
    if let Some(s) = params
        .search
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        where_sql.push_str(" AND (n.name LIKE ? OR u.username LIKE ?)");
        binds.push(format!("%{s}%"));
        binds.push(format!("%{s}%"));
    }
    if let Some(o) = params.owner.as_ref().filter(|s| !s.is_empty()) {
        where_sql.push_str(" AND u.username = ?");
        binds.push(o.clone());
    }
    if let Some(st) = params.status.as_deref() {
        if st == "active" {
            where_sql.push_str(" AND (sh.expires_at IS NULL OR sh.expires_at > ?)");
            binds.push(chrono::Utc::now().timestamp().to_string());
        } else if st == "expired" {
            where_sql.push_str(" AND sh.expires_at IS NOT NULL AND sh.expires_at <= ?");
            binds.push(chrono::Utc::now().timestamp().to_string());
        }
    }
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let offset = (page - 1) * per_page;
    let count_sql = format!(
        "SELECT COUNT(*) FROM shares sh JOIN nodes n ON n.id = sh.node_id \
         JOIN users u ON u.id = n.user_id WHERE 1=1{where_sql}"
    );
    let mut q = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        q = q.bind(b);
    }
    let total: i64 = q.fetch_one(&state.pool).await?;
    let sql = format!(
        "SELECT sh.id, sh.token, sh.node_id, n.name AS file_name, u.username AS owner_name, \
         sh.created_at, sh.expires_at, sh.download_count, sh.max_downloads, \
         CASE WHEN sh.password_hash IS NULL THEN 0 ELSE 1 END AS has_password, sh.allow_download \
         FROM shares sh JOIN nodes n ON n.id = sh.node_id JOIN users u ON u.id = n.user_id \
         WHERE 1=1{where_sql} ORDER BY sh.created_at DESC LIMIT {per_page} OFFSET {offset}"
    );
    let mut q = sqlx::query_as::<_, ShareRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    let rows: Vec<ShareRow> = q.fetch_all(&state.pool).await?;
    let now = chrono::Utc::now().timestamp();
    let items: Vec<_> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "token": r.token,
                "node_id": r.node_id,
                "url": format!("/s/{}", r.token),
                "file_name": r.file_name,
                "owner": r.owner_name,
                "created_at": iso(r.created_at),
                "expires_at": r.expires_at.map(iso),
                "download_count": r.download_count,
                "max_downloads": r.max_downloads,
                "has_password": r.has_password != 0,
                "allow_download": r.allow_download != 0,
                "status": if r.expires_at.map(|e| e <= now).unwrap_or(false) { "expired" } else { "active" },
            })
        })
        .collect();
    Ok(
        Json(json!({ "items": items, "total": total, "page": page, "per_page": per_page }))
            .into_response(),
    )
}

pub async fn revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(token): axum::extract::Path<String>,
) -> ApiResult<Response> {
    let session = require_admin(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT n.name, u.username FROM shares sh \
         JOIN nodes n ON n.id = sh.node_id JOIN users u ON u.id = n.user_id \
         WHERE sh.token = ?",
    )
    .bind(&token)
    .fetch_optional(&state.pool)
    .await?;
    let (file_name, owner) = row.ok_or_else(|| ApiError::not_found("share not found"))?;
    let res = sqlx::query("DELETE FROM shares WHERE token = ?")
        .bind(&token)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(ApiError::not_found("share not found"));
    }
    audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        ACTION_SHARE_REVOKED,
        Some("share"),
        Some(&token),
        Some(&file_name),
        "success",
        query_ip(&headers).as_deref(),
        query_ua(&headers).as_deref(),
        Some(json!({ "owner": owner })),
    )
    .await?;
    Ok(Json(json!({ "revoked": true })).into_response())
}
