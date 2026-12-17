// server/src/ws.rs
use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::interval;

use crate::api::AppState;

pub async fn ws_handler(ws: WebSocketUpgrade, State(st): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, st))
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

async fn handle_socket(socket: WebSocket, st: AppState) {
    let (mut write, mut read) = socket.split();
    let mut bot_id = String::new();
    let mut poll = interval(Duration::from_secs(2));

    loop {
        tokio::select! {
            _ = poll.tick() => {
                if bot_id.is_empty() { continue; }
                let conn = crate::db::conn().lock().unwrap();
                let mut stmt = conn.prepare(
                    "SELECT id, cmd, args FROM commands WHERE bot_id=?1 AND done=0 ORDER BY id ASC LIMIT 10"
                ).unwrap();
                let rows: Vec<(i64, String, String)> = stmt.query_map([&bot_id], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                }).unwrap().flatten().collect();
                drop(stmt);
                drop(conn);
                for (id, cmd, args) in rows {
                    let payload = json!({
                        "type": "command",
                        "id": id,
                        "cmd": cmd,
                        "args": serde_json::from_str::<serde_json::Value>(&args).unwrap_or(json!({})),
                    });
                    let _ = write.send(Message::Text(payload.to_string())).await;
                    let conn = crate::db::conn().lock().unwrap();
                    let _ = conn.execute("UPDATE commands SET done=1 WHERE id=?1", [id]);
                }
            }
            msg = read.next() => {
                let msg = match msg {
                    Some(Ok(m)) => m,
                    Some(Err(_)) => break,
                    None => break,
                };
                match msg {
                    Message::Text(text) => {
                        let v: serde_json::Value = match serde_json::from_str(&text) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };
                        let ty = v.get("type").and_then(|x| x.as_str()).unwrap_or("");
                        if ty == "register" {
                            let conn = crate::db::conn().lock().unwrap();
                            let count: i64 = conn.query_row("SELECT COUNT(*) FROM bots", [], |r| r.get(0)).unwrap_or(0);
                            let id_in = v.get("bot_id").and_then(|x| x.as_str()).unwrap_or("");
                            let exists: i64 = conn.query_row("SELECT COUNT(*) FROM bots WHERE id=?1", [id_in], |r| r.get(0)).unwrap_or(0);
                            if count >= st.max_bots as i64 && exists == 0 {
                                drop(conn);
                                let _ = write.send(Message::Text(json!({"type":"reject","reason":"max bots reached"}).to_string())).await;
                                break;
                            }
                            bot_id = if id_in.is_empty() { uuid::Uuid::new_v4().to_string() } else { id_in.to_string() };
                            let info = v.get("info").cloned().unwrap_or(json!({}));
                            let hostname = info.get("hostname").and_then(|x| x.as_str()).unwrap_or("");
                            let user = info.get("user").and_then(|x| x.as_str()).unwrap_or("");
                            let os = info.get("os").and_then(|x| x.as_str()).unwrap_or("");
                            let ip = info.get("ip").and_then(|x| x.as_str()).unwrap_or("");
                            let _ = conn.execute(
                                "INSERT OR REPLACE INTO bots (id, hostname, user, os, ip, last_seen, info) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                                rusqlite::params![bot_id, hostname, user, os, ip, now(), info.to_string()],
                            );
                            let _ = conn.execute(
                                "INSERT INTO logs (bot_id, level, msg, created_at) VALUES (?1, ?2, ?3, ?4)",
                                rusqlite::params![bot_id, "info", "registered", now()],
                            );
                            drop(conn);
                            let _ = write.send(Message::Text(json!({"type":"registered","bot_id":bot_id}).to_string())).await;
                        } else if ty == "heartbeat" {
                            let conn = crate::db::conn().lock().unwrap();
                            let _ = conn.execute("UPDATE bots SET last_seen=?1 WHERE id=?2", rusqlite::params![now(), bot_id]);
                        } else if ty == "result" {
                            let conn = crate::db::conn().lock().unwrap();
                            let id = v.get("id").and_then(|x| x.as_i64()).unwrap_or(0);
                            let data = v.get("data").cloned().unwrap_or(json!({}));
                            let _ = conn.execute(
                                "UPDATE commands SET result=?1, done=1 WHERE id=?2",
                                rusqlite::params![data.to_string(), id],
                            );
                            let _ = conn.execute(
                                "INSERT INTO logs (bot_id, level, msg, created_at) VALUES (?1, ?2, ?3, ?4)",
                                rusqlite::params![bot_id, "result", data.to_string(), now()],
                            );
                        }
                    }
                    Message::Binary(b) => {
                        let conn = crate::db::conn().lock().unwrap();
                        let _ = conn.execute(
                            "INSERT INTO logs (bot_id, level, msg, created_at) VALUES (?1, ?2, ?3, ?4)",
                            rusqlite::params![bot_id, "binary", format!("{} bytes", b.len()), now()],
                        );
                    }
                    Message::Ping(p) => { let _ = write.send(Message::Pong(p)).await; }
                    Message::Close(_) => break,
                    _ => {}
                }
            }
        }
    }
}
