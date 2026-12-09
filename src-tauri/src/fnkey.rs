//! The one event tap (#505). Every key press, key release, modifier change and mouse-button press passes through it,
//! and the Shortcuts module decides at once whether the tap stops the event. It reads a key code only to compare it
//! with the shortcuts, and logs nothing about an event. A tap that may stop events needs Accessibility; macOS may
//! withhold key presses from it without Input Monitoring, but never modifier changes. Hex's `KeyEventMonitorClient`.

use crate::shortcuts::{Do, Env, Input, Shortcuts};
use crate::hotkey::{ALT, CTRL, EITHER, FN, LEFT, Mods, RIGHT, SHIFT, SUPER};
use core_foundation::base::TCFType;
use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes};
use core_graphics::event::{CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult, EventField};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{Mutex, Once, mpsc};

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGEventTapEnable(tap: *mut c_void, enable: bool);
    fn CGEventTapIsEnabled(tap: *mut c_void) -> bool;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    fn CFMachPortInvalidate(port: *mut c_void);
    fn CFRunLoopStop(rl: *mut c_void);
    fn CFRunLoopGetCurrent() -> *mut c_void;
}

/// `kCGEventSourceStateHIDSystemState`: what the keyboard holds now.
const HID_STATE: i32 = 1;
/// fn's key code, and its flag.
const FN_CODE: u16 = 63;
const FN_FLAG: u64 = 0x80_0000;

/// An event's fields the callback reads.
pub struct Fields {
    pub code: u16,
    pub flags: u64,
    pub repeat: bool,
    /// Myna posted it (the paste's ⌘V and typed characters).
    pub own: bool,
}

/// What the callback needs from the Mac, so a test can fake it.
pub trait Mac {
    /// Switches the tap back on.
    fn enable(&self);
    /// The modifier flags held now.
    fn flags_now(&self) -> u64;
    /// Whether macOS says this key is down now.
    fn key_down(&self, code: u16) -> bool;
}

/// What the tap remembers between events.
#[derive(Default)]
pub struct Tap {
    /// fn is held: set only by a modifier change of fn's own key, since arrow and function keys set the fn flag too.
    fn_down: AtomicBool,
    /// A key press or release reached the tap in this run, so Input Monitoring is allowed.
    pub key_seen: AtomicBool,
}

/// The tap's memory for the app.
pub static TAP: Tap = Tap { fn_down: AtomicBool::new(false), key_seen: AtomicBool::new(false) };

/// The modifiers in `flags`, with their sides from the device bits (Hex's `Modifiers.from(carbonFlags:)`). Caps Lock is
/// never one; fn is one only when `fn_down`.
pub fn mods(flags: u64, fn_down: bool) -> Mods {
    let kinds = [(CTRL, 0x4_0000, 0x1, 0x2000), (ALT, 0x8_0000, 0x20, 0x40), (SUPER, 0x10_0000, 0x8, 0x10), (SHIFT, 0x2_0000, 0x2, 0x4)];
    let mut m = kinds.into_iter().fold(Mods::NONE, |mut m, (kind, general, left, right)| {
        if flags & left != 0 {
            m = m.with(kind, LEFT);
        }
        if flags & right != 0 {
            m = m.with(kind, RIGHT);
        }
        if flags & (left | right) == 0 && flags & general != 0 {
            m = m.with(kind, EITHER);
        }
        m
    });
    if fn_down {
        m = m.with(FN, EITHER);
    }
    m
}

/// A tap event as the module's event (Hex's `KeyEvent(cgEvent:)`), or none for Myna's own events and the rest.
pub fn adapt(t: &Tap, kind: CGEventType, f: &Fields) -> Option<Input> {
    if f.own {
        return None;
    }
    if matches!(kind, CGEventType::KeyDown | CGEventType::KeyUp) {
        t.key_seen.store(true, Ordering::SeqCst);
    }
    if matches!(kind, CGEventType::FlagsChanged) && f.code == FN_CODE {
        t.fn_down.store(f.flags & FN_FLAG != 0, Ordering::SeqCst);
    }
    let mods = mods(f.flags, t.fn_down.load(Ordering::SeqCst));
    match kind {
        CGEventType::FlagsChanged => Some(Input::Flags { mods }),
        CGEventType::KeyDown => Some(Input::Press { code: f.code, mods, repeat: f.repeat }),
        CGEventType::KeyUp => Some(Input::Release { mods }),
        CGEventType::LeftMouseDown | CGEventType::RightMouseDown | CGEventType::OtherMouseDown => Some(Input::Click),
        _ => None,
    }
}

/// After the tap was off: the modifiers held now, and the key of a keyed shortcut in progress when it's still down.
/// macOS is asked each time and nothing is kept, since a flag sticks when a release is lost (trial 1 C12).
pub fn catch_up(t: &Tap, mac: &dyn Mac, sh: &Shortcuts, env: Env, now: f64) {
    let flags = mac.flags_now();
    t.fn_down.store(flags & FN_FLAG != 0, Ordering::SeqCst);
    let code = sh.held_key().filter(|c| mac.key_down(*c));
    sh.event(Input::CatchUp { code, mods: mods(flags, flags & FN_FLAG != 0) }, now, env);
}

/// The tap's callback: whether to stop the event. The module sends the actions.
pub fn callback(t: &Tap, kind: CGEventType, f: &Fields, mac: &dyn Mac, sh: &Shortcuts, env: Env, now: f64) -> bool {
    if matches!(kind, CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput) {
        mac.enable();
        catch_up(t, mac, sh, env, now);
        return false;
    }
    let Some(e) = adapt(t, kind, f) else { return false };
    let env = Env { input: crate::permissions::input_from(env.input, t.key_seen.load(Ordering::SeqCst)), ..env };
    sh.event(e, now, env)
}

/// The tap's mach port, 0 while there is none. `check` holds the lock while it uses the port, and `run` takes it to
/// clear the port before it frees it, so `check` never uses a freed port (trial 2 C112). The callback needs no lock:
/// it runs on `run`'s own thread, which frees the port only after the callbacks have stopped.
static PORT: Mutex<usize> = Mutex::new(0);
/// The tap thread's run loop, stopped to make the tap again.
static LOOP: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
/// `IOHIDCheckAccess` for listening, read once a second off the tap's thread.
pub static INPUT_OK: AtomicBool = AtomicBool::new(false);

struct Real;

impl Mac for Real {
    /// Only from the callback, on the tap's own thread (see `PORT`).
    fn enable(&self) {
        let port = *PORT.lock().unwrap();
        if port != 0 {
            unsafe { CGEventTapEnable(port as *mut c_void, true) };
        }
    }
    fn flags_now(&self) -> u64 {
        unsafe { CGEventSourceFlagsState(HID_STATE) }
    }
    fn key_down(&self, code: u16) -> bool {
        unsafe { CGEventSourceKeyState(HID_STATE, code) }
    }
}

/// Whether the session records now. The module reads it under its lock, for each event.
fn live(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.try_state::<std::sync::Arc<crate::session::Session>>().is_some_and(|s| s.recording())
}

/// The one stream every answer of the Shortcuts module goes through, the tap's and the commands' alike (trial 2 C111):
/// what `Shortcuts::new` sends with, and the receiver `answer` reads. The tap never waits on the mic or the database.
pub fn stream() -> (Box<dyn Fn(Do) + Send + Sync>, mpsc::Receiver<Do>) {
    let (tx, rx) = mpsc::channel::<Do>();
    (Box::new(move |d| { let _ = tx.send(d); }), rx)
}

/// The thread that runs the stream's answers in order: `Shortcuts::step`, which reports each answer it ran and ticks.
/// Started once the module is managed, so it never waits for it (trial 5 C423).
pub fn answer(app: tauri::AppHandle, rx: mpsc::Receiver<Do>) {
    use tauri::Manager;
    std::thread::spawn(move || {
        let sh = app.state::<Shortcuts>();
        while sh.step(&rx, &|d| crate::act(&app, d), &crate::shortcuts::now) {}
    });
}

/// Starts the tap, once; later calls do nothing. The module sends what it answers down `stream`. Until Accessibility
/// is allowed macOS refuses the tap, so it tries again every second.
pub fn watch(app: tauri::AppHandle) {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let a = app.clone();
        std::thread::spawn(move || run(a));
        std::thread::spawn(move || check(app));
        observe_wake();
    });
}

fn catch_up_app(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(sh) = app.try_state::<Shortcuts>() {
        catch_up(&TAP, &Real, &sh, Env { live: &|| live(app), input: INPUT_OK.load(Ordering::SeqCst) }, crate::shortcuts::now());
    }
}

fn run(app: tauri::AppHandle) {
    use tauri::Manager;
    let kinds = vec![CGEventType::KeyDown, CGEventType::KeyUp, CGEventType::FlagsChanged, CGEventType::LeftMouseDown, CGEventType::RightMouseDown, CGEventType::OtherMouseDown];
    let me = i64::from(std::process::id());
    loop {
        let tap = loop {
            let app = app.clone();
            let made = CGEventTap::new(CGEventTapLocation::HID, CGEventTapPlacement::HeadInsertEventTap, CGEventTapOptions::Default, kinds.clone(), move |_, kind, event| {
                let Some(sh) = app.try_state::<Shortcuts>() else { return CallbackResult::Keep };
                let f = Fields {
                    code: event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16,
                    flags: event.get_flags().bits(),
                    repeat: event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0,
                    own: event.get_integer_value_field(EventField::EVENT_SOURCE_UNIX_PROCESS_ID) == me,
                };
                let env = Env { live: &|| live(&app), input: INPUT_OK.load(Ordering::SeqCst) };
                if callback(&TAP, kind, &f, &Real, &sh, env, crate::shortcuts::now()) { CallbackResult::Drop } else { CallbackResult::Keep }
            });
            match made {
                Ok(tap) => break tap,
                Err(()) => std::thread::sleep(std::time::Duration::from_secs(1)),
            }
        };
        let port: *mut c_void = tap.mach_port().as_concrete_TypeRef().cast();
        let Ok(source) = tap.mach_port().create_runloop_source(0) else { return };
        let rl = CFRunLoop::get_current();
        rl.add_source(&source, unsafe { kCFRunLoopCommonModes });
        tap.enable();
        *PORT.lock().unwrap() = port as usize;
        LOOP.store(unsafe { CFRunLoopGetCurrent() }, Ordering::SeqCst);
        catch_up_app(&app);
        CFRunLoop::run_current(); // until wake or session-active stops it
        *PORT.lock().unwrap() = 0; // waits for a `check` using the port; none can use it after
        rl.remove_source(&source, unsafe { kCFRunLoopCommonModes });
        unsafe { CFMachPortInvalidate(port) };
    }
}

/// Once a second: whether Input Monitoring is allowed, and switching the tap back on when macOS switched it off with no
/// message (Hex's watchdog), then catching up.
fn check(app: tauri::AppHandle) {
    loop {
        INPUT_OK.store(crate::permissions::input_check(), Ordering::SeqCst);
        let port = PORT.lock().unwrap();
        let off = *port != 0 && !unsafe { CGEventTapIsEnabled(*port as *mut c_void) };
        if off {
            unsafe { CGEventTapEnable(*port as *mut c_void, true) };
        }
        drop(port);
        if off {
            catch_up_app(&app);
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

/// After the Mac wakes and after its login session becomes active, the tap is made again (Hex's
/// `registerSystemEventObservers`); `run` catches up once it's made.
fn observe_wake() {
    use objc2_app_kit::{NSWorkspace, NSWorkspaceDidWakeNotification, NSWorkspaceSessionDidBecomeActiveNotification};
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    for name in unsafe { [NSWorkspaceDidWakeNotification, NSWorkspaceSessionDidBecomeActiveNotification] } {
        let block = block2::RcBlock::new(|_| {
            let rl = LOOP.load(Ordering::SeqCst);
            if !rl.is_null() {
                unsafe { CFRunLoopStop(rl) };
            }
        });
        let observer = unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &block) };
        std::mem::forget(observer); // for the app's whole run
    }
}

/// Whether "Press 🌐 key to" (or "Press fn key to") in Keyboard settings is Do Nothing. Anything
/// else (emoji, input source, Dictation) fires along with voice typing on every press of fn.
pub fn globe_ok() -> bool {
    let out = std::process::Command::new("/usr/bin/defaults").args(["read", "com.apple.HIToolbox", "AppleFnUsageType"]).output();
    out.is_ok_and(|o| do_nothing(&String::from_utf8_lossy(&o.stdout)))
}

/// `defaults read` prints 0 for Do Nothing. A Mac that never changed the setting has no value,
/// which means macOS's default (emoji or input source).
fn do_nothing(out: &str) -> bool {
    out.trim() == "0"
}

pub fn open_keyboard_settings() {
    let _ = std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.Keyboard-Settings.extension").status();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hotkey::tests::m;
    use crate::shortcuts::tests::{ENV, Rec, notes, voice, with};
    use std::cell::{Cell, RefCell};

    struct Fake {
        enabled: Cell<usize>,
        flags: Cell<u64>,
        down: RefCell<Vec<u16>>,
    }

    impl Mac for Fake {
        fn enable(&self) {
            self.enabled.set(self.enabled.get() + 1);
        }
        fn flags_now(&self) -> u64 {
            self.flags.get()
        }
        fn key_down(&self, code: u16) -> bool {
            self.down.borrow().contains(&code)
        }
    }

    fn fake() -> Fake {
        Fake { enabled: Cell::new(0), flags: Cell::new(0), down: RefCell::new(vec![]) }
    }

    const CTRL_L: u64 = 0x4_0000 | 0x1;
    const ALT_L: u64 = 0x8_0000 | 0x20;
    const CMD_L: u64 = 0x10_0000 | 0x8;

    fn shortcuts(key: &str) -> Rec {
        with(&voice(true, key, None, None, None), &notes(false, ""))
    }

    /// The callback: what the module sent, and whether the event is stopped.
    fn callback(t: &Tap, kind: CGEventType, f: &Fields, mac: &dyn Mac, sh: &Rec, env: Env, now: f64) -> (Vec<Do>, bool) {
        let consumed = super::callback(t, kind, f, mac, sh, env, now);
        (sh.took(), consumed)
    }

    fn ev(code: u16, flags: u64) -> Fields {
        Fields { code, flags, repeat: false, own: false }
    }

    // AC73
    #[test]
    fn myna_s_own_events_give_nothing_and_pass_on() {
        let t = Tap::default();
        let sh = shortcuts("Super+KeyA");
        let f = Fields { own: true, ..ev(0, CMD_L) };
        assert_eq!(adapt(&t, CGEventType::KeyDown, &f), None);
        assert_eq!(callback(&t, CGEventType::KeyDown, &f, &fake(), &sh, ENV, 0.0), (vec![], false));
        assert!(!t.key_seen.load(Ordering::SeqCst), "Myna's paste proves nothing about Input Monitoring");
    }

    // AC73
    #[test]
    fn an_arrow_or_function_key_without_fn_has_no_fn_and_caps_lock_is_never_a_modifier() {
        let t = Tap::default();
        let arrow = ev(0x7b, FN_FLAG | 0x1_0000 | CTRL_L);
        assert_eq!(adapt(&t, CGEventType::KeyDown, &arrow), Some(Input::Press { code: 0x7b, mods: Mods::of(CTRL, LEFT), repeat: false }));
        assert_eq!(adapt(&t, CGEventType::FlagsChanged, &ev(FN_CODE, FN_FLAG)), Some(Input::Flags { mods: m(&[FN]) }));
        assert_eq!(adapt(&t, CGEventType::FlagsChanged, &ev(FN_CODE, 0)), Some(Input::Flags { mods: Mods::NONE }));
        assert_eq!(mods(0x1_0000, false), Mods::NONE);
    }

    #[test]
    fn sides_come_from_the_device_bits_and_the_general_flag_alone_is_either() {
        assert_eq!(mods(0x8_0000 | 0x40, false), Mods::of(ALT, RIGHT));
        assert_eq!(mods(0x8_0000 | 0x20 | 0x40, false), Mods::of(ALT, LEFT).with(ALT, RIGHT));
        assert_eq!(mods(0x8_0000, false), Mods::of(ALT, EITHER));
        assert_eq!(mods(0x4_0000 | 0x2000 | 0x2_0000 | 0x4, false), Mods::of(CTRL, RIGHT).with(SHIFT, RIGHT));
    }

    // AC74, trial 1 C12: a release the tap missed is caught up when it comes back.
    #[test]
    fn a_missed_release_is_caught_up_when_the_tap_comes_back() {
        for kind in [CGEventType::TapDisabledByTimeout, CGEventType::TapDisabledByUserInput] {
            let t = Tap::default();
            let sh = shortcuts("Ctrl+Alt");
            let mac = fake();
            let (out, _) = callback(&t, CGEventType::FlagsChanged, &ev(59, CTRL_L | ALT_L), &mac, &sh, ENV, 0.0);
            assert_eq!(out, [Do::Start { clean: false }]);
            // The release never arrives; macOS switches the tap off. Nothing is held now.
            let (out, consumed) = callback(&t, kind, &ev(0, 0), &mac, &sh, ENV, 1.0);
            assert_eq!((mac.enabled.get(), out, consumed), (1, vec![Do::Stop], false));
            // Under the minimum it's a quick tap: dropped once the double-tap window is over (Q44).
            let sh = shortcuts("Ctrl+Alt");
            callback(&t, CGEventType::FlagsChanged, &ev(59, CTRL_L | ALT_L), &mac, &sh, ENV, 0.0);
            assert_eq!(callback(&t, kind, &ev(0, 0), &mac, &sh, ENV, 0.1).0, []);
            sh.tick(0.4);
            assert_eq!(sh.took(), [Do::Drop]);
        }
    }

    // AC74
    #[test]
    fn a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops() {
        let t = Tap::default();
        let mac = fake();
        let sh = shortcuts("Super+KeyA");
        assert_eq!(callback(&t, CGEventType::KeyDown, &ev(0, CMD_L), &mac, &sh, ENV, 0.0), (vec![Do::Start { clean: false }], true));
        mac.flags.set(CMD_L);
        mac.down.borrow_mut().push(0);
        assert_eq!(callback(&t, CGEventType::TapDisabledByTimeout, &ev(0, 0), &mac, &sh, ENV, 1.5).0, []);
        assert_eq!(sh.held_key(), Some(0), "still recording");
        mac.down.borrow_mut().clear();
        assert_eq!(callback(&t, CGEventType::TapDisabledByTimeout, &ev(0, 0), &mac, &sh, ENV, 2.0).0, [Do::Stop]);
        // The second press of a double tap still held keeps recording too, and letting it go locks (trial 6 C503).
        let sh = shortcuts("Super+KeyA");
        callback(&t, CGEventType::KeyDown, &ev(0, CMD_L), &mac, &sh, ENV, 3.0);
        assert_eq!(callback(&t, CGEventType::KeyUp, &ev(0, CMD_L), &mac, &sh, ENV, 3.1).0, []);
        assert_eq!(callback(&t, CGEventType::KeyDown, &ev(0, CMD_L), &mac, &sh, ENV, 3.2), (vec![], true));
        mac.down.borrow_mut().push(0);
        assert_eq!(callback(&t, CGEventType::TapDisabledByTimeout, &ev(0, 0), &mac, &sh, ENV, 4.5).0, []);
        assert_eq!(sh.held_key(), Some(0), "the second press is still recording");
        mac.down.borrow_mut().clear();
        assert_eq!(callback(&t, CGEventType::TapDisabledByTimeout, &ev(0, 0), &mac, &sh, ENV, 5.0).0, [Do::Lock]);
    }

    // AC79, AC80, trial 2 C131: where the tap decides, a key press it has seen counts as Input Monitoring allowed.
    #[test]
    fn after_a_key_press_reached_the_tap_no_input_monitoring_hint_shows() {
        let no = Env { live: &|| false, input: false };
        let (t, mac, sh) = (Tap::default(), fake(), shortcuts("Alt+Space"));
        callback(&t, CGEventType::FlagsChanged, &ev(58, ALT_L), &mac, &sh, no, 0.0);
        assert_eq!(callback(&t, CGEventType::FlagsChanged, &ev(58, 0), &mac, &sh, no, 0.3).0, [Do::NeedsInput], "no key press seen");
        let (t, sh) = (Tap::default(), shortcuts("Alt+Space"));
        callback(&t, CGEventType::KeyDown, &ev(0x0b, 0), &mac, &sh, no, 0.0);
        callback(&t, CGEventType::FlagsChanged, &ev(58, ALT_L), &mac, &sh, no, 0.1);
        assert_eq!(callback(&t, CGEventType::FlagsChanged, &ev(58, 0), &mac, &sh, no, 0.4).0, [], "a key press reached the tap");
    }

    #[test]
    fn only_zero_is_do_nothing() {
        assert!(do_nothing("0\n"));
        for out in ["", "1\n", "2\n", "3\n"] {
            assert!(!do_nothing(out), "{out:?}");
        }
    }
}
