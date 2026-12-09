---
id: 505
title: Modifier-only shortcuts for voice typing, and a clear rule for what can't be a shortcut
issue: https://github.com/dhruvsaxena1998/myna/issues/505
created: 2026-12-08
---

## Summary

Myna handles every [shortcut](context.md#glossary) the way Hex does ([Q22](questions.md)): one [event tap](context.md#glossary) hears Dictate, Dictate with cleanup, the second keys and meeting notes' key, with Hex's rules for other keys and clicks, its double-tap lock, single modifiers, left and right sides, and fn as a modifier.
Myna's own, from the owner's keyboard check: the recorder saves the side of the modifier pressed ([Q43](questions.md)), a press starts the dictation and its sound at once and a quick tap ends silently unless a second tap locks ([Q44](questions.md)), the lock takes hold when the second press is let go ([Q47](questions.md)), Tap mode is gone ([Q45](questions.md)), the quick-tap setting is "Count as a tap under" from 0.1 s to 0.5 s ([Q48](questions.md)), and a sided keycap shows L or R ([Q49](questions.md)).
Myna keeps what Hex lacks: four voice typing keys, meeting notes' key, the clash refusal, and settings an older build can read.
Out: a time limit for a held or a locked dictation, shortcuts in password fields, fn on an external keyboard, a hint about other apps' shortcuts.
Risk tier: **high**.
91 criteria: 79 by test, 7 by reading, 2 by screenshot, 3 by hand on a real keyboard. AC40 is removed with Tap mode.

## Problem

A new user tried to set Control+Option+Command as the Dictate shortcut, and Settings did nothing. macOS's global shortcuts can't hold a shortcut with no key, and the [recorder](context.md#glossary) waited for a key that isn't a modifier.

Round 1 added [modifier-only keys](context.md#glossary) on a second system: the fn tap for modifier sets, beside macOS's global shortcuts for [keyed shortcuts](context.md#glossary). Trial 1 ([trial-1.md](trial-1.md)) proved that the two systems break where they meet:

- C10 and C60: Dictate on ⌃⌥ and Dictate with cleanup on ⌃⌥C both save, and then cleanup never works.
- C11: in Tap mode, Esc with the set held cancels the dictation, and letting go of the set starts a new one.
- C12: a modifier release that the tap misses is never caught up, so a Hold dictation keeps recording.
- C20: an older build that reads a modifier-only first cleanup key beside a keyed second one refuses every voice typing save.
- C1: the check for a modifier named twice has no test that fails without it.
- C61: in onboarding, a recorder error stays on screen after a valid key is recorded.

The owner then ruled: copy Hex's model, with one system and no patches ([Q22](questions.md)). The builder reworks round 1 on that model.

## What changes

How the builder does it: [design.md](design.md). Where a rule is Hex's, the text says "as Hex does". Where Myna keeps its own behaviour, the text says "Myna's own".

1. **One event tap hears every shortcut.** Myna registers nothing with macOS's global shortcuts any more ([Q22](questions.md), [Q26](questions.md)). Three things follow:
   - Settings no longer says "Another app is using that shortcut." Myna can't tell.
   - Every shortcut needs Accessibility, meeting notes' key included. Until it is allowed, no shortcut is heard. The menu bar items still work. Settings shows the Accessibility row on Listen beside Input Monitoring, and on Listen and Meeting notes its reason is "So Myna can hear your shortcut." Write keeps the paste reason. As Hex does ([Q40](questions.md)).
   - A keyed shortcut needs Input Monitoring when macOS asks for it ([Q23](questions.md), item 12).
2. **What can be a shortcut.**
   - A keyed shortcut, as today: `Alt+Space`, `Ctrl+Shift+KeyD`, `F5`. fn can be one of its [modifiers](context.md#glossary) ([Q25](questions.md)).
   - A modifier-only key, for voice typing only: one or more of fn, ⌃, ⌥, ⌘ and ⇧ held with no other key ([Q24](questions.md), [Q5](questions.md)). [Hyper](context.md#glossary) is one of them.
   - Each ⌃, ⌥, ⌘ and ⇧ of a modifier-only key has a [side](context.md#glossary): the side of the key the user pressed in the recorder ([Q43](questions.md)). A stored key with no side, saved before, means either side. fn has no side ([Q25](questions.md)).
3. **A shortcut fires only on an [exact match](context.md#glossary),** as Hex does: its modifiers and no others, and for a modifier-only key no other key. After a press with more keys or modifiers, the shortcut stays [dirty](context.md#glossary): it does nothing until every key and modifier is let go.
4. **How a press starts and ends, every key** ([Q44](questions.md), Myna's own). A press of a voice typing key starts the dictation at once: the pill shows and the start sound plays. How long it is held decides only how it ends:
   - Let go after the [minimum key time](context.md#glossary) (0.2 s unless changed): it stops and pastes.
   - Let go before it, and pressed again less than 0.3 s after that release: the same dictation goes on, with no second start sound, and is [locked](context.md#glossary) when that second press is let go (item 7).
   - Let go before it, with no second press in 0.3 s, or with the double-tap lock off: the dictation is [dropped](context.md#glossary). No sound plays, nothing is pasted, and the pill says "Didn’t hear anything".
   - A dictation that is thrown away, dropped or discarded, plays no sound.
   The minimum key time is the setting "Count as a tap under", from 0.1 s to 0.5 s ([Q48](questions.md)): a press let go sooner is a quick tap. Its description is "A shorter press is a tap: tap twice to lock.", or "A shorter press adds nothing." with the lock off.
5. **Other keys, clicks and modifiers during a press,** as Hex does. Modifier-only key: in the first 0.3 s (or the minimum key time, when that is higher), a click, another key or another modifier [discards](context.md#glossary) the dictation: the pill hides, nothing is pasted, and the keys reach the app in front. So ⌥E still types ´, and the start sound has already played. Later, they are ignored. Keyed shortcut: the key press does not reach the app in front. Another key or another modifier in the first second ends it: a discard before the minimum key time, a stop after it. After one second, they are ignored. In both, letting go of any modifier of the key is letting go of the key. Once another key or modifier was pressed during the hold, the press is dirty, and the dictation stops when every key and modifier is let go. During the 0.3 s after a quick tap, and while the second press of a double tap is held, another key, another modifier or a click discards the dictation too. When that key is part of another of Myna's shortcuts, such as ⌥D for cleanup or ⌥M for meeting notes, that shortcut starts ([Q47](questions.md)).
6. **Esc is read from the tap.** While a dictation records or is starting, Esc with any modifiers cancels it, and the Esc press does not reach the app in front, as Hex does. After the cancel, the shortcut is dirty. With no dictation recording, Myna leaves Esc alone. Myna registers no Esc combination with macOS. [#507](https://github.com/dhruvsaxena1998/myna/issues/507) stays open: ⌥⌘⎋ pressed during a dictation cancels the dictation and is not passed on, with any Dictate key, so Force Quit may open only at the second press ([Q33](questions.md)).
7. **The [double-tap lock](context.md#glossary)**, Hex's gesture with Myna's start ([Q28](questions.md), [Q44](questions.md)). A quick tap and a second press less than 0.3 s after it keep the dictation the first tap started recording, with nothing held. The second press goes on with the same dictation at once, with no sound, and the lock takes hold when that press is let go, as Hex does ([Q47](questions.md)). Another key while the second press is held discards it (item 5). Pressing the same shortcut again stops and pastes. Esc cancels. A locked dictation has no time limit, and the pill keeps its Hold form, as Hex does ([Q30](questions.md)). Voice typing in Settings has three new settings: the lock (on at first), [double-tap only](context.md#glossary) (off at first, for keyed shortcuts), and the minimum key time (0.2 s at first, 0.1 s to 0.5 s). Double-tap only is [Q31](questions.md)'s two taps: one press starts nothing, and a second press less than 0.3 s after the first starts a locked dictation, so it plays one sound.
8. **Tap mode and the Activation setting are gone** ([Q45](questions.md)). Every key works as above, with the double-tap lock for hands-free dictation. A stored `voice_mode` of `tap` is read as this, with the lock on unless the user turned it off. Myna never rewrites or drops that row, since an older build reads it. The menu bar's Start dictation item works as today.
9. **Several keys, Myna's own.** One press runs at a time. While one voice typing key's press is in progress, waits for a second tap, or its dictation is locked, the other voice typing keys do nothing. When Dictate is ⌃⌥ and Dictate with cleanup is ⌃⌥C, pressing C in the first 0.3 s discards the ⌃⌥ press and starts cleanup ([Q20](questions.md)). After 0.3 s, C is ignored like any other key.
10. **Meeting notes' key goes through the same tap** ([Q26](questions.md)). An exact press starts or stops meeting notes, once for each press, and the key press does not reach the app in front. It stays a keyed shortcut: the recorder and the save refuse a modifier-only key ([Q5](questions.md)). They refuse fn in it too, Myna's own: an older build reads meeting notes' key with no check, and would then refuse every meeting notes save ([Q36](questions.md)).
11. **The recorder.** Holding modifiers and letting go of all of them saves every modifier held since the recorder opened, one modifier included, as Hex does. Each is saved with the side of the key pressed: right ⌥ saves `RAlt`, left ⌥ `LAlt` ([Q43](questions.md)). A modifier already held when the recorder opened, whose key press the page never saw, is saved with no side. When both sides of one modifier are pressed, the first one pressed is saved. Modifiers and then a key save a keyed shortcut at the key press, as today, with no sides. Settings shows no side choices. A pick that saves clears an error shown before. A sided keycap shows a small L or R beside its symbol, and the key's full name ("Right Option") on hover ([Q49](questions.md)). Every place that shows a key draws it with one shared keycap component, so the mark shows there too: the shortcut button, the Listen header, onboarding's last step and the pill ([Q51](questions.md)).
12. **Input Monitoring is asked for like the Microphone and Accessibility** ([Q23](questions.md)): a Permissions row, the onboarding step, and the pill. fn and modifier-only keys work without it. The pill says "Needs Input Monitoring" the first time in a run of the app that a keyed voice typing shortcut can't be heard, for the keys it can catch. A key with no modifier (F5) and meeting notes' key send Myna no event without it, so, as Hex does ([Q38](questions.md)), Myna checks the permissions when a page opens and whenever a window comes to the front, and while Input Monitoring isn't allowed, Listen and Meeting notes (with a key) show a warning, "Input Monitoring is required so Myna can hear your shortcut.", with a button that opens System Settings. The Input Monitoring row then says "Switch Myna on in System Settings, then come back.", as the Accessibility row does, and setup's Allow access step names both.
13. **In a password field** fn and modifier-only keys work, and keyed shortcuts and Esc don't ([Q27](questions.md)).
14. **What is stored.** The setting keys of today and the same text for every key an [older build](context.md#glossary) can read. The new forms (one modifier, a set, a side, fn in a set or with a key) are text an older build can't read, and it falls back as today. When one cleanup key is readable by an older build and the other isn't, Myna stores the readable one first ([Q21](questions.md)). The three new settings are new keys. A stored minimum key time outside 0.1 s to 0.5 s is read as the nearest bound, and an unreadable one as 0.2 s. Reading never rewrites the row ([Q48](questions.md)). `voice_mode` is still written with the value it was read with, and nothing in this build changes it.
15. **The menu bar shows no shortcut beside an action whose key it can't show:** a modifier-only key, or a key with fn in it.
16. **A missed event is caught up.** When macOS switches the tap off and Myna switches it back on, Myna reads which modifiers are held now, so a release it missed still stops the dictation.

## Must never happen

Item 1 is of class security. Its failure model comes from [Q23](questions.md) and [Q27](questions.md): the tap must stay correct with Input Monitoring missing, during Secure Input, while paused, with voice typing or meeting notes off, while a quick tap waits for a second, and after lost events. In each of those states it may hear less. It may never keep or swallow more. Without Accessibility there is no tap, and Myna hears nothing. No item is of class data loss.

1. **Myna keeps, logs or sends a key press, or swallows a key that is not a shortcut.** The tap sees every key press. Myna reads a key code only to compare it with the shortcuts, and stops only the key press of a keyed shortcut and Esc during a dictation. Criteria: [AC71](#the-tap), [AC72](#the-tap), [AC73](#the-tap). Questions: [Q22](questions.md), [Q23](questions.md).
2. **A dictation keeps recording after its shortcut is let go, or, once the press is dirty, after every key and modifier is let go.** This holds when the tap misses the release, when the recorder opens, when voice typing is turned off, and when a key or a setting changes. Two exceptions, both in item 4 and 7 of *What changes*: a quick tap keeps recording for at most 0.3 s while it waits for a second press, and a locked dictation records until the next press or Esc. Criteria: [AC74](#the-tap), [AC75](#the-tap), [AC46](#several-keys-pause-and-changes). Question: [Q22](questions.md). Trial 1: C12.
3. **A discarded or dropped press pastes text, plays a sound, or stops the user's keys.** Criteria: [AC2](#hold-mode-a-modifier-only-key), [AC4](#hold-mode-a-modifier-only-key), [AC6](#hold-mode-a-modifier-only-key), [AC48](#no-tap-mode). Questions: [Q22](questions.md), [Q24](questions.md), [Q44](questions.md).
4. **Myna's own paste keystrokes count as key presses for its shortcuts.** After a paste, the next press of a shortcut must work. Criteria: [AC73](#the-tap), [AC84](#on-a-real-keyboard).
5. **A shortcut fires while the recorder listens.** Criteria: [AC44](#several-keys-pause-and-changes), [AC45](#several-keys-pause-and-changes).
6. **After Esc cancels, the same press starts a dictation again.** Criteria: [AC23](#esc), [AC24](#esc), [AC26](#esc). Trial 1: C11.
7. **Two of Myna's own keys break each other.** Criteria: [AC38](#several-keys-pause-and-changes), [AC39](#several-keys-pause-and-changes), [AC40](#several-keys-pause-and-changes), [AC41](#several-keys-pause-and-changes), [AC90](#several-keys-pause-and-changes). Trial 1: C10, C60. Questions: [Q20](questions.md), [Q47](questions.md).
8. **Meeting notes' key becomes a modifier-only key.** Criteria: [AC49](#meeting-notes-key), [AC57](#the-recorder). Question: [Q5](questions.md).
9. **An older build is locked out, or refuses a save because of what this build stored.** One cost is known, and *Out of scope* names it: an unreadable Dictate key beside another key on `Alt+Space`. Criteria: [AC47](#no-tap-mode), [AC49](#meeting-notes-key), [AC64](#what-is-stored), [AC65](#what-is-stored), [AC67](#what-is-stored), [AC69](#what-is-stored). Trial 1: C20. Questions: [Q6](questions.md), [Q21](questions.md), [Q36](questions.md).
10. **fn or a modifier-only key stops working because Input Monitoring is missing.** Criterion: [AC78](#permissions). Question: [Q23](questions.md).
11. **A double tap plays two start sounds.** Criteria: [AC29](#double-tap-lock), [AC37](#double-tap-lock). Question: [Q44](questions.md).

## Acceptance criteria

AC1 to AC49 are tests of the Shortcuts module with a clock the test sets. The module takes one event at a time and answers with [actions](context.md#glossary) and whether the event is [consumed](context.md#glossary). A step is written `time: key, modifiers`, as in Hex's `HotKeyProcessorTests`. `-` means no key, and `none` means no modifiers. A click is written `time: click`, and a moment with no event, when the module checks the time, `time: tick`. Unless a row says otherwise: the lock is on, double-tap only is off, the minimum key time is 0.2 s, and no event is consumed. The Hex test a row mirrors is named in brackets. Where [Q44](questions.md) changed Hex's rule for a short press, the row says so.

### Hold mode, a modifier-only key

Dictate is `Alt` unless the row says otherwise.

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | `0.0: -, ⌥` answers Start without cleanup. With `Alt` as the Dictate with cleanup key, it answers Start with cleanup. [pressAndHold_startsRecordingOnHotkey_modifierOnly] |
| AC2 | [test] | After `0.0: -, ⌥`, the release `-, none` answers Stop at 0.2 and at 0.5. The release at 0.1 answers nothing, and `0.4: tick` then answers Drop. With the lock off, the release at 0.1 answers Drop. [longPressModifierOnlyProceeds; Q44 replaces modifierOnlyShortPressIsDiscarded] |
| AC3 | [test] | With the minimum key time 0.1 s, the release at 0.15 answers Stop. With the minimum key time 0.5 s, the release at 0.4 answers nothing and `0.75: tick` answers Drop. The 0.3 s for another key, a click or another modifier on a modifier-only key stays: with the minimum key time 0.1 s, a click at 0.25 answers Discard. [modifierOnly_enforcesMinimumDuration_0_3s, modifierOnly_respectsUserPreferenceWhenHigher, as Q44 changes them] |
| AC4 | [test] | `0.0: -, ⌥` then `0.1: C, ⌥` answers Discard, and the C press is not consumed. `0.2: -, ⌥` then answers nothing. [pressAndHold_stopsRecordingOnKeyPressAndStaysDirty] |
| AC5 | [test] | `0.0: -, ⌥` Start. `0.1: -, ⌥⌘` Discard. `0.2: -, ⌥` nothing. `0.3: C, ⌥` nothing. `0.4: -, none` nothing. `0.5: -, ⌥` Start. [dirtyState_blocksInputUntilFullRelease] |
| AC6 | [test] | After `0.0: -, ⌥`, `0.25: click` answers Discard and `0.35: click` answers nothing. With the minimum key time 0.5 s, `0.4: click` answers Discard. [mouseClick_discardsQuickModifierOnlyRecording, mouseClick_ignoredAfterThreshold, mouseClick_respectsHigherUserPreference] |
| AC7 | [test] | `0.0: -, ⌥` Start. `2.0: -, ⌥⌘` nothing. `2.1: -, ⌥` nothing. `2.2: -, none` Stop. A key press `0.5: C, ⌥` in place of the ⌘ steps also answers nothing and is not consumed. [pressAndHold_staysDirtyAfterTwoSeconds, pressAndHold_ignoresExtraModifierAfterThreshold_modifierOnly, pressAndHold_doesNotCancelAfterThreshold_modifierOnly] |
| AC8 | [test] | Dictate `Alt+Super`. `0.0: -, ⌥` nothing. `0.05: -, ⌥⌘` Start. `0.55: -, ⌥` Stop: letting go of one modifier of the key is letting go of the key. [pressAndHold_stopsRecordingOnHotkeyRelease_multipleModifiers, multipleModifiers_partialRelease] |
| AC9 | [test] | Dictate `Alt+Super`. After `0.0: -, ⌥⌘`, `0.25: -, ⌥⌘⇧` answers Discard. In another run, `0.5: -, ⌥⌘⇧` answers nothing and the dictation still records. [multipleModifiers_addingExtra_ignoredAfterThreshold] |
| AC10 | [test] | Dictate `Alt+Super`. `0.0: -, ⌥⌘⇧` nothing. `0.1: -, ⌥⌘` nothing. `0.2: -, none` nothing. `0.3: -, ⌥⌘` Start. [multipleModifiers_noBackslideActivation] |
| AC11 | [test] | Dictate `Alt+Super`. `0.0: T, ⌥⌘` nothing. `0.1: -, ⌥⌘` nothing. `0.2: -, none` nothing. `0.3: -, ⌥⌘` Start. `0.7: -, none` Stop. [modifierOnly_doesNotTriggerWithOtherKeys] |
| AC12 | [test] | Dictate `Fn`. `0.00: C, fn` nothing. `0.05: -, none` nothing. `0.20: -, fn` Start. `0.55: -, none` Stop. [modifierOnly_fn_triggersAfterFnPlusKeyThenFullRelease] |
| AC13 | [test] | Dictate `Fn`. `0.00: C, fn` nothing. `0.05: -, fn` nothing. `0.10: -, none` nothing. `0.25: -, fn` Start. `0.60: -, none` Stop. [modifierOnly_fn_doesNotTriggerWhenFnRemainsHeldAfterKeyRelease] |
| AC14 | [test] | Dictate `LAlt`. Left ⌥ alone answers Start. Right ⌥ alone answers nothing. With Dictate `Alt`, each of left ⌥ and right ⌥ alone answers Start. With Dictate `Ctrl+RAlt`, ⌃ with left ⌥ answers nothing and ⌃ with right ⌥ answers Start. |
| AC15 | [test] | Dictate `LAlt`, and left ⌥ held for 0.5 s. Pressing right ⌥ too answers nothing. Letting go of left ⌥ with right ⌥ still held answers nothing, because the press went dirty when right ⌥ was pressed. Letting go of right ⌥ then answers Stop. |

### Hold mode, a keyed shortcut

Dictate is `Super+KeyA` unless the row says otherwise.

| AC | Check | Criterion |
|---|---|---|
| AC16 | [test] | `0.0: A, ⌘` answers Start, and the A press is consumed. An auto-repeat of that key press while it is held answers nothing and is consumed. [pressAndHold_startsRecordingOnHotkey_standard] |
| AC17 | [test] | After `0.0: A, ⌘`, the release `-, ⌘` answers Stop at 0.2 and at 0.5. The release at 0.1 answers nothing, and `0.4: tick` answers Drop. With the lock off, the release at 0.1 answers Drop. With the minimum key time 0.1 s, the release at 0.15 answers Stop. [pressAndHold_stopsRecordingOnHotkeyRelease_standard, printableKey_doesNotEnforceModifierOnlyMinimum]. Hex's `printableKeyShortPressStillProceeds` is not mirrored ([Q22](questions.md), [Q44](questions.md)). |
| AC18 | [test] | Dictate `Alt+KeyU`. `0.0: -, ⌥` nothing. `0.05: U, ⌥` Start. `1.5: U, none` nothing, and the dictation still records. `1.55: -, none` Stop. In another run, letting go of ⌥ at 0.5 with U still down (`0.5: U, none`) answers Stop. [pressAndHold_releasingModifierBeforeKeyStillStops] |
| AC19 | [test] | `0.0: A, ⌘` Start. `0.5: B, ⌘` Stop, and the B press is not consumed. `0.6: A, ⌘` nothing. `0.7: -, none` nothing. `0.8: A, ⌘` Start. In another run, `0.1: B, ⌘` answers Discard. [pressAndHold_cancelsOnOtherKeyPress_standard] |
| AC20 | [test] | `0.0: A, ⌘` Start. `0.5: A, ⌘⇧` Stop. [keyModifier_changingModifiers_cancelsWithin1s] |
| AC21 | [test] | `0.0: A, ⌘` Start. `1.5: B, ⌘` nothing, and the dictation still records. `1.6: -, ⌘` (B and A let go, ⌘ still held) answers nothing, because the press went dirty at B. `1.7: -, none` Stop. [pressAndHold_doesNotCancelAfterThreshold_standard] |
| AC22 | [test] | `0.0: A, ⌘⇧` nothing. `0.1: A, ⌘` nothing. `0.2: -, none` nothing. `0.3: A, ⌘` Start. A click while the key is held answers nothing. With fn held too, `A, ⌘ fn` answers nothing. The `0.1: A, ⌘` press is consumed: as in Hex, a key press of the exact shortcut is consumed when it answers nothing. [pressAndHold_doesNotTriggerOnBackslide_standard, mouseClick_ignoresKeyPlusModifierHotkey] |

### Esc

| AC | Check | Criterion |
|---|---|---|
| AC23 | [test] | Dictate `Super+KeyA`. `0.0: A, ⌘` Start. `0.5: Escape, ⌘` Cancel, and the Esc press is consumed. `0.6: A, ⌘` nothing. `0.7: -, none` nothing. `0.8: A, ⌘` Start. The Esc press answers Cancel and is consumed in the same way when the Dictation session has not yet said that a dictation is recording: a press in progress is enough. [escape_cancelsFromHold, escape_whileHoldingHotkey_doesNotRestart] |
| AC24 | [test] | Dictate `Ctrl+Alt`. `0.0: -, ⌃⌥` Start. `0.5: Escape, ⌃⌥` Cancel, consumed. `0.6: -, ⌥` nothing. `0.7: -, none` nothing. The same holds with Esc at 0.1. |
| AC25 | [test] | A locked dictation (AC29), then `1.0: Escape, none` answers Cancel, consumed. [escape_cancelsFromLock] |
| AC26 | [test] | Dictate `Ctrl+Alt`, driven through the module and the Dictation session with its fake. ⌃⌥ is pressed at 0.0 and starts a dictation. The user presses Esc at 0.5 with ⌃⌥ held and lets go of ⌃⌥ at 0.6. One dictation was recorded, none is recording, and nothing was pasted. Trial 1: C11. |
| AC27 | [test] | With no dictation recording and no press in progress, an Esc press answers nothing and is not consumed. |
| AC28 | [reading] | `esc_keys` and `World::catch_esc` are gone from `session.rs`, and no code registers an Esc combination with macOS. |

### Double-tap lock

| AC | Check | Criterion |
|---|---|---|
| AC29 | [test] | Dictate `Alt`. `0.0: -, ⌥` Start. `0.1: -, none` nothing. `0.2: -, ⌥` nothing, and no Start. `0.3: -, none` Lock, and the dictation still records. Through the Dictation session with its fake, the double tap plays one start sound and records one dictation. [doubleTap_onlyLocksAfterSecondRelease, as Q44 and Q47 change it; Q44 replaces doubleTapLock_startsRecordingOnDoubleTap_modifierOnly] |
| AC30 | [test] | Dictate `Super+KeyA`. `0.0: A, ⌘` Start. `0.1: -, ⌘` nothing. `0.1: -, none` nothing. `0.15: -, ⌘` nothing. `0.2: A, ⌘` nothing, consumed. `0.3: -, ⌘` Lock. With Dictate `Alt+Super`, two taps of ⌥⌘, each let go by ⌘ alone, answer Start and then Lock at the second release. [doubleTapLock_startsRecordingOnDoubleTap_standard, doubleTapLock_startsRecordingOnDoubleTap_multipleModifiers, as Q44 and Q47 change them] |
| AC31 | [test] | Dictate `Alt`. `0.0` press, `0.1` release, `0.4: tick` answers Drop, and a press at 0.45 answers Start. Without the tick, a press at 0.45 answers Drop and then Start, in that order. A second press at 0.2 held until 2.3 locks at its release: the release answers Lock. [doubleTapLock_ignoresSlowDoubleTap_modifierOnly, doubleTapLock_ignoresSlowDoubleTap_standard; Q44 replaces doubleTap_secondTapHeldTooLongBecomesHold] |
| AC32 | [test] | A locked dictation, for `Alt` and for `Super+KeyA`. Pressing the same key again at 1.0 answers Stop. For the keyed shortcut, that key press is consumed. Hex passes this one key press on. Myna consumes it, so ⌘A does not reach the app in front just before the paste. [doubleTapLock_stopsRecordingOnNextTap_modifierOnly, doubleTapLock_stopsRecordingOnNextTap_standard] |
| AC33 | [test] | A locked dictation. A click, another key, another modifier and a press of another voice typing key each answer nothing, and the dictation still records. [mouseClick_ignoredInDoubleTapLock] |
| AC34 | [test] | With the lock off, the two taps of AC30 answer Start, Drop, Start, Drop, and never Lock. [doubleTapLock_disabled_staysPressAndHold_standard] |
| AC35 | [test] | Double-tap only on, Dictate `Super+KeyA`. One press of ⌘A answers nothing and is consumed, however long it is held. A second press of ⌘A less than 0.3 s after the first press answers Start and then Lock. Letting go of that second press answers nothing, and the dictation still records. A third press answers Stop. A second press 0.4 s after the first answers nothing. This is the recommended option of [Q31](questions.md), which is open. |
| AC36 | [test] | Double-tap only on and the lock off: ⌘A held for 0.2 s answers Start and then Stop, as with double-tap only off. Double-tap only on, Dictate `Alt`: ⌥ held for 0.5 s answers Start and then Stop. [doubleTapOnly_ignoredWhenDoubleTapLockDisabled] |
| AC37 | [test] | In the Dictation session, a Lock on a recording dictation changes nothing: the last pill shown is still the Hold form, the trace's mode is `hold`, and one start sound was played. With the menu's time limit set to a few milliseconds, a locked dictation still records after the limit has passed, and stops only at Stop or Cancel. No time limit, as Hex does ([Q30](questions.md)). |

### Several keys, pause and changes

| AC | Check | Criterion |
|---|---|---|
| AC38 | [test] | Dictate `Ctrl+Alt`, Dictate with cleanup `Ctrl+Alt+KeyC`. `0.0: -, ⌃⌥` Start without cleanup. `0.1: C, ⌃⌥` Discard and then Start with cleanup, in that order, and the C press is consumed. Letting go of C at 1.0 answers Stop. Letting go of ⌃⌥ after it answers nothing. Through the Dictation session with its fake: one dictation was transcribed, and it ran with cleanup. Trial 1: C10, C60. |
| AC39 | [test] | The keys of AC38. `0.0: -, ⌃⌥` Start. `0.5: C, ⌃⌥` nothing, and the C press is not consumed. Letting go of C answers nothing. `2.0: -, ⌥` nothing, because the press went dirty at C. `2.1: -, none` Stop. The dictation ran without cleanup. |
| AC40 | removed | It was Tap mode's cleanup case ([Q45](questions.md)). AC38 covers the same keys in the one mode left. |
| AC41 | [test] | Dictate `Ctrl+Alt`, meeting notes' key `Ctrl+Alt+KeyM`. `0.0: -, ⌃⌥` Start. `0.1: M, ⌃⌥` Discard and ToggleMeeting. In another run, `0.5: M, ⌃⌥` answers ToggleMeeting, and the dictation still records. |
| AC90 | [test] | [Q47](questions.md). Dictate `Alt`, Dictate with cleanup `Alt+KeyD`. `0.0: -, ⌥` Start. `0.1: -, none` nothing. `0.2: -, ⌥` nothing. `0.25: D, ⌥` Discard and then Start with cleanup, and the D press is consumed. With meeting notes' key `Alt+KeyM` in place of cleanup, `0.25: M, ⌥` answers Discard and ToggleMeeting, and no locked dictation is left: letting go and pressing ⌥ again answers Start. During the second press, a click and another modifier each answer Discard too. |
| AC42 | [test] | Dictate `Alt+Space`, Dictate with cleanup `Ctrl+KeyD`. With ⌥Space held for 1.5 s and its dictation recording, a press and release of ⌃D answers nothing and is not consumed. Letting go of Space with ⌥ still held then answers nothing, because the press went dirty at ⌃. Letting go of ⌥ answers Stop. Until every key and modifier is let go, ⌃D answers nothing. |
| AC43 | [test] | Voice typing off: no event answers a voice typing action, and no key press is consumed for a voice typing key. Meeting notes off, or meeting notes' key empty: no event answers ToggleMeeting. |
| AC44 | [test] | While the recorder listens (paused), no event answers Start, Toggle or ToggleMeeting, and no event is consumed. Each fn press and each fn release tells the Settings page. |
| AC45 | [test] | The recorder closes while ⌃⌥ is still held, and Dictate is `Ctrl+Alt`. Nothing is answered until every modifier is let go and ⌃⌥ is pressed again. |
| AC46 | [test] | A dictation has recorded for 1 s with its key held. When the recorder opens, when voice typing is turned off, and when a key or a setting is changed, the module answers Stop once, at that moment. A later release of the key answers nothing. The same holds for a locked dictation. A quick tap that waits for a second press, or whose second press is held, answers Discard at that moment. |

### No Tap mode

| AC | Check | Criterion |
|---|---|---|
| AC47 | [test] | With `voice_mode` stored as `tap` and no lock row, `voice::get` returns the lock on, and a save writes `voice_mode` back as `tap`. The module, given that `Voice`, answers Start and Lock for a double tap of `Alt+Space`, and Start and Stop for a press of 0.5 s. No code in `src-tauri/src` but `voice.rs` reads `mode` ([Q45](questions.md)). |
| AC48 | [test] | In the Dictation session with its fake: a Drop ends the dictation with no sound and no paste, and the pill shows "Didn’t hear anything". A Discard ends it with no sound and no paste, and the pill hides. A Stop and a Cancel play the stop sound as today ([Q44](questions.md)). |

### Meeting notes' key

| AC | Check | Criterion |
|---|---|---|
| AC49 | [test] | Meeting notes on, with the key `Ctrl+Alt+KeyM`. The key press `M, ⌃⌥` answers ToggleMeeting and is consumed. Its auto-repeats answer nothing and are consumed. Its release answers nothing. `M, ⌃⌥⇧` answers nothing and is not consumed. `meeting::set` refuses each of `Ctrl+Alt`, `Alt`, `LAlt`, `Fn`, `Fn+KeyM` and `Fn+Alt+KeyM` with "<key> can't be a shortcut." and writes nothing. Every meeting notes' key it accepts parses as a `Shortcut`, so an older build can read it. |

### The recorder

UI tests on the voice typing page, unless the row says otherwise. The fakes for the commands are the ones the UI tests use today.

| AC | Check | Criterion |
|---|---|---|
| AC50 | [test] | Given the Dictate recorder is listening, when the user presses left ⌥ and lets go, then `voice_set` is called once with `key` `LAlt`, and the row shows the keycap ⌥ with a small L. Right ⌥ saves `RAlt` and shows ⌥ with a small R. Hovering the key shows its full name, such as "Right Option" ([Q49](questions.md)). This holds for each of ⌃, ⌥, ⇧ and ⌘ on each side ([Q43](questions.md)). |
| AC91 | [test] | [Q51](questions.md). With Dictate `RAlt`, the same keycap, ⌥ with a small R, shows in the Listen header ("Hold ⌥ R"), in the last step of onboarding ("hold ⌥ R and talk") and on the listening pill ("Release ⌥ R to paste"). One shared keycap component draws every one of these and the shortcut button. A key with no side, such as `Alt`, shows no mark anywhere. |
| AC92 | [test] | [Q53](questions.md). With Dictate `LCtrl+LAlt+LSuper+LShift` and Settings at its minimum width (640px), the Listen header's value wraps to a second line rather than cut a keycap: all four keycaps and their L marks show whole, inside the toolbar. When it fits, it stays on one line. |
| AC51 | [test] | Given the recorder is listening, when the user holds left ⌃ ⌥ ⌘ ⇧ and lets go of all four, then the key saved is `LCtrl+LAlt+LSuper+LShift`. Pressing the four in the opposite order saves the same string. |
| AC52 | [test] | Given the recorder is listening, when the user presses ⌃, presses ⌥, lets go of ⌃, presses ⇧ and lets go of both, then nothing is saved before the last release, and the key saved is `LCtrl+LAlt+LShift`: every modifier held since the recorder opened. With left ⌥ and then right ⌥ held, the key saved is `LAlt`. |
| AC53 | [test] | Given the recorder is listening and ⌃ ⌥ are held, when the user presses D, then the key saved is `Ctrl+Alt+KeyD`, at the key press. Letting go of the modifiers saves nothing more. A typing key alone still shows "Add ⌘, ⌥ or ⌃, so the key still types normally." |
| AC54 | [test] | Given the recorder is listening and ⌃ ⌥ are held, when the user presses Esc and lets go of the modifiers, then nothing is saved and the old key stays. |
| AC55 | [test] | Given the recorder is listening, when the backend says fn went down, the user presses and lets go of left ⌃, and the backend says fn went up, then the key saved is `Fn+LCtrl`. fn down and up alone save `Fn`, as today. fn down, then ⌥D, saves `Fn+Alt+KeyD`. |
| AC56 | [test] | The second key of Dictate, the Dictate with cleanup key and its second key each take a modifier-only key in the same way: the save carries it in `key2`, `clean` and `clean2`. |
| AC57 | [test] | Given the meeting notes recorder is listening, when the user holds ⌃ ⌥ and lets go, then the error line shows "Modifiers alone can’t start meeting notes. Add another key with them.", `meeting_set` is not called, the old key stays, and `voice_pause` is called with `paused: false`. One modifier alone pressed and let go shows no error, and the recorder still listens ([Q18](questions.md)). fn alone shows today's text. A key pressed with fn down (fn, then ⌥M) is refused by `meeting_set`, the error line shows its text, and the old key stays. |
| AC58 | [test] | Settings shows no side choice for any key ([Q43](questions.md)). A row whose key is stored as `Ctrl+Alt`, with no side, shows the keycaps ⌃ ⌥ and keeps that key until the user records another. |
| AC59 | [test] | A screen reader hears the key by its names: `Ctrl+Alt+Super+Shift` is "Control Option Command Shift", `Ctrl+LAlt` is "Control Left Option", and `Fn+Ctrl` is "fn Control". |
| AC60 | [test] | On `/onboarding`, at the shortcut step: given the recorder shows an error after a refused pick (the A key alone), when the user holds left ⌃ ⌥ and lets go, then `voice_set` is called with `LCtrl+LAlt` and the error line is empty. Trial 1: C61. |
| AC61 | [reading] | The onboarding page builds its recorder as the voice typing page does: it takes a modifier-only key and passes key-up to the recorder ([Q17](questions.md)). |
| AC62 | [test] | Voice typing in Settings shows the switch "Double-tap to lock", the switch "Double-tap only" and the minimum key time, and no Activation setting ([Q45](questions.md)). The minimum key time is labelled "Count as a tap under", offers 0.1 s to 0.5 s only, and is described "A shorter press is a tap: tap twice to lock.", or "A shorter press adds nothing." with the lock off ([Q48](questions.md)). Turning the lock off, with double-tap only on before, calls `voice_set` with the lock off and double-tap only off, and the "Double-tap only" switch can't be turned on. |

### What is stored

| AC | Check | Criterion |
|---|---|---|
| AC63 | [test] | `voice::set` accepts each of the 31 sets of one or more of `Fn`, `Ctrl`, `Alt`, `Super` and `Shift`, in each of `key`, `key2`, `clean` and `clean2`, and `voice::get` then returns the same string in the same field. It also accepts `LAlt`, `RAlt`, `Ctrl+RShift`, `Fn+LSuper`, `Fn+KeyD` and `Fn+Alt+KeyD`. A modifier-only key written in another order (`Alt+Ctrl`) is accepted too. |
| AC64 | [test] | Every key an older build could store is still accepted: `Fn`, `Alt+Space`, `Ctrl+Shift+KeyD`, `Cmd+Shift+D`, `Alt+D`, `F5`, `PageDown` and `End` each save and load unchanged. The voice typing and meeting notes tests of today that save and read keyed shortcuts pass with no change to their keys. |
| AC65 | [test] | Each new form fails the older build's check: `Alt`, `Ctrl+Alt`, `Ctrl+Alt+Super+Shift`, `LAlt`, `Ctrl+RShift`, `Fn+Ctrl`, `Fn+KeyD` and `Fn+Alt+KeyD` each fail to parse as a `Shortcut`, and none is the string `Fn`. |
| AC66 | [test] | `voice::set` refuses each of these with "<key> can't be a shortcut." and writes nothing: `Ctrl+Ctrl`, `Ctrl+Ctrl+Alt`, `Fn+Fn`, `Alt+LAlt`, `LAlt+RAlt`, `Ctrl+`, `Hyper`, and `KeyD+Fn`. The test of the function that reads a modifier-only key holds the same list. With the check for a modifier named twice deleted, at least one of the two tests fails. Trial 1: C1. |
| AC67 | [test] | A save with `clean` `Ctrl+Alt` and `clean2` `Alt+KeyC` stores `voice_key_clean` = `Alt+KeyC` and `voice_key_clean_2` = `Ctrl+Alt`, and `voice::get` returns them in that order. The stored rows, read with the older build's check (a key is kept when it is `Fn` or parses as a `Shortcut`), give a first cleanup key and no second one. A save with two readable cleanup keys, or with two unreadable ones, keeps their order. Trial 1: C20. Question: [Q21](questions.md). |
| AC68 | [test] | The three new settings are stored under `voice_min_key_ms`, `voice_double_tap_lock` and `voice_double_tap_only`. With the rows missing or unreadable, `voice::get` returns 200, on and off. A stored minimum key time below 100 reads as 100 and one above 500 reads as 500, and the row keeps what was stored ([Q48](questions.md)). A `Voice` in JSON without the three fields loads with those values. `voice::set` refuses a minimum key time below 100 or above 500 and stores double-tap only as off when the lock is off. |
| AC69 | [reading] | The diff adds no migration and touches no line of `storage.rs`. It renames and removes no setting key. `voice_mode` still holds `hold` or `tap`. No type that is saved gains `deny_unknown_fields`. |
| AC70 | [test] | A save that gives two actions one key is refused with today's text. `Alt+Ctrl` beside `Ctrl+Alt` is refused. `Alt` beside `LAlt` is refused, because one press matches both. `LAlt` beside `RAlt` is not refused. `Ctrl+Alt` beside `Ctrl+Alt+Super` is not refused ([Q11](questions.md)). `Ctrl+Alt` beside `Ctrl+Alt+KeyC` is not refused ([Q20](questions.md)). A clash that the stored settings had before the save is still not refused. |

### The tap

| AC | Check | Criterion |
|---|---|---|
| AC71 | [test] | A property test of the Shortcuts module. Over random sequences of key presses, key releases, modifier changes, clicks, ticks, catch-up events (AC74) and times, with random keys set, in each state (the lock on, the lock off, paused, voice typing off, meeting notes off, and with every key press and key release left out, as when Input Monitoring is missing or Secure Input is on): an event is consumed only when it is the key press, or an auto-repeat, of a keyed shortcut that is on with exactly its modifiers held, or an Esc press while a dictation records or a press is in progress. A modifier change, a click, a key release and a catch-up event are never consumed. |
| AC72 | [reading] | The tap's callback and the Shortcuts module write no key code and no event to a log, a file, the database or a webview. The actions the module answers carry no key code. The one thing kept about a key press between events is the state of each shortcut. |
| AC73 | [test] | The function that turns a tap event into the module's event gives nothing for an event that Myna posted itself, and the tap passes that event on unchanged. For an arrow key or a function key pressed without fn, the modifiers it gives have no fn. Caps Lock is never one of the modifiers. |
| AC74 | [test] | The tap's callback body is a function a test can call. Given `Ctrl+Alt` as Dictate, a modifier change to ⌃⌥ that answered Start, and a release that never arrives: when the callback gets "tap disabled by timeout" and the modifiers held now are none, it switches the tap on again and the module answers Stop or Discard. The same holds for "tap disabled by user input", and for a keyed shortcut whose key release never arrived. With Dictate `Super+KeyA`, ⌘ and A both still held when the tap comes back, and macOS saying the A key is down, the module answers nothing and the dictation still records. Trial 1: C12. |
| AC75 | [reading] | A check that runs at least once a second switches the tap on again when macOS switched it off with no message. Myna makes the tap again after the Mac wakes and after its login session becomes active. After each, Myna reads the modifiers held now, as in AC74. This is Hex's `KeyEventMonitorClient`. |
| AC76 | [reading] | The app makes one event tap. It lists key down, key up, modifier changes and the three mouse-button presses. No call to `global_shortcut()` is left in `src-tauri/src`, and the plugin is not started. |
| AC77 | [test] | `menu_key` gives none for `Ctrl+Alt`, `Alt`, `LAlt`, `Fn` and `Fn+KeyD`, and `Alt+Space` for `Alt+Space`. |

### Permissions

| AC | Check | Criterion |
|---|---|---|
| AC78 | [test] | With Input Monitoring not allowed, Dictate `Fn` and its second key `Ctrl+Alt` answer Start and Stop as in AC2 and AC12. The module never reads the permission to decide what a modifier-only key does. |
| AC79 | [test] | Input Monitoring counts as allowed when macOS says it is, or when a key press has reached the tap in this run of the app. Otherwise it counts as not allowed. `permissions_state` returns this as `input`. |
| AC80 | [test] | Given Input Monitoring is not allowed and Dictate is `Alt+Space`: when ⌥ is pressed and let go with no key press seen, the module answers NeedsInput once. A second such press in the same run answers nothing. With Input Monitoring allowed, it never answers NeedsInput. In the Dictation session, NeedsInput shows the pill's error "Needs Input Monitoring" with the hint "Allow it in Settings › Voice typing". |
| AC81 | [test] | Given `permissions_state` returns `input: false`: Voice typing in Settings shows a row "Input Monitoring" that says "Switch Myna on in System Settings, then come back." with no button of its own: the warning under it (AC88) has the one button that calls `permission_ask` with `input`, as in Hex ([Q41](questions.md)). Meeting notes in Settings shows the rows "Accessibility" and "Input Monitoring" while meeting notes is on with a key set. Onboarding's Allow access step shows both rows when voice typing or meeting notes is chosen, and its lead names Accessibility and Input Monitoring; with no warning there, its Input Monitoring row keeps its button. With `input: true`, the row says Allowed and "So Myna can hear a shortcut that has a key in it." |
| AC88 | [test] | Given `permissions_state` returns `input: false`, with Dictate `F5`: Listen shows "Input Monitoring is required so Myna can hear your shortcut." with a button "Open Input Monitoring Settings" that calls `permission_ask` with `input`. Meeting notes with a key shows it too. With `input: true` it doesn't show. [Q38](questions.md). |
| AC89 | [test] | Listen shows an Accessibility row beside Microphone and Input Monitoring. Not allowed, it says "Switch Myna on in System Settings, then come back." with a button. Allowed, it says "So Myna can hear your shortcut." Meeting notes' Accessibility row, with a key, says the same. [Q40](questions.md). |
| AC82 | [screenshot] | Voice typing in Settings with Dictate `LCtrl+RAlt` and Input Monitoring not allowed: the keycaps ⌃ with a small L and ⌥ with a small R, in the shortcut button and in the Listen header, the three settings, no Activation setting and no side choices, and the Input Monitoring row. Light and dark. |
| AC83 | [screenshot] | The pill's error "Needs Input Monitoring". Light and dark. |

### On a real keyboard

By hand, in the real app, because no test run has a keyboard, Accessibility or Input Monitoring. Evidence writes each row as a checklist for the owner.

| AC | Check | Criterion |
|---|---|---|
| AC84 | [screenshot] | With Dictate on right ⌥ alone: a press plays the start sound at once. A quick tap ends with no second sound and the pill says "Didn’t hear anything". ⌥ with a click and ⌥ with a letter work in the app in front (⌥E types ´). Holding ⌥ for a second and letting go pastes the words. Three dictations in a row each start on the first press, with the paste by clipboard and by typing. Two quick taps lock with one start sound, and a third press stops. Esc cancels while ⌥ is held, and letting go starts nothing. |
| AC85 | [screenshot] | With Dictate on ⌥Space and meeting notes on ⌃⌥M: each works from another app, the Space and the M don't reach that app, and other typing does. With Dictate on ⌥⌘, pressing ⌥⌘⎋ during a dictation cancels it, and the owner notes whether Force Quit opens at that press, and that it opens at a second ⌥⌘⎋ ([#507](https://github.com/dhruvsaxena1998/myna/issues/507)). Recording right ⌥ saves it, and then left ⌥ starts nothing. Settings has no Activation setting. |
| AC86 | [screenshot] | With Accessibility allowed and Input Monitoring not allowed: the owner notes whether ⌥Space still works on this macOS ([Q23](questions.md)). When it doesn't, fn and ⌃⌥ still dictate, holding ⌥ and letting go shows "Needs Input Monitoring" on the pill once, and allowing it in System Settings makes ⌥Space work with no restart. In a password field, ⌃⌥ dictates and ⌥Space doesn't ([Q27](questions.md)). |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC87 | [reading] | `README.md`, `GLOSSARY.md` (*Shortcut*) and the three wiki pages of [context.md](context.md#wiki-pages) say what this job changes, in the same commit as the code. The Dictation page's decision about the event tap is rewritten for one tap that hears every shortcut. |

## Out of scope

- A time limit for a dictation that is held, or for a locked one ([Q30](questions.md)). Trial 1 showed a held one has none (C12). The job catches up missed releases instead (AC74, AC75). Known cost, as in Hex: a lock the user forgot records until the shortcut or Esc is pressed.
- Passing ⌥⌘⎋ on to macOS during a dictation ([#507](https://github.com/dhruvsaxena1998/myna/issues/507), [Q33](questions.md)). Known cost of copying Hex: Esc with any modifiers cancels and is consumed, so the first ⌥⌘⎋ cancels the dictation and the second one opens Force Quit.
- Esc for a dictation that is being written. Hex cancels there too. Myna has no cancel for that step today, and this job changes shortcuts only.
- Shortcuts in a password field beyond what the tap hears there ([Q27](questions.md)). Known cost: keyed shortcuts and Esc do nothing during Secure Input.
- Telling the user that another app uses the same shortcut. Known cost of [Q22](questions.md): the refusal "Another app is using that shortcut" goes.
- A modifier-only key for meeting notes ([Q5](questions.md)), and fn in meeting notes' key ([Q36](questions.md)).
- Sides for the modifiers of a keyed shortcut. Hex has none.
- Choosing a side, or either side, in Settings ([Q43](questions.md)). The recorder saves the side pressed, and the user records again to change it. A key stored with no side keeps meaning either side.
- Silencing the start sound of a press that another key, a click or another modifier interrupts ([Q44](questions.md)). It has played by then: ⌥E plays the start sound and types ´.
- Tap mode ([Q45](questions.md)). The menu bar's Start dictation item keeps its own toggle and its 5-minute limit.
- fn on an external keyboard ([Q7](questions.md)).
- A hint about combinations other apps use ([Q13](questions.md)).
- Any rule for one modifier-only key inside another ([Q11](questions.md)).
- The issue's wider rule for which keyed shortcuts are refused. Today's rule stays.
- Making an older build read the new forms ([Q6](questions.md)). Known cost: an older build reads an unreadable Dictate key as `Alt+Space` and an unreadable second or cleanup key as none, and its next voice typing save writes that back. When another of Myna's keys is `Alt+Space` by then, the older build can't take its voice typing keys, and it refuses voice typing saves with "Another app is using that shortcut" until one of the two keys is changed in that build. Trial 1 accepted this cost when it was named here (L4).
- A sound for cancel that differs from the stop sound. Myna's cancel plays what it plays today.
- A message when a shortcut is pressed with Accessibility missing. Known cost of [Q22](questions.md): the tap can't hear the press. The Accessibility rows on Listen and Meeting notes ([Q40](questions.md)) and onboarding ask, and the menu bar item still shows "Needs Accessibility".

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Stored data (high) | The four voice typing keys gain new forms, three setting keys are added, `Voice` gains three fields, and the save reorders the two cleanup keys. |
| Concurrency (high) | The tap's callback now decides inside the callback whether to stop an event, under the Shortcuts module's lock. The Dictation session's start, stop, cancel and Esc handling change, and it shares "a dictation is recording" with the callback as a flag. |
| Permissions & signing (high) | `permissions.rs` gains Input Monitoring: its state and its request. |
| IPC (medium) | `permissions_state` returns one more field, `permission_ask` takes one more kind, `voice_get` and `voice_set` carry three more fields, and the `voice-fn` event carries fn down or up. |
| Shared frontend state (medium) | `src/lib/recorder.svelte.ts` and `src/lib/shortcut.ts` serve Settings and onboarding. |

The diff touches `.svelte` files, so **ui** and **ux** join the panel. The *Permissions & signing* row matched, so security hunts that row too.
