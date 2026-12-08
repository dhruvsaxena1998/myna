//! Hex's hotkey processor, ported (#505): modifiers with sides, the exact match, and the state machine that turns
//! key events into start, stop, discard, cancel and lock. Pure: the clock is an argument, so no test sleeps.
//! Source: github.com/kitlangton/Hex, `HotKeyProcessor.swift`, `RecordingDecision.swift` and `HotKey.swift`.
//! Myna's own parts (several keys, Tap mode, the meeting key, pause) live in `shortcuts.rs`.

/// The longest gap between two taps that locks (Hex's `doubleTapWindow`).
pub const DOUBLE_TAP: f64 = 0.3;
/// A modifier-only press shorter than this is discarded, whatever the minimum key time.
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
    /// The double-tap lock: recording with nothing held.
    Locked,
}

/// What the processor answers. `Up` is Hex's stop at a release, before its `RecordingDecisionEngine`: `true` when the
/// press lasted the minimum.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Out {
    Start,
    Stop,
    Discard,
    Cancel,
    Lock,
    Up(bool),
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

    /// The shortest press that counts: the minimum key time, and at least 0.3 s for a modifier-only key.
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
        if key == Some(ESC) && self.state != State::Idle {
            self.reset(true);
            return vec![Out::Cancel];
        }
        if self.dirty {
            if key.is_none() && mods.is_empty() {
                self.dirty = false;
            } else {
                return vec![];
            }
        }
        if key == self.hk.key && mods.exactly(self.hk.mods) {
            return self.matching(now);
        }
        if self.chord_is_dirty(key, mods) {
            self.dirty = true;
        }
        self.nonmatching(key, mods, now)
    }

    /// A mouse button went down: discards a modifier-only press in its first moments (⌥-click, ⌘-click).
    pub fn click(&mut self, now: f64) -> Vec<Out> {
        match self.state {
            State::Hold(start) if self.hk.key.is_none() && now - start < self.least() => {
                self.reset(true);
                vec![Out::Discard]
            }
            _ => vec![],
        }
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
            State::Hold(_) => vec![],
            State::Locked => {
                self.reset(false);
                vec![Out::Stop]
            }
        }
    }

    fn nonmatching(&mut self, key: Option<u16>, mods: Mods, now: f64) -> Vec<Out> {
        let State::Hold(start) = self.state else { return vec![] };
        if self.is_release(key, mods) {
            if self.lock && self.last_tap.is_some_and(|t| now - t < DOUBLE_TAP) {
                self.state = State::Locked;
                return vec![Out::Lock];
            }
            self.state = State::Idle;
            self.last_tap = self.lock.then_some(now);
            return vec![Out::Up(now - start >= self.least())];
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
    const STOP: &[Out] = &[Out::Up(true)];
    const SHORT: &[Out] = &[Out::Up(false)];
    const NOTHING: &[Out] = &[];

    // AC1 [pressAndHold_startsRecordingOnHotkey_modifierOnly], AC2 [pressAndHold_stopsRecordingOnHotkeyRelease_modifierOnly,
    // modifierOnlyShortPressIsDiscarded, longPressModifierOnlyProceeds]
    #[test]
    fn a_modifier_only_press_starts_and_its_release_discards_under_the_minimum_and_stops_after() {
        let alt = m(&[ALT]);
        for (at, want) in [(0.1, SHORT), (0.25, SHORT), (0.3, STOP), (0.5, STOP)] {
            run(&mut hold(None, alt), &[(0.0, None, alt, START), (at, None, N, want)]);
        }
    }

    // AC3 [modifierOnly_enforcesMinimumDuration_0_3s, modifierOnly_proceedsWhenAboveMinimumDuration, modifierOnly_respectsUserPreferenceWhenHigher]
    #[test]
    fn the_modifier_only_minimum_is_the_larger_of_0_3_s_and_the_minimum_key_time() {
        let alt = m(&[ALT]);
        let p = |min| Processor::new(Hotkey { key: None, mods: alt }, true, false, min);
        run(&mut p(0.1), &[(0.0, None, alt, START), (0.25, None, N, SHORT)]);
        run(&mut p(0.1), &[(0.0, None, alt, START), (0.35, None, N, STOP)]);
        run(&mut p(0.5), &[(0.0, None, alt, START), (0.4, None, N, SHORT)]);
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
    fn a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time() {
        let cmd = m(&[SUPER]);
        for (at, want) in [(0.1, SHORT), (0.2, STOP), (0.5, STOP)] {
            run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (at, None, cmd, want)]);
        }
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
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, SHORT), (0.2, None, alt, START), (0.3, None, N, &[Out::Lock]), (1.0, Some(ESC), N, &[Out::Cancel])]);
        assert_eq!(hold(None, alt).process(Some(ESC), N, 0.0), [], "nothing to cancel");
    }

    // AC29 [doubleTapLock_startsRecordingOnDoubleTap_modifierOnly, doubleTap_onlyLocksAfterSecondRelease]
    #[test]
    fn two_quick_taps_lock_at_the_second_release() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, SHORT), (0.2, None, alt, START)]);
        assert!(matches!(p.state, State::Hold(_)), "the second press alone does not lock");
        run(&mut p, &[(0.3, None, N, &[Out::Lock])]);
        assert_eq!(p.state, State::Locked);
    }

    // AC30 [doubleTapLock_startsRecordingOnDoubleTap_standard, doubleTapLock_startsRecordingOnDoubleTap_multipleModifiers]
    #[test]
    fn two_quick_taps_of_a_keyed_shortcut_or_a_set_lock() {
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[
            (0.0, Some(A), cmd, START), (0.1, None, cmd, SHORT), (0.1, None, N, NOTHING), (0.15, None, cmd, NOTHING), (0.2, Some(A), cmd, START), (0.3, None, cmd, &[Out::Lock]),
        ]);
        let am = m(&[ALT, SUPER]);
        let alt = m(&[ALT]);
        run(&mut hold(None, am), &[(0.0, None, am, START), (0.1, None, alt, SHORT), (0.12, None, N, NOTHING), (0.15, None, am, START), (0.25, None, alt, &[Out::Lock])]);
    }

    // AC31 [doubleTapLock_ignoresSlowDoubleTap_modifierOnly, doubleTapLock_ignoresSlowDoubleTap_standard, doubleTap_secondTapHeldTooLongBecomesHold]
    #[test]
    fn a_slow_second_tap_or_a_long_second_hold_does_not_lock() {
        let alt = m(&[ALT]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (0.1, None, N, SHORT), (0.4, None, alt, START), (0.5, None, N, SHORT)]);
        run(&mut hold(None, alt), &[(0.0, None, alt, START), (0.1, None, N, SHORT), (0.2, None, alt, START), (2.3, None, N, STOP)]);
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, SHORT), (0.5, Some(A), cmd, START), (0.6, None, cmd, SHORT)]);
    }

    // AC32 [doubleTapLock_stopsRecordingOnNextTap_modifierOnly, doubleTapLock_stopsRecordingOnNextTap_standard],
    // AC33 [mouseClick_ignoredInDoubleTapLock]
    #[test]
    fn a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest() {
        let alt = m(&[ALT]);
        let mut p = hold(None, alt);
        run(&mut p, &[(0.0, None, alt, START), (0.1, None, N, SHORT), (0.2, None, alt, START), (0.3, None, N, &[Out::Lock])]);
        assert_eq!(p.click(0.6), []);
        run(&mut p, &[(0.7, Some(C), N, NOTHING), (0.8, None, N, NOTHING), (0.9, None, m(&[SUPER]), NOTHING), (0.95, None, N, NOTHING)]);
        assert_eq!(p.state, State::Locked);
        run(&mut p, &[(1.0, None, alt, &[Out::Stop])]);
        let cmd = m(&[SUPER]);
        run(&mut hold(Some(A), cmd), &[(0.0, Some(A), cmd, START), (0.1, None, cmd, SHORT), (0.2, Some(A), cmd, START), (0.3, None, cmd, &[Out::Lock]), (1.0, Some(A), cmd, &[Out::Stop])]);
    }

    // AC34 [doubleTapLock_disabled_staysPressAndHold_standard]
    #[test]
    fn with_the_lock_off_two_taps_are_two_presses() {
        let cmd = m(&[SUPER]);
        let mut p = Processor::new(Hotkey { key: Some(A), mods: cmd }, false, false, DEFAULT_MIN_KEY);
        run(&mut p, &[(0.0, Some(A), cmd, START), (0.1, None, cmd, SHORT), (0.1, None, N, NOTHING), (0.15, None, cmd, NOTHING), (0.2, Some(A), cmd, START), (0.3, None, cmd, SHORT)]);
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
