// src/modules/files.rs
use crate::utils::b64;
use serde_json::{json, Value};
use std::fs;

pub fn list(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
    match fs::read_dir(path) {
        Ok(rd) => {
            let mut items = vec![];
            for entry in rd.flatten() {
                let meta = entry.metadata().ok();
                items.push(json!({
                    "name": entry.file_name().to_string_lossy(),
                    "dir": meta.as_ref().map(|m| m.is_dir()).unwrap_or(false),
                    "size": meta.as_ref().map(|m| m.len()).unwrap_or(0),
                }));
            }
            json!({"items": items})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn read(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    match fs::read(path) {
        Ok(data) => json!({"data": b64(&data), "size": data.len()}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn write(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let data = args.get("data").and_then(|v| v.as_str()).unwrap_or("");
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).unwrap_or_default();
    match fs::write(path, &bytes) {
        Ok(_) => json!({"ok": true, "size": bytes.len()}),
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn delete(args: Value) -> Value {
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    match fs::remove_file(path) {
        Ok(_) => json!({"ok": true}),
        Err(e) => json!({"error": e.to_string()}),
    }
}
