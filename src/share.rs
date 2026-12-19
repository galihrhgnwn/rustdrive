use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::extract::{Form, Path, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use rand_core::OsRng;
use serde::Deserialize;
use serde_json::json;
use tokio_util::io::ReaderStream;

use crate::auth::random_hex;
use crate::error::{ApiError, ApiResult};
use crate::http_util::{check_csrf, content_disposition, require_auth};
use crate::models::{ShareDto, ShareRow};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct CreateShareBody {
    max_downloads: Option<i64>,
    expires_days: Option<i64>,
    password: Option<String>,
    allow_download: Option<bool>,
}

async fn own_node(state: &AppState, user_id: i64, node_id: i64) -> ApiResult<crate::models::Node> {
    let node: crate::models::Node = sqlx::query_as("SELECT * FROM nodes WHERE id = ?")
        .bind(node_id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::not_found("node not found"))?;
    if node.user_id != user_id || node.deleted_at.is_some() {
        return Err(ApiError::not_found("node not found"));
    }
    Ok(node)
}

async fn load_share(state: &AppState, token: &str) -> ApiResult<ShareRow> {
    let row: Option<ShareRow> = sqlx::query_as(
        "SELECT sh.id, sh.node_id, sh.token, sh.max_downloads, sh.download_count, \n                sh.expires_at, sh.created_at, sh.password_hash, sh.allow_download, \n                n.name AS file_name, n.size_bytes, n.stored_name \n         FROM shares sh JOIN nodes n ON n.id = sh.node_id WHERE sh.token = ?",
    )
    .bind(token)
    .fetch_optional(&state.pool)
    .await?;
    row.ok_or_else(|| ApiError::not_found("share not found"))
}

async fn node_deleted(state: &AppState, node_id: i64) -> ApiResult<bool> {
    let d: Option<Option<i64>> = sqlx::query_scalar("SELECT deleted_at FROM nodes WHERE id = ?")
        .bind(node_id)
        .fetch_optional(&state.pool)
        .await?;
    Ok(d.flatten().is_some())
}

fn share_alive(share: &ShareRow, now: i64) -> bool {
    let not_expired = match share.expires_at {
        Some(e) => e > now,
        None => true,
    };
    let not_exhausted = match share.max_downloads {
        Some(m) => share.download_count < m,
        None => true,
    };
    not_expired && not_exhausted
}

pub async fn create(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(node_id): Path<i64>,
    Json(body): Json<CreateShareBody>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let node = own_node(&state, session.user.id, node_id).await?;
    if node.kind != "file" {
        return Err(ApiError::bad_request("only files can be shared"));
    }
    if let Some(m) = body.max_downloads {
        if m < 1 {
            return Err(ApiError::bad_request("max_downloads must be at least 1"));
        }
    }
    let days = body.expires_days.unwrap_or(30);
    if !(0..=3650).contains(&days) {
        return Err(ApiError::bad_request(
            "expires_days must be between 0 and 3650",
        ));
    }
    let max_days = crate::admin::settings::get_i64(
        &state.pool,
        crate::admin::settings::KEY_MAX_SHARE_EXPIRATION_DAYS,
        30,
    )
    .await
    .max(1);
    if days > max_days {
        return Err(ApiError::bad_request(format!(
            "expiration cannot exceed {max_days} days"
        )));
    }
    if !crate::admin::settings::get_bool(
        &state.pool,
        crate::admin::settings::KEY_PUBLIC_SHARING_ENABLED,
    )
    .await
    {
        return Err(ApiError::forbidden("public sharing is disabled"));
    }
    let password_hash = match &body.password {
        Some(p) => {
            if !(4..=64).contains(&p.len()) {
                return Err(ApiError::bad_request("password must be 4-64 characters"));
            }
            let salt = SaltString::generate(&mut OsRng);
            Some(
                Argon2::default()
                    .hash_password(p.as_bytes(), &salt)?
                    .to_string(),
            )
        }
        None => None,
    };
    let allow_download = if body.allow_download.unwrap_or(true) {
        1
    } else {
        0
    };
    let token = random_hex(32);
    let now = Utc::now().timestamp();
    let expires = now + days * 86400;
    sqlx::query(
        "INSERT INTO shares (node_id, token, max_downloads, download_count, expires_at, created_at, password_hash, allow_download) \n         VALUES (?, ?, ?, 0, ?, ?, ?, ?)",
    )
    .bind(node.id)
    .bind(&token)
    .bind(body.max_downloads)
    .bind(expires)
    .bind(now)
    .bind(password_hash)
    .bind(allow_download)
    .execute(&state.pool)
    .await?;
    let row = load_share(&state, &token).await?;
    let dto: ShareDto = row.into();
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_SHARE_CREATED,
        Some("share"),
        Some(&token),
        Some(&dto.file_name),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(json!({ "share": dto }))).into_response())
}

pub async fn list(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    let rows: Vec<ShareRow> = sqlx::query_as(
        "SELECT sh.id, sh.node_id, sh.token, sh.max_downloads, sh.download_count, \n                sh.expires_at, sh.created_at, sh.password_hash, sh.allow_download, \n                n.name AS file_name, n.size_bytes, n.stored_name \n         FROM shares sh JOIN nodes n ON n.id = sh.node_id \n         WHERE n.user_id = ? AND n.deleted_at IS NULL ORDER BY sh.created_at DESC",
    )
    .bind(session.user.id)
    .fetch_all(&state.pool)
    .await?;
    let shares: Vec<ShareDto> = rows.into_iter().map(Into::into).collect();
    Ok(Json(json!({ "shares": shares })).into_response())
}

pub async fn revoke(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(token): Path<String>,
) -> ApiResult<Response> {
    let session = require_auth(&state, &headers).await?;
    check_csrf(&headers, &session)?;
    let row = load_share(&state, &token).await?;
    own_node(&state, session.user.id, row.node_id).await?;
    sqlx::query("DELETE FROM shares WHERE id = ?")
        .bind(row.id)
        .execute(&state.pool)
        .await?;
    crate::admin::audit::record(
        &state,
        Some(session.user.id),
        Some(&session.user.username),
        crate::admin::audit::ACTION_SHARE_REVOKED,
        Some("share"),
        Some(&token),
        Some(&row.file_name),
        "success",
        crate::admin::query_ip(&headers).as_deref(),
        crate::admin::query_ua(&headers).as_deref(),
        None,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

fn dead_response(html: bool) -> Response {
    if html {
        (
            StatusCode::GONE,
            "<!DOCTYPE html><html><head><title>Link expired</title></head><body style='font-family:Geist,system-ui,sans-serif;background:#fafafa;color:#1c1c1f;margin:0;text-align:center;padding-top:15vh'><h1 style='font-size:48px;font-weight:600;letter-spacing:-.02em;margin:0 0 8px'>410</h1><p style='color:#6b6b74;font-size:14px;margin:0'>This share link has expired or reached its download limit.</p></body></html>",
        )
        .into_response()
    } else {
        (
            StatusCode::GONE,
            Json(json!({"error": "share is no longer available", "code": "gone"})),
        )
            .into_response()
    }
}

pub async fn info(State(state): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let share = load_share(&state, &token).await?;
    let now = Utc::now().timestamp();
    if !share_alive(&share, now) {
        return Ok(dead_response(false));
    }
    if node_deleted(&state, share.node_id).await? {
        return Ok(dead_response(false));
    }
    let left = share
        .max_downloads
        .map(|m| (m - share.download_count).max(0));
    Ok(Json(json!({
        "file_name": share.file_name,
        "size_bytes": share.size_bytes,
        "downloads_left": left,
        "expired": false,
        "protected": share.password_hash.is_some(),
        "allow_download": share.allow_download != 0
    }))
    .into_response())
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub async fn page(State(state): State<AppState>, Path(token): Path<String>) -> ApiResult<Response> {
    let share = load_share(&state, &token).await?;
    let now = Utc::now().timestamp();
    if !share_alive(&share, now) {
        return Ok(dead_response(true));
    }
    if node_deleted(&state, share.node_id).await? {
        return Ok(dead_response(true));
    }
    let size = share.size_bytes;
    let size_hr = if size >= 1_073_741_824 {
        format!("{:.1} GB", size as f64 / 1_073_741_824.0)
    } else if size >= 1_048_576 {
        format!("{:.1} MB", size as f64 / 1_048_576.0)
    } else {
        format!("{size} B")
    };
    let name = escape_html(&share.file_name);
    let dl = format!("/s/{token}/download");
    let allow_download = share.allow_download != 0;
    let body_html = if !allow_download {
        "<p class='meta'>Downloading is disabled for this share.</p>".to_string()
    } else if share.password_hash.is_some() {
        format!(
            "<form method='post' action='{dl}' class='pwform'><input type='password' name='password' placeholder='Password' required autocomplete='current-password'><button class='btn' type='submit'>Unlock &amp; download</button></form>"
        )
    } else {
        format!("<a class='btn' href='{dl}' download>Download</a>")
    };
    let html = format!(
        "<!DOCTYPE html><html lang='en'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'>\n         <meta name='robots' content='noindex, nofollow'><title>{name} - RustDrive</title>\n         <link rel='icon' type='image/svg+xml' href='/static/logo.svg'>\n         <link href='https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600&display=swap' rel='stylesheet'>\n         <style>*{{box-sizing:border-box;}} body{{font-family:'Geist',system-ui,-apple-system,sans-serif;background:#fafafa;margin:0;display:flex;align-items:center;justify-content:center;min-height:100vh;color:#1c1c1f;}} \n         .card{{background:#fff;border-radius:12px;box-shadow:0 0 0 1px rgba(0,0,0,.08),0 12px 32px rgba(0,0,0,.06);padding:44px 40px;max-width:420px;width:90%;text-align:center;}} \n         .logo{{width:44px;height:44px;border-radius:10px;background:#232329;display:inline-flex;align-items:center;justify-content:center;margin-bottom:18px;}} .logo svg{{width:22px;height:22px;}} h1{{font-size:18px;font-weight:600;letter-spacing:-.01em;margin:0 0 6px;word-break:break-all;}} \n         .meta{{color:#6b6b74;font-size:14px;margin-bottom:28px;}} .btn{{display:inline-block;background:#5d5d66;color:#fff;text-decoration:none;padding:11px 28px;border-radius:6px;font-weight:500;font-size:14px;transition:background .15s;cursor:pointer;border:0;font-family:inherit;}} \n         .btn:hover{{background:#4c4c54;}} .pwform{{display:flex;flex-direction:column;gap:10px;align-items:center;}} input{{padding:10px 12px;border:1px solid rgba(0,0,0,.12);border-radius:6px;font:inherit;width:220px;max-width:100%;}}</style></head><body><div class='card'>\n         <div class='logo'><svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='#fff' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'><path d='M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4'/><polyline points='17 8 12 3 7 8'/><line x1='12' x2='12' y1='3' y2='15'/></svg></div><h1>{name}</h1><p class='meta'>RustDrive · {size_hr}</p>\n         {body_html}</div></body></html>"
    );
    let mut resp = Response::new(axum::body::Body::from(html));
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    Ok(resp)
}

#[derive(Deserialize)]
pub struct ShareDownloadBody {
    password: Option<String>,
}

pub async fn download(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> ApiResult<Response> {
    download_impl(&state, &token, None).await
}

pub async fn download_protected(
    State(state): State<AppState>,
    Path(token): Path<String>,
    Form(body): Form<ShareDownloadBody>,
) -> ApiResult<Response> {
    download_impl(&state, &token, body.password.as_deref()).await
}

async fn download_impl(
    state: &AppState,
    token: &str,
    password: Option<&str>,
) -> ApiResult<Response> {
    let share = load_share(state, token).await?;
    let now = Utc::now().timestamp();
    if !share_alive(&share, now) {
        return Ok(dead_response(false));
    }
    if node_deleted(state, share.node_id).await? {
        return Ok(dead_response(false));
    }
    if share.allow_download == 0 {
        return Err(ApiError::forbidden(
            "downloading is disabled for this share",
        ));
    }
    if let Some(hash) = &share.password_hash {
        let pw = password.ok_or_else(|| {
            ApiError::new(
                StatusCode::UNAUTHORIZED,
                "password_required",
                "this share is password protected",
            )
        })?;
        let parsed = PasswordHash::new(hash).map_err(|_| ApiError::unauthorized())?;
        if Argon2::default()
            .verify_password(pw.as_bytes(), &parsed)
            .is_err()
        {
            return Err(ApiError::new(
                StatusCode::UNAUTHORIZED,
                "wrong_password",
                "incorrect password",
            ));
        }
    }

    let stored = share.stored_name.clone();
    let name = share.file_name.clone();
    let size = share.size_bytes;

    // Atomically consume one download.
    let affected = sqlx::query(
        "UPDATE shares SET download_count = download_count + 1 \n         WHERE id = ? AND (max_downloads IS NULL OR download_count < max_downloads) \n           AND (expires_at IS NULL OR expires_at > ?)",
    )
    .bind(share.id)
    .bind(now)
    .execute(&state.pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Ok(dead_response(false));
    }

    let _ = crate::admin::audit::record(
        state,
        None,
        Some("anonymous"),
        crate::admin::audit::ACTION_FILE_DOWNLOAD,
        Some("share"),
        Some(token),
        Some(name.as_str()),
        "success",
        None,
        None,
        None,
    )
    .await;

    let path = state.file_path(&stored);
    let file = tokio::fs::File::open(&path).await?;
    let body = axum::body::Body::from_stream(ReaderStream::new(file));
    let mime = mime_guess::from_path(&name)
        .first()
        .map(|m| m.to_string())
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let mut resp = Response::new(body);
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, mime.parse().unwrap());
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        content_disposition(&name).parse().unwrap(),
    );
    resp.headers_mut()
        .insert(header::CONTENT_LENGTH, size.to_string().parse().unwrap());
    resp.headers_mut()
        .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    Ok(resp)
}
