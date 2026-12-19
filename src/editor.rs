// Read/write text file content for the built-in code editor.
// Authentication + CSRF guard every mutation; content is validated as UTF-8
// text server-side so binary blobs can never be opened as source.
// For editing, an optional `base_sha256` is verified against the current blob
// before writing: if the file changed on disk since it was opened, the write
// is rejected with 409 so the client can ask the user how to proceed.
// Saving snapshots the previous content into the `versions` table (kept to a
// bounded number per file) so the version history / diff viewer can work.

use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::auth::random_hex;
use crate::error::{ApiError, ApiResult};
use crate::http_util::{check_csrf, require_auth};
use crate::models::{Node, NodeDto};
use crate::state::AppState;

/// Largest file the editor is willing to load or save.
pub const MAX_EDIT_BYTES: i64 = 2 * 1024 * 1024;

const MAX_VERSIONS_KEPT: i64 = 20;

async fn owned_file_node(state: &AppState, user_id: i64, id: i64) -> ApiResult<Node> {
    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("node not found"))?;
    if node.user_id != user_id || node.kind != "file" || node.deleted_at.is_some() {
        return Err(ApiError::not_found("node not found"));
    }
    Ok(node)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Snapshot the current bytes of a file as a new version. Empty files are not
/// snapshot (nothing worth keeping). Old versions beyond the cap are pruned.
pub(crate) async fn snapshot_version(state: &AppState, node: &Node, bytes: &[u8]) -> ApiResult<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    tokio::fs::create_dir_all(&state.versions_dir).await?;
    let stored = random_hex(16);
    tokio::fs::write(state.version_path(&stored), bytes).await?;
    let next: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_number), 0) + 1 FROM versions WHERE node_id = ?",
    )
    .bind(node.id)
    .fetch_one(&state.pool)
    .await?;
    sqlx::query(
        "INSERT INTO versions (node_id, version_number, stored_name, size_bytes, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(node.id)
    .bind(next)
    .bind(&stored)
    .bind(bytes.len() as i64)
    .bind(Utc::now().timestamp())
    .execute(&state.pool)
    .await?;
    let old: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, stored_name FROM versions WHERE node_id = ? ORDER BY version_number DESC LIMIT ? OFFSET ?",
    )
    .bind(node.id)
    .bind(MAX_VERSIONS_KEPT)
    .bind(MAX_VERSIONS_KEPT)
    .fetch_all(&state.pool)
    .await?;
    for (id, s) in old {
        let _ = tokio::fs::remove_file(state.version_path(&s)).await;
        let _ = sqlx::query("DELETE FROM versions WHERE id = ?")
            .bind(id)
            .execute(&state.pool)
            .await;
    }
    Ok(())
}

/// Record that a file was opened (used by the Recent view).
pub(crate) async fn record_recent(state: &AppState, user_id: i64, node_id: i64) -> ApiResult<()> {
    sqlx::query(
        "INSERT INTO recent (user_id, node_id, opened_at) VALUES (?, ?, ?) \n         ON CONFLICT(user_id, node_id) DO UPDATE SET opened_at = excluded.opened_at",
    )
    .bind(user_id)
    .bind(node_id)
    .bind(Utc::now().timestamp())
    .execute(&state.pool)
    .await?;
    Ok(())
}

pub async fn read_content(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let node = owned_file_node(&state, session.user.id, id).await?;

    if node.size_bytes > MAX_EDIT_BYTES {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "file_too_large",
            "file is too large to open in the editor",
        ));
    }

    let stored = node
        .stored_name
        .as_deref()
        .ok_or_else(|| ApiError::internal("file has no stored blob"))?;
    let bytes = tokio::fs::read(state.file_path(stored)).await?;

    // Binary guard: a NUL byte in the head means this is not editable text.
    if bytes.iter().take(8192).any(|&b| b == 0) {
        return Err(ApiError::bad_request(
            "binary files cannot be opened in the editor",
        ));
    }
    let content = String::from_utf8(bytes)
        .map_err(|_| ApiError::bad_request("file is not valid UTF-8 text"))?;

    record_recent(&state, session.user.id, node.id).await?;

    Ok(Json(json!({
        "content": content,
        "size_bytes": node.size_bytes,
        "mime_type": node.mime_type,
        "name": node.name,
        "sha256": sha256_hex(content.as_bytes()),
    }))
    .into_response())
}

#[derive(Deserialize)]
pub struct WriteBody {
    content: String,
    /// Optional hash of the content the client loaded. When supplied it must
    /// match the file on disk, otherwise someone else modified the file first.
    base_sha256: Option<String>,
}

pub async fn write_content(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<WriteBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_file_node(&state, session.user.id, id).await?;

    if body.content.len() as i64 > MAX_EDIT_BYTES {
        return Err(ApiError::payload_too_large());
    }

    let stored = node
        .stored_name
        .as_deref()
        .ok_or_else(|| ApiError::internal("file has no stored blob"))?;
    let path = state.file_path(stored);
    let old_bytes = tokio::fs::read(&path).await?;

    if let Some(expected) = &body.base_sha256 {
        let current = sha256_hex(&old_bytes);
        if current != *expected {
            return Err(ApiError::new(
                StatusCode::CONFLICT,
                "content_conflict",
                "file changed on disk since it was opened",
            ));
        }
    }

    let old_size = node.size_bytes;
    let new_size = body.content.len() as i64;
    let delta = new_size - old_size;

    if delta > 0 {
        if let Some(available) =
            crate::admin::settings::quota_available(&state.pool, session.user.id).await?
        {
            if available < delta {
                return Err(ApiError::quota());
            }
        }
    }

    // Snapshot the current content before overwriting (bounded version history).
    snapshot_version(&state, &node, &old_bytes).await?;

    // Atomic replace: write a temp file first, then rename over the blob.
    let tmp_path = state
        .data_dir
        .join("tmp")
        .join(format!("edit-{}-{}", id, random_hex(8)));
    tokio::fs::write(&tmp_path, body.content.as_bytes()).await?;
    if let Err(e) = tokio::fs::rename(&tmp_path, &path).await {
        let _ = tokio::fs::remove_file(&tmp_path).await;
        return Err(e.into());
    }

    let now = Utc::now().timestamp();
    sqlx::query("UPDATE nodes SET size_bytes = ?, updated_at = ? WHERE id = ?")
        .bind(new_size)
        .bind(now)
        .bind(id)
        .execute(&state.pool)
        .await?;
    sqlx::query("UPDATE users SET quota_used = quota_used + ? WHERE id = ?")
        .bind(delta)
        .bind(session.user.id)
        .execute(&state.pool)
        .await?;

    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    Ok(
        Json(json!({ "node": NodeDto::from(node), "sha256": sha256_hex(body.content.as_bytes()) }))
            .into_response(),
    )
}

/// Stream a file inline (no Content-Disposition) for image/PDF/video/audio
/// previews inside the app. It requires authentication and ownership, same as
/// every other node endpoint. Opening a file also records it in Recent.
pub async fn media_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let node = owned_file_node(&state, session.user.id, id).await?;
    let stored = node
        .stored_name
        .as_deref()
        .ok_or_else(|| ApiError::internal("file has no stored blob"))?;
    let bytes = tokio::fs::read(state.file_path(stored)).await?;
    let mime = node
        .mime_type
        .as_deref()
        .unwrap_or("application/octet-stream");
    let mut resp = Response::new(axum::body::Body::from(bytes));
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, mime.parse().unwrap());
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        "private, max-age=3600".parse().unwrap(),
    );
    record_recent(&state, session.user.id, node.id).await?;
    Ok(resp)
}
