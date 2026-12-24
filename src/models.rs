use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(sqlx::FromRow, Clone)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub avatar: Option<String>,
    pub quota_bytes: i64,
    pub quota_used: i64,
    pub role: String,
    pub status: String,
    pub created_at: i64,
    pub last_login_at: Option<i64>,
    pub last_activity_at: Option<i64>,
    pub must_change_password: i64,
    pub twofa_enabled: i64,
    pub email_verified: i64,
    pub verify_token_hash: Option<String>,
    pub verify_expires_at: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub quota_bytes: i64,
    pub quota_used: i64,
    pub created_at: String,
    pub last_login_at: Option<String>,
    pub last_activity_at: Option<String>,
    pub must_change_password: bool,
    pub twofa_enabled: bool,
    pub avatar: Option<String>,
    pub avatar_url: Option<String>,
}

impl From<User> for UserDto {
    fn from(u: User) -> Self {
        let avatar_url = u.avatar.as_ref().map(|_| "/api/me/avatar".to_string());
        Self {
            id: u.id,
            username: u.username,
            email: u.email,
            role: u.role,
            status: u.status,
            quota_bytes: u.quota_bytes,
            quota_used: u.quota_used,
            created_at: iso(u.created_at),
            last_login_at: u.last_login_at.map(iso),
            last_activity_at: u.last_activity_at.map(iso),
            must_change_password: u.must_change_password != 0,
            twofa_enabled: u.twofa_enabled != 0,
            avatar: u.avatar,
            avatar_url,
        }
    }
}

#[derive(sqlx::FromRow, Clone)]
pub struct Node {
    pub id: i64,
    pub user_id: i64,
    pub parent_id: Option<i64>,
    pub kind: String,
    pub name: String,
    pub stored_name: Option<String>,
    pub size_bytes: i64,
    pub mime_type: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted_at: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct NodeDto {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub kind: String,
    pub name: String,
    pub size_bytes: i64,
    pub mime_type: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<Node> for NodeDto {
    fn from(n: Node) -> Self {
        Self {
            id: n.id,
            parent_id: n.parent_id,
            kind: n.kind,
            name: n.name,
            size_bytes: n.size_bytes,
            mime_type: n.mime_type,
            created_at: iso(n.created_at),
            updated_at: iso(n.updated_at),
            deleted_at: n.deleted_at.map(iso),
        }
    }
}

#[derive(sqlx::FromRow, Clone)]
pub struct Share {
    pub id: i64,
    pub node_id: i64,
    pub token: String,
    pub max_downloads: Option<i64>,
    pub download_count: i64,
    pub expires_at: Option<i64>,
    pub created_at: i64,
}

#[derive(sqlx::FromRow, Clone)]
pub struct ShareRow {
    pub id: i64,
    pub node_id: i64,
    pub token: String,
    pub max_downloads: Option<i64>,
    pub download_count: i64,
    pub expires_at: Option<i64>,
    pub created_at: i64,
    pub file_name: String,
    pub size_bytes: i64,
    pub stored_name: String,
    pub mime_type: Option<String>,
    pub password_hash: Option<String>,
    pub allow_download: i64,
}

#[derive(Serialize)]
pub struct ShareDto {
    pub id: i64,
    pub node_id: i64,
    pub token: String,
    pub url: String,
    pub max_downloads: Option<i64>,
    pub download_count: i64,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub file_name: String,
    pub size_bytes: i64,
    pub mime_type: Option<String>,
    pub has_password: bool,
    pub allow_download: bool,
}

impl From<ShareRow> for ShareDto {
    fn from(s: ShareRow) -> Self {
        Self {
            id: s.id,
            node_id: s.node_id,
            token: s.token.clone(),
            url: format!("/s/{}", s.token),
            max_downloads: s.max_downloads,
            download_count: s.download_count,
            expires_at: s.expires_at.map(iso),
            created_at: iso(s.created_at),
            file_name: s.file_name,
            size_bytes: s.size_bytes,
            mime_type: s.mime_type,
            has_password: s.password_hash.is_some(),
            allow_download: s.allow_download != 0,
        }
    }
}

fn iso(ts: i64) -> String {
    DateTime::<Utc>::from_timestamp(ts, 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default()
}
