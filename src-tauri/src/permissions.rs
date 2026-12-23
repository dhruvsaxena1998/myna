//! Microphone, Accessibility, Input Monitoring and System Audio: what macOS allows Myna, and asking for it.
//! In `tauri dev` the binary is unbundled, so macOS asks on behalf of the app that launched it (the terminal).

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
use serde::Serialize;
use std::ffi::c_void;

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mic {
    /// macOS hasn't asked yet; asking shows its pop-up.
    Ask,
    Allowed,
    /// Denied or restricted: only System Settings can change it.
    Denied,
}

/// Recording other apps' sound (Screen & System Audio Recording), for a meeting's Them track.
#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Audio {
    Ask,
    Allowed,
    Denied,
    /// macOS has no public way to tell; it asks the first time a meeting records.
    Unknown,
}

#[derive(Serialize)]
pub struct State {
    pub mic: Mic,
    pub ax: bool,
    pub audio: Audio,
    /// Input Monitoring, so the event tap hears a shortcut with a key in it (#505).
    pub input: bool,
    /// Screen Recording, for a meeting's window video. A yes given while Myna runs may count only after a restart.
    pub screen: bool,
}

pub fn state() -> State {
    State { mic: mic(), ax: ax(), audio: audio(), input: input(), screen: screen() }
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOHIDCheckAccess(request: u32) -> u32;
    fn IOHIDRequestAccess(request: u32) -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn screen() -> bool {
    unsafe { CGPreflightScreenCaptureAccess() }
}

/// macOS's pop-up the first time, then the Screen Recording pane.
pub fn ask_screen() {
    if !unsafe { CGRequestScreenCaptureAccess() } {
        open_pane("Privacy_ScreenCapture");
    }
}

/// `kIOHIDRequestTypeListenEvent`, and `kIOHIDAccessTypeGranted`.
const LISTEN: u32 = 1;
const GRANTED: u32 = 0;

/// What macOS says about Input Monitoring. It can say no while key presses still arrive (a stale answer).
pub fn input_check() -> bool {
    unsafe { IOHIDCheckAccess(LISTEN) == GRANTED }
}

/// Input Monitoring counts as allowed when macOS says so, or when a key press reached the tap in this run, as Hex's
/// `currentInputMonitoringTrust` reads it.
pub fn input() -> bool {
    input_from(input_check(), crate::fnkey::TAP.key_seen.load(std::sync::atomic::Ordering::SeqCst))
}

pub fn input_from(granted: bool, seen: bool) -> bool {
    granted || seen
}

/// macOS's pop-up the first time, then the Input Monitoring pane.
pub fn ask_input() {
    unsafe { IOHIDRequestAccess(LISTEN) };
    open_pane("Privacy_ListenEvent");
}

unsafe extern "C" {
    fn myna_audio_capture_state() -> isize;
    fn myna_audio_capture_ask() -> bool;
}

pub fn audio() -> Audio {
    audio_from(unsafe { myna_audio_capture_state() })
}

/// The Swift bridge's code for System Audio Recording.
fn audio_from(code: isize) -> Audio {
    match code {
        0 => Audio::Allowed,
        1 => Audio::Denied,
        2 => Audio::Ask,
        _ => Audio::Unknown,
    }
}

/// macOS's pop-up the first time; after that, or when Myna can't ask, the System Settings pane.
pub fn ask_audio() {
    if pane_after_ask(audio(), || unsafe { myna_audio_capture_ask() }) {
        open_pane("Privacy_ScreenCapture"); // "Screen & System Audio Recording"
    }
}

/// Whether System Settings must open: macOS's pop-up shows only while the state is Ask, and only if it agreed to ask.
fn pane_after_ask(state: Audio, ask: impl FnOnce() -> bool) -> bool {
    state != Audio::Ask || !ask()
}

pub fn mic() -> Mic {
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else { return Mic::Denied };
    mic_from(unsafe { AVCaptureDevice::authorizationStatusForMediaType(audio) })
}

fn mic_from(status: AVAuthorizationStatus) -> Mic {
    match status {
        AVAuthorizationStatus::NotDetermined => Mic::Ask,
        AVAuthorizationStatus::Authorized => Mic::Allowed,
        _ => Mic::Denied,
    }
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

pub fn ax() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Shows macOS's pop-up once, then waits for the answer. Afterwards only System Settings can change it.
pub fn ask_mic() {
    let Some(audio) = (unsafe { AVMediaTypeAudio }) else { return };
    let (tx, rx) = std::sync::mpsc::channel();
    let done = RcBlock::new(move |_: Bool| {
        let _ = tx.send(());
    });
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(audio, &done) };
    let _ = rx.recv();
}

/// Adds Myna to the Accessibility list (macOS only lists apps that asked) and opens that pane.
pub fn ask_ax() {
    use objc2_core_foundation::{kCFBooleanTrue, CFDictionary, CFString};
    let key = CFString::from_static_str("AXTrustedCheckOptionPrompt");
    let opts = CFDictionary::from_slices(&[&*key], &[unsafe { kCFBooleanTrue }.unwrap()]);
    unsafe { AXIsProcessTrustedWithOptions(&*opts as *const _ as *const c_void) };
    open_pane("Privacy_Accessibility");
}

pub fn open_pane(anchor: &str) {
    let url = pane_url(anchor);
    let _ = std::process::Command::new("/usr/bin/open").arg(url).status();
}

fn pane_url(anchor: &str) -> String {
    format!("x-apple.systempreferences:com.apple.preference.security?{anchor}")
}

// Factory job 437 (#441): what runs without macOS. Nothing here asks macOS, opens a pane or touches a device.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_serialises_as_the_ui_reads_it() {
        let s = State { mic: Mic::Allowed, ax: true, audio: Audio::Unknown, input: true, screen: true };
        assert_eq!(serde_json::to_string(&s).unwrap(), r#"{"mic":"allowed","ax":true,"audio":"unknown","input":true,"screen":true}"#);
        let s = State { mic: Mic::Ask, ax: false, audio: Audio::Denied, input: false, screen: false };
        assert_eq!(serde_json::to_value(&s).unwrap(), serde_json::json!({ "mic": "ask", "ax": false, "audio": "denied", "input": false, "screen": false }));
    }

    // AC79
    #[test]
    fn input_monitoring_is_allowed_when_macos_says_so_or_a_key_press_reached_the_tap() {
        assert!(input_from(true, false));
        assert!(input_from(false, true));
        assert!(!input_from(false, false));
    }

    #[test]
    fn audio_codes_map_to_states() {
        assert_eq!(audio_from(0), Audio::Allowed);
        assert_eq!(audio_from(1), Audio::Denied);
        assert_eq!(audio_from(2), Audio::Ask);
        assert_eq!(audio_from(3), Audio::Unknown);
        assert_eq!(audio_from(-1), Audio::Unknown);
    }

    #[test]
    fn mic_statuses_map_to_states() {
        assert_eq!(mic_from(AVAuthorizationStatus::NotDetermined), Mic::Ask);
        assert_eq!(mic_from(AVAuthorizationStatus::Authorized), Mic::Allowed);
        assert_eq!(mic_from(AVAuthorizationStatus::Denied), Mic::Denied);
        assert_eq!(mic_from(AVAuthorizationStatus::Restricted), Mic::Denied);
    }

    #[test]
    fn system_settings_opens_unless_macos_shows_its_own_pop_up() {
        let mut asked = false;
        assert!(pane_after_ask(Audio::Allowed, || { asked = true; true }));
        assert!(!asked, "asks macOS only while the state is Ask");
        assert!(pane_after_ask(Audio::Denied, || true));
        assert!(pane_after_ask(Audio::Unknown, || true));
        assert!(!pane_after_ask(Audio::Ask, || true));
        assert!(pane_after_ask(Audio::Ask, || false), "macOS wouldn't ask");
    }

    #[test]
    fn panes_open_at_their_anchor() {
        assert_eq!(pane_url("Privacy_Microphone"), "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone");
    }
}
