//! Audit log list and CSV export. The underlying table is append-only; this
//! module only ever reads rows.

use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::ApiResult;
use crate::state::AppState;

use super::require_admin;

#[derive(sqlx::FromRow)]
pub struct AuditRow {
    pub id: i64,
    pub actor_user_id: Option<i64>,
    pub actor_name: Option<String>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub target_name: Option<String>,
    pub status: String,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<String>,
    pub created_at: i64,
}

impl AuditRow {
    pub fn to_json(&self) -> Value {
        let iso = chrono::DateTime::<chrono::Utc>::from_timestamp(self.created_at, 0)
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        let meta: Option<Value> = self
            .metadata
            .as_ref()
            .and_then(|m| serde_json::from_str(m).ok());
        json!({
            "id": self.id,
            "actor_user_id": self.actor_user_id,
            "actor": self.actor_name,
            "action": self.action,
            "target_type": self.target_type,
            "target_id": self.target_id,
            "target": self.target_name,
            "status": self.status,
            "ip": self.ip,
            "user_agent": self.user_agent,
            "metadata": meta,
            "created_at": iso,
        })
    }
}

#[derive(Deserialize, Default)]
pub struct AuditParams {
    search: Option<String>,
    action: Option<String>,
    user: Option<String>,
    status: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
    page: Option<u32>,
    per_page: Option<u32>,
}

fn build_query(p: &AuditParams) -> (String, Vec<String>) {
    let mut clauses = Vec::new();
    let mut binds = Vec::new();
    if let Some(s) = p
        .search
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        clauses.push("(actor_name LIKE ? OR COALESCE(target_name, '') LIKE ?)".to_string());
        binds.push(format!("%{s}%"));
        binds.push(format!("%{s}%"));
    }
    if let Some(a) = p.action.as_ref().filter(|s| !s.is_empty()) {
        clauses.push("action = ?".to_string());
        binds.push(a.clone());
    }
    if let Some(u) = p.user.as_ref().filter(|s| !s.is_empty()) {
        clauses.push("actor_name = ?".to_string());
        binds.push(u.clone());
    }
    if let Some(st) = p.status.as_ref().filter(|s| !s.is_empty()) {
        clauses.push("status = ?".to_string());
        binds.push(st.clone());
    }
    if let Some(f) = p.from {
        clauses.push("created_at >= ?".to_string());
        binds.push(f.to_string());
    }
    if let Some(t) = p.to {
        clauses.push("created_at <= ?".to_string());
        binds.push(t.to_string());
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
    Query(params): Query<AuditParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let (where_sql, binds) = build_query(&params);
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(25).min(200);
    let offset = (page - 1) * per_page;
    let count_sql = format!("SELECT COUNT(*) FROM audit_logs{where_sql}");
    let mut q = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &binds {
        q = q.bind(b);
    }
    let total: i64 = q.fetch_one(&state.pool).await?;
    let sql = format!(
        "SELECT id, actor_user_id, actor_name, action, target_type, target_id, target_name, status, ip, user_agent, metadata, created_at \
         FROM audit_logs{where_sql} ORDER BY created_at DESC, id DESC LIMIT {per_page} OFFSET {offset}"
    );
    let mut q = sqlx::query_as::<_, AuditRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    let rows: Vec<AuditRow> = q.fetch_all(&state.pool).await?;
    let items: Vec<_> = rows.iter().map(AuditRow::to_json).collect();
    Ok(
        Json(json!({ "items": items, "total": total, "page": page, "per_page": per_page }))
            .into_response(),
    )
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub async fn export_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<AuditParams>,
) -> ApiResult<Response> {
    require_admin(&state, &headers).await?;
    let (where_sql, binds) = build_query(&params);
    let sql = format!(
        "SELECT id, actor_user_id, actor_name, action, target_type, target_id, target_name, status, ip, user_agent, metadata, created_at \
         FROM audit_logs{where_sql} ORDER BY created_at DESC, id DESC LIMIT 10000"
    );
    let mut q = sqlx::query_as::<_, AuditRow>(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    let rows: Vec<AuditRow> = q.fetch_all(&state.pool).await?;
    let mut csv = String::from(
        "id,actor,action,target_type,target_id,target,status,ip,metadata,created_at\n",
    );
    for r in &rows {
        let iso = chrono::DateTime::<chrono::Utc>::from_timestamp(r.created_at, 0)
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\n",
            r.id,
            csv_escape(r.actor_name.as_deref().unwrap_or("")),
            csv_escape(&r.action),
            csv_escape(r.target_type.as_deref().unwrap_or("")),
            csv_escape(r.target_id.as_deref().unwrap_or("")),
            csv_escape(r.target_name.as_deref().unwrap_or("")),
            csv_escape(&r.status),
            csv_escape(r.ip.as_deref().unwrap_or("")),
            csv_escape(r.metadata.as_deref().unwrap_or("")),
            csv_escape(&iso),
        ));
    }
    let mut resp = Response::new(axum::body::Body::from(csv));
    resp.headers_mut().insert(
        "content-type",
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    resp.headers_mut().insert(
        "content-disposition",
        HeaderValue::from_static("attachment; filename=\"audit-logs.csv\""),
    );
    Ok(resp)
}
