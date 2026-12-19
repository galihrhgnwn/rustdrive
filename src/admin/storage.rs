//! Storage management: global overview, per-user table, largest and recent
//! files, orphan detection and user quota administration.

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashSet;

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

use super::require_admin;

#[derive(Deserialize, Default)]
pub struct StorageParams {
    search: Option<String>,
    sort: Option<String>,
    order: Option<String>,
    page: Option<u32>,
    per_page: Option<u32>,
}

pub async fn overview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<StorageParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;

    let total_capacity =
        super::settings::get_i64(&state.pool, super::settings::KEY_MAX_STORAGE_QUOTA_BYTES, 0)
            .await;
    let total_capacity = if total_capacity > 0 {
        total_capacity
    } else {
        sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(SUM(quota_bytes), 0) FROM users WHERE quota_bytes >= 0",
        )
        .fetch_one(&state.pool)
        .await?
    };
    let used: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(quota_used), 0) FROM users")
        .fetch_one(&state.pool)
        .await?;
    let total_files: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM nodes WHERE kind='file' AND deleted_at IS NULL")
            .fetch_one(&state.pool)
            .await?;
    let total_folders: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM nodes WHERE kind='folder' AND deleted_at IS NULL")
            .fetch_one(&state.pool)
            .await?;

    // Largest files overall.
    let largest: Vec<(i64, String, String, i64, Option<String>, i64)> = sqlx::query_as(
        "SELECT n.id, n.name, u.username, n.size_bytes, n.mime_type, n.created_at \
         FROM nodes n JOIN users u ON u.id = n.user_id \
         WHERE n.kind='file' AND n.deleted_at IS NULL \
         ORDER BY n.size_bytes DESC LIMIT 10",
    )
    .fetch_all(&state.pool)
    .await?;
    let largest_json: Vec<_> = largest
        .iter()
        .map(|(id, name, username, size, mime, created)| {
            let iso = chrono::DateTime::<chrono::Utc>::from_timestamp(*created, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default();
            json!({
                "id": id,
                "name": name,
                "owner": username,
                "size_bytes": size,
                "mime_type": mime,
                "created_at": iso,
            })
        })
        .collect();

    // Recently uploaded files.
    let recent: Vec<(i64, String, String, i64, i64)> = sqlx::query_as(
        "SELECT n.id, n.name, u.username, n.size_bytes, n.created_at \
         FROM nodes n JOIN users u ON u.id = n.user_id \
         WHERE n.kind='file' AND n.deleted_at IS NULL \
         ORDER BY n.created_at DESC LIMIT 10",
    )
    .fetch_all(&state.pool)
    .await?;
    let recent_json: Vec<_> = recent
        .iter()
        .map(|(id, name, username, size, created)| {
            let iso = chrono::DateTime::<chrono::Utc>::from_timestamp(*created, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default();
            json!({
                "id": id,
                "name": name,
                "owner": username,
                "size_bytes": size,
                "created_at": iso,
            })
        })
        .collect();

    // Per-user usage table with optional search.
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let mut where_sql = String::new();
    if let Some(s) = params
        .search
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        where_sql = format!(" WHERE u.username LIKE '%{s}%' OR u.email LIKE '%{s}%'");
    }
    let sort_col = match params.sort.as_deref() {
        Some("storage") => "u.quota_used",
        Some("files") => "file_count",
        _ => "u.quota_used",
    };
    let order = if params.order.as_deref() == Some("asc") {
        "ASC"
    } else {
        "DESC"
    };
    let offset = (page - 1) * per_page;
    let total_users: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM users u{where_sql}"))
        .fetch_one(&state.pool)
        .await?;
    let sql = format!(
        "SELECT u.id, u.username, u.email, u.quota_bytes, u.quota_used, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='file' AND n.deleted_at IS NULL) AS file_count, \
         (SELECT COUNT(*) FROM nodes n WHERE n.user_id = u.id AND n.kind='folder' AND n.deleted_at IS NULL) AS folder_count \
         FROM users u{where_sql} ORDER BY {sort_col} {order}, u.id LIMIT {per_page} OFFSET {offset}"
    );
    let rows: Vec<(i64, String, String, i64, i64, i64, i64)> =
        sqlx::query_as(&sql).fetch_all(&state.pool).await?;
    let users_json: Vec<_> = rows
        .iter()
        .map(|(id, username, email, quota, qused, files, folders)| {
            json!({
                "id": id,
                "username": username,
                "email": email,
                "quota_bytes": quota,
                "quota_used": qused,
                "file_count": files,
                "folder_count": folders,
            })
        })
        .collect();

    let capacity = if total_capacity > 0 {
        total_capacity as f64
    } else {
        1.0
    };
    let percent = (used as f64 / capacity * 100.0 * 10.0).round() / 10.0;

    Ok(Json(json!({
        "storage": {
            "total_bytes": total_capacity,
            "used_bytes": used,
            "available_bytes": (total_capacity - used).max(0),
            "percent": percent,
            "total_files": total_files,
            "total_folders": total_folders,
        },
        "largest_files": largest_json,
        "recent_files": recent_json,
        "users": {
            "items": users_json,
            "total": total_users,
            "page": page,
            "per_page": per_page,
        },
    }))
    .into_response())
}

/// Files on disk that are not referenced by any node row. Orphaned blobs can
/// exist after a database restore or a failed purge, and can be reclaimed.
pub async fn orphans(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let mut disk = HashSet::new();
    let mut entries = tokio::fs::read_dir(&state.files_dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        if let Some(name) = entry.file_name().to_str() {
            disk.insert(name.to_string());
        }
    }
    let rows: Vec<String> =
        sqlx::query_scalar("SELECT stored_name FROM nodes WHERE stored_name IS NOT NULL")
            .fetch_all(&state.pool)
            .await?;
    for r in &rows {
        disk.remove(r);
    }
    let mut orphans: Vec<String> = disk.into_iter().collect();
    orphans.sort();
    let mut total_bytes = 0u64;
    for o in &orphans {
        if let Ok(md) = tokio::fs::metadata(state.file_path(o)).await {
            total_bytes += md.len();
        }
    }
    Ok(
        Json(json!({ "orphans": orphans, "count": orphans.len(), "total_bytes": total_bytes }))
            .into_response(),
    )
}

pub async fn inspect_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let row: Option<(i64, String, String, i64, Option<String>, i64, Option<i64>, String)> =
        sqlx::query_as(
            "SELECT n.id, n.name, u.username, n.size_bytes, n.mime_type, n.created_at, n.deleted_at, n.kind \
             FROM nodes n JOIN users u ON u.id = n.user_id WHERE n.id = ?",
        )
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    let row = row.ok_or_else(|| ApiError::not_found("file not found"))?;
    let (fid, name, owner, size, mime, created, deleted, kind) = row;
    let iso = |ts: i64| {
        chrono::DateTime::<chrono::Utc>::from_timestamp(ts, 0)
            .map(|d| d.to_rfc3339())
            .unwrap_or_default()
    };
    Ok(Json(json!({
        "id": fid,
        "name": name,
        "owner": owner,
        "kind": kind,
        "size_bytes": size,
        "mime_type": mime,
        "created_at": iso(created),
        "deleted_at": deleted.map(iso),
    }))
    .into_response())
}

/// Snapshot total storage usage for the day. Called once per day by the
/// dashboard when needed; kept cheap and idempotent.
pub async fn snapshot_today(pool: &sqlx::SqlitePool) -> Result<(), sqlx::Error> {
    let now = Utc::now().timestamp();
    let day = (now / 86400) * 86400;
    let total: i64 = sqlx::query_scalar("SELECT COALESCE(SUM(quota_used), 0) FROM users")
        .fetch_one(pool)
        .await?;
    sqlx::query(
        "INSERT INTO storage_snapshots (day, total_bytes, created_at) VALUES (?, ?, ?) \
         ON CONFLICT(day) DO UPDATE SET total_bytes = excluded.total_bytes",
    )
    .bind(day)
    .bind(total)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}
