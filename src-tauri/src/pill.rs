//! The dictation pill: a click-through window that never takes focus, in the style and screen spot the user picked.
//!
//! Showing a window through Tauri makes it key, which takes focus from the app being typed into and
//! breaks the paste. So the window is never shown that way: it stays ordered front, transparent and
//! ignoring the mouse, and the page draws the pill only while there's something to show.

use objc2::ClassType;
use objc2_app_kit::{NSEvent, NSPanel, NSScreen, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior as B, NSWindowStyleMask};
use std::sync::Mutex;
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize};
use crate::{look, storage};
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

pub const STYLES: [&str; 2] = ["capsule", "wave"];
pub const PLACES: [&str; 4] = ["bottom", "top", "bottom-right", "top-right"];
/// The hint on every "permission missing" error.
pub const ALLOW: &str = "Allow it in Settings › Voice typing";

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Look {
    pub style: String,
    pub place: String,
}

pub fn look(conn: &Connection) -> Result<Look, String> {
    let read = |key, choices: &[&str]| storage::read_choice(conn, key, choices, choices[0]).map_err(|e| format!("Couldn't read the pill's look: {e}"));
    Ok(Look { style: read("pill_style", &STYLES)?, place: read("pill_place", &PLACES)? })
}

pub fn set_look(conn: &Connection, style: &str, place: &str) -> Result<(), String> {
    if !STYLES.contains(&style) || !PLACES.contains(&place) {
        return Err(format!("{style} at {place} isn't one of the choices."));
    }
    for (k, v) in [("pill_style", style), ("pill_place", place)] {
        storage::write_text(conn, k, v).map_err(|e| format!("Couldn't save the pill's look: {e}"))?;
    }
    Ok(())
}

pub fn ns(w: &WebviewWindow) -> Option<&NSWindow> {
    // SAFETY: Tauri hands back the window's live NSWindow; it outlives the call.
    w.ns_window().ok().map(|p| unsafe { &*p.cast::<NSWindow>() })
}

/// Puts the pill window on screen for good. Runs on the main thread, in setup.
pub fn setup(w: &WebviewWindow) {
    let Some(ns) = ns(w) else { return };
    // A non-activating panel: a click on 👍/👎 leaves the app being typed into frontmost and focused.
    // Same as tauri-nspanel: swap the class, since only an NSPanel honours NonactivatingPanel.
    // SAFETY: raw object_setClass, as tauri-nspanel does: tao's window class is 8 bytes bigger (its own ivar),
    // which objc2's checked set_class refuses. The memory stays allocated; NSPanel just doesn't use it, and the
    // pill is never closed or released.
    unsafe { objc2::ffi::object_setClass((ns as *const NSWindow).cast_mut().cast(), NSPanel::class()) };
    ns.setStyleMask(ns.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    // The swap skips NSPanel's init, and setStyleMask: alone doesn't tell the WindowServer: without this a click
    // still activated Myna (seen: 👎 took focus from the app being typed into). Private, so only if it's there.
    let sel = objc2::sel!(_setPreventsActivation:);
    // SAFETY: plain message sends to the live pill window, on the main thread (setup runs there).
    unsafe {
        let responds: bool = objc2::msg_send![ns, respondsToSelector: sel];
        if responds {
            let _: () = objc2::msg_send![ns, _setPreventsActivation: true];
        } else {
            eprintln!("dictation: the pill can't stop a click activating Myna on this macOS");
        }
    }
    ns.setIgnoresMouseEvents(true);
    ns.setLevel(NSStatusWindowLevel);
    ns.setCollectionBehavior(B::CanJoinAllSpaces | B::FullScreenAuxiliary | B::Stationary | B::IgnoresCycle);
    ns.setHidesOnDeactivate(false);
    ns.orderFrontRegardless();
}

/// Moves the pill window to `place` ("bottom", "top-right", ...) on the main screen.
/// The page sets the pill `MARGIN` points inside the window.
pub fn place(app: &AppHandle, place: String) {
    let Some(w) = app.get_webview_window("pill") else { return };
    let _ = app.run_on_main_thread(move || {
        let (Some(ns), Some(mtm)) = (ns(&w), MainThreadMarker::new()) else { return };
        let Some(screen) = NSScreen::mainScreen(mtm) else { return };
        // visible: below the menubar, above the Dock. Only the origin is set: the window's size is the config's.
        let to = frame(screen.visibleFrame(), &place, ns.frame().size);
        ns.setFrameOrigin(to.origin);
    });
}

/// The points between the window's edge and the pill. The page's `.spot` offsets are the same 8 px.
const MARGIN: f64 = 8.0;
/// The pill's gaps to the visible frame (not the window's): at the bottom, at the right and at the top.
const GAP_BOTTOM: f64 = 24.0;
const GAP_RIGHT: f64 = 24.0;
const GAP_TOP: f64 = 12.0;

/// The pill window's frame on the screen with visible frame `visible`, for the Position `place` (#577, slice 2a).
/// AppKit's y grows upward. An unknown `place` is the bottom, as before.
fn frame(visible: NSRect, place: &str, size: NSSize) -> NSRect {
    let (o, v) = (visible.origin, visible.size);
    let x = if place.ends_with("right") { o.x + v.width - GAP_RIGHT + MARGIN - size.width } else { o.x + (v.width - size.width) / 2.0 };
    let y = if place.starts_with("top") { o.y + v.height - GAP_TOP + MARGIN - size.height } else { o.y + GAP_BOTTOM - MARGIN };
    NSRect::new(NSPoint::new(x, y), size)
}

// Slice 2b stubs (tests first): no behaviour yet, the builder replaces each body.
/// The screen a placement asks for.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Which {
    Main,
    Focused,
    Own,
}

/// What a screen change does to the window.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
enum Move {
    Stay,
    By(f64, f64),
    Place(String, Which),
}

/// The placement state, under one lock in the build.
#[allow(dead_code)]
#[derive(Default)]
struct Placing {
    ticket: u64,
    want: Option<String>,
    placed: Option<(f64, f64)>,
    dragged: bool,
}

#[allow(dead_code)]
impl Placing {
    fn ask(&mut self, _place: String) -> u64 {
        todo!()
    }
    fn newest(&self, _t: u64) -> bool {
        todo!()
    }
    fn applied(&mut self, _origin: (f64, f64)) {
        todo!()
    }
    fn away(&mut self, _origin: (f64, f64)) -> bool {
        todo!()
    }
}

#[allow(dead_code)]
fn flip(_at: NSPoint, _first_height: f64) -> NSPoint {
    todo!()
}
#[allow(dead_code)]
fn screen_of(_centre: Option<NSPoint>, _frames: &[NSRect], _main: usize) -> usize {
    todo!()
}
#[allow(dead_code)]
fn pick(_which: Which, _window: NSPoint, _focused: Option<NSPoint>, _frames: &[NSRect], _main: usize) -> usize {
    todo!()
}
#[allow(dead_code)]
fn clamp(_pill: NSRect, _visible: NSRect) -> (f64, f64) {
    todo!()
}
#[allow(dead_code)]
fn after_screens(_window: NSRect, _want: Option<&str>, _dragged: bool, _hit: Option<[f64; 4]>, _screens: &[(NSRect, NSRect)]) -> Move {
    todo!()
}

/// The pill shows it; setup's key test listens too.
fn tell(app: &AppHandle, v: serde_json::Value) {
    for w in ["pill", "onboarding"] {
        let _ = app.emit_to(w, "dictation", &v);
    }
}

/// Shows "writing", "cleaning", "added" or "idle" (nothing) on the pill.
pub fn show(app: &AppHandle, state: &str) {
    tell(app, serde_json::json!({ "state": state }));
}

/// Shows the meeting recording pill, for a meeting that started at `started` (unix ms), or hides it. `mic` is
/// "live" or "muted" while the browser add-on mirrors the mute button; `words` is how the pill says it.
pub fn meeting(app: &AppHandle, started: Option<i64>, mic: Option<&str>, words: Option<&str>) {
    let _ = app.emit_to("pill", "meeting", serde_json::json!({ "started": started, "mic": mic, "words": words }));
}

/// 👍/👎 on the pill for the dictation just saved.
pub fn ask(app: &AppHandle, trace: i64) {
    let _ = app.emit_to("pill", "dictation-ask", trace);
}

/// The poll's state, under one lock: the click rects (CSS pixels from the window's top left: x, y, width, height)
/// and whether a poll thread runs. The decisions are in `set` and `pass`, so tests need no window.
struct Poll {
    rects: Vec<[f64; 4]>,
    polling: bool,
}
static POLL: Mutex<Poll> = Mutex::new(Poll { rects: Vec::new(), polling: false });

/// The app's look (Liquid Glass, its tint) as `look_set` and setup last saw it, so `pill_frame` never locks the database.
static LOOK: Mutex<Option<look::Look>> = Mutex::new(None);

/// Remembers the app's look for `pill_frame`: setup fills it once, `look_set` refreshes it before it emits `look`.
pub fn remember(l: look::Look) {
    *LOOK.lock().unwrap() = Some(l);
}

/// Stores the click rects. True only when the caller must start the poll: there is a rect and no poll runs.
fn set(rects: Vec<[f64; 4]>) -> bool {
    let mut p = POLL.lock().unwrap();
    let start = !rects.is_empty() && !p.polling;
    p.rects = rects;
    p.polling |= start;
    start
}

/// The poll's pass: the rects to test, or `None` (and the poll is over) when there are none.
fn pass() -> Option<Vec<[f64; 4]>> {
    let mut p = POLL.lock().unwrap();
    if p.rects.is_empty() {
        p.polling = false;
        return None;
    }
    Some(p.rects.clone())
}

/// The page says where its buttons are (`hits`) and where the native glass goes (`glass`), in one message. The window
/// takes the mouse only while the pointer is over a click rect, so the rest of it never blocks a click on the app
/// underneath. Not `async`: Tauri then runs it on the main thread in the order the page sent it (#517, ADR 0008).
#[tauri::command]
pub fn pill_frame(app: AppHandle, hits: Vec<[f64; 4]>, glass: Vec<look::Glass>) {
    if set(hits) {
        poll(app.clone());
    }
    let l = LOOK.lock().unwrap().clone();
    let tint = l.as_ref().and_then(look::tint);
    look::glass(&app, "pill", if l.as_ref().is_some_and(look::glass_on) { glass } else { vec![] }, tint);
}

/// The thread that checks every 40 ms whether the pointer is over a click rect; it ends on the pass that finds none.
fn poll(app: AppHandle) {
    std::thread::spawn(move || loop {
        let rects = pass();
        let a = app.clone();
        let rects_now = rects.clone();
        let _ = app.run_on_main_thread(move || {
            let Some(w) = a.get_webview_window("pill") else { return };
            let Some(ns) = ns(&w) else { return };
            let at = over(rects_now.as_deref().unwrap_or(&[]), NSEvent::mouseLocation(), ns.frame());
            if let Some(take) = hover(ns.ignoresMouseEvents(), at) {
                ns.setIgnoresMouseEvents(!take);
                // The page can't see the pointer leave: the window stops taking the mouse first. So this tells it.
                let _ = a.emit_to("pill", "pill-hover", take);
            }
        });
        if rects.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    });
}

/// Whether the pointer (screen points, from the bottom left) is over `r` (CSS pixels from the window's top left).
fn inside(r: [f64; 4], at: NSPoint, frame: objc2_foundation::NSRect) -> bool {
    let (x, y) = (at.x - frame.origin.x, frame.size.height - (at.y - frame.origin.y));
    x >= r[0] && x <= r[0] + r[2] && y >= r[1] && y <= r[1] + r[3]
}

/// Whether the pointer is over any of `rects`; never when there is none.
fn over(rects: &[[f64; 4]], at: NSPoint, frame: objc2_foundation::NSRect) -> bool {
    rects.iter().any(|r| inside(*r, at, frame))
}

/// `Some(take)` when the window must start (`true`) or stop (`false`) taking the mouse, else `None`.
fn hover(ignoring: bool, over: bool) -> Option<bool> {
    (ignoring == over).then_some(over)
}

/// Shows "Added without cleanup": the words went in as the rules left them, and `reason` says why.
pub fn fallback(app: &AppHandle, reason: &str) {
    tell(app, serde_json::json!({ "state": "fallback", "reason": reason }));
}

/// Shows "listening": `hold` says let go of `key` to paste; otherwise press it again, before `limit` seconds run out.
/// `id` names the dictation, so a later lines event can say which dictation it belongs to (#518).
pub fn listening(app: &AppHandle, hold: bool, key: &str, limit: u64, id: i64) {
    tell(app, listening_payload(hold, key, limit, id));
}

/// The `listening` payload: today's fields and the dictation's id (#518).
pub fn listening_payload(hold: bool, key: &str, limit: u64, id: i64) -> serde_json::Value {
    serde_json::json!({ "state": "listening", "hold": hold, "key": key, "limit": limit, "id": id })
}

/// Sends a dictation's last chunk texts to the pill, which doesn't draw them yet (#518, #517).
pub fn lines(app: &AppHandle, id: i64, lines: &[String], more: bool) {
    let (event, payload) = lines_payload(id, lines, more);
    let _ = app.emit_to("pill", event, payload);
}

/// The lines event's name and payload: the dictation's id, its last chunk texts and whether more speech waits (#518).
pub fn lines_payload(id: i64, lines: &[String], more: bool) -> (&'static str, serde_json::Value) {
    ("dictation-lines", serde_json::json!({ "id": id, "lines": lines, "more": more }))
}

/// Shows an error: what went wrong, and what to do about it.
pub fn error(app: &AppHandle, title: &str, hint: &str) {
    tell(app, serde_json::json!({ "state": "error", "title": title, "hint": hint }));
}

/// The mic loudness for the level bars, 0 to 1.
pub fn level(app: &AppHandle, level: f32) {
    let _ = app.emit_to("pill", "dictation-level", level);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_is_inside_only_over_the_buttons() {
        use objc2_foundation::{NSRect, NSSize};
        // A 496×186 window at (100, 50); the buttons 40×20 at 10 px from its top left.
        let frame = NSRect::new(NSPoint::new(100.0, 50.0), NSSize::new(496.0, 186.0));
        let r = [10.0, 10.0, 40.0, 20.0];
        assert!(inside(r, NSPoint::new(120.0, 216.0), frame)); // 20 in, 20 down
        assert!(!inside(r, NSPoint::new(120.0, 60.0), frame)); // near the bottom
        assert!(!inside(r, NSPoint::new(200.0, 216.0), frame)); // right of them
    }

    // Job 518, AC47: the payloads the pill window gets, as the page reads them.
    // #517 AC39
    #[test]
    fn the_pointer_is_over_any_of_several_rects() {
        use objc2_foundation::{NSRect, NSSize};
        let frame = NSRect::new(NSPoint::new(100.0, 50.0), NSSize::new(496.0, 186.0));
        let (a, b) = ([10.0, 10.0, 40.0, 20.0], [200.0, 30.0, 60.0, 30.0]);
        let (in_a, in_b, in_none) = (NSPoint::new(120.0, 216.0), NSPoint::new(330.0, 196.0), NSPoint::new(600.0, 70.0));
        assert!(over(&[a, b], in_a, frame));
        assert!(over(&[a, b], in_b, frame));
        assert!(!over(&[a, b], in_none, frame));
        assert!(!over(&[], in_a, frame), "no rect is never over");
    }

    // #517 AC40
    #[test]
    fn pill_hover_is_sent_only_when_the_window_starts_or_stops_taking_the_mouse() {
        assert_eq!(hover(true, true), Some(true), "ignoring, pointer arrives: start taking the mouse");
        assert_eq!(hover(false, false), Some(false), "taking, pointer leaves: stop taking it");
        assert_eq!(hover(false, true), None, "moving from one rect to another: no event");
        assert_eq!(hover(true, false), None, "nowhere near: no event");
    }

    // #517 AC41
    #[test]
    fn the_poll_starts_once_and_ends_when_no_rect_is_set() {
        let (a, b) = ([1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]);
        assert!(!set(vec![]), "no rect, no poll");
        assert!(set(vec![a]), "the first rects start the poll");
        assert!(!set(vec![a, b]), "no second poll while one runs");
        assert_eq!(pass(), Some(vec![a, b]));
        assert!(!set(vec![]));
        assert!(!set(vec![b]), "cleared and set again before the poll's next pass: still the same poll");
        assert_eq!(pass(), Some(vec![b]));
        assert!(!set(vec![]));
        assert_eq!(pass(), None, "the pass that finds no rect ends the poll");
        assert!(set(vec![a]), "a later set starts a new poll");
        assert_eq!(pass(), Some(vec![a]));
    }

    #[test]
    fn the_pill_payloads_add_the_id_and_the_lines() {
        let listening = listening_payload(true, "Alt+Space", 300, 1_765_000_000_123);
        assert_eq!(listening, serde_json::json!({ "state": "listening", "hold": true, "key": "Alt+Space", "limit": 300, "id": 1_765_000_000_123i64 }));
        let lines = ["One.".to_string(), "Two.".into(), "Three.".into()];
        let (event, payload) = lines_payload(1_765_000_000_123, &lines, true);
        assert_eq!(event, "dictation-lines");
        assert_eq!(payload, serde_json::json!({ "id": 1_765_000_000_123i64, "lines": ["One.", "Two.", "Three."], "more": true }));
        assert_eq!(lines_payload(7, &[], false).1, serde_json::json!({ "id": 7, "lines": [], "more": false }));
    }

    #[test]
    fn look_defaults_to_capsule_at_the_bottom_and_saves_only_listed_choices() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let is = |s: &str, p: &str| Look { style: s.into(), place: p.into() };
        assert_eq!(look(&conn), Ok(is("capsule", "bottom")));
        set_look(&conn, "wave", "top-right").unwrap();
        assert_eq!(look(&conn), Ok(is("wave", "top-right")));
        assert!(set_look(&conn, "huge", "top").is_err());
        assert!(set_look(&conn, "capsule", "middle").is_err());
        assert_eq!(look(&conn), Ok(is("wave", "top-right")));
    }

    fn stored(conn: &Connection, key: &str) -> Option<String> {
        conn.query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| r.get(0)).ok()
    }

    // #581 AC1
    #[test]
    fn a_stored_orb_or_card_reads_as_capsule() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        for old in ["orb", "card", "blob"] {
            conn.execute("INSERT INTO setting(key, value) VALUES ('pill_style', ?1), ('pill_place', 'top') ON CONFLICT(key) DO UPDATE SET value = excluded.value", [old]).unwrap();
            assert_eq!(look(&conn), Ok(Look { style: "capsule".into(), place: "top".into() }), "stored {old}");
        }
        assert_eq!(STYLES.as_slice(), ["capsule", "wave"].as_slice());
    }

    // #581 AC2
    #[test]
    fn set_look_refuses_orb_and_card() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        set_look(&conn, "wave", "top-right").unwrap();
        for refused in ["orb", "card"] {
            assert!(set_look(&conn, refused, "bottom").is_err(), "{refused} must be refused");
            assert_eq!(stored(&conn, "pill_style").as_deref(), Some("wave"));
            assert_eq!(stored(&conn, "pill_place").as_deref(), Some("top-right"));
        }
        set_look(&conn, "capsule", "top").unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("capsule"));
        set_look(&conn, "wave", "top").unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("wave"));
    }

    // #581 AC3
    #[test]
    fn a_new_position_after_orb_stores_capsule() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute_batch("INSERT INTO setting VALUES ('pill_style', 'orb'), ('pill_place', 'bottom')").unwrap();
        let read = look(&conn).unwrap();
        set_look(&conn, &read.style, "top-right").unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("capsule"));
        assert_eq!(stored(&conn, "pill_place").as_deref(), Some("top-right"));
    }

    #[test]
    fn an_unknown_saved_look_falls_back_to_capsule_at_the_bottom() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute_batch("INSERT INTO setting VALUES ('pill_style', 'blob'), ('pill_place', 'middle')").unwrap();
        assert_eq!(look(&conn), Ok(Look { style: "capsule".into(), place: "bottom".into() }));
    }

    // #577 slice 2a. The window's inner area: the frame shrunk by the 8-point margin on each side.
    fn inner(f: NSRect) -> (f64, f64, f64, f64) {
        (f.origin.x + 8.0, f.origin.y + 8.0, f.origin.x + f.size.width - 8.0, f.origin.y + f.size.height - 8.0)
    }
    fn visible(x: f64, y: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(1440.0, 875.0))
    }
    const WINDOW: (f64, f64) = (496.0, 186.0);

    // AC2
    #[test]
    fn the_window_keeps_its_size_at_every_position() {
        for place in PLACES {
            let f = frame(visible(0.0, 0.0), place, NSSize::new(WINDOW.0, WINDOW.1));
            assert_eq!((f.size.width, f.size.height), WINDOW, "{place}");
        }
    }

    fn gaps_hold(x: f64, y: f64) {
        let v = visible(x, y);
        let (vr, vt) = (v.origin.x + v.size.width, v.origin.y + v.size.height);
        for place in PLACES {
            let (l, b, r, t) = inner(frame(v, place, NSSize::new(WINDOW.0, WINDOW.1)));
            if place.starts_with("top") {
                assert_eq!(vt - t, 12.0, "{place}: 12 below the top");
            } else {
                assert_eq!(b - v.origin.y, 24.0, "{place}: 24 above the bottom");
            }
            if place.ends_with("right") {
                assert_eq!(vr - r, 24.0, "{place}: 24 from the right edge");
            } else {
                assert_eq!(l - v.origin.x, vr - r, "{place}: centred");
            }
        }
    }

    // AC15
    #[test]
    fn the_pill_keeps_todays_gaps_at_each_position() {
        gaps_hold(0.0, 0.0);
    }

    // AC16
    #[test]
    fn the_gaps_hold_on_a_screen_left_of_the_first() {
        gaps_hold(-1920.0, 200.0);
    }

    // AC17
    #[test]
    fn an_unknown_position_is_placed_at_the_bottom() {
        let v = visible(0.0, 0.0);
        let size = NSSize::new(WINDOW.0, WINDOW.1);
        let (got, bottom) = (frame(v, "middle", size), frame(v, "bottom", size));
        assert_eq!((got.origin.x, got.origin.y), (bottom.origin.x, bottom.origin.y));
        assert_eq!((got.size.width, got.size.height), WINDOW);
    }

    // #577 slice 2b. Two screens: 1440 x 900 at the origin (visible 875 high), 1920 x 1080 beside it (visible 1055).
    fn r(x: f64, y: f64, w: f64, h: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
    }
    fn two() -> [NSRect; 2] {
        [r(0.0, 0.0, 1440.0, 900.0), r(1440.0, 0.0, 1920.0, 1080.0)]
    }
    fn two_with_visible() -> [(NSRect, NSRect); 2] {
        [(r(0.0, 0.0, 1440.0, 900.0), r(0.0, 0.0, 1440.0, 875.0)), (r(1440.0, 0.0, 1920.0, 1080.0), r(1440.0, 0.0, 1920.0, 1055.0))]
    }
    fn pt(x: f64, y: f64) -> NSPoint {
        NSPoint::new(x, y)
    }

    // AC18
    #[test]
    fn an_accessibility_point_is_flipped_with_the_first_screens_height() {
        let p = flip(pt(100.0, 200.0), 900.0);
        assert_eq!((p.x, p.y), (100.0, 700.0));
        let top_left = flip(pt(0.0, 0.0), 900.0);
        assert_eq!((top_left.x, top_left.y), (0.0, 900.0));
    }

    // AC19
    #[test]
    fn the_screen_is_the_one_that_holds_the_focused_windows_centre() {
        let f = two();
        assert_eq!(screen_of(Some(pt(2000.0, 500.0)), &f, 0), 1, "inside the second screen");
        assert_eq!(screen_of(Some(pt(100.0, 100.0)), &f, 1), 0, "inside the first screen, whatever the main one is");
        assert_eq!(screen_of(Some(pt(1440.0, 10.0)), &f, 0), 1, "the right edge of a frame is not inside it");
    }

    // AC20
    #[test]
    fn a_failed_read_picks_the_main_screen() {
        let f = two();
        assert_eq!(screen_of(None, &f, 1), 1);
        assert_eq!(screen_of(None, &f, 0), 0);
    }

    // AC21
    #[test]
    fn a_centre_on_no_screen_picks_the_main_screen() {
        let f = two();
        assert_eq!(screen_of(Some(pt(5000.0, 5000.0)), &f, 1), 1);
        assert_eq!(screen_of(Some(pt(-10.0, -10.0)), &f, 0), 0);
    }

    // AC47
    #[test]
    fn placing_again_keeps_the_pill_on_its_own_screen() {
        let f = two();
        let own = pick(Which::Own, pt(2000.0, 500.0), Some(pt(100.0, 100.0)), &f, 0);
        assert_eq!(own, 1, "the window's centre is on the second screen, the focused window's on the first");
        let own = pick(Which::Own, pt(100.0, 100.0), Some(pt(2000.0, 500.0)), &f, 1);
        assert_eq!(own, 0, "and the other way round");
    }

    // AC48
    #[test]
    fn a_pill_whose_screen_is_gone_goes_to_the_focused_screen() {
        let f = two();
        assert_eq!(pick(Which::Own, pt(9000.0, 9000.0), Some(pt(2000.0, 500.0)), &f, 0), 1, "the focused window's screen");
        assert_eq!(pick(Which::Own, pt(9000.0, 9000.0), Some(pt(100.0, 100.0)), &f, 1), 0, "the focused window's screen");
        assert_eq!(pick(Which::Own, pt(9000.0, 9000.0), None, &f, 1), 1, "no focused centre: the main screen");
        assert_eq!(pick(Which::Own, pt(9000.0, 9000.0), Some(pt(7000.0, 7000.0)), &f, 1), 1, "a focused centre on no screen: the main screen");
    }

    // AC27
    #[test]
    fn a_later_placement_wins_over_a_slower_earlier_one() {
        let mut p = Placing::default();
        let first = p.ask("bottom".into());
        let second = p.ask("top".into());
        assert_ne!(first, second);
        assert!(!p.newest(first), "the earlier ticket is no longer the newest, whichever read finishes last");
        assert!(p.newest(second));
        assert_eq!(p.want.as_deref(), Some("top"), "the Position of the newest placement");
    }

    // AC28
    #[test]
    fn a_screen_change_places_a_pill_at_its_position_again() {
        let window = r(500.0, 24.0, 496.0, 186.0);
        let got = after_screens(window, Some("top"), false, None, &two_with_visible());
        assert_eq!(got, Move::Place("top".into(), Which::Own));
        let got = after_screens(window, Some("bottom-right"), false, Some([8.0, 8.0, 400.0, 100.0]), &two_with_visible());
        assert_eq!(got, Move::Place("bottom-right".into(), Which::Own), "a click rect doesn't matter when the pill is at its Position");
    }

    // AC29
    #[test]
    fn a_screen_change_before_any_placement_moves_nothing() {
        let window = r(500.0, 24.0, 496.0, 186.0);
        for dragged in [false, true] {
            for hit in [None, Some([8.0, 8.0, 400.0, 100.0])] {
                assert_eq!(after_screens(window, None, dragged, hit, &two_with_visible()), Move::Stay, "dragged {dragged}, hit {hit:?}");
            }
        }
    }

    // AC30
    #[test]
    fn a_dragged_pill_partly_off_its_screen_moves_fully_inside() {
        let hit = Some([8.0, 8.0, 400.0, 100.0]);
        // Click rect x 1208..1608, y 178..278: 168 points past the first screen's right edge, centre inside that screen.
        let got = after_screens(r(1200.0, 100.0, 496.0, 186.0), Some("bottom"), true, hit, &two_with_visible());
        assert_eq!(got, Move::By(-168.0, 0.0));
        // Click rect x 208..608, y 778..878: 3 points above the visible top (875), centre inside the frame.
        let got = after_screens(r(200.0, 700.0, 496.0, 186.0), Some("bottom"), true, hit, &two_with_visible());
        assert_eq!(got, Move::By(0.0, -3.0));
    }

    // AC31
    #[test]
    fn a_dragged_pill_inside_its_screen_stays() {
        let got = after_screens(r(200.0, 100.0, 496.0, 186.0), Some("bottom"), true, Some([8.0, 8.0, 400.0, 100.0]), &two_with_visible());
        assert_eq!(got, Move::Stay);
    }

    // AC32
    #[test]
    fn a_dragged_pill_on_no_screen_goes_to_its_position() {
        let got = after_screens(r(5000.0, 5000.0, 496.0, 186.0), Some("top-right"), true, Some([8.0, 8.0, 400.0, 100.0]), &two_with_visible());
        assert_eq!(got, Move::Place("top-right".into(), Which::Focused));
    }

    // AC33
    #[test]
    fn a_dragged_window_with_no_pill_goes_to_its_position() {
        let got = after_screens(r(200.0, 100.0, 496.0, 186.0), Some("top"), true, None, &two_with_visible());
        assert_eq!(got, Move::Place("top".into(), Which::Focused));
    }

    // AC34
    #[test]
    fn a_window_away_from_its_last_placement_is_dragged() {
        let mut p = Placing::default();
        assert!(!p.away((10.0, 10.0)), "no placement yet: not dragged");
        p.applied((100.0, 200.0));
        assert!(!p.away((100.0, 200.0)));
        assert!(!p.away((100.4, 200.4)), "within 0.5 points");
        assert!(!p.dragged);
        assert!(p.away((101.0, 200.0)), "more than 0.5 on x");
        assert!(p.dragged);
        p.applied((101.0, 200.0));
        assert!(!p.dragged, "a placement makes it count as at its Position again");
        assert!(!p.away((101.0, 200.0)));
        assert!(p.away((101.0, 201.0)), "more than 0.5 on y");
    }
}
