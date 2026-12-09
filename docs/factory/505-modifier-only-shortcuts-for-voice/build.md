# Build

## Round 2

### What changed

Round 1 was reworked to the Hex-based spec rather than patched (Q22).

- `src-tauri/src/hotkey.rs` (new): Hex's `HotKeyProcessor` ported: exact match, dirty until full release, the 0.3 s modifier-only rule, the 1 s cancel window, the minimum key time, the double-tap lock, double-tap only, and Myna's differences (keyed press under the minimum discarded, catch-up). 25 tests carried from Hex's suite.
- `src-tauri/src/shortcuts.rs`: rewritten on the processor. One `event` entry takes every tap input (press, release, flags, click, catch-up) and answers `Do` actions and whether to stop the event. Esc cancel and reset (C11), meeting key, one active press across voice keys (Q20), Input Monitoring hint once a run, `sync_voice`, `sync_meeting`, `pause`. Tests for the module's ACs, the property test (AC71) and C11.
- `src-tauri/src/fnkey.rs`: one event tap for key downs, key ups, flag changes and mouse downs; own-pid events skipped; sides from device bits; fn from keycode 63. On re-enable it reads the held flags and sends a catch-up event (C12, tested). Checks every second and on wake or session switch, and makes the tap again.
- `src-tauri/src/voice.rs`: `parse` reads keyed shortcuts with an optional `Fn+`, and modifier-only keys with sides. A kind named twice is refused, `Ctrl+Ctrl+Alt` included, in both refused lists (C1). New settings `voice_min_key_ms`, `voice_double_tap_lock`, `voice_double_tap_only`, all new keys with serde defaults; cleanup keys stored readable-first (Q21).
- `src-tauri/src/session.rs`: `run(Do)` replaces `key`; Esc keys and `catch_esc` removed (the tap reads Esc); `live` flag tells the module whether a dictation records. Tests for AC26 (C11), AC37, AC38, AC40, AC80.
- `src-tauri/src/lib.rs`, `meeting.rs`, `permissions.rs`: global-shortcut plugin no longer registered (its `Shortcut` parser stays); `act` carries the module's answers after the lock is dropped; Input Monitoring check and ask (`IOHIDCheckAccess`, `IOHIDRequestAccess`); meeting key refuses fn and modifier-only keys; `menu_key` hides keys it can't show.
- `src/lib/recorder.svelte.ts`, `shortcut.ts`, `VoiceShortcut.svelte`, `Permissions.svelte`, `MeetingNotes.svelte`, onboarding page: the recorder saves every modifier held since it opened, one included, with fn from the backend; a pick that saves clears the error (C61); one key-reading function (C30); side choices; Hold's three settings; Input Monitoring rows.
- `src/lib/SelectMenu.svelte`: focusing the menu no longer scrolls the page, and a scroll event from before the menu opened no longer closes it. The Listen page now runs past the window, which made `select-menu.spec.ts` fail.
- Tests: `tests/voice.spec.ts`, `meeting.spec.ts`, new `onboarding.spec.ts`, `pill.spec.ts` (AC83), `tauri.ts`.
- Exhibits: `exhibits/settings-voice-modifier-key-{light,dark}.png` (AC82), `exhibits/pill-needs-input-{light,dark}.png` (AC83).
- Docs: `README.md`, `GLOSSARY.md` (*Shortcut*), wiki pages `04-dictation.md` (shortcut lines and the event tap decision rewritten), `05-meeting-capture.md`, `02-onboarding.md`.

The branch is not rebased on `main` (merge-base 9352b70); that is the PR step's job.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, macOS's global shortcuts (the plugin) fired keyed shortcuts into `lib.rs`, and a second path in `fnkey.rs` sent fn and modifier sets. Now `fnkey::watch` makes one `CGEventTap` (HID level, head insert, may change events) for key down, key up, flags changed and mouse downs. Its callback turns each event into a `shortcuts::Input` (`adapt`), calls `Shortcuts::event(input, now, env)` under the module's `Mutex`, and returns null for an event the module says to stop. The answers (`Do`) go on a channel to a consumer thread that calls `crate::act` with no lock held. `act` sends `Do::ToggleMeeting` to meeting notes, `TellSettings` to the recorder pages as `voice-fn`, `NeedsInput` to the pill unless Input Monitoring is now allowed, and the rest to `Session::run`. State lives in `shortcuts::State` (one `hotkey::Processor` per voice key, the meeting key, the active press, pause flag) and the session's `live` flag. Settings saves call `voice_set`, then `Shortcuts::pause(false, …)`, which syncs the processors and answers a Stop for a held or locked dictation whose key changed.
2. **Why this approach:** The owner ruled for Hex's model with one system (Q22), after trial 1 showed two systems break where they meet. I ported Hex's processor as a pure state machine so its tests port one for one; the tap stays thin. Alternatives I didn't take: keeping the plugin for keyed shortcuts (round 1, ruled out); a listen-only tap (cannot stop the shortcut's key press).
3. **Assumptions:** That macOS keeps an HID-level tap's events in order and sends the device side bits for ⌃⌥⌘⇧ (if not, a Left or Right pick never matches; Either still works). That `IOHIDCheckAccess(1)` reports Input Monitoring as granted with 0 (if wrong, the pill hint shows once a run when it shouldn't, and the row says not allowed). That a disabled tap's missed release can be recovered from `CGEventSourceFlagsState` (the C12 fix); a missed keyed key-up is caught up with `CGEventSourceKeyState`. That keycode 63 is fn on built-in keyboards; external fn is out of scope. Without Input Monitoring, I assume macOS drops key events but not flag changes, so fn and modifier-only keys still work (AC86 checks this by hand).
4. **Races & failure:** The tap callback and Settings commands both take the module's lock; neither calls `act` while holding it. The consumer thread runs `act` in event order. A Discard shows the idle pill synchronously in `Session::end` so a quick next start isn't hidden by the previous finish thread. When macOS disables the tap (timeout or user input), the next event re-enables it and the catch-up input stops a dictation whose key is no longer held. On sleep, session switch or a dead tap, the run loop is stopped and the tap made again. A crash mid-dictation is the session's existing case. An older build reads the new key forms as invalid and falls back (Voice key to `Alt+Space`); the new settings are new keys it ignores; cleanup keys are stored readable-first so the older build doesn't refuse saves (Q21, `voice::tests` AC67).
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml`: 642 passed, 11 ignored. Charge tests: `voice::tests` refused list with `Ctrl+Ctrl+Alt` (removing the duplicate-kind check fails two tests: C1); `shortcuts` and `session` Tap-mode Esc-then-release tests (removing the Esc reset fails three: C11); `fnkey::tests` catch-up after re-enable (C12; test A as regression). `pnpm exec playwright test -c <config on port 1438>`: 456 passed, including AC50–AC62, AC81, AC60 (C61). `grep -rn "global_shortcut()" src-tauri/src` finds nothing; `grep -n "CGEventTap::new" src-tauri/src` finds one call. The gate below passed.
6. **Blast radius:** Every shortcut (Dictate, cleanup, second keys, meeting notes) now goes through `shortcuts::Shortcuts::event`. The recorder serves Settings voice typing, Meeting notes and onboarding. `menu_key` serves both menu items. `SelectMenu.svelte` serves every `<select class="select">`; the change only stops a stale scroll event from closing it. The permissions state gains `input`, read by the three permission lists. Intended side effects: the shortcut's key press and Esc during a dictation no longer reach the app in front; Settings no longer says another app uses a key.
7. **Not tested:** The tap callback, `IOHIDCheckAccess` and the wake observers run only in the app; no test drives a real keyboard (AC84–AC86 are by hand). Password fields (Q27) not checked. Tests were mostly written beside the code, not each red first; for C1 and C11 I checked red by removing the fix. The UI tests ran on port 1438 with a throwaway config, because port 1430 is held by another job's dev server.

### Gate

- app builds: pass (30s)

<details><summary>app builds output</summary>

```
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
warning: method `is_clean` is never used
   --> src/voice.rs:158:12
    |
148 | impl Voice {
    | ---------- method in this implementation
...
158 |     pub fn is_clean(&self, key: &str) -> bool {
    |            ^^^^^^^^
    |
    = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.29s
       Built application at: src-tauri/target/debug/myna
exit 0 30s
```

</details>

- Rust tests: pass (32s)

<details><summary>Rust tests output</summary>

```
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 642 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.25s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-ccf8083430bccef6)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

exit 0 32s
```

</details>

- clippy: pass (14s), no new warnings (the one left in a changed file, `is_clean` in `voice.rs`, is on `main` too)

<details><summary>clippy output</summary>

```
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.04s
exit 0 14s
```

</details>

- pnpm check: pass (5s)

<details><summary>pnpm check output</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from factory/dashboard/vite.config.ts
1796749461089 START "<worktree>"
1796749461090 COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
exit 0 5s
```

</details>

- pnpm test:unit: pass (31s)

<details><summary>pnpm test:unit output</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.088625ms)
✔ a record from before #463 has no minutes text (0.051542ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1199.134375ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (394.048417ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (796.973042ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1403.293458ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (1036.923334ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (741.552834ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1740.066416ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1131.460042ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (514.773958ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30157.478459
exit 0 31s
```

</details>

- pnpm test:extension: pass (0s)

<details><summary>pnpm test:extension output</summary>

```
✔ the constants are the fixture's (1.398291ms)
✔ every message matches the fixture (0.614125ms)
✔ what the add-on doesn't understand is ignored (0.147209ms)
✔ frames match the fixture (0.121917ms)
✔ the bundled file is valid (1.159834ms)
✔ a good remote file is taken, and a numeric version is allowed (0.168792ms)
✔ anything off is refused (0.744459ms)
✔ a selector the page can't compile is refused when the caller can check (0.144292ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.759458ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.137167ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.743ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 186.1225
exit 0 0s
```

</details>

- pnpm test:ui: pass (83s), run with a copy of `playwright.config.ts` on port 1438 (1430 held by another job)

<details><summary>pnpm test:ui output</summary>

```
  ✓  441 tests/voice.spec.ts:608:1 › AC53: modifiers and a key are saved at the key press, letting go saves nothing more, and a typing key alone is refused (341ms)
  ✓  442 tests/voice.spec.ts:623:1 › AC54: Esc while modifiers are held cancels, and letting go after saves nothing (311ms)
  ✓  443 tests/voice.spec.ts:635:1 › AC55: fn from the backend joins the modifiers held, alone or with a key (394ms)
  ✓  444 tests/voice.spec.ts:655:1 › AC56: the second Dictate key and both cleanup keys take a modifier-only key too (399ms)
  ✓  445 tests/voice.spec.ts:669:1 › AC58: a modifier-only key shows Either, Left and Right for each modifier, and a pick saves its side (553ms)
  ✓  446 tests/voice.spec.ts:683:1 › AC59: a screen reader hears a key by its names, sides and fn included (514ms)
  ✓  447 tests/voice.spec.ts:690:1 › AC62: Hold shows the lock, double-tap only and the minimum key time; turning the lock off turns double-tap only off (331ms)
  ✓  448 tests/voice.spec.ts:705:1 › AC81: Input Monitoring has a row under voice typing that asks macOS (310ms)
  ✓  449 tests/voice.spec.ts:714:1 › AC81: with Input Monitoring allowed, its row says Allowed (278ms)
  ✓  450 tests/voice.spec.ts:719:1 › AC82: the Settings page with a modifier-only key and Input Monitoring missing (449ms)
  ✓  430 tests/pill.spec.ts:161:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  451 tests/pill.spec.ts:171:1 › hold mode never counts down (9.6s)
  ✓  452 tests/pill.spec.ts:187:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (296ms)
  ✓  453 tests/pill.spec.ts:199:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (260ms)
  ✓  454 tests/pill.spec.ts:212:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (372ms)
  ✓  455 tests/pill.spec.ts:237:1 › a new dictation clears the question (266ms)
  ✓  456 tests/pill.spec.ts:246:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (447ms)

  456 passed (1.4m)
exit 0 83s
```

</details>


Test counts: Rust 607 passed, 11 ignored -> 642 passed, 11 ignored. UI 446 -> 456. Unit 66 -> 66, extension 30 -> 30. The "before" counts are round 1's gate.

#### Rebase

Rebased onto `origin/main` (`52a6a7a`) with no conflicts. Main changed `session.rs`, `meeting.rs`, `tests/pill.spec.ts`, `README.md` and two story pages in other hunks than this job's (job 490's cut and model events, #506's glass tint); git merged them on its own, and nothing in this job's code changed. The UI tests ran on port 1431 through a temporary Playwright config, because another job's dev server holds 1430.

- app builds: pass (122s)
- Rust tests: pass (118s)
- clippy: pass (118s, no new warnings (the same 10 lib warnings as before the rebase))
- frontend types: pass (5s)
- unit tests: pass (31s)
- extension tests: pass (0s)
- UI tests: pass (96s)

<details><summary>app builds output (rebase)</summary>

```
  Wrote site to "build"
  ✔ done
   Compiling transcribe-cpp-sys v0.5.2
   Compiling transcribe-cpp v0.5.2
   Compiling transcribe-cpp-types v0.5.2
   Compiling myna v0.0.2-beta.28 (src-tauri)
warning: method `is_clean` is never used
   --> src/voice.rs:158:12
    |
148 | impl Voice {
    | ---------- method in this implementation
...
158 |     pub fn is_clean(&self, key: &str) -> bool {
    |            ^^^^^^^^
    |
    = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 57s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests output (rebase)</summary>

```
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test voice::tests::saving_writes_every_key_as_text_and_an_unset_key_as_empty ... ok
test voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys ... ok
test voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 677 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 9.26s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

</details>

<details><summary>clippy output (rebase)</summary>

```

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 56s
```

</details>

<details><summary>frontend types output (rebase)</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from factory/dashboard/vite.config.ts
1796790167552 START "<path>
1796790167554 COMPLETED 302 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests output (rebase)</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.060083ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.081459ms)
✔ a record from before #463 has no minutes text (0.046625ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1495.280541ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (446.415625ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1022.444792ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1384.891459ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (906.17475ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (651.898042ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1738.974334ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1121.756417ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (544.465459ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30717.102792
```

</details>

<details><summary>extension tests output (rebase)</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.16275ms)
✔ the constants are the fixture's (0.890792ms)
✔ every message matches the fixture (0.218625ms)
✔ what the add-on doesn't understand is ignored (0.059125ms)
✔ frames match the fixture (0.093917ms)
✔ the bundled file is valid (1.040667ms)
✔ a good remote file is taken, and a numeric version is allowed (0.168625ms)
✔ anything off is refused (0.333334ms)
✔ a selector the page can't compile is refused when the caller can check (0.283541ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.121042ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.084875ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.744666ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 204.022041
```

</details>

<details><summary>UI tests output (rebase)</summary>

```
  ✓  468 tests/voice.spec.ts:594:1 › AC52: every modifier held since the recorder opened is saved, once all are let go (394ms)
  ✓  469 tests/voice.spec.ts:608:1 › AC53: modifiers and a key are saved at the key press, letting go saves nothing more, and a typing key alone is refused (355ms)
  ✓  470 tests/voice.spec.ts:623:1 › AC54: Esc while modifiers are held cancels, and letting go after saves nothing (315ms)
  ✓  471 tests/voice.spec.ts:635:1 › AC55: fn from the backend joins the modifiers held, alone or with a key (393ms)
  ✓  472 tests/voice.spec.ts:655:1 › AC56: the second Dictate key and both cleanup keys take a modifier-only key too (382ms)
  ✓  473 tests/voice.spec.ts:669:1 › AC58: a modifier-only key shows Either, Left and Right for each modifier, and a pick saves its side (541ms)
  ✓  474 tests/voice.spec.ts:683:1 › AC59: a screen reader hears a key by its names, sides and fn included (513ms)
  ✓  475 tests/voice.spec.ts:690:1 › AC62: Hold shows the lock, double-tap only and the minimum key time; turning the lock off turns double-tap only off (348ms)
  ✓  476 tests/voice.spec.ts:705:1 › AC81: Input Monitoring has a row under voice typing that asks macOS (309ms)
  ✓  477 tests/voice.spec.ts:714:1 › AC81: with Input Monitoring allowed, its row says Allowed (297ms)
  ✓  478 tests/voice.spec.ts:719:1 › AC82: the Settings page with a modifier-only key and Input Monitoring missing (430ms)
  ✓  456 tests/pill.spec.ts:161:3 › card: tap mode counts down its last 30 s (9.1s)
  ✓  479 tests/pill.spec.ts:171:1 › hold mode never counts down (9.6s)
  ✓  480 tests/pill.spec.ts:187:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (291ms)
  ✓  481 tests/pill.spec.ts:199:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (267ms)
  ✓  482 tests/pill.spec.ts:212:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (375ms)
  ✓  483 tests/pill.spec.ts:237:1 › a new dictation clears the question (272ms)
  ✓  484 tests/pill.spec.ts:246:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (455ms)

  484 passed (1.6m)
```

</details>

Test counts after the rebase: Rust 642 passed, 11 ignored -> 677 passed, 12 ignored (main's job 490 tests). UI 456 -> 484 (main's tests). Unit 66 -> 66, extension 30 -> 30.

### Left running

None.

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
