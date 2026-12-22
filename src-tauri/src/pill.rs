//! The dictation pill: a click-through window that never takes focus, in the style and screen spot the user picked.
//!
//! Showing a window through Tauri makes it key, which takes focus from the app being typed into and
//! breaks the paste. So the window is never shown that way: it stays ordered front, transparent and
//! ignoring the mouse, and the page draws the pill only while there's something to show.

use objc2::ClassType;
use objc2_app_kit::{NSEvent, NSPanel, NSScreen, NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior as B, NSWindowStyleMask};
use std::ffi::c_void;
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
    pub live_text: bool,
}

pub fn look(conn: &Connection) -> Result<Look, String> {
    let read = |key, choices: &[&str]| storage::read_choice(conn, key, choices, choices[0]).map_err(|e| format!("Couldn't read the pill's look: {e}"));
    let live_text = storage::read_switch(conn, "pill_live_text", true).map_err(|e| format!("Couldn't read the pill's look: {e}"))?;
    Ok(Look { style: read("pill_style", &STYLES)?, place: read("pill_place", &PLACES)?, live_text })
}

pub fn set_look(conn: &Connection, style: &str, place: &str, live_text: bool) -> Result<(), String> {
    if !STYLES.contains(&style) || !PLACES.contains(&place) {
        return Err(format!("{style} at {place} isn't one of the choices."));
    }
    for (k, v) in [("pill_style", style), ("pill_place", place)] {
        storage::write_text(conn, k, v).map_err(|e| format!("Couldn't save the pill's look: {e}"))?;
    }
    // Last, so a refused or failed save leaves the switch as it was (#579).
    storage::write_switch(conn, "pill_live_text", live_text).map_err(|e| format!("Couldn't save the pill's look: {e}"))
}

pub fn ns(w: &WebviewWindow) -> Option<&NSWindow> {
    // SAFETY: Tauri hands back the window's live NSWindow; it outlives the call.
    w.ns_window().ok().map(|p| unsafe { &*p.cast::<NSWindow>() })
}

/// Makes a window one that floats over every app and never takes the focus from it. On the main thread, in setup.
fn panel(ns: &NSWindow) {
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
    ns.setLevel(NSStatusWindowLevel);
    ns.setCollectionBehavior(B::CanJoinAllSpaces | B::FullScreenAuxiliary | B::Stationary | B::IgnoresCycle);
    ns.setHidesOnDeactivate(false);
}

/// Puts the pill window on screen for good. Runs on the main thread, in setup.
pub fn setup(w: &WebviewWindow) {
    let Some(ns) = ns(w) else { return };
    panel(ns);
    ns.setIgnoresMouseEvents(true);
    ns.orderFrontRegardless();
    observe_screens(w.app_handle().clone());
}

/// Readies the window picker, hidden. Runs on the main thread, in setup.
pub fn setup_picker(w: &WebviewWindow) {
    if let Some(ns) = ns(w) {
        panel(ns);
    }
}

/// The pill's row, and the gap between it and the window picker.
const ROW: f64 = 48.0;

/// Shows the window picker beside the pill, on the side away from the screen's edge, or hides it.
pub fn picker(app: &AppHandle, on: bool) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let window = |l| handle.get_webview_window(l);
        let (Some(pill), Some(picker)) = (window("pill"), window("picker")) else { return };
        let (Some(pill), Some(ns), Some(mtm)) = (ns(&pill), ns(&picker), MainThreadMarker::new()) else { return };
        if !on {
            return ns.orderOut(None);
        }
        let (p, size) = (pill.frame(), ns.frame().size);
        let screens = NSScreen::screens(mtm);
        let Some(visible) = screens.iter().find(|s| holds(s.frame(), centre_of(p))).or_else(|| screens.firstObject()).map(|s| s.visibleFrame()) else { return };
        let to = beside(p, size, visible);
        ns.setFrameOrigin(to);
        ns.orderFrontRegardless();
    });
}

/// Where a window of `size` goes beside the pill's window `pill`: above a pill at the bottom, below one at the top.
fn beside(pill: NSRect, size: NSSize, visible: NSRect) -> NSPoint {
    let top = centre_of(pill).y > centre_of(visible).y;
    let x = pill.origin.x + (pill.size.width - size.width) / 2.0;
    let y = if top { pill.origin.y + pill.size.height - 2.0 * MARGIN - ROW - size.height } else { pill.origin.y + 2.0 * MARGIN + ROW };
    let (dx, dy) = clamp(NSRect::new(NSPoint::new(x, y), size), visible);
    NSPoint::new(x + dx, y + dy)
}

/// Moves the pill window to `place` ("bottom", "top-right", ...) on the focused screen: the one holding the
/// focused window's centre, and the main screen when the read fails. The page sets the pill `MARGIN` points
/// inside the window.
pub fn place(app: &AppHandle, place: String) {
    place_on(app, place, Which::Focused);
}

/// Places the window at `place` on the screen `which` asks for. The newest placement wins. Never waits for the
/// focused-window read: it runs on its own thread, so the caller (the main thread) returns at once.
pub fn place_on(app: &AppHandle, place: String, which: Which) {
    let Some(w) = app.get_webview_window("pill") else { return };
    let t = PLACING.lock().unwrap().ask(place.clone());
    let app = app.clone();
    if which == Which::Main {
        apply(&app, w, place, which, None, t);
        return;
    }
    std::thread::spawn(move || {
        let centre = focused_centre();
        apply(&app, w, place, which, centre, t);
    });
}

/// Step two of a placement, on the main thread: a newer placement makes this one do nothing.
fn apply(app: &AppHandle, w: WebviewWindow, place: String, which: Which, centre: Option<NSPoint>, t: u64) {
    let _ = app.run_on_main_thread(move || {
        if !PLACING.lock().unwrap().newest(t) {
            return;
        }
        let (Some(ns), Some(mtm)) = (ns(&w), MainThreadMarker::new()) else { return };
        let screens = NSScreen::screens(mtm);
        if screens.is_empty() {
            return;
        }
        let frames: Vec<NSRect> = screens.iter().map(|s| s.frame()).collect();
        let main = NSScreen::mainScreen(mtm).and_then(|m| frames.iter().position(|f| *f == m.frame())).unwrap_or(0);
        let centre = centre.map(|c| flip(c, frames[0].size.height));
        let i = pick(which, centre_of(ns.frame()), centre, &frames, main);
        // visible: below the menubar, above the Dock. Only the origin is set: the window's size is the config's.
        let to = frame(screens.objectAtIndex(i).visibleFrame(), &place, ns.frame().size);
        ns.setFrameOrigin(to.origin);
        let o = ns.frame().origin; // read back: AppKit may round it
        PLACING.lock().unwrap().applied((o.x, o.y));
    });
}

/// A screen change, on the main thread: places the window again, or clamps a dragged pill.
fn on_screens(app: &AppHandle) {
    if MainThreadMarker::new().is_none() {
        return;
    }
    let Some(w) = app.get_webview_window("pill") else { return };
    let Some(ns) = ns(&w) else { return };
    let Some(mtm) = MainThreadMarker::new() else { return };
    let window = ns.frame();
    let (want, dragged) = {
        let p = PLACING.lock().unwrap();
        (p.want.clone(), p.dragged)
    };
    let hit = POLL.lock().unwrap().rects.first().copied();
    let screens: Vec<(NSRect, NSRect)> = NSScreen::screens(mtm).iter().map(|s| (s.frame(), s.visibleFrame())).collect();
    match after_screens(window, want.as_deref(), dragged, hit, &screens) {
        Move::Stay => {}
        Move::Place(p, which) => place_on(app, p, which),
        Move::By(dx, dy) => ns.setFrameOrigin(NSPoint::new(window.origin.x + dx, window.origin.y + dy)),
    }
}

/// Watches for a change of the screens (one plugged in or out, a new resolution) for the app's whole run.
fn observe_screens(app: AppHandle) {
    use objc2_app_kit::NSApplicationDidChangeScreenParametersNotification;
    use objc2_foundation::{NSNotificationCenter, NSOperationQueue};
    // The main queue, so the block runs on the main thread whichever thread AppKit posts from.
    let block = block2::RcBlock::new(move |_| on_screens(&app));
    let queue = NSOperationQueue::mainQueue();
    // SAFETY: the name is AppKit's own constant; the block is kept alive below.
    let observer = unsafe { NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(NSApplicationDidChangeScreenParametersNotification), None, Some(&queue), &block) };
    std::mem::forget(observer); // for the app's whole run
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

/// The screen a placement asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Which {
    /// The main screen, with no read: the launch.
    Main,
    /// The screen of the focused window.
    Focused,
    /// The screen the pill is on now, else the focused one.
    Own,
}

/// What a screen change does to the window.
#[derive(Debug, Clone, PartialEq)]
enum Move {
    Stay,
    By(f64, f64),
    Place(String, Which),
}

/// The placement state, under one lock (`PLACING`). Its methods take `&mut self`, so a test builds its own.
#[derive(Default)]
struct Placing {
    /// The newest placement asked for.
    ticket: u64,
    /// Its Position: none until a placement is asked for.
    want: Option<String>,
    /// The window's origin as the last applied placement left it.
    placed: Option<(f64, f64)>,
    /// The poll saw the window away from `placed`.
    dragged: bool,
}

impl Placing {
    /// A placement for `place` is asked for: the new newest ticket.
    fn ask(&mut self, place: String) -> u64 {
        self.ticket += 1;
        self.want = Some(place);
        self.ticket
    }
    fn newest(&self, t: u64) -> bool {
        self.ticket == t
    }
    /// A placement was applied and the window's origin read back: it counts as at its Position again.
    fn applied(&mut self, origin: (f64, f64)) {
        self.placed = Some(origin);
        self.dragged = false;
    }
    /// True when `origin` is more than 0.5 points from the last placement; then the window counts as dragged.
    fn away(&mut self, origin: (f64, f64)) -> bool {
        let Some(p) = self.placed else { return false };
        let away = (origin.0 - p.0).abs() > 0.5 || (origin.1 - p.1).abs() > 0.5;
        self.dragged |= away;
        away
    }
}

/// Held for one call of one method, in a statement of its own: never across `run_on_main_thread`, an
/// Accessibility call, a `POLL` lock or the database lock.
static PLACING: Mutex<Placing> = Mutex::new(Placing { ticket: 0, want: None, placed: None, dragged: false });

/// Accessibility's point (from the top left of the first screen, y down) as AppKit's (from its bottom left, y up).
fn flip(at: NSPoint, first_height: f64) -> NSPoint {
    NSPoint::new(at.x, first_height - at.y)
}

fn holds(r: NSRect, p: NSPoint) -> bool {
    p.x >= r.origin.x && p.x < r.origin.x + r.size.width && p.y >= r.origin.y && p.y < r.origin.y + r.size.height
}

fn centre_of(r: NSRect) -> NSPoint {
    NSPoint::new(r.origin.x + r.size.width / 2.0, r.origin.y + r.size.height / 2.0)
}

/// The first screen whose frame holds `centre`, else `main`.
fn screen_of(centre: Option<NSPoint>, frames: &[NSRect], main: usize) -> usize {
    centre.and_then(|c| frames.iter().position(|f| holds(*f, c))).unwrap_or(main)
}

/// The screen a placement of kind `which` goes to. `window` is the centre of the pill's window.
fn pick(which: Which, window: NSPoint, focused: Option<NSPoint>, frames: &[NSRect], main: usize) -> usize {
    match which {
        Which::Main => main,
        Which::Focused => screen_of(focused, frames, main),
        Which::Own => frames.iter().position(|f| holds(*f, window)).unwrap_or_else(|| screen_of(focused, frames, main)),
    }
}

/// The smallest move, per axis, that puts `pill` inside `visible`. Too big for it: the left or bottom edges meet.
fn clamp(pill: NSRect, visible: NSRect) -> (f64, f64) {
    let axis = |p: f64, len: f64, v: f64, vlen: f64| {
        if len > vlen || p < v {
            v - p
        } else if p + len > v + vlen {
            v + vlen - (p + len)
        } else {
            0.0
        }
    };
    (axis(pill.origin.x, pill.size.width, visible.origin.x, visible.size.width), axis(pill.origin.y, pill.size.height, visible.origin.y, visible.size.height))
}

/// What a screen change does. `want` is the Position of the newest placement, `hit` the first click rect (CSS
/// pixels from the window's top left), and a screen is its frame and its visible frame.
fn after_screens(window: NSRect, want: Option<&str>, dragged: bool, hit: Option<[f64; 4]>, screens: &[(NSRect, NSRect)]) -> Move {
    let Some(want) = want else { return Move::Stay };
    let want = want.to_string();
    if !dragged {
        return Move::Place(want, Which::Own);
    }
    let Some(h) = hit else { return Move::Place(want, Which::Focused) };
    // The click rect in screen coordinates: the reverse of `inside`.
    let pill = NSRect::new(NSPoint::new(window.origin.x + h[0], window.origin.y + window.size.height - h[1] - h[3]), NSSize::new(h[2], h[3]));
    let Some((_, visible)) = screens.iter().find(|(f, _)| holds(*f, centre_of(pill))) else { return Move::Place(want, Which::Focused) };
    match clamp(pill, *visible) {
        (0.0, 0.0) => Move::Stay,
        (dx, dy) => Move::By(dx, dy),
    }
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> *const c_void;
    fn AXUIElementSetMessagingTimeout(element: *const c_void, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(element: *const c_void, attribute: *const c_void, value: *mut *const c_void) -> i32;
    fn AXValueGetValue(value: *const c_void, kind: u32, out: *mut c_void) -> bool;
    fn CFRelease(cf: *const c_void);
}

/// A copied Core Foundation value, released when dropped.
struct Owned(*const c_void);
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a Create or Copy call and is released once.
        unsafe { CFRelease(self.0) };
    }
}

/// The attribute `name` of `element`, or none on any error.
fn attribute(element: &Owned, name: &str) -> Option<Owned> {
    let key = core_foundation::string::CFString::new(name);
    let mut out: *const c_void = std::ptr::null();
    // SAFETY: `element` is a live AXUIElement, `key` a live CFString and `out` a valid pointer.
    let err = unsafe { AXUIElementCopyAttributeValue(element.0, core_foundation::base::TCFType::as_concrete_TypeRef(&key).cast(), &mut out) };
    (err == 0 && !out.is_null()).then(|| Owned(out)) // not then_some: that makes and drops an Owned of null when the read fails
}

/// Reads the AXValue `v` as a pair of numbers: `kind` 1 is a CGPoint, 2 a CGSize.
fn pair(v: &Owned, kind: u32) -> Option<(f64, f64)> {
    let mut out = [0f64; 2];
    // SAFETY: a CGPoint and a CGSize are two f64; `out` holds both. A value of another type returns false.
    unsafe { AXValueGetValue(v.0, kind, out.as_mut_ptr().cast()) }.then_some((out[0], out[1]))
}

/// The centre of the focused window of the frontmost app, in Accessibility's coordinates (from the top left of the
/// first screen, y down); none on any failure. Each read waits at most 0.1 s. Runs off the main thread (#577).
fn focused_centre() -> Option<NSPoint> {
    let app = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication()?;
    // SAFETY: a plain message send; the typed `processIdentifier` needs a feature Cargo.toml doesn't turn on.
    let pid: i32 = unsafe { objc2::msg_send![&app, processIdentifier] };
    if pid < 0 {
        return None;
    }
    // SAFETY: Create returns an owned element; `Owned` releases it.
    let element = Owned(unsafe { AXUIElementCreateApplication(pid) });
    if element.0.is_null() {
        return None;
    }
    // SAFETY: live elements.
    unsafe { AXUIElementSetMessagingTimeout(element.0, 0.1) };
    let window = attribute(&element, "AXFocusedWindow")?;
    // SAFETY: live element; the timeout is per element.
    unsafe { AXUIElementSetMessagingTimeout(window.0, 0.1) };
    let (x, y) = pair(&attribute(&window, "AXPosition")?, 1)?;
    let (w, h) = pair(&attribute(&window, "AXSize")?, 2)?;
    Some(NSPoint::new(x + w / 2.0, y + h / 2.0))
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
            let o = ns.frame().origin;
            PLACING.lock().unwrap().away((o.x, o.y)); // a window away from its placement was dragged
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
        let is = |s: &str, p: &str| Look { style: s.into(), place: p.into(), live_text: true };
        assert_eq!(look(&conn), Ok(is("capsule", "bottom")));
        set_look(&conn, "wave", "top-right", true).unwrap();
        assert_eq!(look(&conn), Ok(is("wave", "top-right")));
        assert!(set_look(&conn, "huge", "top", true).is_err());
        assert!(set_look(&conn, "capsule", "middle", true).is_err());
        assert_eq!(look(&conn), Ok(is("wave", "top-right")));
    }

    fn stored(conn: &Connection, key: &str) -> Option<String> {
        conn.query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| r.get(0)).ok()
    }

    // #579 AC17
    #[test]
    fn the_look_carries_the_live_text_switch_and_a_missing_row_reads_on() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        assert_eq!(stored(&conn, "pill_live_text"), None);
        assert!(look(&conn).unwrap().live_text, "no row reads as on");
        set_look(&conn, "wave", "top-right", false).unwrap();
        let saved = look(&conn).unwrap();
        assert!(!saved.live_text, "saved off reads off");
        assert_eq!(stored(&conn, "pill_live_text").as_deref(), Some("0"));
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("wave"));
        assert_eq!(stored(&conn, "pill_place").as_deref(), Some("top-right"));
        assert_eq!(serde_json::to_value(&saved).unwrap(), serde_json::json!({ "style": "wave", "place": "top-right", "live_text": false }));
        // Only the new row: each key is read on its own.
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute_batch("INSERT INTO setting VALUES ('pill_live_text', '0')").unwrap();
        assert_eq!(look(&conn), Ok(Look { style: "capsule".into(), place: "bottom".into(), live_text: false }));
        set_look(&conn, "capsule", "bottom", true).unwrap();
        assert_eq!(stored(&conn, "pill_live_text").as_deref(), Some("1"));
        assert!(look(&conn).unwrap().live_text);
    }

    // #581 AC1
    #[test]
    fn a_stored_orb_or_card_reads_as_capsule() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        for old in ["orb", "card", "blob"] {
            conn.execute("INSERT INTO setting(key, value) VALUES ('pill_style', ?1), ('pill_place', 'top') ON CONFLICT(key) DO UPDATE SET value = excluded.value", [old]).unwrap();
            assert_eq!(look(&conn), Ok(Look { style: "capsule".into(), place: "top".into(), live_text: true }), "stored {old}");
        }
        assert_eq!(STYLES.as_slice(), ["capsule", "wave"].as_slice());
    }

    // #581 AC2
    #[test]
    fn set_look_refuses_orb_and_card() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        set_look(&conn, "wave", "top-right", true).unwrap();
        for refused in ["orb", "card"] {
            assert!(set_look(&conn, refused, "bottom", true).is_err(), "{refused} must be refused");
            assert_eq!(stored(&conn, "pill_style").as_deref(), Some("wave"));
            assert_eq!(stored(&conn, "pill_place").as_deref(), Some("top-right"));
        }
        set_look(&conn, "capsule", "top", true).unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("capsule"));
        set_look(&conn, "wave", "top", true).unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("wave"));
    }

    // #581 AC3
    #[test]
    fn a_new_position_after_orb_stores_capsule() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute_batch("INSERT INTO setting VALUES ('pill_style', 'orb'), ('pill_place', 'bottom')").unwrap();
        let read = look(&conn).unwrap();
        set_look(&conn, &read.style, "top-right", true).unwrap();
        assert_eq!(stored(&conn, "pill_style").as_deref(), Some("capsule"));
        assert_eq!(stored(&conn, "pill_place").as_deref(), Some("top-right"));
    }

    #[test]
    fn an_unknown_saved_look_falls_back_to_capsule_at_the_bottom() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        conn.execute_batch("INSERT INTO setting VALUES ('pill_style', 'blob'), ('pill_place', 'middle')").unwrap();
        assert_eq!(look(&conn), Ok(Look { style: "capsule".into(), place: "bottom".into(), live_text: true }));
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

    #[test]
    fn the_picker_sits_beside_the_pill_and_stays_on_the_screen() {
        let (screen, size) = (r(0.0, 0.0, 1512.0, 900.0), NSSize::new(496.0, 340.0));
        let pill = |place| frame(screen, place, NSSize::new(496.0, 186.0));
        assert_eq!(beside(pill("bottom"), size, screen), NSPoint::new(508.0, 80.0));
        assert_eq!(beside(pill("top"), size, screen), NSPoint::new(508.0, 492.0));
        let right = beside(pill("bottom-right"), size, screen);
        assert!(right.x + size.width <= 1512.0);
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

    #[test]
    fn an_attribute_that_cant_be_read_is_none() {
        // SAFETY: a Create call; no process has this pid, so every read of it fails.
        let nobody = Owned(unsafe { AXUIElementCreateApplication(i32::MAX) });
        assert!(attribute(&nobody, "AXFocusedWindow").is_none());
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
