// server/src/auth.rs
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::api::AppState;

#[derive(Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResp {
    pub ok: bool,
    pub token: Option<String>,
    pub error: Option<String>,
}

pub fn hash_password(pw: &str) -> String {
    let mut h = Sha256::new();
    h.update(pw.as_bytes());
    hex::encode(h.finalize())
}

pub async fn login(State(st): State<AppState>, Json(req): Json<LoginReq>) -> Json<LoginResp> {
    let conn = crate::db::conn().lock().unwrap();
    let hash = hash_password(&req.password);
    let mut stmt = conn.prepare("SELECT id FROM users WHERE username=?1 AND password_hash=?2").unwrap();
    let found: Result<i64, _> = stmt.query_row([&req.username, &hash], |r| r.get(0));
    drop(conn);
    match found {
        Ok(_) => {
            let token = uuid::Uuid::new_v4().to_string();
            st.tokens.lock().unwrap().insert(token.clone(), req.username);
            Json(LoginResp { ok: true, token: Some(token), error: None })
        }
        Err(_) => Json(LoginResp { ok: false, token: None, error: Some("invalid credentials".into()) }),
    }
}

pub fn check_token(st: &AppState, token: &str) -> bool {
    st.tokens.lock().unwrap().contains_key(token)
}
