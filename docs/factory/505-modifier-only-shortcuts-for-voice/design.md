# Design

The job is small. Add one form of key, the [modifier-only key](context.md#glossary), to voice typing, and change nothing else. When a choice is open, take the one that changes the least code.

## Outputs

| File | Change |
|---|---|
| `src/lib/recorder.svelte.ts` | A `mods` option beside `fn`, a key-up handler, and the largest set held |
| `src/lib/ShortcutButton.svelte`, or the three users of the recorder | Pass key-up to the recorder |
| `src/lib/VoiceShortcut.svelte`, `src/routes/onboarding/+page.svelte` | `mods: true` |
| `src/lib/MeetingNotes.svelte` | `mods: false` |
| `src-tauri/src/voice.rs` | One function that reads a modifier-only key into its set; `valid` accepts it |
| `src-tauri/src/shortcuts.rs` | Skip such a key at registration, start the tap for it, answer the held set, compare sets in `clash` |
| `src-tauri/src/fnkey.rs` | The one tap also reports the held set |
| `src-tauri/src/lib.rs` | `menu_key` hides such a key; the tap's callback passes the held set to the Shortcuts module |
| `src-tauri/src/session.rs` | `esc_keys` only: a modifier-only key gives Esc with its whole set (AC36) |
| `tests/voice.spec.ts`, `tests/meeting.spec.ts` | AC1 to AC7, AC9, AC10, AC12. Onboarding has no UI test; AC8 is checked by reading |
| `README.md`, `docs/wiki/product/stories/04-dictation.md` | AC35 |

No file under `src-tauri/capabilities/`, no `Info.plist`, no `Entitlements.plist`, no `permissions.rs`, no `storage.rs`, no `meeting.rs` code (a test only), and nothing in `session.rs` but `esc_keys`.

## Rules for the builder

### The stored form

- A modifier-only key is two or more of `Ctrl`, `Alt`, `Super` and `Shift`, each at most once, joined by `+`, with nothing else.
- The recorder always writes them in this order: `Ctrl`, `Alt`, `Super`, `Shift`. This is the order of [Q6](questions.md), and it shows Hyper as ⌃ ⌥ ⌘ ⇧. It is not the order `fromKey` uses for a keyed shortcut; leave `fromKey`'s order alone.
- The backend reads any order into a set of the four modifiers. Write one function for this in `voice.rs` (for example `mods(key) -> Option<set>`, `None` for anything that is not a modifier-only key). `valid`, the registration skip, `menu_key`, `clash`, `esc_keys` and the firing all use it. Don't write the rule twice.
- `valid` becomes: `Fn`, or a modifier-only key, or a string `Shortcut` parses. Don't change what it accepts today (AC18).
- `keycaps` and `spoken` in `shortcut.ts`, and `spoken` in `shortcuts.rs`, already handle the form. Add test rows; change them only if a test fails.

### The recorder

- `fromKey` stays as it is. The recorder handles modifiers itself.
- On each key-down of a modifier while listening, read the set from the event's `ctrlKey`, `altKey`, `metaKey` and `shiftKey`. Keep it as the largest set when it has more modifiers than the one kept.
- On a key-up after which no modifier is down: with two or more modifiers in the largest set, pick the key; with one, show the error and keep listening; with none (a key was pressed since), do nothing. Then forget the largest set.
- A key that is not a modifier goes through `fromKey` as today, and the largest set is forgotten. Esc cancels as today.
- With `mods: false`, a modifier-only pick ends like the fn refusal does: the error, `voice_pause` with `paused: false`, focus back on the button, no save. One modifier alone does nothing there, as today: no error, still listening (AC12).
- The browser sees modifier keys, so the recorder needs nothing from the backend for this. Don't add an event like `voice-fn`.
- The two error texts are the recommended option of [Q15](questions.md).

### The tap

- Keep one tap: `Session`, `HeadInsertEventTap`, `Default`, `FlagsChanged` only. Don't add a second tap, and don't add key-down or key-up to its list.
- On each `FlagsChanged`, read two things from the flags: fn down or not, as today, and the set of Control, Alternate, Command and Shift. Send a message when either changed, and make it say which: `on_fn` runs only when fn changed, as today, and the held set is answered only when the set changed. Otherwise a modifier pressed while fn is held would answer fn's press again. Caps Lock and fn are never part of the set. The generic flags make left and right the same.
- Keep `edge` and its test. The tap's callback still does nothing but read flags and send on the channel.
- The Registrar's `watch_fn` starts the tap when voice typing is on and a key is `Fn` or modifier-only, or the recorder is listening. Rename it only if that costs nothing.

### Firing

In `shortcuts.rs`, beside `dispatch_fn`, add the answer to a held set. Keep in `State` the last held set and the modifier-only key whose press was answered, if any.

1. Store the new held set as the last one, always, paused or not.
2. When a press was answered and the held set is no longer that key's set, answer Dictate released for it, and forget it. Do this even when paused, when voice typing is off, or when the key is gone (AC25).
3. When not paused, the held set differs from the one before, and it is exactly the set of a key in the registered voice group, answer Dictate pressed with that key's cleanup flag, and remember the key.
4. A step can give two answers (a release, then a press). Return them in that order, and let `lib.rs` act on each after the lock is dropped, as `on_fn` does.

`swap` skips a modifier-only key exactly where it skips `voice::FN`. `clash` compares two modifier-only keys by their sets and every other pair by string, as today.

The module does not read the mode. `Session::key` already turns pressed and released into Hold and Tap behaviour.

### Esc while the set is held

`esc_keys` builds `<modifiers>+Escape` by cutting each key at its last `+`, so `Ctrl+Alt` would give `Ctrl+Escape`. For a modifier-only key, give `<the whole key>+Escape`. Change nothing else in `session.rs`.

### One source

A voice typing key lives in the `setting` table, in the Shortcuts module's `State` and on the Settings page.

- A change takes effect at one point: `Shortcuts::sync_voice`, which `voice_set` reaches through `pause(false, …)` after `voice::set` wrote the table. Keep that order. When registration fails, `voice_set` writes the old settings back, as today. A modifier-only key is never registered, so it adds no new failure there.
- The page shows the new key only after `voice_set` returns, as today.
- The held set has one writer, the tap's thread, and the module's `State` holds the only copy the firing reads. The key whose press was answered is remembered with its own set, so its release is right even after the table and the group moved to a new key (AC25).

### What stays

- `meeting::set` already refuses the key, because `Shortcut` can't parse it. Add the test of AC13 and no code.
- An older build drops a modifier-only key when it reads it ([Q6](questions.md)). Write nothing to help it.
- `Ctrl+Alt` beside `Ctrl+Alt+KeyD`, or beside `Ctrl+Alt+Super`, gets no special handling ([Q11](questions.md)).

## Order of steps

1. `voice.rs`: the set function and `valid`, with AC14 to AC16 red, then green.
2. `shortcuts.rs`: the registration skip, `clash`, and the firing, with AC19 to AC30 red, then green. AC24 is one loop over every sequence; no new crate. Then `esc_keys` (AC36).
3. `fnkey.rs` and `lib.rs`: the held set through the tap, and `menu_key` (AC32, AC33).
4. The recorder and its three users, with the UI tests (AC1 to AC7, AC9, AC10, AC12).
5. `README.md` and the wiki page.
6. The gate: Rust tests with a time limit, `pnpm check`, clippy with no new warning, `pnpm test:ui`.

## Checks by reading

- AC8: `src/routes/onboarding/+page.svelte` builds its `Recorder` with `mods: true` and passes key-up, as `VoiceShortcut.svelte` does.
- AC17 and AC18: `git diff main -- src-tauri/src/storage.rs` is empty, and the `Voice` struct is unchanged.
- AC31: `grep -n "CGEventTap::new" src-tauri/src` finds one call, and its event list is `FlagsChanged` alone.

## Screenshots

- AC11: `settings-voice-modifier-key-light.png` and `settings-voice-modifier-key-dark.png`, with `voice_get` faked to return `key: "Ctrl+Alt+Super+Shift"`.

## By hand

AC34 needs a real keyboard and Accessibility. The builder doesn't run it. Evidence writes its checklist in `verify.md`, and the owner signs it off.
