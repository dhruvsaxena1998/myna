//! The macOS folder picker through the Swift bridge (`swift/Sources/MynaSwift/Folder.swift`).

use std::ffi::{CStr, CString, c_char, c_void};
use tauri::AppHandle;

unsafe extern "C" {
    fn myna_pick_folder(start: *const c_char) -> *mut c_char;
    fn free(p: *mut c_void);
}

/// The folder the user picked, or none when they cancelled. Opens at `start`. Waits for the panel on the main thread.
pub fn pick(app: &AppHandle, start: Option<String>) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let start = start.and_then(|s| CString::new(s).ok());
        let p = unsafe { myna_pick_folder(start.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())) };
        let picked = (!p.is_null()).then(|| {
            let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
            unsafe { free(p.cast()) };
            s
        });
        let _ = tx.send(picked);
    })
    .map_err(|e| format!("Couldn't open the folder picker: {e}"))?;
    rx.recv().map_err(|_| "The folder picker closed unexpectedly.".to_string())
}
