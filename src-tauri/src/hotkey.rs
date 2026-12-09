//! Hex's hotkey processor, ported (#505): modifiers with sides, the exact match, and the state machine that turns
//! key events into start, stop, discard, cancel and lock. Pure: the clock is an argument, so no test sleeps.
//! Source: github.com/kitlangton/Hex, `HotKeyProcessor.swift`, `RecordingDecision.swift` and `HotKey.swift`.
//! Myna's own start (Q44): a press starts at once, and a quick tap waits for a second press, or is dropped. The
//! second press goes on with the same dictation, and its release locks it (Q47).
//! Myna's other parts (several keys, the meeting key, pause) live in `shortcuts.rs`.

/// The longest gap between two taps that locks (Hex's `doubleTapWindow`).
pub const DOUBLE_TAP: f64 = 0.3;
/// Within this, another key, a click or another modifier discards a modifier-only press, whatever the minimum key time.
pub const MODIFIER_ONLY_MIN: f64 = 0.3;
/// Within this, another key ends a keyed press; after it, other keys are ignored.
pub const CANCEL_WINDOW: f64 = 1.0;
/// The minimum key time until the user changes it (`voice::min_key_ms` stores it).
#[cfg(test)]
pub const DEFAULT_MIN_KEY: f64 = 0.2;
/// The macOS key code of Esc.
pub const ESC: u16 = 0x35;

/// Kinds of modifier, in the stored order after fn: Control, Option, Command, Shift, then fn.
pub const CTRL: usize = 0;
pub const ALT: usize = 1;
pub const SUPER: usize = 2;
pub const SHIFT: usize = 3;
pub const FN: usize = 4;
/// Sides of a modifier.
pub const EITHER: usize = 0;
pub const LEFT: usize = 1;
pub const RIGHT: usize = 2;

/// A set of modifiers, each a kind and a side. An event can hold left and right of one kind at once; a shortcut holds
/// at most one of each kind. fn has no side.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mods(pub u16);

fn sides_match(a: usize, b: usize) -> bool {
    a == EITHER || b == EITHER || a == b
}

impl Mods {
    pub const NONE: Mods = Mods(0);

    pub fn of(kind: usize, side: usize) -> Mods {
        Mods(1 << (kind * 3 + side))
    }

    pub fn with(self, kind: usize, side: usize) -> Mods {
        Mods(self.0 | Mods::of(kind, side).0)
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Each (kind, side) in the set.
    pub fn each(self) -> impl Iterator<Item = (usize, usize)> {
        (0..15).filter(move |b| self.0 & (1 << b) != 0).map(|b| (b / 3, b % 3))
    }

    /// The side of `kind`, when the set holds it (the first, for an event holding both sides).
    pub fn side(self, kind: usize) -> Option<usize> {
        self.each().find(|(k, _)| *k == kind).map(|(_, s)| s)
    }

    fn contains(self, kind: usize, side: usize) -> bool {
        self.each().any(|(k, s)| k == kind && sides_match(s, side))
    }

    /// Hex's `isSubset(of:)`: each modifier here is matched by one in `other`.
    pub fn subset_of(self, other: Mods) -> bool {
        self.each().all(|(k, s)| other.contains(k, s))
    }

    /// Hex's `matchesExactly`: every modifier `want` asks for is held, and nothing else is.
    pub fn exactly(self, want: Mods) -> bool {
        want.subset_of(self) && self.each().all(|(k, s)| want.side(k).is_some_and(|w| sides_match(s, w)))
    }
}

/// A shortcut: a key code, or none for a modifier-only key, and its modifiers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey {
    pub key: Option<u16>,
    pub mods: Mods,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Idle,
    /// Pressed at this time and still held.
    Hold(f64),
    /// Let go quickly at this time, still recording: a second press in the double-tap window goes on with it (Q44).
    Tapped(f64),
    /// The second press of a double tap, held, still recording: its release locks, as in Hex (Q47).
    Second,
    /// The double-tap lock: recording with nothing held.
    Locked,
}

/// What the processor answers. `Discard` is Hex's, for a press another key, a click or another modifier ended; `Drop`
/// is Myna's, for a quick tap no second press followed (Q44).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Out {
    Start,
    Stop,
    Discard,
    Drop,
    Cancel,
    Lock,
}

#[derive(Clone, Debug)]
pub struct Processor {
    pub hk: Hotkey,
    /// The double-tap lock is on.
    pub lock: bool,
    /// Double-tap only is on.
    pub only: bool,
    /// The minimum key time, in seconds.
    pub min: f64,
    pub state: State,
    last_tap: Option<f64>,
    pub dirty: bool,
}

impl Processor {
    pub fn new(hk: Hotkey, lock: bool, only: bool, min: f64) -> Self {
        Processor { hk, lock, only, min, state: State::Idle, last_tap: None, dirty: false }
    }

    /// Hex's rule: double-tap only applies with the lock on, to a shortcut with a key.
    fn only_on(&self) -> bool {
        self.only && self.lock && self.hk.key.is_some()
    }

    /// How long another key, a click or another modifier discards a press: the minimum key time, and at least 0.3 s
    /// for a modifier-only key.
    pub fn least(&self) -> f64 {
        if self.hk.key.is_some() { self.min } else { self.min.max(MODIFIER_ONLY_MIN) }
    }

    /// Back to idle; `dirty` until every key and modifier is let go.
    pub fn reset(&mut self, dirty: bool) {
        self.state = State::Idle;
        self.last_tap = None;
        self.dirty = dirty;
    }

    /// One key event: `key` is a key press's code, none for a release or a modifier change.
    pub fn process(&mut self, key: Option<u16>, mods: Mods, now: f64) -> Vec<Out> {
        let mut out = self.tick(now);
        if key == Some(ESC) && self.state != State::Idle {
            self.reset(true);
            out.push(Out::Cancel);
            return out;
        }
        if self.dirty {
            if key.is_none() && mods.is_empty() {
                self.dirty = false;
            } else {
                return out;
            }
        }
        if key == self.hk.key && mods.exactly(self.hk.mods) {
            out.extend(self.matching(now));
            return out;
        }
        if self.chord_is_dirty(key, mods) {
            self.dirty = true;
        }
        out.extend(self.nonmatching(key, mods, now));
        out
    }

    /// The time passed with no event: a quick tap whose double-tap window is over is dropped.
    pub fn tick(&mut self, now: f64) -> Vec<Out> {
        match self.state {
            State::Tapped(at) if now - at >= DOUBLE_TAP => {
                self.state = State::Idle;
                vec![Out::Drop]
            }
            _ => vec![],
        }
    }

    /// A mouse button went down: discards a modifier-only press in its first moments (⌥-click, ⌘-click), and a quick
    /// tap waiting for its second.
    pub fn click(&mut self, now: f64) -> Vec<Out> {
        let mut out = self.tick(now);
        match self.state {
            State::Hold(start) if self.hk.key.is_none() && now - start < self.least() => self.reset(true),
            State::Tapped(_) => self.reset(false), // nothing is held, so nothing waits for a release
            State::Second => self.reset(true),
            _ => return out,
        }
        out.push(Out::Discard);
        out
    }

    fn matching(&mut self, now: f64) -> Vec<Out> {
        match self.state {
            // Myna's double-tap only: the first press records its time, a quick second one starts locked.
            State::Idle if self.only_on() => {
                if self.last_tap.is_some_and(|t| now - t < DOUBLE_TAP) {
                    self.state = State::Locked;
                    self.last_tap = None;
                    vec![Out::Start, Out::Lock]
                } else {
                    self.last_tap = Some(now);
                    vec![]
                }
            }
            State::Idle => {
                self.state = State::Hold(now);
                vec![Out::Start]
            }
            State::Hold(_) | State::Second => vec![],
            // The second press of a double tap: the dictation the first started goes on, with no second start (Q44).
            State::Tapped(_) => {
                self.state = State::Second;
                vec![]
            }
            State::Locked => {
                self.reset(false);
                vec![Out::Stop]
            }
        }
    }

    fn nonmatching(&mut self, key: Option<u16>, mods: Mods, now: f64) -> Vec<Out> {
        if let State::Tapped(_) = self.state {
            if key.is_none() && mods.subset_of(self.hk.mods) {
                return vec![];
            }
            self.reset(true);
            return vec![Out::Discard];
        }
        if self.state == State::Second {
            if self.is_release(key, mods) {
                self.state = State::Locked;
                return vec![Out::Lock];
            }
            // ⌥ then ⌥D: the D is for another shortcut, which the module hands it to (Q47).
            self.reset(true);
            return vec![Out::Discard];
        }
        let State::Hold(start) = self.state else { return vec![] };
        if self.is_release(key, mods) {
            if now - start >= self.min {
                self.state = State::Idle;
                return vec![Out::Stop];
            }
            if self.lock {
                self.state = State::Tapped(now);
                return vec![];
            }
            self.state = State::Idle;
            return vec![Out::Drop];
        }
        let elapsed = now - start;
        if self.hk.key.is_none() {
            if elapsed < self.least() {
                self.reset(true);
                return vec![Out::Discard];
            }
        } else if elapsed < CANCEL_WINDOW {
            self.reset(true);
            return vec![if elapsed < self.min { Out::Discard } else { Out::Stop }];
        }
        vec![]
    }

    fn chord_is_dirty(&self, key: Option<u16>, mods: Mods) -> bool {
        let extra = !mods.subset_of(self.hk.mods);
        match self.hk.key {
            None => key.is_some() || extra,
            Some(k) => extra || key.is_some_and(|c| c != k),
        }
    }

    fn is_release(&self, key: Option<u16>, mods: Mods) -> bool {
        key.is_none() && if self.hk.key.is_some() { mods.subset_of(self.hk.mods) } else { !self.hk.mods.subset_of(mods) }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const A: u16 = 0x00;
    pub const B: u16 = 0x0b;
    pub const C: u16 = 0x08;
    pub const T: u16 = 0x11;
    pub const U: u16 = 0x20;

    pub fn m(kinds: &[usize]) -> Mods {
        kinds.iter().fold(Mods::NONE, |m, k| m.with(*k, EITHER))
    }

    /// Runs `steps` of (time, key, modifiers, what it answers) through one processor, as Hex's `runScenario` does.
    fn run(p: &mut Processor, steps: &[(f64, Option<u16>, Mods, &[Out])]) {
        for (i, (t, k, ms, want)) in steps.iter().enumerate() {
            assert_eq!(p.process(*k, *ms, *t), *want, "step {i} at {t}");
        }
    }

    fn hold(key: Option<u16>, mods: Mods) -> Processor {
        Processor::new(Hotkey { key, mods }, true, false, DEFAULT_MIN_KEY)
    }

    const N: Mods = Mods::NONE;
    const START: &[Out] = &[Out::Start];
    const STOP: &[Out] = &[Out::Stop];
    const DROP: &[Out] = &[Out::Drop];
    const LOCK: &[Out] = &[Out::Lock];
    const NOTHING: &[Out] = &[];

    fn unlocked(key: Option<u16>, mods: Mods) -> Processor {
        Processor::new(Hotkey { key, mods }, false, false, DEFAULT_MIN_KEY)
    }

    // AC1 [pressAndHold_startsRecordingOnHotkey_modifierOnly], AC2 [longPressModifierOnlyProceeds; Q44 replaces
    // modifierOnlyShortPressIsDiscarded]
    #[test]
    fn a_modifier_only_release_stops_after_the_minimum_key_time_and_a_quick_tap_waits_then_drops() {
        let alt = m(&[ALT]);
        for at in [0.2, 0.5] {
            run(&mut hold(None, alt), &[(0.0, None, alt, START), (at, None, N, STOP)]);
        }
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING)]);
        assert_eq!(p.tick(0.35), [], "still in the double-tap window");
        assert_eq!(p.tick(0.4), [Out::Drop]);
        assert_eq!(p.state, State::Idle);
        run(&mut unlocked(None, alt), &[(0.0, None, alt, START), (0.1, None, N, DROP)]);
    }

    // AC3 [modifierOnly_enforcesMinimumDuration_0_3s, modifierOnly_respectsUserPreferenceWhenHigher, as Q44 changes them]
    #[test]
    fn the_minimum_key_time_is_the_quick_tap_and_the_0_3_s_floor_stays_for_interruptions() {
        let alt = m(&[ALT]);
        let p = |min| Processor::new(Hotkey { key: None, mods: alt }, true, false, min);
        run(&mut p(0.1), &[(0.0, None, alt, START), (0.15, None, N, STOP)]);
        let mut slow = p(0.5);
        run(&mut slow, &[(0.0, None, alt, START), (0.4, None, N, NOTHING)]);
        assert_eq!(slow.tick(0.75), [Out::Drop]);
        let mut q = p(0.1);
        q.process(None, alt, 0.0);
        assert_eq!(q.click(0.25), [Out::Discard], "a click in the first 0.3 s still discards");
    }

    // AC4 [pressAndHold_stopsRecordingOnKeyPressAndStaysDirty]
    #[test]
    fn a_key_in_the_first_moments_discards_and_stays_dirty() {
        let alt = m(&[ALT]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (0.1, Some(C), alt, &[Out::Discard]), (0.2, None, alt, NOTHING)]);
    }

    // AC5 [dirtyState_blocksInputUntilFullRelease]
    #[test]
    fn dirty_blocks_everything_until_a_full_release() {
        let alt = m(&[ALT]);
        let am = m(&[ALT, SUPER]);
        run(&mut hold(None, alt), &[
            (0.0, None, alt, START), (0.1, None, am, &[Out::Discard]), (0.2, None, alt, NOTHING),
            (0.3, Some(C), alt, NOTHING), (0.4, None, N, NOTHING), (0.5, None, alt, START),
        ]);
    }

    // AC6 [mouseClick_discardsQuickModifierOnlyRecording, mouseClick_ignoredAfterThreshold, mouseClick_respectsHigherUserPreference]
    #[test]
    fn a_click_discards_only_in_the_first_moments() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        p.process(None, alt, 0.0);
        assert_eq!(p.click(0.25), [Out::Discard]);
        let mut p = hold(None, alt);
        p.process(None, alt, 0.0);
        assert_eq!(p.click(0.35), []);
        let mut p = Processor::new(Hotkey { key: None, mods: alt }, true, false, 0.5);
        p.process(None, alt, 0.0);
        assert_eq!(p.click(0.4), [Out::Discard]);
    }

    // AC7 [pressAndHold_staysDirtyAfterTwoSeconds, pressAndHold_ignoresExtraModifierAfterThreshold_modifierOnly,
    // pressAndHold_doesNotCancelAfterThreshold_modifierOnly]
    #[test]
    fn after_the_minimum_other_modifiers_and_keys_are_ignored_and_the_full_release_stops() {
        let alt = m(&[ALT]);
        let am = m(&[ALT, SUPER]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (2.0, None, am, NOTHING), (2.1, None, alt, NOTHING), (2.2, None, N, STOP)]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (0.5, Some(C), alt, NOTHING)]);
    }

    // AC8 [pressAndHold_stopsRecordingOnHotkeyRelease_multipleModifiers, multipleModifiers_partialRelease]
    #[test]
    fn letting_go_of_one_modifier_of_the_key_lets_go_of_the_key() {
        let am = m(&[ALT, SUPER]);
        run(&mut hold(None, am), &[(0.0, None, m(&[ALT]), NOTHING), (0.05, None, am, START), (0.55, None, m(&[ALT]), STOP)]);
    }

    // AC9 [multipleModifiers_addingExtra_ignoredAfterThreshold]
    #[test]
    fn an_extra_modifier_discards_early_and_is_ignored_late() {
        let am = m(&[ALT, SUPER]);
        let ams = m(&[ALT, SUPER, SHIFT]);
        run(&mut hold(None, am), &[(0.0, None, am, START), (0.25, None, ams, &[Out::Discard])]);
        let mut p = hold(None, am);
        run(&mut p, &[(0.0, None, am, START), (0.5, None, ams, NOTHING)]);
        assert!(matches!(p.state, State::Hold(_)));
    }

    // AC10 [multipleModifiers_noBackslideActivation], AC11 [modifierOnly_doesNotTriggerWithOtherKeys]
    #[test]
    fn no_backslide_into_a_modifier_only_key() {
        let am = m(&[ALT, SUPER]);
        run(&mut hold(None, am), &[(0.0, None, m(&[ALT, SUPER, SHIFT]), NOTHING), (0.1, None, am, NOTHING), (0.2, None, N, NOTHING), (0.3, None, am, START)]);
        run(&mut hold(None, am), &[(0.0, Some(T), am, NOTHING), (0.1, None, am, NOTHING), (0.2, None, N, NOTHING), (0.3, None, am, START), (0.7, None, N, STOP)]);
    }

    // AC12 [modifierOnly_fn_triggersAfterFnPlusKeyThenFullRelease], AC13 [modifierOnly_fn_doesNotTriggerWhenFnRemainsHeldAfterKeyRelease]
    #[test]
    fn fn_with_a_key_waits_for_a_full_release() {
        let f = m(&[FN]);
        run(&mut hold(None, f), &[(0.0, Some(C), f, NOTHING), (0.05, None, N, NOTHING), (0.2, None, f, START), (0.55, None, N, STOP)]);
        run(&mut hold(None, f), &[(0.0, Some(C), f, NOTHING), (0.05, None, f, NOTHING), (0.1, None, N, NOTHING), (0.25, None, f, START), (0.6, None, N, STOP)]);
    }

    // AC14
    #[test]
    fn a_side_matches_only_that_side_and_either_matches_both() {
        let la = Mods::of(ALT, LEFT);
        let ra = Mods::of(ALT, RIGHT);
        assert!(la.exactly(la) && !ra.exactly(la));
        assert!(la.exactly(m(&[ALT])) && ra.exactly(m(&[ALT])));
        let want = Mods::of(CTRL, EITHER).with(ALT, RIGHT);
        assert!(!Mods::of(CTRL, LEFT).with(ALT, LEFT).exactly(want));
        assert!(Mods::of(CTRL, LEFT).with(ALT, RIGHT).exactly(want));
        run(&mut hold(None, la), &[(0.0, None, ra, NOTHING), (0.1, None, N, NOTHING), (0.2, None, la, START)]);
    }

    // AC15
    #[test]
    fn the_other_side_held_too_makes_the_press_dirty() {
        let la = Mods::of(ALT, LEFT);
        let both = la.with(ALT, RIGHT);
        let mut p = hold(None, la);
        run(&mut p, &[(0.0, None, la, START), (0.5, None, both, NOTHING), (0.6, None, Mods::of(ALT, RIGHT), NOTHING), (0.7, None, N, STOP)]);
    }

    // AC16 [pressAndHold_startsRecordingOnHotkey_standard], AC17 [pressAndHold_stopsRecordingOnHotkeyRelease_standard,
    // printableKey_doesNotEnforceModifierOnlyMinimum]
    #[test]
    fn a_keyed_press_starts_and_its_release_stops_after_the_minimum_key_time_or_waits_for_a_second_tap() {
        let cmd = m(&[SUPER]);
        for at in [0.2, 0.5] {
            run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (at, None, cmd, STOP)]);
        }
        let mut p = hold(Some(A), cmd);
        run(&mut p, &[(0.0, Some(A), cmd, START), (0.1, None, cmd, NOTHING)]);
        assert_eq!(p.tick(0.4), [Out::Drop]);
        run(&mut unlocked(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, DROP)]);
        let mut p = Processor::new(Hotkey { key: Some(A), mods: cmd }, true, false, 0.1);
        run(&mut p, &[(0.0, Some(A), cmd, START), (0.15, None, cmd, STOP)]);
    }

    // AC18 [pressAndHold_releasingModifierBeforeKeyStillStops]
    #[test]
    fn letting_go_of_the_modifier_before_the_key_still_stops() {
        let alt = m(&[ALT]);
        run(&mut hold(Some(U), alt), &[(0.0, None, alt, NOTHING), (0.05, Some(U), alt, START), (1.5, Some(U), N, NOTHING), (1.55, None, N, STOP)]);
        run(&mut hold(Some(U), alt), &[(0.0, Some(U), alt, START), (0.5, Some(U), N, &[Out::Stop])]);
    }

    // AC19 [pressAndHold_cancelsOnOtherKeyPress_standard], AC20 [keyModifier_changingModifiers_cancelsWithin1s]
    #[test]
    fn another_key_or_modifier_in_the_first_second_ends_a_keyed_press() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[
            (0.0, Some(A), cmd, START), (0.5, Some(B), cmd, &[Out::Stop]), (0.6, Some(A), cmd, NOTHING), (0.7, None, N, NOTHING), (0.8, Some(A), cmd, START),
        ]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, Some(B), cmd, &[Out::Discard])]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.5, Some(A), m(&[SUPER, SHIFT]), &[Out::Stop])]);
    }

    // AC21 [pressAndHold_doesNotCancelAfterThreshold_standard]
    #[test]
    fn after_a_second_other_keys_are_ignored_and_the_full_release_stops() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (1.5, Some(B), cmd, NOTHING), (1.6, None, cmd, NOTHING), (1.7, None, N, STOP)]);
    }

    // AC22 [pressAndHold_doesNotTriggerOnBackslide_standard, mouseClick_ignoresKeyPlusModifierHotkey]
    #[test]
    fn no_backslide_into_a_keyed_shortcut_and_clicks_are_ignored() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), m(&[SUPER, SHIFT]), NOTHING), (0.1, Some(A), cmd, NOTHING), (0.2, None, N, NOTHING), (0.3, Some(A), cmd, START)]);
        let mut p = hold(Some(A), cmd);
        p.process(Some(A), cmd, 0.0);
        assert_eq!(p.click(0.1), []);
        assert_eq!(hold(Some(A), cmd).process(Some(A), m(&[SUPER, FN]), 0.0), []);
    }

    // AC23 [escape_cancelsFromHold, escape_whileHoldingHotkey_doesNotRestart], AC25 [escape_cancelsFromLock]
    #[test]
    fn esc_cancels_a_press_or_a_lock_and_leaves_it_dirty() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[
            (0.0, Some(A), cmd, START), (0.5, Some(ESC), cmd, &[Out::Cancel]), (0.6, Some(A), cmd, NOTHING), (0.7, None, N, NOTHING), (0.8, Some(A), cmd, START),
        ]);
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, None, alt, NOTHING), (0.3, None, N, LOCK), (1.0, Some(ESC), N, &[Out::Cancel])]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, Some(ESC), N, &[Out::Cancel])]);
        assert_eq!(p.tick(1.0), [], "a quick tap Esc cancelled drops nothing later");
        assert_eq!(hold(None, alt).process(Some(ESC), N, 0.0), [], "nothing to cancel");
    }

    // AC29 [doubleTap_onlyLocksAfterSecondRelease, as Q44 and Q47 change it; Q44 replaces doubleTapLock_startsRecordingOnDoubleTap_modifierOnly]
    #[test]
    fn a_quick_tap_and_a_second_press_lock_the_same_dictation_at_its_release_with_no_second_start() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, None, alt, NOTHING)]);
        assert_eq!(p.tick(1.0), [], "the second press is held: nothing to drop");
        run(&mut p, &[(1.1, None, N, LOCK)]);
        assert_eq!(p.state, State::Locked);
        assert_eq!(p.tick(5.0), []);
    }

    // AC30 [doubleTapLock_startsRecordingOnDoubleTap_standard, doubleTapLock_startsRecordingOnDoubleTap_multipleModifiers, as Q44 and Q47 change them]
    #[test]
    fn two_quick_taps_of_a_keyed_shortcut_or_a_set_lock_at_the_second_release() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[
            (0.0, Some(A), cmd, START), (0.1, None, cmd, NOTHING), (0.1, None, N, NOTHING), (0.15, None, cmd, NOTHING), (0.2, Some(A), cmd, NOTHING), (0.3, None, cmd, LOCK),
        ]);
        let am = m(&[ALT, SUPER]);
        let alt = m(&[ALT]);
        run(&mut hold(None, am), &[(0.0, None, am, START), (0.1, None, alt, NOTHING), (0.12, None, N, NOTHING), (0.13, None, alt, NOTHING), (0.15, None, am, NOTHING), (0.25, None, alt, LOCK)]);
    }

    // AC31 [doubleTapLock_ignoresSlowDoubleTap_modifierOnly, doubleTapLock_ignoresSlowDoubleTap_standard; Q44 replaces
    // doubleTap_secondTapHeldTooLongBecomesHold]
    #[test]
    fn a_slow_second_press_drops_the_first_and_starts_anew_and_a_long_second_press_locks_at_its_release() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING)]);
        assert_eq!(p.tick(0.4), [Out::Drop]);
        run(&mut p, &[(0.45, None, alt, START)]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.45, None, alt, &[Out::Drop, Out::Start])]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, None, alt, NOTHING), (2.3, None, N, LOCK)]);
        assert_eq!(p.state, State::Locked);
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, NOTHING), (0.5, Some(A), cmd, &[Out::Drop, Out::Start])]);
    }

    // Q44: during the double-tap window, another key, another modifier or a click discards, as in the first moments.
    #[test]
    fn a_key_a_modifier_or_a_click_after_a_quick_tap_discards() {
        let alt = m(&[ALT]);
        let tapped = || {
            let mut p = hold(None, alt);
            run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING)]);
            p
        };
        run(&mut tapped(), &[(0.15, Some(C), N, &[Out::Discard]), (0.2, None, N, NOTHING), (0.3, None, alt, START)]);
        run(&mut tapped(), &[(0.15, None, m(&[SUPER]), &[Out::Discard]), (0.2, None, N, NOTHING), (0.3, None, alt, START)]);
        let mut p = tapped();
        assert_eq!(p.click(0.15), [Out::Discard]);
        run(&mut p, &[(0.2, None, alt, START)]);
    }

    // AC90, Q47: while the second press of a double tap is held, another key, another modifier or a click discards,
    // and the press stays dirty until a full release.
    #[test]
    fn a_key_a_modifier_or_a_click_during_the_second_press_discards() {
        let alt = m(&[ALT]);
        let second = || {
            let mut p = hold(None, alt);
            run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, None, alt, NOTHING)]);
            p
        };
        run(&mut second(), &[(0.25, Some(C), alt, &[Out::Discard]), (0.3, None, alt, NOTHING), (0.4, None, N, NOTHING), (0.5, None, alt, START)]);
        run(&mut second(), &[(0.25, None, m(&[ALT, SUPER]), &[Out::Discard]), (0.3, None, alt, NOTHING), (0.4, None, N, NOTHING), (0.5, None, alt, START)]);
        let mut p = second();
        assert_eq!(p.click(1.5), [Out::Discard]);
        assert!(p.dirty, "⌥ is still held after the click, so it must be let go before it starts anything (trial 6 C502)");
        run(&mut p, &[(1.6, None, N, NOTHING), (1.7, None, alt, START)]);
        let mut p = second();
        assert_eq!(p.process(Some(ESC), alt, 0.25), [Out::Cancel]);
    }

    // AC32 [doubleTapLock_stopsRecordingOnNextTap_modifierOnly, doubleTapLock_stopsRecordingOnNextTap_standard],
    // AC33 [mouseClick_ignoredInDoubleTapLock]
    #[test]
    fn a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, NOTHING), (0.2, None, alt, NOTHING), (0.3, None, N, LOCK)]);
        assert_eq!(p.click(0.6), []);
        run(&mut p, &[(0.7, Some(C), N, NOTHING), (0.8, None, N, NOTHING), (0.9, None, m(&[SUPER]), NOTHING), (0.95, None, N, NOTHING)]);
        assert_eq!(p.state, State::Locked);
        run(&mut p, &[(1.0, None, alt, STOP)]);
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, NOTHING), (0.2, Some(A), cmd, NOTHING), (0.3, None, cmd, LOCK), (1.0, Some(A), cmd, STOP)]);
    }

    // AC34 [doubleTapLock_disabled_staysPressAndHold_standard]
    #[test]
    fn with_the_lock_off_two_taps_are_two_dropped_presses() {
        let cmd = m(&[SUPER]);
        run(&mut unlocked(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, DROP), (0.1, None, N, NOTHING), (0.15, None, cmd, NOTHING), (0.2, Some(A), cmd, START), (0.3, None, cmd, DROP)]);
    }
    // AC35: Q31 (a), two taps
    #[test]
    fn double_tap_only_starts_locked_at_a_quick_second_press() {
        let cmd = m(&[SUPER]);
        let only = || Processor::new(Hotkey { key: Some(A), mods: cmd }, true, true, DEFAULT_MIN_KEY);
        let mut p = only();
        run(&mut p, &[(0.0, Some(A), cmd, NOTHING), (2.0, None, cmd, NOTHING), (2.1, None, N, NOTHING)]);
        let mut p = only();
        run(&mut p, &[
            (0.0, Some(A), cmd, NOTHING), (0.1, None, cmd, NOTHING), (0.2, Some(A), cmd, &[Out::Start, Out::Lock]), (0.3, None, cmd, NOTHING), (0.4, None, N, NOTHING),
        ]);
        assert_eq!(p.state, State::Locked);
        run(&mut p, &[(1.0, Some(A), cmd, &[Out::Stop])]);
        run(&mut only(), &[(0.0, Some(A), cmd, NOTHING), (0.1, None, cmd, NOTHING), (0.4, Some(A), cmd, NOTHING)]);
    }

    // AC36 [doubleTapOnly_ignoredWhenDoubleTapLockDisabled]
    #[test]
    fn double_tap_only_needs_the_lock_and_a_key() {
        let cmd = m(&[SUPER]);
        let mut p = Processor::new(Hotkey { key: Some(A), mods: cmd }, false, true, DEFAULT_MIN_KEY);
        run(&mut p, &[(0.0, Some(A), cmd, START), (0.2, None, cmd, STOP)]);
        let alt = m(&[ALT]);
        let mut p = Processor::new(Hotkey { key: None, mods: alt }, true, true, DEFAULT_MIN_KEY);
        run(&mut p, &[(0.0, None, alt, START), (0.5, None, N, STOP)]);
    }
}
