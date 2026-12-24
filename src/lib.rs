use std::net::SocketAddr;

use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::Router;
use tower_http::services::ServeDir;

use crate::state::AppState;

pub mod account;
pub mod admin;
pub mod auth;
pub mod config;
pub mod editor;
pub mod error;
pub mod files;
pub mod http_util;
pub mod library;
pub mod mail;
pub mod models;
pub mod ratelimit;
pub mod security;
pub mod share;
pub mod state;

async fn app_page(State(state): State<AppState>) -> Response {
    match tokio::fs::read_to_string(state.config.assets_dir.join("index.html")).await {
        Ok(html) => {
            let mut resp = Response::new(axum::body::Body::from(html));
            resp.headers_mut().insert(
                header::CONTENT_TYPE,
                header::HeaderValue::from_static("text/html; charset=utf-8"),
            );
            resp.headers_mut()
                .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
            resp
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "index.html not found").into_response(),
    }
}

async fn admin_page(State(state): State<AppState>) -> Response {
    match tokio::fs::read_to_string(state.config.assets_dir.join("admin.html")).await {
        Ok(html) => {
            let mut resp = Response::new(axum::body::Body::from(html));
            resp.headers_mut().insert(
                header::CONTENT_TYPE,
                header::HeaderValue::from_static("text/html; charset=utf-8"),
            );
            resp.headers_mut()
                .insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
            resp
        }
        Err(_) => app_page(State(state)).await,
    }
}

async fn api_404() -> Response {
    (
        StatusCode::NOT_FOUND,
        axum::Json(serde_json::json!({"error": "not found", "code": "not_found"})),
    )
        .into_response()
}

/// Build the full application router. The frontend SPA is served as static
/// files from `assets_dir` (defaults to ./static).
pub fn build_app(state: AppState) -> Router {
    let assets = state.config.assets_dir.clone();
    // Hard ceiling for the HTTP body. The real per-upload cap is enforced by
    // the upload handler against the current admin setting, so changing the
    // setting takes effect without a restart.
    let max_body: usize = 4 * 1024 * 1024 * 1024usize;
    Router::new()
        .route(
            "/",
            get(|| async { axum::response::Redirect::permanent("/app") }),
        )
        .route("/app", get(app_page))
        .route("/app/{*path}", get(app_page))
        .nest_service("/static", ServeDir::new(assets))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/me", get(auth::me))
        .route(
            "/api/me/avatar",
            post(account::upload_avatar).get(account::get_avatar),
        )
        .route("/api/me/password", patch(account::change_password))
        .route("/api/me/username", patch(account::change_username))
        .route("/api/me/email", patch(account::change_email))
        .route("/api/me/2fa/secret", get(account::twofa_secret))
        .route("/api/me/2fa/enable", post(account::twofa_enable))
        .route("/api/me/2fa/disable", post(account::twofa_disable))
        .route("/api/auth/forgot-password", post(auth::forgot_password))
        .route("/api/auth/reset-password", post(auth::reset_password))
        .route("/api/auth/verify-otp", post(auth::verify_otp))
        .route("/api/files", post(files::upload))
        .route("/api/files/create", post(files::create_file))
        .route("/api/folders", post(files::create_folder))
        .route("/api/browse", get(files::browse))
        .route("/api/search", get(files::search))
        .route(
            "/api/nodes/{id}",
            patch(files::patch_node).delete(files::delete_node),
        )
        .route(
            "/api/nodes/{id}/content",
            get(editor::read_content).put(editor::write_content),
        )
        .route("/api/nodes/{id}/media", get(editor::media_preview))
        .route("/api/trash", get(library::list_trash))
        .route("/api/trash/empty", post(library::empty_trash))
        .route("/api/nodes/{id}/restore", post(library::restore))
        .route("/api/nodes/{id}/purge", post(library::permanent_delete))
        .route("/api/favorites", get(library::list_favorites))
        .route(
            "/api/nodes/{id}/favorite",
            post(library::add_favorite).delete(library::remove_favorite),
        )
        .route("/api/recent", get(library::list_recent))
        .route("/api/nodes/{id}/versions", get(library::list_versions))
        .route(
            "/api/nodes/{id}/versions/{vid}",
            get(library::version_content).post(library::restore_version),
        )
        .route("/api/storage", get(library::storage_stats))
        .route("/api/nodes/{id}/download", get(files::download))
        .route("/api/nodes/{id}/copy", post(files::copy_node))
        .route("/api/nodes/{id}/share", post(share::create))
        .route("/api/shares", get(share::list))
        .route("/api/shares/{token}", delete(share::revoke))
        .route("/s/{token}", get(share::page))
        .route("/s/{token}/info", get(share::info))
        .route(
            "/s/{token}/download",
            get(share::download).post(share::download_protected),
        )
        .route("/s/{token}/media", get(share::media))
        .route("/admin", get(admin_page))
        .route("/admin/{*path}", get(admin_page))
        .nest("/api/admin", admin::router())
        .fallback(get(api_404))
        .layer(DefaultBodyLimit::max(max_body))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            admin::maintenance_layer,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            admin::must_change_password_layer,
        ))
        .with_state(state)
}

/// Helper used by main.rs to bind and serve.
pub async fn serve(state: AppState, addr: SocketAddr) -> anyhow::Result<()> {
    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
