---
id: 505
title: Modifier-only shortcuts for voice typing, and a clear rule for what can't be a shortcut
issue: https://github.com/dhruvsaxena1998/myna/issues/505
created: 2026-12-08
---

## Summary

A voice typing [shortcut](context.md#glossary) can be two or more [modifiers](context.md#glossary) held alone, [Hyper](context.md#glossary) (⌃⌥⌘⇧) included.
Everything else stays as it is: no hold threshold, no cancel on other keys, no new permission, no hints, no change to fn, and the meeting notes key still refuses such a key ([Q14](questions.md)).
Risk tier: **high**.
36 criteria: 29 by test, 5 by reading, 1 by screenshot, 1 by hand on a real keyboard.

## Problem

A new user tried to set Control+Option+Command as the Dictate shortcut, and Settings did nothing.
There are two causes:

- The [recorder](context.md#glossary) waits for a key that isn't a modifier (`fromKey` in `src/lib/shortcut.ts` returns nothing while only modifiers are down), so it never saves a [modifier-only key](context.md#glossary).
- macOS's global shortcuts can't hold a shortcut with no key, and `voice.rs` accepts only fn or a key those shortcuts can parse.

## What changes

How the builder does it: [design.md](design.md).

1. **The recorder takes a modifier-only key.** In Settings (Dictate, Dictate with cleanup and the second key of each) and in onboarding, the user holds two or more of ⌃ ⌥ ⇧ ⌘ and lets go. When the last modifier is let go, the recorder saves the [largest set](context.md#glossary) that was held. The row shows it as keycaps, for example ⌃ ⌥ ⌘ ⇧ ([Q10](questions.md)).
2. **One modifier alone is refused.** The recorder shows an error and keeps listening ([Q1](questions.md), [Q10](questions.md)).
3. **A [keyed shortcut](context.md#glossary) is recorded as today.** Modifiers and then a key (⌃⌥D) save at the key press.
4. **Hold mode.** A dictation starts when the [exact set](context.md#glossary) is held. It stops when the set is no longer the exact set: one of its modifiers is let go, or one more modifier is pressed ([Q2](questions.md), [Q4](questions.md)). Esc pressed while the set is held drops the dictation, as it does while a keyed shortcut is held ([Q16](questions.md)).
5. **Tap mode.** Holding the exact set and letting go starts a dictation, and doing it again stops it, as a keyed shortcut does today ([Q3](questions.md)).
6. **Left and right are the same.** Left ⌥ and right ⌥ are both ⌥ ([Q8](questions.md)).
7. **The key is stored where shortcuts are stored today,** in the same form: `Ctrl+Alt+Super+Shift` ([Q6](questions.md)).
8. **While the recorder listens, no modifier-only key starts a dictation,** as fn doesn't today.
9. **The menu bar shows no shortcut beside an action whose key is modifier-only,** as it shows none for fn.
10. **The meeting notes recorder refuses a modifier-only key,** with an error, as it refuses fn ([Q5](questions.md)). One modifier alone does nothing there, as today ([Q18](questions.md)).

## Must never happen

None of these is of class security or data loss, so the spec has no fault matrix. Item 3 has a test over every sequence of modifier changes.

1. **The meeting notes key becomes a modifier-only key.** The recorder refuses it and so does the save. Criteria: [AC12](#meeting-notes), [AC13](#meeting-notes). Question: [Q5](questions.md).
2. **A modifier-only key starts a dictation while the recorder listens.** Criteria: [AC26](#when-a-modifier-only-key-fires), [AC27](#when-a-modifier-only-key-fires).
3. **A dictation in Hold mode keeps recording after the set is let go.** Each start that is sent gets its stop at the next modifier change that leaves the set, even when a modifier change was missed, the recorder opened, or the key was removed in between. Criteria: [AC20](#when-a-modifier-only-key-fires), [AC24](#when-a-modifier-only-key-fires), [AC25](#when-a-modifier-only-key-fires). Questions: [Q2](questions.md), [Q4](questions.md).
4. **Myna watches key presses, or asks for a new permission.** The [tap](context.md#glossary) sees modifier changes only, and Accessibility stays the only permission. Criterion: [AC31](#the-tap-and-the-menu-bar). Question: [Q12](questions.md).
5. **An older build is locked out or loses a setting it can read.** The job adds no setting key and changes no stored name. An older build that can't read a modifier-only key falls back as it does today for any key it can't read. Criteria: [AC17](#what-is-stored), [AC18](#what-is-stored). Question: [Q6](questions.md).
6. **fn or a keyed shortcut works differently.** Criteria: [AC5](#the-recorder), [AC28](#when-a-modifier-only-key-fires), [AC32](#the-tap-and-the-menu-bar). Question: [Q14](questions.md).

## Acceptance criteria

The error texts in AC4 and AC12 are the recommended option of [Q15](questions.md), which is open and not blocking.

### The recorder

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | Given the Dictate recorder is listening, when the user presses ⌃, presses ⌥, lets go of ⌥ and lets go of ⌃, then `voice_set` is called once with `key` `Ctrl+Alt`, and the row shows the keycaps ⌃ ⌥. |
| AC2 | [test] | Given the Dictate recorder is listening, when the user holds ⌃ ⌥ ⌘ ⇧ and lets go of all four, then the key saved is `Ctrl+Alt+Super+Shift`. Pressing the four modifiers in the opposite order saves the same string. |
| AC3 | [test] | Given the recorder is listening and ⌃ ⌥ ⌘ are held, when the user lets go of ⌘ and then of ⌥, nothing is saved yet. When the user lets go of ⌃, the key saved is `Ctrl+Alt+Super`: the largest set that was held, and not the set held last. |
| AC4 | [test] | Given the recorder is listening, when the user presses one modifier and lets go, then the error line shows "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key.", nothing is saved, and the recorder still listens: a pick made next is saved. This holds for each of ⌃, ⌥, ⇧ and ⌘. |
| AC5 | [test] | Given the recorder is listening, when the user holds ⌃ ⌥ and presses D, then the key saved is `Ctrl+Alt+KeyD`, at the key press, as today. Letting go of the modifiers after it saves nothing more. |
| AC6 | [test] | Given the recorder is listening and ⌃ ⌥ are held, when the user presses Esc and then lets go of the modifiers, then nothing is saved and the old key stays. |
| AC7 | [test] | The second key of Dictate, the Dictate with cleanup key and its second key each take a modifier-only key in the same way: the save carries it in `key2`, `clean` and `clean2`. |
| AC8 | [reading] | The onboarding page builds its recorder with `mods: true` and passes key-up to it, as the voice typing page of AC1 does. Onboarding has no UI test today, and the job adds none ([Q17](questions.md)). |
| AC9 | [test] | A screen reader hears a modifier-only key by its names: the label of a row whose key is `Ctrl+Alt+Super+Shift` says "Control Option Command Shift". |
| AC10 | [test] | While the recorder listens for a modifier-only key, `voice_pause` is called once, with `paused: true`, when it opens. After the pick it is not called again: `voice_set` brings the shortcuts back, as after any pick today. |
| AC11 | [screenshot] | Voice typing in Settings with `Ctrl+Alt+Super+Shift` as the Dictate key: the row shows ⌃ ⌥ ⌘ ⇧. Light and dark. |

### Meeting notes

| AC | Check | Criterion |
|---|---|---|
| AC12 | [test] | Given the meeting notes recorder is listening, when the user holds ⌃ ⌥ and lets go, then the error line shows "Modifiers alone can’t start meeting notes. Add another key with them.", `meeting_set` is not called, the old key stays, and `voice_pause` is called with `paused: false`. When the user presses one modifier and lets go instead, no error shows and the recorder still listens, as today ([Q18](questions.md)). |
| AC13 | [test] | `meeting::set` with the key `Ctrl+Alt` returns the error "Ctrl+Alt can't be a shortcut." and writes nothing. |

### What is stored

| AC | Check | Criterion |
|---|---|---|
| AC14 | [test] | `voice::set` accepts each of the 11 sets of two or more of `Ctrl`, `Alt`, `Shift` and `Super`, in each of the four keys (`key`, `key2`, `clean`, `clean2`), and `voice::get` then returns the same string. |
| AC15 | [test] | `voice::set` refuses each of these with "<key> can't be a shortcut." and writes nothing: one modifier alone (`Ctrl`, `Alt`, `Shift`, `Super`), a modifier named twice (`Ctrl+Ctrl`), and fn with a modifier (`Fn+Ctrl`). |
| AC16 | [test] | Given a stored `voice_key` that is one modifier alone, `voice::get` returns the default `Alt+Space`, as it does today for any key it can't read. |
| AC17 | [reading] | The diff adds no key to the `setting` table, adds no migration and changes no field of `Voice`. A modifier-only key is a value of `voice_key`, `voice_key_2`, `voice_key_clean` or `voice_key_clean_2`. |
| AC18 | [reading] | `valid` in `voice.rs` still accepts every string it accepts today: `Fn` and every string that `Shortcut` parses. |
| AC19 | [test] | A save that gives two voice typing actions the same set is refused with today's text, for example "Control Option is already the Dictate shortcut. Pick another key." The same set written in another order (`Alt+Ctrl`) is refused too. Two different sets (`Ctrl+Alt` and `Ctrl+Alt+Super`) are not refused ([Q11](questions.md)). |

### When a modifier-only key fires

These are tests of the Shortcuts module with its fake registrar. "The held set" is what the tap reports.

| AC | Check | Criterion |
|---|---|---|
| AC20 | [test] | Given voice typing is on with Dictate on `Ctrl+Alt`, when the held set becomes exactly ⌃ ⌥, the module answers Dictate, pressed, without cleanup. When one of the two is let go, it answers Dictate, released. This holds for each of the two modifiers. |
| AC21 | [test] | With `Ctrl+Alt` as the Dictate with cleanup key, the same two answers carry cleanup. |
| AC22 | [test] | Given Dictate on `Ctrl+Alt`: a held set that is a part of the key's set (⌃ alone) answers nothing. A larger set reached without passing the exact set (⌃ ⌘, then ⌃ ⌥ ⌘) answers nothing. |
| AC23 | [test] | Given Dictate on `Ctrl+Alt` and the exact set held, when ⌘ is pressed too, the module answers Dictate, released. When ⌘ is let go and the set is ⌃ ⌥ again, it answers Dictate, pressed. |
| AC24 | [test] | For Dictate on `Ctrl+Alt`, over every sequence of up to four held sets (each any of the 16 sets of ⌃ ⌥ ⇧ ⌘, a set repeated included): the answers alternate pressed and released, the first is pressed, and after each step the last answer is pressed when the held set is exactly ⌃ ⌥, and otherwise there is no answer yet or the last one is released. |
| AC25 | [test] | Given the exact set is held and pressed was answered, when the recorder opens (pause), voice typing is turned off, or the key is changed, the next held set that is not the exact set still answers Dictate, released, once. |
| AC26 | [test] | Given the recorder is listening (paused), a held set that becomes exactly a voice typing key's set answers nothing, and nothing is sent to the Settings page. fn let go while paused still tells the Settings page, as today. |
| AC27 | [test] | Given the recorder closes (unpause) while the exact set is still held, the module answers nothing until the set is left and held again. |
| AC28 | [test] | Given Dictate on `Fn` and its second key on `Ctrl+Alt`, fn down and up answer Dictate pressed and released as today, and the set ⌃ ⌥ answers them too. Given voice typing is off, a held set answers nothing. |
| AC29 | [test] | The answers are the same in Hold mode and in Tap mode: the module does not read the mode, as for a keyed shortcut. The Dictation session's `key` is unchanged, so in Tap mode the released answer starts or stops the dictation, as today. |
| AC36 | [test] | `esc_keys` in `session.rs`, for a `Voice` whose Dictate key is `Ctrl+Alt`, gives `Ctrl+Alt+Escape` and `Escape`, and not `Ctrl+Escape`: Esc is caught with the whole set held. Its rows of today (`Alt+Space` gives `Alt+Escape`, `Fn` gives `Escape` alone) still pass unchanged ([Q16](questions.md)). |

### The tap and the menu bar

| AC | Check | Criterion |
|---|---|---|
| AC30 | [test] | Given voice typing is on with Dictate on `Ctrl+Alt+Super+Shift` and its second key on `Alt+KeyD`, the module registers `Alt+KeyD` with macOS, never registers the modifier-only key, and starts the tap. |
| AC31 | [reading] | There is one event tap, it lists `FlagsChanged` only, and it returns every event unchanged. The diff touches none of `Info.plist`, `Entitlements.plist`, `capabilities/` and `permissions.rs`. |
| AC32 | [test] | The function that reads the tap's flags gives the set {⌃, ⌥} for flags with Control, Alternate, Caps Lock and fn: Caps Lock and fn are not part of a set ([Q9](questions.md)). The fn test of today (`only_fn_changing_counts`) still passes unchanged. |
| AC33 | [test] | `menu_key` gives none for `Ctrl+Alt`, none for `Fn`, and `Alt+Space` for `Alt+Space`. |

### On a real keyboard

| AC | Check | Criterion |
|---|---|---|
| AC34 | [screenshot] | By hand, in the real app, because no test run has a keyboard or Accessibility. Evidence writes it as a manual checklist for the owner. With ⌃ ⌥ ⌘ ⇧ as the Dictate key: in Hold mode, holding the four keys shows the pill, and letting go of any one pastes the words. In Tap mode, holding and letting go starts it, and doing it again stops it. With the recorder open in Settings, holding the set starts nothing. A key from Hyper remapping software (Karabiner or the like), if the owner has one, behaves the same. |

### Docs

| AC | Check | Criterion |
|---|---|---|
| AC35 | [reading] | `README.md` and `docs/wiki/product/stories/04-dictation.md` say that two or more modifiers held alone can be a voice typing shortcut, in the same commit as the code. |

## Out of scope

- A hold threshold, and a cancel when another key is pressed ([Q2](questions.md)). Known cost, accepted: holding the set for another app's shortcut (⌃⌥⌘← in a window manager) starts a dictation too.
- One modifier alone as a shortcut ([Q1](questions.md)).
- A modifier-only key for meeting notes ([Q5](questions.md)).
- fn on an external keyboard, and fn as one modifier of a set ([Q7](questions.md), [Q9](questions.md)).
- Telling left from right modifiers ([Q8](questions.md)).
- Any rule for one modifier-only key inside another, or inside a keyed shortcut (⌃⌥ and ⌃⌥D). Keys clash only when they are the same ([Q11](questions.md)).
- Input Monitoring, and watching key presses ([Q12](questions.md)).
- A hint about sets other apps use ([Q13](questions.md)).
- The issue's wider rule for what can't be a shortcut. Today's rule stays, with the one addition ([Q1](questions.md), [Q14](questions.md)).
- Making an older build read a modifier-only key ([Q6](questions.md)). Known cost: an older build reads such a Dictate key as `Alt+Space`, which another action may hold by then, and the user picks a key again in that build.

## Risk

Tier: **high**.

| Row of `risk.md` | Why it matches |
|---|---|
| Stored data (high) | The values that `voice_key`, `voice_key_2`, `voice_key_clean` and `voice_key_clean_2` may hold gain a new form. No key is added or renamed. |
| Concurrency (high) | The fn tap, its thread and its channel now carry the held set, and the Shortcuts module keeps the held set behind its lock. Both start and stop a dictation. `esc_keys` in `session.rs` changes too. |
| Shared frontend state (medium) | `src/lib/recorder.svelte.ts` and `src/lib/shortcut.ts` serve Settings (voice typing and meeting notes) and onboarding. |

The Permissions & signing row must not match ([AC31](#the-tap-and-the-menu-bar)). The diff touches `.svelte` files, so **ui** and **ux** join the panel.
