// src/modules/screenshot.rs
use crate::utils::b64;
use serde_json::{json, Value};
use screenshots::Screen;

pub fn grab() -> Value {
    let screens = Screen::all().unwrap_or_default();
    let screen = match screens.first() {
        Some(s) => s,
        None => return json!({"error": "no screen"}),
    };
    match screen.capture() {
        Ok(img) => {
            let mut buf = std::io::Cursor::new(Vec::new());
            if img.write_to(&mut buf, image::ImageFormat::Png).is_ok() {
                let data = buf.into_inner();
                json!({"data": b64(&data), "size": data.len()})
            } else {
                json!({"error": "encode failed"})
            }
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}
