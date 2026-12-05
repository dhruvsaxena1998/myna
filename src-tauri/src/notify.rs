//! macOS notifications through the Swift bridge (`swift/Sources/MynaSwift/Notify.swift`).

use std::ffi::{CString, c_char};
use std::sync::OnceLock;

unsafe extern "C" {
    fn myna_notify_setup(clicked: extern "C" fn());
    fn myna_notify(title: *const c_char, body: *const c_char);
}

static CLICKED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

extern "C" fn clicked() {
    if let Some(f) = CLICKED.get() {
        f();
    }
}

/// Once at launch: `on_click` runs when the user clicks one of Myna's notifications.
pub fn setup(on_click: impl Fn() + Send + Sync + 'static) {
    keep(on_click);
    unsafe { myna_notify_setup(clicked) };
}

/// The first closure stays: `setup` runs once.
fn keep(on_click: impl Fn() + Send + Sync + 'static) {
    let _ = CLICKED.set(Box::new(on_click));
}

/// Sends nothing outside a .app bundle, or when the user said no.
pub fn send(title: &str, body: &str) {
    if let Some((t, b)) = c_texts(title, body) {
        unsafe { myna_notify(t.as_ptr(), b.as_ptr()) };
    }
}

/// None when either has a NUL byte, which C can't carry: then nothing is sent.
fn c_texts(title: &str, body: &str) -> Option<(CString, CString)> {
    Some((CString::new(title).ok()?, CString::new(body).ok()?))
}

// Factory job 437 (#441): no test calls the Swift bridge (`setup`, `send`); outside an app bundle there's no notification centre.
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_nul_byte_sends_nothing() {
        assert!(c_texts("Update", "Myna 1.2 is ready").is_some());
        assert!(c_texts("Upd\0ate", "body").is_none());
        assert!(c_texts("Update", "bo\0dy").is_none());
    }

    #[test]
    fn a_click_runs_the_kept_closure() {
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        keep(|| {
            RUNS.fetch_add(1, Ordering::SeqCst);
        });
        // A second setup changes nothing.
        keep(|| {
            RUNS.fetch_add(100, Ordering::SeqCst);
        });
        clicked();
        assert_eq!(RUNS.load(Ordering::SeqCst), 1);
    }
}
