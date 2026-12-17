// src/modules/clipboard.rs
use serde_json::{json, Value};

#[cfg(windows)]
pub fn get() -> Value {
    use winapi::um::winuser::{OpenClipboard, GetClipboardData, CloseClipboard, EmptyClipboard};
    use winapi::um::winbase::GlobalLock;
    use winapi::um::winuser::CF_UNICODETEXT;
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return json!({"error": "open failed"});
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        if handle.is_null() {
            CloseClipboard();
            return json!({"text": ""});
        }
        let ptr = GlobalLock(handle);
        if ptr.is_null() {
            CloseClipboard();
            return json!({"text": ""});
        }
        let text = std::ffi::CStr::from_ptr(ptr as *const i8)
            .to_string_lossy().to_string();
        winapi::um::winbase::GlobalUnlock(handle);
        CloseClipboard();
        json!({"text": text})
    }
}

#[cfg(not(windows))]
pub fn get() -> Value {
    json!({"error": "not windows"})
}
