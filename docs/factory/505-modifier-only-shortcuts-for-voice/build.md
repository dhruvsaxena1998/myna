# Build

## Round 1

### What changed

- `src-tauri/src/voice.rs`: `mods` reads a modifier-only key (two or more of `Ctrl`, `Alt`, `Super`, `Shift`, each once, any order) into a set of bits; `valid` accepts it. Tests for AC14 to AC16.
- `src-tauri/src/shortcuts.rs`: `swap` never registers a modifier-only key, `sync_voice` starts the tap for one, `clash` compares two such keys by their sets, and `dispatch_mods` answers the held set (release of the answered key once its set is left, then the press of a key whose set is now held exactly). Tests for AC19 to AC30, AC24 over all 65,536 sequences of four held sets.
- `src-tauri/src/fnkey.rs`: the one tap also sends the held set of ⌃ ⌥ ⌘ ⇧ (`held`, no Caps Lock, no fn) when it changes, as `Change::Held`; fn changes go as `Change::Fn`, as before. Test for AC32.
- `src-tauri/src/lib.rs`: `on_mods` carries the module's answers to the Dictation session after the lock is dropped; `menu_key` hides a modifier-only key. Test row for AC33.
- `src-tauri/src/session.rs`: `esc_keys` gives `<whole key>+Escape` for a modifier-only key. Test row for AC36.
- `src-tauri/src/meeting.rs`: test row for AC13 only, no code.
- `src/lib/recorder.svelte.ts`: a `mods` option, the largest set held, `onkeyup` that picks it when the last modifier goes up or shows the one-modifier error, and the meeting notes refusal.
- `src/lib/VoiceShortcut.svelte`, `src/routes/onboarding/+page.svelte` (`mods: true`), `src/lib/MeetingNotes.svelte` (`mods: false`): pass key-up to the recorder.
- `tests/voice.spec.ts`, `tests/meeting.spec.ts`: AC1 to AC7, AC9, AC10, AC12. The fake `voice_set` now fails only `Ctrl+Alt+KeyK` as taken by another app, so a `Ctrl+Alt` pick can save.
- `README.md`, `docs/wiki/product/stories/04-dictation.md`: AC35.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, the tap in `fnkey.rs` sent fn's edges on a channel to a thread that called `on_fn` in `lib.rs`, which asked `Shortcuts::dispatch_fn` and acted. Now the tap's callback also reads the set of Control, Option, Command and Shift from each `FlagsChanged` and sends `Change::Held(set)` when it changed, beside `Change::Fn(down)` when fn changed. The watcher thread calls `on_mods`, which asks `Shortcuts::dispatch_mods(held)`. That takes the module's lock, stores the held set in `State.held`, answers `Dictate { pressed: false }` when `State.down` (the answered key's set and cleanup flag) is no longer the held set, then, when not paused and the set changed, answers `Dictate { pressed: true }` for a voice key in the registered group whose `voice::mods` is the held set, and remembers it in `State.down`. `on_mods` drops the lock and calls `act` for each answer, which runs `Session::key`. The key lives in the `setting` table as before; `swap` keeps a modifier-only key in the group but never registers it. In the Settings page and onboarding, `Recorder.onkeydown` keeps the largest modifier set seen while only modifiers are down, and `Recorder.onkeyup` picks it when no modifier is left down.
2. **Why this approach:** the design fixed it: one tap, `FlagsChanged` only, so Accessibility stays the only permission. A second tap or watching key-downs would need more (Q12). Storing the set as a `u8` of four bits keeps comparison and the exhaustive test trivial. The recorder reads modifiers from the browser's key events; no backend event like `voice-fn` was needed.
3. **Assumptions:** that WKWebView, like the WebKit the UI tests use, reports `ctrlKey` and the others as false on the key-up of the last modifier; if not, the pick never happens and the recorder keeps listening (Esc still cancels). That macOS sends one `FlagsChanged` per modifier change with generic flags set for left and right; if a change is missed, the next one still sends the new set and the release comes then (AC25 test). That Hyper from remapping software arrives as the four flags; not checked (AC34 is by hand). That `Shortcut` doesn't parse one modifier alone, `Ctrl+Ctrl` or `Fn+Ctrl`: the AC15 test checks this.
4. **Races & failure:** the tap thread and the Settings commands both take the module's `Mutex`; `dispatch_mods` holds it only to read and write `State`, and `act` runs after it is dropped, as `on_fn` does. A key change or pause between press and release still gets the release, because `State.down` keeps the answered set itself (AC25). A press whose set is still held when the recorder closes isn't answered until the set is left and held again (AC27). A crash or quit mid-dictation is the session's existing case. An older build reads a modifier-only key as not valid and falls back (`voice_key` to `Alt+Space`, the others to none), as `get` does for any key it can't read; no setting key or migration was added.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml` gives 607 passed, 11 ignored, including `shortcuts::tests::over_every_sequence_presses_and_releases_alternate_and_match_the_held_set` and the other AC tests named in *What changed*. `pnpm exec playwright test tests/voice.spec.ts tests/meeting.spec.ts -g AC` gives 13 passed; with `recorder.svelte.ts` put back to `main`'s, 9 of them fail (AC1-AC4, AC7, AC12), AC5, AC6 and AC9 pass on both, since they pin behaviour that stays. `grep -n "CGEventTap::new" src-tauri/src` finds one call, with `FlagsChanged` only (AC31). `git diff main -- src-tauri/src/storage.rs` is empty (AC17). The full gate passed (below).
6. **Blast radius:** `fnkey::watch` has one caller, `Mac::watch_fn`. `Shortcuts::swap` serves both groups; meeting notes never holds a modifier-only key (`meeting::set` refuses it). `clash` and `refused` serve both Settings pages; `same` keeps string equality for every pair but two modifier-only keys. `esc_keys` changes only for a modifier-only key. The recorder serves voice typing, meeting notes and onboarding; a keyed shortcut and fn are picked as before. `menu_key` serves both menu items. Intended side effect: holding the exact set for another app's shortcut starts a dictation (spec, *Out of scope*).
7. **Not tested:** AC34, a real keyboard with Accessibility, in Hold and Tap mode and with Hyper from remapping software: no test run has either. AC11's screenshots are for the evidence stage. Onboarding has no UI test (AC8 is by reading). The tap's callback itself runs only in the app.

### Gate

- app builds: pass (89 s)

<details><summary>app builds output</summary>

```
   |
88 | impl Voice {
   | ---------- method in this implementation
...
98 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 23s
       Built application at: src-tauri/target/debug/myna
app builds: pass (89s)
```

</details>

- Rust tests: pass (43 s)

<details><summary>Rust tests output</summary>

```
whisper_vad_segments_from_probs: Final speech segments after filtering: 3
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test result: ok. 607 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 8.19s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-ccf8083430bccef6)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (43s)
```

</details>

- clippy: pass (130 s)

<details><summary>clippy output</summary>

```
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default
warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 09s
clippy: pass (130s)
```

</details>

- frontend types: pass (5 s)

<details><summary>frontend types output</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯
failed to load config from factory/dashboard/vite.config.ts
1796732534321 START "."
1796732534322 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

- unit tests: pass (30 s)

<details><summary>unit tests output</summary>

```
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1518.017708ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1101.680792ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (486.306333ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 29643.393041
unit tests: pass (30s)
```

</details>

- extension tests: pass (0 s)

<details><summary>extension tests output</summary>

```
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.141541ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.089167ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (1.905625ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 201.351667
extension tests: pass (0s)
```

</details>

- UI tests: pass (89 s)

<details><summary>UI tests output</summary>

```
  ✓  438 tests/voice.spec.ts:631:1 › AC6: Esc while modifiers are held cancels, and letting go after saves nothing (324ms)
  ✓  439 tests/voice.spec.ts:643:1 › AC7: the second Dictate key and both cleanup keys take modifiers alone too (378ms)
  ✓  440 tests/voice.spec.ts:657:1 › AC9: a screen reader hears a modifier-only key by its names (274ms)
  ✓  420 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  441 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  442 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (296ms)
  ✓  443 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (260ms)
  ✓  444 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (364ms)
  ✓  445 tests/pill.spec.ts:226:1 › a new dictation clears the question (264ms)
  ✓  446 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (452ms)
  446 passed (1.5m)
UI tests: pass (89s)
```

</details>

Test counts: Rust 592 passed, 11 ignored -> 607 passed, 11 ignored. UI 434 -> 446. Unit 66 -> 66, extension 30 -> 30. The "before" counts are not from a run: Rust is the `#[test]` count on the base commit (603, 11 of them ignored), and UI is this run less the 12 UI tests the job added.

### Left running

None.
