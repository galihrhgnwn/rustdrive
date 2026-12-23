// Extra library features: trash/recycle bin, favorites, recent files, version
// history, and storage usage statistics. Every endpoint is authenticated and
// mutations require CSRF. Trashed subtrees are soft-deleted (deleted_at set on
// all rows) so restore is possible; permanent delete removes blobs, version
// snapshots, and releases quota. Expired trash is purged lazily on list.

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde_json::json;

use crate::error::{ApiError, ApiResult};
use crate::files::{collect_subtree_files, owned_node};
use crate::http_util::{check_csrf, require_auth};
use crate::models::{Node, NodeDto};
use crate::state::AppState;

fn iso(ts: i64) -> String {
    chrono::DateTime::<Utc>::from_timestamp(ts, 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default()
}

/// Categorize a file for storage breakdown / search type filters.
pub(crate) fn categorize(name: &str, mime: Option<&str>) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    let m = mime.unwrap_or("").to_lowercase();
    if m.starts_with("image/")
        || matches!(
            ext.as_str(),
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif"
        )
    {
        "images"
    } else if m.starts_with("video/")
        || matches!(ext.as_str(), "mp4" | "webm" | "ogv" | "mov" | "m4v")
    {
        "videos"
    } else if m.starts_with("audio/")
        || matches!(
            ext.as_str(),
            "mp3" | "wav" | "oga" | "m4a" | "flac" | "opus" | "aac"
        )
    {
        "audio"
    } else if ext == "pdf" || m == "application/pdf" {
        "docs"
    } else if matches!(
        ext.as_str(),
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz"
    ) {
        "archives"
    } else if matches!(
        ext.as_str(),
        "js" | "mjs"
            | "cjs"
            | "jsx"
            | "ts"
            | "tsx"
            | "rs"
            | "py"
            | "java"
            | "c"
            | "h"
            | "cpp"
            | "cc"
            | "cxx"
            | "hpp"
            | "cs"
            | "go"
            | "php"
            | "rb"
            | "kt"
            | "kts"
            | "swift"
            | "dart"
            | "lua"
            | "sh"
            | "bash"
            | "zsh"
            | "sql"
            | "html"
            | "htm"
            | "vue"
            | "css"
            | "scss"
            | "sass"
            | "less"
            | "json"
            | "xml"
            | "yml"
            | "yaml"
            | "toml"
            | "ini"
            | "env"
            | "properties"
            | "conf"
            | "nginx"
            | "cfg"
            | "dockerfile"
    ) {
        "code"
    } else if matches!(ext.as_str(), "md" | "markdown" | "txt" | "text" | "log") {
        "docs"
    } else {
        "other"
    }
}

pub(crate) async fn purge_expired(state: &AppState, now: i64) -> ApiResult<()> {
    let retention = state.config.trash_retention_days.saturating_mul(86400);
    let cutoff = now.saturating_sub(retention);
    let rows: Vec<Node> =
        sqlx::query_as("SELECT * FROM nodes WHERE deleted_at IS NOT NULL AND deleted_at <= ?")
            .bind(cutoff)
            .fetch_all(&state.pool)
            .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let trashed: HashSet<i64> = rows.iter().map(|n| n.id).collect();
    for n in rows {
        let parent_trashed = matches!(n.parent_id, Some(p) if trashed.contains(&p));
        if !parent_trashed {
            purge_node(state, &n).await?;
        }
    }
    Ok(())
}

/// Permanently delete a node and its whole subtree: stored blobs, version
/// snapshots, DB rows (shares/favorites/recent cascade), and release quota.
async fn purge_node(state: &AppState, node: &Node) -> ApiResult<()> {
    let files = collect_subtree_files(state, node.user_id, node.id).await?;
    let mut total = 0i64;
    let mut ids: Vec<i64> = Vec::with_capacity(files.len());
    for f in &files {
        if let Some(stored) = &f.stored_name {
            let _ = tokio::fs::remove_file(state.file_path(stored)).await;
        }
        let versions: Vec<(String,)> =
            sqlx::query_as("SELECT stored_name FROM versions WHERE node_id = ?")
                .bind(f.id)
                .fetch_all(&state.pool)
                .await?;
        for (v,) in versions {
            let _ = tokio::fs::remove_file(state.version_path(&v)).await;
        }
        total += f.size_bytes;
        ids.push(f.id);
    }
    if !ids.is_empty() {
        let placeholders = vec!["?"; ids.len()].join(",");
        let sql = format!("DELETE FROM nodes WHERE id IN ({placeholders})");
        let mut q = sqlx::query(&sql);
        for id in &ids {
            q = q.bind(id);
        }
        q.execute(&state.pool).await?;
        if total > 0 {
            sqlx::query("UPDATE users SET quota_used = MAX(0, quota_used - ?) WHERE id = ?")
                .bind(total)
                .bind(node.user_id)
                .execute(&state.pool)
                .await?;
        }
    }
    Ok(())
}

pub(crate) async fn resolve_name(
    state: &AppState,
    user_id: i64,
    parent_id: Option<i64>,
    name: &str,
    self_id: i64,
) -> ApiResult<String> {
    let mut candidate = name.to_string();
    let mut n = 1u32;
    loop {
        let exists: Option<i64> = match parent_id {
            Some(p) => {
                sqlx::query_scalar(
                    "SELECT id FROM nodes WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL \n                     AND name = ? AND id != ? LIMIT 1",
                )
                .bind(user_id)
                .bind(p)
                .bind(&candidate)
                .bind(self_id)
                .fetch_optional(&state.pool)
                .await?
            }
            None => {
                sqlx::query_scalar(
                    "SELECT id FROM nodes WHERE user_id = ? AND parent_id IS NULL AND deleted_at IS NULL \n                     AND name = ? AND id != ? LIMIT 1",
                )
                .bind(user_id)
                .bind(&candidate)
                .bind(self_id)
                .fetch_optional(&state.pool)
                .await?
            }
        };
        if exists.is_none() {
            return Ok(candidate);
        }
        candidate = format!("{} ({n})", name.trim_end());
        n += 1;
        if n > 1000 {
            return Err(ApiError::internal("name conflict resolution failed"));
        }
    }
}

// Trash helpers: list, restore, empty and permanent delete.
pub async fn list_trash(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    purge_expired(&state, Utc::now().timestamp()).await?;
    let rows: Vec<Node> = sqlx::query_as(
        "SELECT * FROM nodes WHERE user_id = ? AND deleted_at IS NOT NULL ORDER BY deleted_at DESC",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;
    let items: Vec<NodeDto> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "items": items })).into_response())
}

pub async fn restore(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_none() {
        return Err(ApiError::bad_request("node is not in trash"));
    }
    if let Some(p) = node.parent_id {
        let parent_deleted: Option<Option<i64>> =
            sqlx::query_scalar("SELECT deleted_at FROM nodes WHERE id = ? AND user_id = ?")
                .bind(p)
                .bind(session.user.id)
                .fetch_optional(&state.pool)
                .await?;
        if matches!(parent_deleted, Some(Some(_))) {
            return Err(ApiError::bad_request("restore the parent folder first"));
        }
    }
    let now = Utc::now().timestamp();
    let name = resolve_name(&state, session.user.id, node.parent_id, &node.name, node.id).await?;
    let files = collect_subtree_files(&state, session.user.id, node.id).await?;
    for f in files {
        let nm = if f.id == node.id {
            name.clone()
        } else {
            f.name
        };
        sqlx::query("UPDATE nodes SET deleted_at = NULL, name = ?, updated_at = ? WHERE id = ?")
            .bind(nm)
            .bind(now)
            .bind(f.id)
            .execute(&state.pool)
            .await?;
    }
    let restored: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(node.id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "node": NodeDto::from(restored) })).into_response())
}

pub async fn permanent_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_none() {
        return Err(ApiError::bad_request("node is not in trash"));
    }
    if let Some(p) = node.parent_id {
        let parent_deleted: Option<Option<i64>> =
            sqlx::query_scalar("SELECT deleted_at FROM nodes WHERE id = ? AND user_id = ?")
                .bind(p)
                .bind(session.user.id)
                .fetch_optional(&state.pool)
                .await?;
        if matches!(parent_deleted, Some(Some(_))) {
            return Err(ApiError::bad_request("delete the parent folder instead"));
        }
    }
    purge_node(&state, &node).await?;
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_FILE_DELETE,
        Some("node"),
        Some(&id.to_string()),
        Some(&node.name),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        Some(json!({ "permanent": true })),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn empty_trash(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let rows: Vec<Node> =
        sqlx::query_as("SELECT * FROM nodes WHERE user_id = ? AND deleted_at IS NOT NULL")
            .bind(session.user.id)
            .fetch_all(&state.pool)
            .await?;
    let trashed: HashSet<i64> = rows.iter().map(|n| n.id).collect();
    for n in rows {
        let parent_trashed = matches!(n.parent_id, Some(p) if trashed.contains(&p));
        if !parent_trashed {
            purge_node(&state, &n).await?;
        }
    }
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_FILE_DELETE,
        Some("trash"),
        None,
        Some("empty trash"),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        Some(json!({ "permanent": true, "roots": trashed.len() })),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

// Favorites helpers.
pub async fn list_favorites(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let rows: Vec<Node> = sqlx::query_as(
        "SELECT n.* FROM favorites f JOIN nodes n ON n.id = f.node_id \n         WHERE f.user_id = ? AND n.deleted_at IS NULL ORDER BY f.created_at DESC",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;
    let items: Vec<NodeDto> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "items": items })).into_response())
}

pub async fn add_favorite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_some() {
        return Err(ApiError::bad_request("node is in trash"));
    }
    sqlx::query("INSERT OR IGNORE INTO favorites (user_id, node_id, created_at) VALUES (?, ?, ?)")
        .bind(session.user.id)
        .bind(id)
        .bind(Utc::now().timestamp())
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn remove_favorite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    sqlx::query("DELETE FROM favorites WHERE user_id = ? AND node_id = ?")
        .bind(session.user.id)
        .bind(id)
        .execute(&state.pool)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

// Recent files helpers.
pub async fn list_recent(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let rows: Vec<Node> = sqlx::query_as(
        "SELECT n.* FROM recent r JOIN nodes n ON n.id = r.node_id \n         WHERE r.user_id = ? AND n.deleted_at IS NULL ORDER BY r.opened_at DESC LIMIT 50",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;
    let items: Vec<NodeDto> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "items": items })).into_response())
}

// Version history helpers.
pub async fn list_versions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.kind != "file" {
        return Err(ApiError::bad_request("folders do not have versions"));
    }
    let rows: Vec<(i64, i64, i64, i64)> = sqlx::query_as(
        "SELECT id, version_number, size_bytes, created_at FROM versions WHERE node_id = ? \n         ORDER BY version_number DESC",
    )
    .bind(id)
    .fetch_all(&state.pool)
    .await?;
    let versions: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, vn, sz, ts)| {
            json!({
                "id": id,
                "version_number": vn,
                "size_bytes": sz,
                "created_at": iso(ts)
            })
        })
        .collect();
    Ok(Json(json!({ "versions": versions })).into_response())
}

pub async fn version_content(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, vid)): Path<(i64, i64)>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let node = owned_node(&state, session.user.id, id).await?;
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT stored_name, size_bytes FROM versions WHERE id = ? AND node_id = ?")
            .bind(vid)
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let (stored, size) = row.ok_or_else(|| ApiError::not_found("version not found"))?;
    if size > crate::editor::MAX_EDIT_BYTES {
        return Err(ApiError::payload_too_large());
    }
    let bytes = tokio::fs::read(state.version_path(&stored)).await?;
    if bytes.iter().take(8192).any(|&b| b == 0) {
        return Err(ApiError::bad_request("binary version cannot be viewed"));
    }
    let content = String::from_utf8(bytes)
        .map_err(|_| ApiError::bad_request("file is not valid UTF-8 text"))?;
    Ok(Json(json!({
        "content": content,
        "size_bytes": size,
        "name": node.name
    }))
    .into_response())
}

pub async fn restore_version(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, vid)): Path<(i64, i64)>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    let row: Option<(String, i64)> =
        sqlx::query_as("SELECT stored_name, size_bytes FROM versions WHERE id = ? AND node_id = ?")
            .bind(vid)
            .bind(id)
            .fetch_optional(&state.pool)
            .await?;
    let (stored, v_size) = row.ok_or_else(|| ApiError::not_found("version not found"))?;
    let blob = node
        .stored_name
        .as_deref()
        .ok_or_else(|| ApiError::internal("file has no stored blob"))?;
    let path = state.file_path(blob);
    let current = tokio::fs::read(&path).await?;
    crate::editor::snapshot_version(&state, &node, &current).await?;

    let delta = v_size - node.size_bytes;
    if delta > 0 {
        if let Some(available) =
            crate::admin::settings::quota_available(&state.pool, session.user.id).await?
        {
            if available < delta {
                return Err(ApiError::quota());
            }
        }
    }

    let vbytes = tokio::fs::read(state.version_path(&stored)).await?;
    let tmp =
        state
            .data_dir
            .join("tmp")
            .join(format!("restore-{}-{}", id, crate::auth::random_hex(8)));
    tokio::fs::write(&tmp, &vbytes).await?;
    tokio::fs::rename(&tmp, &path).await?;

    let now = Utc::now().timestamp();
    sqlx::query("UPDATE nodes SET size_bytes = ?, updated_at = ? WHERE id = ?")
        .bind(v_size)
        .bind(now)
        .bind(id)
        .execute(&state.pool)
        .await?;
    if delta != 0 {
        sqlx::query("UPDATE users SET quota_used = quota_used + ? WHERE id = ?")
            .bind(delta)
            .bind(session.user.id)
            .execute(&state.pool)
            .await?;
    }
    let updated: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(json!({ "node": NodeDto::from(updated) })).into_response())
}

// Storage statistics helpers.
pub async fn storage_stats(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let files: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM nodes WHERE user_id = ? AND kind = 'file' AND deleted_at IS NULL",
    )
    .bind(session.user.id)
    .fetch_one(&state.pool)
    .await?;
    let folders: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM nodes WHERE user_id = ? AND kind = 'folder' AND deleted_at IS NULL",
    )
    .bind(session.user.id)
    .fetch_one(&state.pool)
    .await?;
    let rows: Vec<(String, Option<String>, i64)> = sqlx::query_as(
        "SELECT name, mime_type, size_bytes FROM nodes WHERE user_id = ? AND kind = 'file' AND deleted_at IS NULL",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;
    let mut by_type: HashMap<String, i64> = HashMap::new();
    for (name, mime, size) in rows {
        let cat = categorize(&name, mime.as_deref()).to_string();
        *by_type.entry(cat).or_insert(0) += size;
    }
    Ok(Json(json!({
        "used": session.user.quota_used,
        "total": session.user.quota_bytes,
        "free": (session.user.quota_bytes - session.user.quota_used).max(0),
        "files": files,
        "folders": folders,
        "by_type": by_type
    }))
    .into_response())
}
