// src/modules/webcam.rs
use crate::utils::b64;
use serde_json::{json, Value};
use std::process::Command;

pub fn grab() -> Value {
    // Windows: используем ffmpeg, если есть
    let tmp = std::env::temp_dir().join("cam.jpg");
    let status = Command::new("ffmpeg")
        .args([
            "-f", "dshow", "-i", "video=Integrated Camera",
            "-frames:v", "1", "-y", tmp.to_str().unwrap_or("cam.jpg")
        ])
        .output();
    match status {
        Ok(out) if out.status.success() => {
            match std::fs::read(&tmp) {
                Ok(data) => {
                    let _ = std::fs::remove_file(&tmp);
                    json!({"data": b64(&data), "size": data.len()})
                }
                Err(e) => json!({"error": e.to_string()}),
            }
        }
        Ok(out) => json!({"error": String::from_utf8_lossy(&out.stderr)}),
        Err(e) => json!({"error": e.to_string()}),
    }
}
