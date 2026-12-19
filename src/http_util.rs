use std::collections::HashMap;

use axum::http::{header, HeaderMap, HeaderValue};
use axum::response::Response;
use subtle::ConstantTimeEq;

use crate::auth::{user_from_session, CSRF_COOKIE, SESSION_COOKIE};
use crate::error::{ApiError, ApiResult};
use crate::models::UserDto;
use crate::state::AppState;

pub struct AuthSession {
    pub user: UserDto,
    pub csrf: String,
}

pub fn parse_cookies(headers: &HeaderMap) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for v in headers.get_all(header::COOKIE) {
        if let Ok(s) = v.to_str() {
            for part in s.split(';') {
                if let Some((k, val)) = part.trim().split_once('=') {
                    out.insert(k.to_string(), val.to_string());
                }
            }
        }
    }
    out
}

pub async fn require_auth(state: &AppState, headers: &HeaderMap) -> ApiResult<AuthSession> {
    let cookies = parse_cookies(headers);
    let raw = cookies.get(SESSION_COOKIE).map(String::as_str);
    match user_from_session(&state.pool, raw).await {
        Some(s) => Ok(AuthSession {
            user: s.user,
            csrf: s.csrf,
        }),
        None => Err(ApiError::unauthorized()),
    }
}

pub fn check_csrf(headers: &HeaderMap, session: &AuthSession) -> ApiResult<()> {
    let supplied = headers.get("x-csrf-token").and_then(|v| v.to_str().ok());
    match supplied {
        Some(t)
            if t.len() == session.csrf.len()
                && t.as_bytes().ct_eq(session.csrf.as_bytes()).into() =>
        {
            Ok(())
        }
        _ => Err(ApiError::forbidden("invalid csrf token")),
    }
}

pub fn append_session_cookies(resp: &mut Response, session: &str, csrf: &str, state: &AppState) {
    let ttl = state.config.session_ttl_hours * 3600;
    let sec = if state.config.cookie_secure {
        "; Secure"
    } else {
        ""
    };
    let s =
        format!("{SESSION_COOKIE}={session}; Path=/; HttpOnly; SameSite=Lax; Max-Age={ttl}{sec}");
    let c = format!("{CSRF_COOKIE}={csrf}; Path=/; SameSite=Lax; Max-Age={ttl}{sec}");
    resp.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&s).unwrap());
    resp.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&c).unwrap());
}

pub fn append_clear_cookie(resp: &mut Response, name: &str) {
    let s = format!("{name}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax");
    resp.headers_mut()
        .append(header::SET_COOKIE, HeaderValue::from_str(&s).unwrap());
}

pub fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .filter(|c| c.is_ascii_graphic() && *c != '"')
        .collect();
    let mut encoded = String::new();
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_') {
            encoded.push(b as char);
        } else {
            encoded.push_str(&format!("%{:02X}", b));
        }
    }
    format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{}",
        ascii.replace(' ', "_"),
        encoded
    )
}
