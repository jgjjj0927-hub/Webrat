// src/modules/shell.rs
use serde_json::{json, Value};
use std::process::Command;

pub fn run(args: Value) -> Value {
    let cmd = args.get("command").and_then(|v| v.as_str()).unwrap_or("");
    if cmd.is_empty() {
        return json!({"error": "empty command"});
    }
    match Command::new("cmd").args(["/C", cmd]).output() {
        Ok(out) => json!({
            "stdout": String::from_utf8_lossy(&out.stdout),
            "stderr": String::from_utf8_lossy(&out.stderr),
            "code": out.status.code(),
        }),
        Err(e) => json!({"error": e.to_string()}),
    }
}
