// src/utils.rs
#[cfg(windows)]
pub fn hide_console() {
    use winapi::um::wincon::GetConsoleWindow;
    use winapi::um::winuser::{ShowWindow, SW_HIDE};
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
        }
    }
}

#[cfg(not(windows))]
pub fn hide_console() {}

#[cfg(windows)]
pub fn set_hidden_system(path: &str) {
    use std::process::Command;
    let _ = Command::new("attrib")
        .args(["+h", "+s", path])
        .output();
}

#[cfg(not(windows))]
pub fn set_hidden_system(_path: &str) {}

pub fn b64(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}
