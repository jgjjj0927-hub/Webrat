// src/modules/location.rs
use serde_json::{json, Value};

pub fn get(_args: Value) -> Value {
    match local_ip_address::local_ip() {
        Ok(ip) => json!({"ip": ip.to_string()}),
        Err(e) => json!({"error": e.to_string()}),
    }
}
