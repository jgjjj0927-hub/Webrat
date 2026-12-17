// server/src/api.rs
use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub tokens: Arc<Mutex<HashMap<String, String>>>,
    pub max_bots: usize,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            tokens: Arc::new(Mutex::new(HashMap::new())),
            max_bots: 5,
        }
    }
}

pub fn check_auth(st: &AppState, headers: &HeaderMap) -> bool {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .unwrap_or("");
    crate::auth::check_token(st, token)
}

pub async fn list_bots(State(st): State<AppState>, headers: HeaderMap) -> Json<serde_json::Value> {
    if !check_auth(&st, &headers) {
        return Json(serde_json::json!({"error": "unauthorized"}));
    }
    let conn = crate::db::conn().lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, hostname, user, os, ip, last_seen, info FROM bots ORDER BY last_seen DESC LIMIT ?1")
        .unwrap();
    let rows: Vec<serde_json::Value> = stmt
        .query_map([st.max_bots as i64], |r| {
            Ok(serde_json::json!({
                "id": r.get::<_, String>(0)?,
                "hostname": r.get::<_, String>(1)?,
                "user": r.get::<_, String>(2)?,
                "os": r.get::<_, String>(3)?,
                "ip": r.get::<_, String>(4)?,
                "last_seen": r.get::<_, i64>(5)?,
                "info": r.get::<_, String>(6)?,
            }))
        })
        .unwrap()
        .flatten()
        .collect();
    Json(serde_json::json!({"bots": rows, "limit": st.max_bots}))
}

pub async fn get_bot(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    if !check_auth(&st, &headers) {
        return Json(serde_json::json!({"error": "unauthorized"}));
    }
    let conn = crate::db::conn().lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, hostname, user, os, ip, last_seen, info FROM bots WHERE id=?1")
        .unwrap();
    let row = stmt.query_row([&id], |r| {
        Ok(serde_json::json!({
            "id": r.get::<_, String>(0)?,
            "hostname": r.get::<_, String>(1)?,
            "user": r.get::<_, String>(2)?,
            "os": r.get::<_, String>(3)?,
            "ip": r.get::<_, String>(4)?,
            "last_seen": r.get::<_, i64>(5)?,
            "info": r.get::<_, String>(6)?,
        }))
    });
    match row {
        Ok(b) => Json(serde_json::json!({"bot": b})),
        Err(_) => Json(serde_json::json!({"error": "not found"})),
    }
}

#[derive(Deserialize)]
pub struct CmdReq {
    pub cmd: String,
    pub args: serde_json::Value,
}

pub async fn send_cmd(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<CmdReq>,
) -> Json<serde_json::Value> {
    if !check_auth(&st, &headers) {
        return Json(serde_json::json!({"error": "unauthorized"}));
    }
    if req.cmd.is_empty() {
        return Json(serde_json::json!({"error": "empty cmd"}));
    }
    let conn = crate::db::conn().lock().unwrap();
    let _ = conn.execute(
        "INSERT INTO commands (bot_id, cmd, args, created_at) VALUES (?1,?2,?3,strftime('%s','now'))",
        rusqlite::params![id, req.cmd, req.args.to_string()],
    );
    Json(serde_json::json!({"ok": true}))
}

#[derive(Deserialize)]
pub struct LogsQuery {
    pub bot_id: Option<String>,
    pub limit: Option<i64>,
}

pub async fn get_logs(
    State(st): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<LogsQuery>,
) -> Json<serde_json::Value> {
    if !check_auth(&st, &headers) {
        return Json(serde_json::json!({"error": "unauthorized"}));
    }
    let conn = crate::db::conn().lock().unwrap();
    let limit = q.limit.unwrap_or(100);
    let mut stmt = conn
        .prepare("SELECT bot_id, level, msg, created_at FROM logs WHERE (?1 IS NULL OR bot_id=?1) ORDER BY id DESC LIMIT ?2")
        .unwrap();
    let rows: Vec<serde_json::Value> = stmt
        .query_map(rusqlite::params![q.bot_id, limit], |r| {
            Ok(serde_json::json!({
                "bot_id": r.get::<_, String>(0)?,
                "level": r.get::<_, String>(1)?,
                "msg": r.get::<_, String>(2)?,
                "created_at": r.get::<_, i64>(3)?,
            }))
        })
        .unwrap()
        .flatten()
        .collect();
    Json(serde_json::json!({"logs": rows}))
}
