// Integration tests for RustDrive. Each test spawns its own server with a
// temporary data directory, isolated from all others.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use rustdrive::config::Config;
use serde_json::{json, Value};

struct TestServer {
    base: String,
    data_dir: std::path::PathBuf,
    _guard: tempfile::TempDir,
}

async fn spawn_with_config(config: Config) -> TestServer {
    let tmp = tempfile::tempdir().unwrap();
    let state = rustdrive::state::AppState::with_config(tmp.path().to_path_buf(), config)
        .await
        .expect("state init");
    let app = rustdrive::build_app(state);
    // Bind a loopback port and hand the socket to Tokio in non-blocking mode.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let l = tokio::net::TcpListener::from_std(listener).unwrap();
        axum::serve(
            l,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .expect("server");
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    TestServer {
        base: format!("http://{addr}"),
        data_dir: tmp.path().to_path_buf(),
        _guard: tmp,
    }
}

async fn spawn() -> TestServer {
    spawn_with_config(Config::from_env()).await
}

fn parse_set_cookies(resp: &reqwest::Response) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for v in resp.headers().get_all("set-cookie") {
        if let Ok(s) = v.to_str() {
            if let Some((k, val)) = s.split_once('=') {
                let name = k.trim();
                if name == "session" || name == "csrf" {
                    map.insert(
                        name.to_string(),
                        val.split(';').next().unwrap_or("").to_string(),
                    );
                }
            }
        }
    }
    map
}

fn cookie_header(map: &HashMap<String, String>) -> String {
    map.iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

async fn register(
    client: &Client,
    base: &str,
    username: &str,
) -> (reqwest::StatusCode, HashMap<String, String>) {
    let resp = client
        .post(format!("{base}/api/auth/register"))
        .json(&json!({
            "username": username,
            "email": format!("{username}@example.com"),
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let cookies = parse_set_cookies(&resp);
    (status, cookies)
}

async fn login(
    client: &Client,
    base: &str,
    identifier: &str,
    password: &str,
) -> (reqwest::StatusCode, HashMap<String, String>) {
    let resp = client
        .post(format!("{base}/api/auth/login"))
        .json(&json!({"identifier": identifier, "password": password}))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let cookies = parse_set_cookies(&resp);
    (status, cookies)
}

async fn upload(
    client: &Client,
    base: &str,
    cookie: &str,
    csrf: &str,
    name: &str,
    bytes: &[u8],
) -> reqwest::StatusCode {
    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(bytes.to_vec())
            .file_name(name.to_string())
            .mime_str("text/plain")
            .unwrap(),
    );
    client
        .post(format!("{base}/api/files"))
        .header("Cookie", cookie)
        .header("X-CSRF-Token", csrf)
        .multipart(form)
        .send()
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn full_flow() {
    let srv = spawn().await;
    let c = Client::new();

    // Register
    let (status, cookies) = register(&c, &srv.base, "alice").await;
    assert_eq!(status, 200);
    let csrf = cookies.get("csrf").cloned().expect("csrf cookie");
    let cookie = cookie_header(&cookies);

    // me
    let r = c
        .get(format!("{}/api/me", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let me: Value = r.json().await.unwrap();
    assert_eq!(me["user"]["username"], "alice");

    // Upload
    let (status, up) = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"hello world".to_vec())
                .file_name("a.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        (r.status(), r.json::<Value>().await.unwrap())
    };
    assert_eq!(status, 201);
    let fid = up["node"]["id"].as_i64().unwrap();

    // Browse root
    let r = c
        .get(format!("{}/api/browse", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    assert_eq!(br["items"].as_array().unwrap().len(), 1);

    // Download
    let r = c
        .get(format!("{}/api/nodes/{fid}/download", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.text().await.unwrap(), "hello world");

    // Create folder, move file into it
    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "Docs"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let fv: Value = r.json().await.unwrap();
    let folder = fv["node"]["id"].as_i64().unwrap();

    let r = c
        .patch(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"parent_id": folder}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    let r = c
        .get(format!("{}/api/browse?folder_id={folder}", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    assert_eq!(br["items"].as_array().unwrap().len(), 1);

    // Rename
    let r = c
        .patch(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "b.txt"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // Search
    let r = c
        .get(format!("{}/api/search?q=b.t", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let s: Value = r.json().await.unwrap();
    assert_eq!(s["items"].as_array().unwrap().len(), 1);

    // Share with max 1 download
    let r = c
        .post(format!("{}/api/nodes/{fid}/share", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"max_downloads": 1}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let sh: Value = r.json().await.unwrap();
    let token = sh["share"]["token"].as_str().unwrap().to_string();

    // Public page for a plain file redirects straight to the download.
    let nofollow = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let r = nofollow
        .get(format!("{}/s/{token}", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 307);
    assert_eq!(
        r.headers().get("location").unwrap().to_str().unwrap(),
        format!("/s/{token}/download")
    );

    // Public download consumes the single allowed download
    let r = c
        .get(format!("{}/s/{token}/download", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.text().await.unwrap(), "hello world");
    let r = c
        .get(format!("{}/s/{token}/download", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 410);

    // Copy
    let r = c
        .post(format!("{}/api/nodes/{fid}/copy", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);

    // Delete folder recursively (file + copy = 3 nodes)
    let r = c
        .delete(format!("{}/api/nodes/{folder}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let d: Value = r.json().await.unwrap();
    assert_eq!(d["deleted"].as_u64().unwrap(), 3);

    // Logout then login again
    let r = c
        .post(format!("{}/api/auth/logout", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);

    let r = c
        .get(format!("{}/api/me", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);

    let (status, _) = login(&c, &srv.base, "alice", "secret123").await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn auth_failures_and_csrf() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, _) = register(&c, &srv.base, "bob").await;
    assert_eq!(status, 200);

    // Duplicate username
    let (status, _) = register(&c, &srv.base, "bob").await;
    assert_eq!(status, 409);

    // Wrong password
    let (status, _) = login(&c, &srv.base, "bob", "wrong-pass").await;
    assert_eq!(status, 401);

    // SQL injection probe must not authenticate and must not 500
    let (status, _) = login(&c, &srv.base, "bob' OR 1=1 --", "x").await;
    assert_eq!(status, 401);

    // Unauthenticated requests
    let r = c
        .get(format!("{}/api/browse", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);

    // Need valid login cookies for CSRF test
    let (status, cookies) = login(&c, &srv.base, "bob", "secret123").await;
    assert_eq!(status, 200);
    let cookie = cookie_header(&cookies);

    // Mutation without CSRF header is rejected
    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .json(&json!({"name": "X"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);

    // With CSRF it works
    let csrf = cookies.get("csrf").cloned().unwrap();
    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "X"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
}

#[tokio::test]
async fn rate_limit_login() {
    let srv = spawn().await;
    let c = Client::new();
    let mut saw_429 = false;
    for i in 0..30 {
        let (status, _) = login(&c, &srv.base, &format!("u{i}"), "wrong").await;
        if status == 429 {
            saw_429 = true;
            break;
        }
    }
    assert!(saw_429, "expected rate limit to kick in");
}

#[tokio::test]
async fn share_expiry() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "carol").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(b"data".to_vec())
            .file_name("f.txt")
            .mime_str("text/plain")
            .unwrap(),
    );
    let r = c
        .post(format!("{}/api/files", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .multipart(form)
        .send()
        .await
        .unwrap();
    let up: Value = r.json().await.unwrap();
    let fid = up["node"]["id"].as_i64().unwrap();

    // expires_days = 0 means already expired
    let r = c
        .post(format!("{}/api/nodes/{fid}/share", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"expires_days": 0}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let sh: Value = r.json().await.unwrap();
    let token = sh["share"]["token"].as_str().unwrap().to_string();

    let r = c
        .get(format!("{}/s/{token}/download", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 410);
}

#[tokio::test]
async fn quota_enforced() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "dave").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    // Lower quota to 6 bytes directly in the DB
    let opts = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(srv.data_dir.join("app.db"))
        .create_if_missing(true);
    let pool = sqlx::SqlitePool::connect_with(opts).await.unwrap();
    sqlx::query("UPDATE users SET quota_bytes = 6")
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;

    let status = upload(&c, &srv.base, &cookie, &csrf, "one.txt", b"12345").await;
    assert_eq!(status, 201);

    let status = upload(&c, &srv.base, &cookie, &csrf, "two.txt", b"12345").await;
    assert_eq!(status, 403);
}

#[tokio::test]
async fn folder_move_cycle_rejected() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "erin").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let mk = |name: String| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        async move {
            let r = c
                .post(format!("{base}/api/folders"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .json(&json!({"name": name}))
                .send()
                .await
                .unwrap();
            r.json::<Value>().await.unwrap()["node"]["id"]
                .as_i64()
                .unwrap()
        }
    };

    let a = mk("a".to_string()).await;
    let b = mk("b".to_string()).await;

    // move b into a
    let r = c
        .patch(format!("{}/api/nodes/{b}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"parent_id": a}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // move a into b => cycle => 400
    let r = c
        .patch(format!("{}/api/nodes/{a}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"parent_id": b}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
}

#[tokio::test]
async fn account_update_flow() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, cookies) = register(&c, &srv.base, "ava").await;
    assert_eq!(status, 200);
    let csrf = cookies.get("csrf").cloned().expect("csrf cookie");
    let cookie = cookie_header(&cookies);

    // Change username.
    let r = c
        .patch(format!("{}/api/me/username", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"username": "ava2"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["user"]["username"], "ava2");

    // Invalid username.
    let r = c
        .patch(format!("{}/api/me/username", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"username": "ab"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);

    // Second account to test conflicts.
    let (status, other) = register(&c, &srv.base, "zoe").await;
    assert_eq!(status, 200);
    let other_cookie = cookie_header(&other);
    let other_csrf = other.get("csrf").cloned().expect("csrf cookie");

    // Duplicate username conflict.
    let r = c
        .patch(format!("{}/api/me/username", srv.base))
        .header("Cookie", &other_cookie)
        .header("X-CSRF-Token", &other_csrf)
        .json(&json!({"username": "ava2"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);

    // Change email.
    let r = c
        .patch(format!("{}/api/me/email", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"email": "ava2@example.com"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // Duplicate email conflict.
    let r = c
        .patch(format!("{}/api/me/email", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"email": "zoe@example.com"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);

    // Wrong current password.
    let r = c
        .patch(format!("{}/api/me/password", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"current_password": "nope", "new_password": "newsecret123"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);

    // Short new password.
    let r = c
        .patch(format!("{}/api/me/password", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"current_password": "secret123", "new_password": "short"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);

    // Valid password change.
    let r = c
        .patch(format!("{}/api/me/password", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"current_password": "secret123", "new_password": "newsecret123"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);

    // Old password is rejected, new password works.
    let (status, _) = login(&c, &srv.base, "ava2", "secret123").await;
    assert_eq!(status, 401);
    let (status, _) = login(&c, &srv.base, "ava2", "newsecret123").await;
    assert_eq!(status, 200);
}

#[tokio::test]
async fn avatar_upload_flow() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, cookies) = register(&c, &srv.base, "picasso").await;
    assert_eq!(status, 200);
    let csrf = cookies.get("csrf").cloned().expect("csrf cookie");
    let cookie = cookie_header(&cookies);

    // Non-image content must be rejected even with an .webp filename.
    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(b"this is not an image".to_vec())
            .file_name("evil.webp")
            .mime_str("image/webp")
            .unwrap(),
    );
    let r = c
        .post(format!("{}/api/me/avatar", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);

    // Minimal WebP with a valid RIFF/WEBP container.
    let mut webp = b"RIFF".to_vec();
    webp.extend_from_slice(&20u32.to_le_bytes());
    webp.extend_from_slice(b"WEBP");
    webp.extend_from_slice(b"VP8L");
    webp.extend_from_slice(&10u32.to_le_bytes());
    webp.extend_from_slice(&[0x2f, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(webp.clone())
            .file_name("avatar.webp")
            .mime_str("image/webp")
            .unwrap(),
    );
    let r = c
        .post(format!("{}/api/me/avatar", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert!(v["user"]["avatar_url"].is_string());

    // The stored avatar is served back as-is.
    let r = c
        .get(format!("{}/api/me/avatar", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers().get("content-type").unwrap(), "image/webp");
    assert_eq!(r.bytes().await.unwrap().as_ref(), webp.as_slice());

    // Unauthenticated access is rejected.
    let r = c
        .get(format!("{}/api/me/avatar", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn editor_content_flow() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, cookies) = register(&c, &srv.base, "edgy").await;
    assert_eq!(status, 200);
    let csrf = cookies.get("csrf").cloned().expect("csrf cookie");
    let cookie = cookie_header(&cookies);

    let (status, up) = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"let x = 1;\n".to_vec())
                .file_name("a.js")
                .mime_str("text/javascript")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        (r.status(), r.json::<Value>().await.unwrap())
    };
    assert_eq!(status, 201);
    let fid = up["node"]["id"].as_i64().unwrap();

    let r = c
        .get(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["content"], "let x = 1;\n");

    let r = c
        .put(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"content": "let y = 2;\n"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["node"]["size_bytes"], "let y = 2;\n".len() as i64);

    let r = c
        .get(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["content"], "let y = 2;\n");

    let r = c
        .get(format!("{}/api/nodes/{fid}/download", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.text().await.unwrap(), "let y = 2;\n");

    // Missing CSRF is rejected.
    let r = c
        .put(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .json(&json!({"content": "hax"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 403);
}

#[tokio::test]
async fn editor_rejects_binary() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, cookies) = register(&c, &srv.base, "bina").await;
    assert_eq!(status, 200);
    let csrf = cookies.get("csrf").cloned().expect("csrf cookie");
    let cookie = cookie_header(&cookies);

    let png: Vec<u8> = vec![
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 11, 73, 68, 65, 84, 120, 156, 99, 96, 0, 2, 0, 0, 5, 0,
        1, 122, 94, 171, 63, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];
    let form = reqwest::multipart::Form::new().part(
        "file",
        reqwest::multipart::Part::bytes(png)
            .file_name("pix.png")
            .mime_str("image/png")
            .unwrap(),
    );
    let r = c
        .post(format!("{}/api/files", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let up: Value = r.json().await.unwrap();
    let fid = up["node"]["id"].as_i64().unwrap();

    let r = c
        .get(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["code"], "invalid_input");
}

#[tokio::test]
async fn trash_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "trashy").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let fid = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"hello trash".to_vec())
                .file_name("trash.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 201);
        r.json::<Value>().await.unwrap()["node"]["id"]
            .as_i64()
            .unwrap()
    };

    // Delete moves to trash (soft delete).
    let r = c
        .delete(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["deleted"].as_u64().unwrap(), 1);

    // Root browse no longer shows it.
    let r = c
        .get(format!("{}/api/browse", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    assert_eq!(br["items"].as_array().unwrap().len(), 0);

    // Trash lists it.
    let r = c
        .get(format!("{}/api/trash", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let tr: Value = r.json().await.unwrap();
    assert_eq!(tr["items"].as_array().unwrap().len(), 1);

    // Restore brings it back.
    let r = c
        .post(format!("{}/api/nodes/{fid}/restore", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let r = c
        .get(format!("{}/api/browse", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    assert_eq!(br["items"].as_array().unwrap().len(), 1);

    // Delete again, then permanent delete.
    let _ = c
        .delete(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    let r = c
        .post(format!("{}/api/nodes/{fid}/purge", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let r = c
        .get(format!("{}/api/trash", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let tr: Value = r.json().await.unwrap();
    assert_eq!(tr["items"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn favorites_recent_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "favre").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let fid = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"fav content".to_vec())
                .file_name("fav.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 201);
        r.json::<Value>().await.unwrap()["node"]["id"]
            .as_i64()
            .unwrap()
    };

    // Add favorite.
    let r = c
        .post(format!("{}/api/nodes/{fid}/favorite", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);

    let r = c
        .get(format!("{}/api/favorites", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let f: Value = r.json().await.unwrap();
    let favs = f["items"].as_array().unwrap();
    assert_eq!(favs.len(), 1);
    assert_eq!(favs[0]["id"].as_i64().unwrap(), fid);

    // Opening content records recent.
    let r = c
        .get(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let r = c
        .get(format!("{}/api/recent", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let rc: Value = r.json().await.unwrap();
    let recents = rc["items"].as_array().unwrap();
    assert_eq!(recents.len(), 1);
    assert_eq!(recents[0]["id"].as_i64().unwrap(), fid);

    // Remove favorite.
    let r = c
        .delete(format!("{}/api/nodes/{fid}/favorite", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let r = c
        .get(format!("{}/api/favorites", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let f: Value = r.json().await.unwrap();
    assert_eq!(f["items"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn versions_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "versy").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let fid = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"v1".to_vec())
                .file_name("code.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 201);
        r.json::<Value>().await.unwrap()["node"]["id"]
            .as_i64()
            .unwrap()
    };

    let save = |content: String| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        async move {
            c.put(format!("{base}/api/nodes/{fid}/content"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .json(&json!({"content": content}))
                .send()
                .await
                .unwrap()
                .status()
        }
    };
    assert_eq!(save("v2".to_string()).await, 200);
    assert_eq!(save("v3".to_string()).await, 200);

    let r = c
        .get(format!("{}/api/nodes/{fid}/versions", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let v: Value = r.json().await.unwrap();
    let versions = v["versions"].as_array().unwrap();
    assert!(versions.len() >= 2);

    // Restore the earliest version (v1).
    let vid = versions.last().unwrap()["id"].as_i64().unwrap();
    let r = c
        .post(format!("{}/api/nodes/{fid}/versions/{vid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let r = c
        .get(format!("{}/api/nodes/{fid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let cv: Value = r.json().await.unwrap();
    assert_eq!(cv["content"], "v1");
}

#[tokio::test]
async fn share_password_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "shpass").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let fid = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"secret".to_vec())
                .file_name("note.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 201);
        r.json::<Value>().await.unwrap()["node"]["id"]
            .as_i64()
            .unwrap()
    };

    let r = c
        .post(format!("{}/api/nodes/{fid}/share", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"password": "hunter2", "allow_download": true}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let sh: Value = r.json().await.unwrap();
    let token = sh["share"]["token"].as_str().unwrap().to_string();
    assert_eq!(sh["share"]["has_password"], true);

    // GET without password -> 401.
    let r = c
        .get(format!("{}/s/{token}/download", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
    // Wrong password -> 401.
    let r = c
        .post(format!("{}/s/{token}/download", srv.base))
        .form(&[("password", "wrong")])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
    // Correct password -> 200 and content.
    let r = c
        .post(format!("{}/s/{token}/download", srv.base))
        .form(&[("password", "hunter2")])
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.text().await.unwrap(), "secret");
}

#[tokio::test]
async fn create_file_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "cfile").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    // Create a folder to hold the new file.
    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "proj"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let fid = r.json::<Value>().await.unwrap()["node"]["id"]
        .as_i64()
        .unwrap();

    // Create an empty file inside the folder.
    let r = c
        .post(format!("{}/api/files/create", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "a.rs", "parent_id": fid}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let node = r.json::<Value>().await.unwrap();
    let nid = node["node"]["id"].as_i64().unwrap();
    assert_eq!(node["node"]["kind"], "file");
    assert_eq!(node["node"]["size_bytes"], 0);
    assert_eq!(node["node"]["parent_id"].as_i64().unwrap(), fid);

    // It shows up when browsing the folder.
    let r = c
        .get(format!("{}/api/browse?folder_id={fid}", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    let items = br["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["name"], "a.rs");

    // It can be edited like any uploaded file.
    let r = c
        .put(format!("{}/api/nodes/{nid}/content", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"content": "fn main() {}"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let r = c
        .get(format!("{}/api/nodes/{nid}/content", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["content"], "fn main() {}");
}

#[tokio::test]
async fn upload_with_parent_flow() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "uppar").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "docs"}))
        .send()
        .await
        .unwrap();
    let fid = r.json::<Value>().await.unwrap()["node"]["id"]
        .as_i64()
        .unwrap();

    let form = reqwest::multipart::Form::new()
        .text("parent_id", fid.to_string())
        .part(
            "file",
            reqwest::multipart::Part::bytes(b"hello".to_vec())
                .file_name("hello.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
    let r = c
        .post(format!("{}/api/files", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let v: Value = r.json().await.unwrap();
    let nid = v["node"]["id"].as_i64().unwrap();
    assert_eq!(v["node"]["parent_id"].as_i64().unwrap(), fid);

    let r = c
        .get(format!("{}/api/browse?folder_id={fid}", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    let br: Value = r.json().await.unwrap();
    let items = br["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"].as_i64().unwrap(), nid);
}

#[tokio::test]
async fn unique_sibling_names_enforced() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "unique").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let mkfolder = |name: String| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        async move {
            let r = c
                .post(format!("{base}/api/folders"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .json(&json!({"name": name}))
                .send()
                .await
                .unwrap();
            let status = r.status();
            let id = if status == 201 {
                r.json::<Value>().await.unwrap()["node"]["id"].as_i64()
            } else {
                None
            };
            (status, id)
        }
    };

    // Duplicate folder names are rejected, case-insensitively.
    assert_eq!(mkfolder("dup".to_string()).await.0, 201);
    assert_eq!(mkfolder("dup".to_string()).await.0, 409);
    assert_eq!(mkfolder("DUP".to_string()).await.0, 409);

    let (sa, a) = mkfolder("a".to_string()).await;
    let (sb, b) = mkfolder("b".to_string()).await;
    assert_eq!(sa, 201);
    assert_eq!(sb, 201);
    let a = a.unwrap();
    let b = b.unwrap();

    // Rename to an existing sibling is rejected; renaming to the same name is fine.
    let r = c
        .patch(format!("{}/api/nodes/{b}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "a"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);

    let r = c
        .patch(format!("{}/api/nodes/{a}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "a"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    let up = |name: &str, bytes: &[u8]| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        let name = name.to_string();
        let bytes = bytes.to_vec();
        async move {
            let form = reqwest::multipart::Form::new().part(
                "file",
                reqwest::multipart::Part::bytes(bytes)
                    .file_name(name)
                    .mime_str("text/plain")
                    .unwrap(),
            );
            let r = c
                .post(format!("{base}/api/files"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .multipart(form)
                .send()
                .await
                .unwrap();
            let status = r.status();
            let id = if status == 201 {
                r.json::<Value>().await.unwrap()["node"]["id"].as_i64()
            } else {
                None
            };
            (status, id)
        }
    };

    // Duplicate upload filenames are rejected.
    let (s1, fid) = up("same.txt", b"one").await;
    assert_eq!(s1, 201);
    let fid = fid.unwrap();
    assert_eq!(up("same.txt", b"two").await.0, 409);

    // Trashed duplicates do not block a fresh upload.
    let r = c
        .delete(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(up("same.txt", b"three").await.0, 201);

    // Copying a file into the same folder auto-dedupes its name.
    let (s3, copy_id) = up("copy.txt", b"four").await;
    assert_eq!(s3, 201);
    let copy_id = copy_id.unwrap();
    let r = c
        .post(format!("{}/api/nodes/{copy_id}/copy", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let v: Value = r.json().await.unwrap();
    let name = v["node"]["name"].as_str().unwrap().to_string();
    assert_ne!(name, "copy.txt");
    assert!(name.starts_with("copy.txt"), "got: {name}");
}

#[tokio::test]
async fn password_reset_flow() {
    let srv = spawn().await;
    let c = Client::new();

    let (status, _) = register(&c, &srv.base, "resetuser").await;
    assert_eq!(status, 200);

    // Request a reset token for the registered email.
    let r = c
        .post(format!("{}/api/auth/forgot-password", srv.base))
        .json(&json!({"email": "resetuser@example.com"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let body: Value = r.json().await.unwrap();
    let token = body["reset_token"]
        .as_str()
        .expect("reset token")
        .to_string();

    // Reset the password with the token.
    let r = c
        .post(format!("{}/api/auth/reset-password", srv.base))
        .json(&json!({"token": token, "new_password": "newsecret123"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let body: Value = r.json().await.unwrap();
    assert_eq!(body["ok"].as_bool(), Some(true));
    // The registration session is revoked by the reset.
    assert_eq!(body["sessions_revoked"].as_i64(), Some(1));

    // The old password no longer works; the new one does.
    let (status, _) = login(&c, &srv.base, "resetuser", "secret123").await;
    assert_eq!(status, 401);
    let (status, _) = login(&c, &srv.base, "resetuser", "newsecret123").await;
    assert_eq!(status, 200);

    // A used token is rejected after a successful reset.
    let r = c
        .post(format!("{}/api/auth/reset-password", srv.base))
        .json(&json!({"token": token, "new_password": "anothersecret123"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 400);

    // Unknown addresses get the same 200 envelope without a token.
    let r = c
        .post(format!("{}/api/auth/forgot-password", srv.base))
        .json(&json!({"email": "nobody@example.com"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let body: Value = r.json().await.unwrap();
    assert!(body.get("reset_token").is_none());
}

#[tokio::test]
async fn trash_reaper_flow() {
    let mut config = Config::from_env();
    config.trash_retention_days = 0;
    config.reap_interval_secs = 1;
    let srv = spawn_with_config(config).await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "reaper").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let fid = {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(b"doomed".to_vec())
                .file_name("doomed.txt")
                .mime_str("text/plain")
                .unwrap(),
        );
        let r = c
            .post(format!("{}/api/files", srv.base))
            .header("Cookie", &cookie)
            .header("X-CSRF-Token", &csrf)
            .multipart(form)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 201);
        r.json::<Value>().await.unwrap()["node"]["id"]
            .as_i64()
            .unwrap()
    };

    // Trash the file (soft delete).
    let r = c
        .delete(format!("{}/api/nodes/{fid}", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);

    // Let the background reaper (1s interval) sweep. The trash view is
    // deliberately not opened because the lazy purge in list_trash would
    // mask a dead background task.
    tokio::time::sleep(Duration::from_secs(3)).await;

    // The node row must be gone from the database.
    let opts = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(srv.data_dir.join("app.db"))
        .read_only(true);
    let pool = sqlx::SqlitePool::connect_with(opts).await.unwrap();
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM nodes WHERE id = ?")
        .bind(fid)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 0);

    // And the stored blob must be removed from disk.
    let blobs = std::fs::read_dir(srv.data_dir.join("files")).unwrap();
    assert_eq!(blobs.count(), 0);
}

#[tokio::test]
async fn folder_download_zips_subtree() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "zippy").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    // Create a folder and upload two files into it.
    let r = c
        .post(format!("{}/api/folders", srv.base))
        .header("Cookie", &cookie)
        .header("X-CSRF-Token", &csrf)
        .json(&json!({"name": "docs"}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 201);
    let fid = r.json::<Value>().await.unwrap()["node"]["id"]
        .as_i64()
        .unwrap();

    let upload_into = |name: &str, bytes: &[u8]| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        let name = name.to_string();
        let bytes = bytes.to_vec();
        async move {
            let form = reqwest::multipart::Form::new()
                .text("parent_id", fid.to_string())
                .part(
                    "file",
                    reqwest::multipart::Part::bytes(bytes)
                        .file_name(name)
                        .mime_str("text/plain")
                        .unwrap(),
                );
            let r = c
                .post(format!("{base}/api/files"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .multipart(form)
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), 201);
        }
    };
    upload_into("a.txt", b"alpha").await;
    upload_into("b.txt", b"beta").await;

    // Downloading the folder returns a ZIP of the subtree.
    let r = c
        .get(format!("{}/api/nodes/{fid}/download", srv.base))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers().get("content-type").unwrap(), "application/zip");
    let bytes = r.bytes().await.unwrap();
    assert_eq!(&bytes[..2], b"PK");

    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).expect("valid zip archive");
    let names: Vec<String> = archive.file_names().map(String::from).collect();
    assert!(
        names.iter().any(|n| n == "docs/a.txt"),
        "entries: {names:?}"
    );
    assert!(
        names.iter().any(|n| n == "docs/b.txt"),
        "entries: {names:?}"
    );

    let mut entry = archive.by_name("docs/a.txt").unwrap();
    let mut content = String::new();
    use std::io::Read;
    entry.read_to_string(&mut content).unwrap();
    assert_eq!(content, "alpha");
}

#[tokio::test]
async fn share_media_preview() {
    let srv = spawn().await;
    let c = Client::new();
    let (_, cookies) = register(&c, &srv.base, "mediashare").await;
    let csrf = cookies.get("csrf").cloned().unwrap();
    let cookie = cookie_header(&cookies);

    let upload = |name: &str, mime: &str, bytes: Vec<u8>| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        let name = name.to_string();
        let mime = mime.to_string();
        async move {
            let form = reqwest::multipart::Form::new().part(
                "file",
                reqwest::multipart::Part::bytes(bytes)
                    .file_name(name)
                    .mime_str(&mime)
                    .unwrap(),
            );
            let r = c
                .post(format!("{base}/api/files"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .multipart(form)
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), 201);
            r.json::<Value>().await.unwrap()["node"]["id"]
                .as_i64()
                .unwrap()
        }
    };

    let share_id = |fid: i64| {
        let c = c.clone();
        let base = srv.base.clone();
        let cookie = cookie.clone();
        let csrf = csrf.clone();
        async move {
            let r = c
                .post(format!("{base}/api/nodes/{fid}/share"))
                .header("Cookie", &cookie)
                .header("X-CSRF-Token", &csrf)
                .json(&json!({}))
                .send()
                .await
                .unwrap();
            assert_eq!(r.status(), 201);
            r.json::<Value>().await.unwrap()["share"]["token"]
                .as_str()
                .unwrap()
                .to_string()
        }
    };

    // Audio file: the share page embeds an <audio> player.
    let mp3 = b"ID3\x04\x00\x00\x00\x00\x00\x00fake-audio-data".to_vec();
    let aid = upload("song.mp3", "audio/mpeg", mp3.clone()).await;
    let atoken = share_id(aid).await;

    let r = c
        .get(format!("{}/s/{atoken}", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let html = r.text().await.unwrap();
    assert!(html.contains("<audio"), "expected audio player in page");
    assert!(html.contains(&format!("/s/{atoken}/media")));

    let r = c
        .get(format!("{}/s/{atoken}/media", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers().get("content-type").unwrap(), "audio/mpeg");
    assert_eq!(r.bytes().await.unwrap().as_ref(), mp3.as_slice());

    // Range requests are honored so seeking works.
    let total = mp3.len();
    let r = c
        .get(format!("{}/s/{atoken}/media", srv.base))
        .header("Range", "bytes=0-3")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 206);
    assert_eq!(
        r.headers().get("content-range").unwrap().to_str().unwrap(),
        format!("bytes 0-3/{total}")
    );
    assert_eq!(r.bytes().await.unwrap().as_ref(), b"ID3\x04");

    // Video file: the share page embeds a <video> player.
    let webm = b"\x1aE\xdf\xa3fake-video-data".to_vec();
    let vid = upload("clip.webm", "video/webm", webm).await;
    let vtoken = share_id(vid).await;

    let r = c
        .get(format!("{}/s/{vtoken}", srv.base))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    let html = r.text().await.unwrap();
    assert!(html.contains("<video"), "expected video player in page");

    // Info reports the mime type and media category.
    let r = c
        .get(format!("{}/s/{atoken}/info", srv.base))
        .send()
        .await
        .unwrap();
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["mime_type"], "audio/mpeg");
    assert_eq!(v["media"], "audio");
}

/// In-memory mailer for registration OTP tests. Records the recipient and the
/// six-digit code exactly as the server would hand them to Brevo.
#[derive(Clone)]
struct FakeMailer {
    sent: Arc<std::sync::Mutex<VecDeque<(String, String)>>>,
}

impl rustdrive::mail::Mailer for FakeMailer {
    fn send_otp(&self, email: &str, _name: &str, code: &str) -> rustdrive::mail::SendOtpFut {
        let sent = self.sent.clone();
        let email = email.to_string();
        let code = code.to_string();
        Box::pin(async move {
            sent.lock().unwrap().push_back((email, code));
            Ok(())
        })
    }
}

async fn spawn_with_mailer(config: Config, mailer: Arc<dyn rustdrive::mail::Mailer>) -> TestServer {
    let tmp = tempfile::tempdir().unwrap();
    let state =
        rustdrive::state::AppState::with_config_ext(tmp.path().to_path_buf(), config, mailer)
            .await
            .expect("state init");
    let app = rustdrive::build_app(state);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let l = tokio::net::TcpListener::from_std(listener).unwrap();
        axum::serve(
            l,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .expect("server");
    });
    tokio::time::sleep(Duration::from_millis(200)).await;
    TestServer {
        base: format!("http://{addr}"),
        data_dir: tmp.path().to_path_buf(),
        _guard: tmp,
    }
}

#[tokio::test]
async fn register_otp_flow() {
    let mut config = Config::from_env();
    config.email_verification_enabled = true;
    let mailer = FakeMailer {
        sent: Arc::new(std::sync::Mutex::new(VecDeque::new())),
    };
    let srv = spawn_with_mailer(config, Arc::new(mailer.clone())).await;
    let c = Client::new();

    // Registering requires email verification, so no session cookie yet.
    let resp = c
        .post(format!("{}/api/auth/register", srv.base))
        .json(&json!({
            "username": "otpuser",
            "email": "otpuser@example.com",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cookies = parse_set_cookies(&resp);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["otp_pending"], true);
    assert!(!cookies.contains_key("session"));
    let token = body["verify_token"].as_str().unwrap().to_string();

    // Wrong code is rejected.
    let wrong = c
        .post(format!("{}/api/auth/verify-otp", srv.base))
        .json(&json!({ "token": token, "code": "000000" }))
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), 400);

    // The correct code arrives through the mailer.
    let code = {
        let sent = mailer.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        let (email, code) = sent.front().unwrap().clone();
        assert_eq!(email, "otpuser@example.com");
        assert_eq!(code.len(), 6);
        code
    };

    let resp = c
        .post(format!("{}/api/auth/verify-otp", srv.base))
        .json(&json!({ "token": token, "code": code }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cookies = parse_set_cookies(&resp);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["user"]["status"], "active");
    assert!(cookies.contains_key("session"));

    // The session works for authenticated requests.
    let r = c
        .get(format!("{}/api/me", srv.base))
        .header("Cookie", cookie_header(&cookies))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn login_pending_account_requests_otp() {
    let mut config = Config::from_env();
    config.email_verification_enabled = true;
    let mailer = FakeMailer {
        sent: Arc::new(std::sync::Mutex::new(VecDeque::new())),
    };
    let srv = spawn_with_mailer(config, Arc::new(mailer.clone())).await;
    let c = Client::new();

    let resp = c
        .post(format!("{}/api/auth/register", srv.base))
        .json(&json!({
            "username": "pendinguser",
            "email": "pendinguser@example.com",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let reg: Value = resp.json().await.unwrap();
    assert_eq!(reg["otp_pending"], true);
    let verify_token = reg["verify_token"].as_str().unwrap().to_string();

    // Logging in while still pending returns a fresh OTP challenge instead of
    // a session, because the account was never verified.
    let resp = c
        .post(format!("{}/api/auth/login", srv.base))
        .json(&json!({
            "identifier": "pendinguser",
            "password": "secret123"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cookies = parse_set_cookies(&resp);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["otp_pending"], true);
    assert!(!cookies.contains_key("session"));
    let token2 = body["verify_token"].as_str().unwrap().to_string();

    // Two mails: the registration one and the login-triggered one. The
    // second code verifies the account.
    let code = {
        let sent = mailer.sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        sent.back().unwrap().1.clone()
    };

    let resp = c
        .post(format!("{}/api/auth/verify-otp", srv.base))
        .json(&json!({ "token": token2, "code": code }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let cookies = parse_set_cookies(&resp);
    assert!(cookies.contains_key("session"));

    // The original registration token is now useless.
    let resp = c
        .post(format!("{}/api/auth/verify-otp", srv.base))
        .json(&json!({ "token": verify_token, "code": code }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}
