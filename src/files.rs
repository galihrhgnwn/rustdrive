use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::auth::random_hex;
use crate::error::{ApiError, ApiResult};
use crate::http_util::{check_csrf, content_disposition, require_auth};
use crate::models::{Node, NodeDto};
use crate::security::{sanitize_filename, valid_name};
use crate::state::AppState;

pub(crate) async fn owned_node(state: &AppState, user_id: i64, id: i64) -> ApiResult<Node> {
    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("node not found"))?;
    if node.user_id != user_id {
        return Err(ApiError::not_found("node not found"));
    }
    Ok(node)
}

async fn ensure_folder(state: &AppState, user_id: i64, id: i64) -> ApiResult<()> {
    let node = owned_node(state, user_id, id).await?;
    if node.kind != "folder" {
        return Err(ApiError::bad_request("target is not a folder"));
    }
    if node.deleted_at.is_some() {
        return Err(ApiError::bad_request("target folder is in trash"));
    }
    Ok(())
}

/// True when `node_id` is inside `parent_id`'s ancestor chain (or equals it).
async fn is_ancestor(
    state: &AppState,
    user_id: i64,
    node_id: i64,
    parent_id: i64,
) -> ApiResult<bool> {
    let mut cur = Some(parent_id);
    for _ in 0..1024 {
        let id = match cur {
            Some(i) => i,
            None => return Ok(false),
        };
        if id == node_id {
            return Ok(true);
        }
        let pid: Option<Option<i64>> =
            sqlx::query_scalar("SELECT parent_id FROM nodes WHERE id = ? AND user_id = ?")
                .bind(id)
                .bind(user_id)
                .fetch_optional(&state.pool)
                .await?;
        cur = pid.flatten();
    }
    Ok(true)
}

/// True when another live node in the same parent already uses `name`.
///
/// A node's own id can be passed as `self_id` so rename operations do not
/// see the node itself as a conflict. Deleted (trashed) nodes are ignored.
async fn sibling_name_conflict(
    state: &AppState,
    user_id: i64,
    parent_id: Option<i64>,
    name: &str,
    self_id: i64,
) -> ApiResult<bool> {
    let existing: Option<i64> = match parent_id {
        Some(p) => {
            sqlx::query_scalar(
                "SELECT id FROM nodes WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL \n                 AND name = ? COLLATE NOCASE AND id != ? LIMIT 1",
            )
            .bind(user_id)
            .bind(p)
            .bind(name)
            .bind(self_id)
            .fetch_optional(&state.pool)
            .await?
        }
        None => {
            sqlx::query_scalar(
                "SELECT id FROM nodes WHERE user_id = ? AND parent_id IS NULL AND deleted_at IS NULL \n                 AND name = ? COLLATE NOCASE AND id != ? LIMIT 1",
            )
            .bind(user_id)
            .bind(name)
            .bind(self_id)
            .fetch_optional(&state.pool)
            .await?
        }
    };
    Ok(existing.is_some())
}

#[derive(Deserialize)]
pub struct CreateFolderBody {
    name: String,
    parent_id: Option<i64>,
}

#[derive(Deserialize)]
pub struct CreateFileBody {
    name: String,
    parent_id: Option<i64>,
}

pub async fn create_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateFileBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    if !valid_name(&body.name) {
        return Err(ApiError::bad_request("invalid file name"));
    }
    if let Some(p) = body.parent_id {
        ensure_folder(&state, session.user.id, p).await?;
    }
    if sibling_name_conflict(
        &state,
        session.user.id,
        body.parent_id,
        body.name.trim(),
        -1,
    )
    .await?
    {
        return Err(ApiError::conflict(
            "name_conflict",
            "a file or folder with this name already exists",
        ));
    }
    let mime = mime_guess::from_path(&body.name)
        .first()
        .map(|m| m.to_string())
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let stored = random_hex(16);
    let blob_path = state.file_path(&stored);
    tokio::fs::write(&blob_path, b"").await?;
    let allowed =
        crate::admin::settings::get(&state.pool, crate::admin::settings::KEY_ALLOWED_EXTENSIONS)
            .await;
    if !allowed.trim().is_empty() {
        let ext = std::path::Path::new(body.name.trim())
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        let ok = allowed
            .split(',')
            .map(|s| s.trim().trim_start_matches('.'))
            .any(|a| a.eq_ignore_ascii_case(&ext));
        if !ok {
            let _ = tokio::fs::remove_file(&blob_path).await;
            return Err(ApiError::bad_request(format!(
                "file type .{ext} is not allowed"
            )));
        }
    }
    let now = Utc::now().timestamp();
    let id = match sqlx::query_scalar::<_, i64>(
        "INSERT INTO nodes (user_id, parent_id, kind, name, stored_name, size_bytes, mime_type, created_at, updated_at) \n         VALUES (?, ?, 'file', ?, ?, 0, ?, ?, ?) RETURNING id",
    )
    .bind(session.user.id)
    .bind(body.parent_id)
    .bind(body.name.trim())
    .bind(&stored)
    .bind(&mime)
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await
    {
        Ok(id) => id,
        Err(e) => {
            let _ = tokio::fs::remove_file(&blob_path).await;
            return Err(e.into());
        }
    };
    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let dto: NodeDto = node.clone().into();
    {
        use crate::admin::audit::{record, ACTION_FILE_UPLOAD};
        let _ = record(
            &state,
            Some(session.user.id),
            Some(&session.user.username),
            ACTION_FILE_UPLOAD,
            Some("node"),
            Some(&id.to_string()),
            Some(&node.name),
            "success",
            crate::admin::query_ip(&headers).as_deref(),
            crate::admin::query_ua(&headers).as_deref(),
            Some(json!({ "size_bytes": node.size_bytes })),
        )
        .await;
    }
    Ok((StatusCode::CREATED, Json(json!({ "node": dto }))).into_response())
}

pub async fn create_folder(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateFolderBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    if !valid_name(&body.name) {
        return Err(ApiError::bad_request("invalid folder name"));
    }
    if let Some(p) = body.parent_id {
        ensure_folder(&state, session.user.id, p).await?;
    }
    if sibling_name_conflict(
        &state,
        session.user.id,
        body.parent_id,
        body.name.trim(),
        -1,
    )
    .await?
    {
        return Err(ApiError::conflict(
            "name_conflict",
            "a file or folder with this name already exists",
        ));
    }
    let now = Utc::now().timestamp();
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO nodes (user_id, parent_id, kind, name, stored_name, size_bytes, mime_type, created_at, updated_at) \n         VALUES (?, ?, 'folder', ?, NULL, 0, NULL, ?, ?) RETURNING id",
    )
    .bind(session.user.id)
    .bind(body.parent_id)
    .bind(body.name.trim())
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await?;
    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let dto: NodeDto = node.clone().into();
    {
        use crate::admin::audit::{record, ACTION_FILE_UPLOAD};
        let _ = record(
            &state,
            Some(session.user.id),
            Some(&session.user.username),
            ACTION_FILE_UPLOAD,
            Some("node"),
            Some(&id.to_string()),
            Some(&node.name),
            "success",
            crate::admin::query_ip(&headers).as_deref(),
            crate::admin::query_ua(&headers).as_deref(),
            Some(json!({ "size_bytes": node.size_bytes })),
        )
        .await;
    }
    Ok((StatusCode::CREATED, Json(json!({ "node": dto }))).into_response())
}

pub async fn upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;

    // The embed form contains exactly one `file` field, so take it directly.
    let mut parent_id: Option<i64> = None;
    let field = loop {
        match multipart.next_field().await? {
            Some(f) => match f.name().unwrap_or("") {
                "parent_id" => {
                    if let Ok(t) = f.text().await {
                        parent_id = t.trim().parse::<i64>().ok();
                    }
                }
                "file" => break Some(f),
                _ => {}
            },
            None => break None,
        }
    };
    let mut field = field.ok_or_else(|| ApiError::bad_request("missing file field"))?;
    if let Some(p) = parent_id {
        ensure_folder(&state, session.user.id, p).await?;
    }
    let original = field.file_name().unwrap_or("file").to_string();
    let name = sanitize_filename(&original);
    if sibling_name_conflict(&state, session.user.id, parent_id, &name, -1).await? {
        return Err(ApiError::conflict(
            "name_conflict",
            "a file or folder with this name already exists",
        ));
    }
    let mime = field
        .content_type()
        .map(|s| s.to_string())
        .or_else(|| mime_guess::from_path(&name).first().map(|m| m.to_string()))
        .unwrap_or_else(|| "application/octet-stream".to_string());

    let stored = random_hex(16);
    let tmp_dir = state.data_dir.join("tmp");
    tokio::fs::create_dir_all(&tmp_dir).await?;
    let tmp_path = tmp_dir.join(&stored);
    let final_path = state.file_path(&stored);

    let max_mb = crate::admin::settings::get_i64(
        &state.pool,
        crate::admin::settings::KEY_MAX_UPLOAD_MB,
        (state.config.max_upload_bytes / 1024 / 1024) as i64,
    )
    .await
    .max(1);
    let max = (max_mb * 1024 * 1024) as u64;
    let mut total: u64 = 0;
    let mut tmp = tokio::fs::File::create(&tmp_path).await?;
    loop {
        let chunk = field.chunk().await?;
        match chunk {
            Some(bytes) => {
                total += bytes.len() as u64;
                if total > max {
                    drop(tmp);
                    let _ = tokio::fs::remove_file(&tmp_path).await;
                    return Err(ApiError::payload_too_large());
                }
                tmp.write_all(&bytes).await?;
            }
            None => break,
        }
    }
    tmp.flush().await?;
    drop(tmp);

    // Enforce the admin-configured allowed-extension list when one is set.
    let allowed =
        crate::admin::settings::get(&state.pool, crate::admin::settings::KEY_ALLOWED_EXTENSIONS)
            .await;
    if !allowed.trim().is_empty() {
        let ext = std::path::Path::new(&name)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        let ok = allowed
            .split(',')
            .map(|s| s.trim().trim_start_matches('.'))
            .any(|a| a.eq_ignore_ascii_case(&ext));
        if !ok {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(ApiError::bad_request(format!(
                "file type .{ext} is not allowed"
            )));
        }
    }

    tokio::fs::rename(&tmp_path, &final_path).await?;

    let size = total as i64;
    // Conditionally claim quota: this fails when the user is over quota.
    let claimed = sqlx::query(
        "UPDATE users SET quota_used = quota_used + ? WHERE id = ? AND (quota_bytes < 0 OR quota_used + ? <= quota_bytes)",
    )
    .bind(size)
    .bind(session.user.id)
    .bind(size)
    .execute(&state.pool)
    .await?
    .rows_affected();
    if claimed == 0 {
        let _ = tokio::fs::remove_file(&final_path).await;
        return Err(ApiError::quota());
    }

    let now = Utc::now().timestamp();
    let id = match sqlx::query_scalar::<_, i64>(
        "INSERT INTO nodes (user_id, parent_id, kind, name, stored_name, size_bytes, mime_type, created_at, updated_at) \n         VALUES (?, ?, 'file', ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(session.user.id)
    .bind(parent_id)
    .bind(&name)
    .bind(&stored)
    .bind(size)
    .bind(&mime)
    .bind(now)
    .bind(now)
    .fetch_one(&state.pool)
    .await
    {
        Ok(id) => id,
        Err(e) => {
            // Roll back both the file and the quota claim.
            let _ = tokio::fs::remove_file(&final_path).await;
            let _ = sqlx::query("UPDATE users SET quota_used = quota_used - ? WHERE id = ?")
                .bind(size)
                .bind(session.user.id)
                .execute(&state.pool)
                .await;
            return Err(e.into());
        }
    };

    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let dto: NodeDto = node.clone().into();
    {
        use crate::admin::audit::{record, ACTION_FILE_UPLOAD};
        let _ = record(
            &state,
            Some(session.user.id),
            Some(&session.user.username),
            ACTION_FILE_UPLOAD,
            Some("node"),
            Some(&id.to_string()),
            Some(&node.name),
            "success",
            crate::admin::query_ip(&headers).as_deref(),
            crate::admin::query_ua(&headers).as_deref(),
            Some(json!({ "size_bytes": node.size_bytes })),
        )
        .await;
    }
    Ok((StatusCode::CREATED, Json(json!({ "node": dto }))).into_response())
}

#[derive(Deserialize)]
pub struct BrowseQuery {
    folder_id: Option<i64>,
}

pub async fn browse(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<BrowseQuery>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let folder = q.folder_id;
    if let Some(f) = folder {
        ensure_folder(&state, session.user.id, f).await?;
    }
    let items: Vec<Node> = if let Some(f) = folder {
        sqlx::query_as("SELECT * FROM nodes WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL ORDER BY kind DESC, name COLLATE NOCASE ASC")
            .bind(session.user.id)
            .bind(f)
            .fetch_all(&state.pool)
            .await?
    } else {
        sqlx::query_as("SELECT * FROM nodes WHERE user_id = ? AND parent_id IS NULL AND deleted_at IS NULL ORDER BY kind DESC, name COLLATE NOCASE ASC")
            .bind(session.user.id)
            .fetch_all(&state.pool)
            .await?
    };
    let items: Vec<NodeDto> = items.into_iter().map(Into::into).collect();

    // Attach favorite flags so the UI can render star states without an extra request.
    let fav_ids: Vec<i64> = sqlx::query_scalar("SELECT node_id FROM favorites WHERE user_id = ?")
        .bind(session.user.id)
        .fetch_all(&state.pool)
        .await?;
    let fav_set: HashSet<i64> = fav_ids.into_iter().collect();
    let items: Vec<serde_json::Value> = items
        .into_iter()
        .map(|d| {
            let mut v = serde_json::to_value(d).unwrap_or_default();
            let id = v["id"].as_i64().unwrap_or(-1);
            v["favorite"] = json!(fav_set.contains(&id));
            v
        })
        .collect();

    // Build the breadcrumb path.
    let mut path = Vec::new();
    if let Some(f) = folder {
        let mut cur = Some(f);
        for _ in 0..1024 {
            let id = match cur {
                Some(i) => i,
                None => break,
            };
            let node: Option<Node> =
                sqlx::query_as("SELECT * FROM nodes WHERE id = ? AND user_id = ?")
                    .bind(id)
                    .bind(session.user.id)
                    .fetch_optional(&state.pool)
                    .await?;
            match node {
                Some(n) => {
                    path.insert(0, json!({ "id": n.id, "name": n.name }));
                    cur = n.parent_id;
                }
                None => break,
            }
        }
    }

    Ok(Json(json!({
        "items": items,
        "path": path,
        "quota": {"used": session.user.quota_used, "total": session.user.quota_bytes}
    }))
    .into_response())
}

#[derive(Deserialize, Default)]
pub struct SearchQuery {
    q: Option<String>,
    ext: Option<String>,
    #[serde(rename = "type")]
    ftype: Option<String>,
    min_size: Option<i64>,
    max_size: Option<i64>,
    after: Option<i64>,
    before: Option<i64>,
    sort: Option<String>,
    order: Option<String>,
    in_content: Option<bool>,
}

pub async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SearchQuery>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let term = q.q.as_deref().unwrap_or("").trim();
    if term.len() > 100 {
        return Err(ApiError::bad_request(
            "search term must be at most 100 characters",
        ));
    }
    let mut rows: Vec<Node> = sqlx::query_as(
        "SELECT * FROM nodes WHERE user_id = ? AND kind = 'file' AND deleted_at IS NULL \n         ORDER BY updated_at DESC LIMIT 2000",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;

    if !term.is_empty() {
        let lq = term.to_lowercase();
        rows.retain(|n| n.name.to_lowercase().contains(&lq));
    }
    if let Some(ext) = q.ext.as_deref().map(str::trim).filter(|e| !e.is_empty()) {
        let e = ext.trim_start_matches('.').to_lowercase();
        rows.retain(|n| {
            n.name
                .rsplit('.')
                .next()
                .map(|x| x.eq_ignore_ascii_case(&e))
                .unwrap_or(false)
        });
    }
    if let Some(cat) = q.ftype.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        rows.retain(|n| crate::library::categorize(&n.name, n.mime_type.as_deref()) == cat);
    }
    if let Some(mn) = q.min_size {
        rows.retain(|n| n.size_bytes >= mn);
    }
    if let Some(mx) = q.max_size {
        rows.retain(|n| n.size_bytes <= mx);
    }
    if let Some(a) = q.after {
        rows.retain(|n| n.updated_at >= a);
    }
    if let Some(b) = q.before {
        rows.retain(|n| n.updated_at <= b);
    }

    // Optional content search: bounded to 50 files at most 512 KB each.
    if q.in_content.unwrap_or(false) {
        let mut hits: Vec<Node> = Vec::new();
        let needle = term.to_lowercase();
        for n in &rows {
            if hits.len() >= 50 {
                break;
            }
            if n.size_bytes > 512 * 1024 {
                continue;
            }
            let Some(stored) = n.stored_name.as_deref() else {
                continue;
            };
            let Ok(bytes) = tokio::fs::read(state.file_path(stored)).await else {
                continue;
            };
            if bytes.iter().take(8192).any(|&b| b == 0) {
                continue;
            }
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            if needle.is_empty() || text.to_lowercase().contains(&needle) {
                hits.push(n.clone());
            }
        }
        rows = hits;
    }

    let sort_field = q.sort.as_deref().unwrap_or("updated");
    let desc = q
        .order
        .as_deref()
        .map(|o| o.eq_ignore_ascii_case("desc"))
        .unwrap_or(true);
    match sort_field {
        "name" => rows.sort_by_key(|n| n.name.to_lowercase()),
        "size" => rows.sort_by_key(|n| n.size_bytes),
        _ => rows.sort_by_key(|n| n.updated_at),
    }
    if desc {
        rows.reverse();
    }
    rows.truncate(200);

    let items: Vec<NodeDto> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "items": items })).into_response())
}

#[derive(Deserialize, Default)]
pub struct PatchBody {
    name: Option<String>,
    /// When present, change the parent folder. Use 0 to mean root.
    parent_id: Option<i64>,
}

pub async fn patch_node(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<PatchBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_some() {
        return Err(ApiError::bad_request("node is in trash"));
    }

    let mut new_name = node.name.clone();
    let mut new_parent = node.parent_id;
    if let Some(name) = &body.name {
        if !valid_name(name) {
            return Err(ApiError::bad_request("invalid name"));
        }
        new_name = name.trim().to_string();
    }
    if let Some(p) = body.parent_id {
        let target = if p == 0 { None } else { Some(p) };
        if let Some(t) = target {
            ensure_folder(&state, session.user.id, t).await?;
            if is_ancestor(&state, session.user.id, id, t).await? {
                return Err(ApiError::bad_request("cannot move a folder into itself"));
            }
        }
        new_parent = target;
    }
    if sibling_name_conflict(&state, session.user.id, new_parent, &new_name, id).await? {
        return Err(ApiError::conflict(
            "name_conflict",
            "a file or folder with this name already exists",
        ));
    }
    let now = Utc::now().timestamp();
    sqlx::query("UPDATE nodes SET name = ?, parent_id = ?, updated_at = ? WHERE id = ?")
        .bind(&new_name)
        .bind(new_parent)
        .bind(now)
        .bind(id)
        .execute(&state.pool)
        .await?;
    let node: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(id)
        .fetch_one(&state.pool)
        .await?;
    let dto: NodeDto = node.into();
    Ok(Json(json!({ "node": dto })).into_response())
}

pub(crate) async fn collect_subtree_files(
    state: &AppState,
    user_id: i64,
    root: i64,
) -> ApiResult<Vec<Node>> {
    // Ordered by depth so the parent mapping is computed level by level.
    let rows: Vec<Node> = sqlx::query_as(
        "WITH RECURSIVE sub(id) AS (\n            SELECT id FROM nodes WHERE id = ? AND user_id = ?\n            UNION ALL\n            SELECT n.id FROM nodes n JOIN sub s ON n.parent_id = s.id\n            WHERE n.user_id = ?\n         )\n         SELECT * FROM nodes WHERE id IN (SELECT id FROM sub) ORDER BY id",
    )
    .bind(root)
    .bind(user_id)
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;
    Ok(rows)
}

pub async fn delete_node(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_some() {
        return Err(ApiError::bad_request("node is already in trash"));
    }
    // Soft-delete the whole subtree so it can be restored from Trash.
    let now = Utc::now().timestamp();
    let affected = sqlx::query(
        "WITH RECURSIVE sub(id) AS (\n            SELECT id FROM nodes WHERE id = ? AND user_id = ?\n            UNION ALL\n            SELECT n.id FROM nodes n JOIN sub s ON n.parent_id = s.id\n            WHERE n.user_id = ?\n         )\n         UPDATE nodes SET deleted_at = ?, updated_at = ?\n         WHERE id IN (SELECT id FROM sub)",
    )
    .bind(node.id)
    .bind(session.user.id)
    .bind(session.user.id)
    .bind(now)
    .bind(now)
    .execute(&state.pool)
    .await?
    .rows_affected();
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
        Some(json!({ "deleted": affected })),
    )
    .await?;
    Ok(Json(json!({ "deleted": affected })).into_response())
}

pub async fn download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let node = owned_node(&state, session.user.id, id).await?;
    if node.deleted_at.is_some() {
        return Err(ApiError::not_found("node not found"));
    }
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_FILE_DOWNLOAD,
        Some("node"),
        Some(&id.to_string()),
        Some(&node.name),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    if node.kind == "folder" {
        folder_download(&state, &node).await
    } else {
        file_download(&state, &node).await
    }
}

/// Stream a single stored blob with attachment headers.
async fn file_download(state: &AppState, node: &Node) -> ApiResult<Response> {
    let stored = node
        .stored_name
        .as_deref()
        .ok_or_else(|| ApiError::internal("file has no stored blob"))?;
    let path = state.file_path(stored);
    let file = tokio::fs::File::open(&path).await?;
    let stream = ReaderStream::new(file);
    let body = axum::body::Body::from_stream(stream);
    let mime = node
        .mime_type
        .as_deref()
        .unwrap_or("application/octet-stream");
    let mut resp = Response::new(body);
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, mime.parse().unwrap());
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        content_disposition(&node.name).parse().unwrap(),
    );
    resp.headers_mut().insert(
        header::CONTENT_LENGTH,
        node.size_bytes.to_string().parse().unwrap(),
    );
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    Ok(resp)
}

/// Collect every node in the subtree with a ZIP-safe relative path. Folders
/// map to directory entries (None blob) and files to their stored blob name.
async fn collect_zip_items(
    state: &AppState,
    root: &Node,
) -> ApiResult<Vec<(String, Option<String>)>> {
    let rows = collect_subtree_files(state, root.user_id, root.id).await?;
    let mut paths: HashMap<i64, String> = HashMap::with_capacity(rows.len());
    let mut items = Vec::with_capacity(rows.len());
    for n in rows {
        let seg = n.name.replace(['/', '\\'], "_");
        if n.id == root.id {
            paths.insert(n.id, seg.clone());
            items.push((seg, None));
            continue;
        }
        let full = match n.parent_id.and_then(|p| paths.get(&p).cloned()) {
            Some(parent) => format!("{parent}/{seg}"),
            None => seg.clone(),
        };
        paths.insert(n.id, full.clone());
        if n.kind == "folder" {
            items.push((full, None));
        } else {
            items.push((full, n.stored_name.clone()));
        }
    }
    Ok(items)
}

/// Stream the entire folder subtree as a ZIP archive written to a temporary
/// file first. The temp file is removed when the response stream is dropped,
/// which also covers client disconnects mid-transfer.
async fn folder_download(state: &AppState, node: &Node) -> ApiResult<Response> {
    let items = collect_zip_items(state, node).await?;

    let tmp_dir = state.data_dir.join("tmp");
    tokio::fs::create_dir_all(&tmp_dir).await?;
    let tmp_path = tmp_dir.join(format!("dl-{}-{}", node.id, crate::auth::random_hex(8)));

    let build_state = state.clone();
    let build_path = tmp_path.clone();
    let built = tokio::task::spawn_blocking(move || -> zip::result::ZipResult<()> {
        let file = std::fs::File::create(&build_path)?;
        let mut zip = zip::ZipWriter::new(file);
        let opts =
            zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (rel, stored) in &items {
            match stored {
                Some(stored_name) => {
                    zip.start_file(rel, opts)?;
                    let bytes = std::fs::read(build_state.file_path(stored_name))?;
                    zip.write_all(&bytes)?;
                }
                None => {
                    zip.add_directory(rel, opts)?;
                }
            }
        }
        zip.finish()?.sync_all()?;
        Ok(())
    })
    .await;

    match built {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(ApiError::internal(e));
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&tmp_path).await;
            return Err(ApiError::internal(e));
        }
    }

    let meta = tokio::fs::metadata(&tmp_path).await?;
    let file = tokio::fs::File::open(&tmp_path).await?;
    let stream = CleanupStream {
        inner: ReaderStream::new(file),
        cleanup: Some(tmp_path),
    };
    let mut resp = Response::new(axum::body::Body::from_stream(stream));
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("application/zip"),
    );
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        content_disposition(&format!("{}.zip", node.name))
            .parse()
            .unwrap(),
    );
    resp.headers_mut().insert(
        header::CONTENT_LENGTH,
        meta.len().to_string().parse().unwrap(),
    );
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    Ok(resp)
}

/// Body stream that deletes its backing temporary file when dropped.
struct CleanupStream {
    inner: ReaderStream<tokio::fs::File>,
    cleanup: Option<std::path::PathBuf>,
}

impl futures_core::Stream for CleanupStream {
    type Item = Result<axum::body::Bytes, std::io::Error>;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        std::pin::Pin::new(&mut self.inner).poll_next(cx)
    }
}

impl Drop for CleanupStream {
    fn drop(&mut self) {
        if let Some(path) = self.cleanup.take() {
            let _ = std::fs::remove_file(&path);
        }
    }
}

pub async fn copy_node(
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

    // Compute how much storage the copy will consume and reject it upfront if it
    // would push the user over their quota.
    let top_bytes: i64 = if node.kind == "file" {
        node.size_bytes
    } else {
        files_in_subtree(&state, session.user.id, node.id).await?
    };
    if top_bytes > 0 {
        if let Some(available) =
            crate::admin::settings::quota_available(&state.pool, session.user.id).await?
        {
            if available < top_bytes {
                return Err(ApiError::quota());
            }
        }
    }

    let all = collect_subtree_files(&state, session.user.id, node.id).await?;
    let mut id_map: HashMap<i64, i64> = HashMap::new();
    let now = Utc::now().timestamp();

    // files come ordered by id, so parents always appear before children.
    for n in all {
        // If the parent is inside the copied subtree, map it to the newly
        // created copy; otherwise keep the original parent id.
        let new_parent: Option<i64> = n.parent_id.map(|p| id_map.get(&p).copied().unwrap_or(p));
        // Only the root of the copy lands in an existing folder, so only its
        // name can collide with a live sibling. Children are recreated inside
        // the freshly made folder copies, which are empty.
        let name = if n.id == node.id {
            crate::library::resolve_name(&state, session.user.id, new_parent, &n.name, 0).await?
        } else {
            n.name.clone()
        };
        let new_id = if n.kind == "folder" {
            sqlx::query_scalar::<_, i64>(
                    "INSERT INTO nodes (user_id, parent_id, kind, name, stored_name, size_bytes, mime_type, created_at, updated_at) \n                     VALUES (?, ?, 'folder', ?, NULL, 0, NULL, ?, ?) RETURNING id",
                )
                .bind(session.user.id)
                .bind(new_parent)
                .bind(&name)
                .bind(now)
                .bind(now)
                .fetch_one(&state.pool)
                .await?
        } else {
            let stored = n.stored_name.as_deref().unwrap();
            let new_stored = random_hex(16);
            tokio::fs::copy(state.file_path(stored), state.file_path(&new_stored)).await?;
            sqlx::query_scalar::<_, i64>(
                    "INSERT INTO nodes (user_id, parent_id, kind, name, stored_name, size_bytes, mime_type, created_at, updated_at) \n                     VALUES (?, ?, 'file', ?, ?, ?, ?, ?, ?) RETURNING id",
                )
                .bind(session.user.id)
                .bind(new_parent)
                .bind(&name)
                .bind(&new_stored)
                .bind(n.size_bytes)
                .bind(&n.mime_type)
                .bind(now)
                .bind(now)
                .fetch_one(&state.pool)
                .await?
        };
        id_map.insert(n.id, new_id);
    }

    // The copy is complete; account for the storage it now occupies.
    if top_bytes > 0 {
        sqlx::query("UPDATE users SET quota_used = quota_used + ? WHERE id = ?")
            .bind(top_bytes)
            .bind(session.user.id)
            .execute(&state.pool)
            .await?;
    }

    let new_root = id_map.get(&node.id).copied();
    match new_root {
        Some(nid) => {
            let n: Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
                .bind(nid)
                .fetch_one(&state.pool)
                .await?;
            let dto: NodeDto = n.into();
            Ok((StatusCode::CREATED, Json(json!({ "node": dto }))).into_response())
        }
        None => Err(ApiError::internal("copy failed")),
    }
}

async fn files_in_subtree(state: &AppState, user_id: i64, root: i64) -> ApiResult<i64> {
    let sum: Option<i64> = sqlx::query_scalar(
        "WITH RECURSIVE sub(id) AS (\n            SELECT id FROM nodes WHERE id = ? AND user_id = ?\n            UNION ALL\n            SELECT n.id FROM nodes n JOIN sub s ON n.parent_id = s.id\n            WHERE n.user_id = ?\n         )\n         SELECT SUM(size_bytes) FROM nodes WHERE id IN (SELECT id FROM sub) AND kind = 'file'",
    )
    .bind(root)
    .bind(user_id)
    .bind(user_id)
    .fetch_one(&state.pool)
    .await?;
    Ok(sum.unwrap_or(0))
}

pub async fn file_download_path(state: &AppState, stored: &str) -> PathBuf {
    state.file_path(stored)
}
