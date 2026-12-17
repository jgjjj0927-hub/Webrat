// src/modules/process.rs
use serde_json::{json, Value};
use sysinfo::System;

pub fn list() -> Value {
    let mut sys = System::new_all();
    sys.refresh_all();
    let procs: Vec<_> = sys.processes().iter().map(|(pid, p)| {
        json!({"pid": pid.to_string(), "name": p.name().to_string_lossy()})
    }).collect();
    json!({"procs": procs})
}

pub fn kill(args: Value) -> Value {
    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
    if name.is_empty() {
        return json!({"error": "empty name"});
    }
    let mut sys = System::new_all();
    sys.refresh_all();
    let mut killed = 0;
    for (pid, p) in sys.processes() {
        if p.name().to_string_lossy().eq_ignore_ascii_case(name) {
            if p.kill() { killed += 1; }
        }
    }
    json!({"killed": killed, "name": name})
}
