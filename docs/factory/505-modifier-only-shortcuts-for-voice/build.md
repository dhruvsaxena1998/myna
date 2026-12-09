# Build

## Round 8

### What changed

- `src/lib/StagePath.svelte`: Listen's value (`.sv.keys-row`) wraps to a second line with no row gap when it doesn't fit, so every keycap and mark shows and the header stays inside the 56px toolbar (Q53 (a), C600). Understand and Write keep one clipped line.
- `src/lib/Keys.svelte`: the kbds are `aria-hidden`, and the key's name follows as `.sr-only` text, so a screen reader reads it in the sentence, not as an image (C610). A `named` prop (default true) leaves the name out inside a control that names itself. The opening comment names #505 (C612).
- `src/lib/ShortcutButton.svelte`: `Keys … named={false}`, since its `aria-label` already names the key.
- `src/lib/Pill.svelte`: the comment on `.hud :global(kbd .side)` says the mark takes the keycap's colour and sits on the baseline (C601, C611).
- `DESIGN.md` *Keycap*: "a user's shortcut"; footnote size in Settings and onboarding, the text's size elsewhere; on the pill the mark takes the keycap's colour and sits on the baseline (C601, C611); the name reads in the sentence.
- `spec.md`: AC92 (Q53). 91 criteria.
- Tests: `tests/stage-path.spec.ts` AC92 (640px, Hyper: `.sv` scrollWidth ≤ clientWidth, the last kbd inside `.sv`, the nav inside the header). AC91 in `tests/pill.spec.ts` and `tests/onboarding.spec.ts` asserts the aria snapshot reads "Release Right Option to paste" and "hold Right Option and talk" (C602, C610); `tests/voice.spec.ts` AC91 asserts "Hold Right Option" and no `img`. The pill's exact-text tests now include the hidden name ("⌥SpaceOption Space").
- Exhibits retaken: `settings-voice-hyper-key-*` (640px, the header wraps). The pill's mark didn't move, so its exhibit wasn't retaken.

### Defaults taken

None.

### Oath

1. **Architecture:** No data flow changed. `Keys` renders `kbd[aria-hidden]` per key plus `span.sr-only` with `spoken(accel)`; `StagePath`'s Listen value is a wrapping flex row. CSS and markup only.
2. **Why this approach:** Wrap over dropping the marks, as the owner ruled (Q53 (a)). For C601 I took the DESIGN.md wording over a pill layout change: the shot shows a baseline mark that reads fine, and it's zero code. For C610, the fix the charge named. `named={false}` on the button avoids a second copy of a name its `aria-label` already gives; without it 16 button-text assertions would have read "⌥SpaceOption Space".
3. **Assumptions:** That WebKit's aria snapshot matches what VoiceOver reads; if not, the owner's VoiceOver check on the PR build shows it. That the header's 56px holds two 16px value lines with no row gap; AC92 measures it at 640px.
4. **Races & failure:** None: pure rendering, no stored data, nothing an older Myna reads.
5. **Proof:** Red first: AC92 failed with scrollWidth 146 against clientWidth 131 (the trial's measurement), then the nav 1px outside the header before `row-gap: 0`; AC91 pill and onboarding failed with `- img "Right Option"` in the snapshot. All green after; 161 tests in pill, onboarding, voice, stage-path and meetings pass. Header at 880px: one line, unchanged (scratch shot).
6. **Blast radius:** Every `Keys` user: the pill's text now has the name as hidden text, onboarding's last step, the Listen header (its button name is unchanged: "Listen Hold Option Space"). The shortcut buttons render as before.
7. **Not tested:** VoiceOver itself (the PR's manual notes); point 3 of C611 (Liquid Glass computed colours) wasn't measured, the wording says "the keycap's colour", which `color: inherit` gives by construction.

### Gate

- app builds: pass (36s)
- Rust tests: pass (46s)
- clippy: pass (18s), 13 warnings, the same as round 7, none in this job's files
- frontend types: pass (6s), 0 errors, 0 warnings
- unit tests: pass (30s)
- extension tests: pass (1s)
- UI tests: pass (99s), run as `playwright test` on port 1440 with `.scratch/pw.config.ts`, because 1430 is held by job 506 and 1420 by the owner's `tauri dev`

Every check passed on its first run; nothing flaky this round.

Tests: Rust 691 → 691 passed (12 ignored), UI 492 → 493, unit 66, extension 30.

<details><summary>gate output (last lines)</summary>

```
== build
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 31.37s
       Built application at: src-tauri/target/debug/myna
== rust (the lib run above: 691 passed, 12 ignored)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
== clippy
warning: `myna` (lib) generated 9 warnings
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.84s
== check
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
== unit
ℹ pass 66
ℹ fail 0
== extension
ℹ pass 30
ℹ fail 0
== ui
  493 passed (1.6m)
```

</details>

### Left running

None.

## Round 7

### What changed

- `spec.md`: the owner's ruling Q51 (a). *What changes* item 11 says every place that shows a key draws it with one shared keycap component. A new AC91: right ⌥ shows its R in the Listen header, onboarding's last step and the pill, drawn by the same component as the shortcut button. AC82's screenshot names the header too. 90 criteria.
- `src/lib/Keys.svelte` (new): one `kbd` per key, a sided modifier with a small L or R, inside a `span.keys` with `role="img"` and the spoken name. The mark is `--fs-caption` (11px, was 9px), `--text-2`, 2px up from the keycap's bottom (C530).
- `src/lib/ShortcutButton.svelte`, `src/lib/StagePath.svelte`, `src/lib/Pill.svelte`, `src/routes/onboarding/+page.svelte`: each draws its keys with `Keys` (Q51, C520). `git grep -n "keycaps(" -- src` now finds only `Keys.svelte` and `shortcut.ts`. The pill's `kbd` style moves to `.hud :global(kbd)`, and its mark takes the words' colour. Onboarding's own `.keys` rule goes: `tokens.css` already sets it for `.prefs`. Onboarding's last step and the pill now read the key's name to a screen reader ("Right Option").
- `DESIGN.md`: a *Keycap* entry naming the component, the mark's size, colour and place (C530).
- `src-tauri/src/hotkey.rs`: `a_key_a_modifier_or_a_click_during_the_second_press_discards` asserts `p.dirty` right after the click (C502).
- `src-tauri/src/fnkey.rs`: the AC74 catch-up test goes on to a keyed shortcut (⌘A) still in its second press when the tap times out: it keeps recording, and letting go locks (C503).
- `src-tauri/src/shortcuts.rs`: the property test asserts that when `wait(t)` is none, `tick(t + 1.0)` takes nothing (C521). Its generator also lets go of everything at once a third of the time it changes modifiers, because without that the 400 runs never reached `Tapped` (443 `Hold`s, 0 `Tapped`), and the new assertion couldn't fail.
- `design.md`: names `Shortcuts::wait`, its 50 ms poll while a press is held, and says `step` ticks every turn (C500).
- `README.md`, `docs/wiki/product/stories/04-dictation.md`: the L or R mark shows wherever the key shows (Q51).
- Tests: `tests/voice.spec.ts`, `tests/onboarding.spec.ts`, `tests/pill.spec.ts`, one AC91 test each.
- Exhibits retaken: `settings-voice-modifier-key-*` (AC82, by its test), `settings-voice-right-option-*`, `settings-voice-hyper-key-*`, `settings-listen-no-ax-*`, `settings-voice-recorder-{before,open}-*` and `onboarding-key-modifier-only-*`: every shot with a sided key. New: `onboarding-done-right-option-*` (the last step, "hold ⌥R and talk") and `pill-listening-right-option-*` ("Release ⌥R to paste"). Shots with no sided key didn't change and weren't retaken.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, five sites turned an accelerator into keycaps themselves with `keycaps()`, and only `ShortcutButton` drew the side mark. Now `Keys.svelte` takes `accel`, splits it on `+`, and renders each key as `keycaps(k)[0]` plus `small.side` when `sided(k)` names a side, inside `span.keys[role=img][aria-label=spoken(accel)]`. `ShortcutButton` (Listen's four keys, onboarding's key step, Meeting notes' key), `StagePath` (the Listen header), onboarding's last step (voice and meeting keys) and `Pill`'s `ends` snippet (listening) use it. No state is added; the key still comes from `voice_get`/`meeting_get` and the `dictation` event's `key`. No Rust code changed, only tests.
2. **Why this approach:** The ruling offered two options: return the side from `shortcut.ts` with each keycap, or add one component. One component means a single place that draws the mark, so a later site can't miss it. I put the wrapper and its spoken name in the component too, because three of the five sites had a wrapper and only one named the key. For C530 I took `--fs-caption` over naming a 9px size in DESIGN.md, so no new size enters the type scale. For C521 I widened the generator, not a new test, because the ruling asks for the assertion in the property test and the test never reached `Tapped` without it.
3. **Assumptions:** That a `role="img"` span inside the button doesn't change the button's name: the button's `aria-label` wins, and AC50's tests, which find the button by that name, pass. That an 11px mark beside a 12px symbol still reads as a mark: the exhibits show it in `--text-2`, smaller and lower. If it doesn't, only the size in `Keys.svelte` changes. That `.hud :global(kbd .side)` outranks `Keys`' own `.side` colour (0,2,1 against 0,2,0); the pill exhibit shows the mark in the words' grey.
4. **Races & failure:** None new: the component is pure rendering of a prop. No stored data changes, so an older Myna is unaffected. The Rust changes are test-only.
5. **Proof:** Red first: the three AC91 UI tests failed (header "⌥" against "⌥R"; the onboarding and pill texts without R). Green after `Keys`. Mutation Q5 (`reset(true)` → `reset(false)` in `click`, `State::Second`): `a_key_a_modifier_or_a_click_during_the_second_press_discards` fails at the new `assert!(p.dirty, …)`. Mutation E2 (drop `| Press::Second` in `held_key`): `a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` fails with `left: [Lock] right: []` at the 4.5 s catch-up. Mutation "no `Tapped` arm in `wait`": the property test fails, "run 6: a tick took something while the loop would block", `[Drop]`. Before the generator change, the same mutation passed. All three mutations reverted; the gate below ran on the clean tree.
6. **Blast radius:** Every keycap in the app except the search fields' `/` hint (`History`, `Meetings`), which shows no shortcut. The pill's text for any key, the Listen header, onboarding's last step, the shortcut buttons on Listen, onboarding and Meeting notes. Keys with no side render as before, apart from the onboarding keys' gap (3px from `tokens.css` in place of 2px) and the new screen reader names on onboarding's last step and the pill. The property test's random sequence changed, so its 400 runs now cover different event orders; it still passes.
7. **Not tested:** The mark on a real Retina screen in the app (headless WebKit only), and VoiceOver reading the pill's "Release Right Option to paste". The `title` hover stays on the shortcut button only; the other sites don't show a tooltip, which AC91 doesn't ask for.

### Gate

- app builds: pass (235s)
- Rust tests: fail twice, then pass (246s, 69s, 84s). The two failures were wall-clock meeting tests this round doesn't touch, at load averages of 35 to 50 from other jobs' test runs: `meeting::tests::them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` (both runs), `a_meeting_takes_the_tab_as_its_source_and_them_lasts_the_whole_meeting` and `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (second run). Run alone, `them_wav_lines_up…` failed 1 time in 4, so it is load-sensitive, not something this round broke. The third run passed.
- clippy: pass (95s), 13 warnings, the same count as round 6, none in this job's files (`agent.rs`, `ai.rs`, `echo.rs`, `markdown.rs`, `lib.rs:1201` and others from `main`).
- frontend types: pass (40s)
- unit tests: pass (126s)
- extension tests: fail once (3s), then pass (1s). The failure was `connect.node-test.mjs:38`, a fully faked test that waits 50 ms under that load. This round doesn't touch `extension/`.
- UI tests: fail twice (288s, 301s), then pass (234s). Run as `playwright test` on port 1440 with `.scratch/pw.config.ts`, because port 1430 is held by job 506 and 1420 by the owner's `tauri dev`. Both failures were `calls.spec.ts:14` and `coverage.spec.ts:5`, the first test of a worker while the dev server warmed up, as in round 6. Run alone they passed 12 of 12.

Tests: Rust 691 → 691 passed (12 ignored; this round extends three tests and adds none), UI 489 → 492, unit 66, extension 30.

<details><summary>build output</summary>

```
   Compiling objc2-audio-toolbox v0.3.2
   Compiling objc2-app-kit v0.3.2
   Compiling coreaudio-rs v0.14.2
   Compiling cpal v0.18.2
   Compiling objc2-web-kit v0.3.2
   Compiling tao v0.37.2
   Compiling muda v0.20.0
   Compiling window-vibrancy v0.8.1
   Compiling objc2-osa-kit v0.3.2
   Compiling global-hotkey v0.8.0
   Compiling osakit v0.3.1
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3m 36s
       Built application at: src-tauri/target/debug/myna
```

</details>
<details><summary>rust output</summary>

```
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys ... ok
test voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 691 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 57.49s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

</details>
<details><summary>clippy output</summary>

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 33s
```

</details>
<details><summary>check output</summary>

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
1796818828766 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-505-modifier-only-shortcuts-for-voice"
1796818829162 COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>
<details><summary>unit output</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.084625ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.113ms)
✔ a record from before #463 has no minutes text (0.0665ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (3828.06275ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (5534.285209ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (9085.554542ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (7156.3795ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (3393.796083ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (4944.139333ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (14712.995584ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (5996.356125ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (2105.956416ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 125576.737209
```

</details>
<details><summary>extension output</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.287292ms)
✔ the constants are the fixture's (1.965834ms)
✔ every message matches the fixture (0.469083ms)
✔ what the add-on doesn't understand is ignored (0.132292ms)
✔ frames match the fixture (0.195ms)
✔ the bundled file is valid (121.424875ms)
✔ a good remote file is taken, and a numeric version is allowed (0.43425ms)
✔ anything off is refused (0.805458ms)
✔ a selector the page can't compile is refused when the caller can check (1.3385ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.819458ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.243125ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (6.45775ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 857.190167
```

</details>
<details><summary>ui output</summary>

```
  ✓  475 tests/voice.spec.ts:566:3 › AC50: Meta pressed and let go is saved alone, with the side pressed and shown (Q43, Q49) (776ms)
  ✓  476 tests/voice.spec.ts:578:1 › AC91: the Listen header shows right ⌥ with its R, drawn by the same keycap as the button (Q51) (722ms)
  ✓  477 tests/voice.spec.ts:588:1 › AC51: Hyper is saved as LCtrl+LAlt+LSuper+LShift, in whatever order the keys go down (823ms)
  ✓  478 tests/voice.spec.ts:598:1 › AC52: every modifier held since the recorder opened is saved, once all are let go (752ms)
  ✓  479 tests/voice.spec.ts:616:1 › AC53: modifiers and a key are saved at the key press, letting go saves nothing more, and a typing key alone is refused (648ms)
  ✓  480 tests/voice.spec.ts:631:1 › AC54: Esc while modifiers are held cancels, and letting go after saves nothing (637ms)
  ✓  481 tests/voice.spec.ts:643:1 › AC55: fn from the backend joins the modifiers held, alone or with a key (717ms)
  ✓  482 tests/voice.spec.ts:663:1 › AC56: the second Dictate key and both cleanup keys take a modifier-only key too (748ms)
  ✓  483 tests/voice.spec.ts:677:1 › AC58: no side choice shows, and a key stored with no side keeps its keycaps (Q43) (1.8s)
  ✓  484 tests/voice.spec.ts:689:1 › AC59: a screen reader hears a key by its names, sides and fn included (1.3s)
  ✓  485 tests/voice.spec.ts:696:1 › AC62: the lock, double-tap only and the tap time show; turning the lock off saves double-tap only off (Q48, trial 5 C402) (855ms)
  ✓  486 tests/voice.spec.ts:714:1 › AC81: Input Monitoring has a row under voice typing; while the warning shows, only the warning has a button (Q41) (744ms)
  ✓  487 tests/voice.spec.ts:725:1 › Trial 3 C231: in a narrow window the Input Monitoring warning's button sits under its text (1.8s)
  ✓  488 tests/voice.spec.ts:734:1 › AC88: while Input Monitoring isn't allowed, Listen warns that Myna can't hear the shortcut, with a button to System Settings (Q38) (618ms)
  ✓  489 tests/voice.spec.ts:742:1 › AC81: with Input Monitoring allowed, its row says Allowed and its reason, and no warning shows (689ms)
  ✓  490 tests/voice.spec.ts:750:1 › AC89: Listen shows Accessibility beside Input Monitoring, for the shortcut (Q40) (746ms)
  ✓  491 tests/voice.spec.ts:761:1 › Trial 2 C151: opening the recorder on a modifier-only key moves no row (536ms)
  ✓  492 tests/voice.spec.ts:770:1 › AC82: the Settings page with a modifier-only key and Input Monitoring missing (712ms)

  492 passed (3.9m)
```

</details>

### Left running

None.

## Round 6

### What changed

- `spec.md`, `design.md`, `context.md`: the owner's rulings Q47 to Q49. *What changes* items 4, 5, 7, 11 and 14, *Must never happen* item 7, criteria AC29 to AC31, AC46, AC50, AC62, AC68, AC82, and a new AC90 (a key during the second press of a double tap): 89 criteria. design.md now matches the code where trial 5 C422 found it didn't: the states and outputs, where the tick lives, a click in `Tapped`, the loop's wait, the one mode, the lock's description.
- `src-tauri/src/hotkey.rs`: a new state `Second`, the second press of a double tap, still recording (Q47). Its release answers `Lock`, however long it was held. Another key, another modifier or a click during it answers `Discard`, dirty. Tests for AC29 to AC32 move the lock to the release; a new test for AC90.
- `src-tauri/src/shortcuts.rs`: `end` and `held_key` know `Second`. `Shortcuts::wait` gives the loop's timeout: none while idle or locked, 50 ms while a press is held, and until the window ends while a quick tap waits (C424). Tests: ⌥ then ⌥D starts cleanup and ⌥ then ⌥M starts meeting notes with no lock left (AC90, C410, C450); the kept C401 assertion; a second press at a change answers Discard (AC46); the loop tests run on a thread with a 5 s limit and at most 10 turns (C400); a test of `wait` (C424).
- `src-tauri/src/fnkey.rs`, `src-tauri/src/lib.rs`: `stream()` returns the sender and the receiver, and `answer` starts the loop after `lib.rs` manages the module, so the 10 ms poll goes (C423).
- `src-tauri/src/voice.rs`: the minimum key time takes 100 to 500 ms; a save outside is refused with "Pick a time from 0.1 to 0.5 seconds.", and a stored value outside reads as the nearest bound without rewriting the row (Q48). The doc comment on `mode` says what's true (C411).
- `src-tauri/src/session.rs`: the test helpers lose the stored mode nothing read; the loops say "menu" for the menu bar item (C420).
- `src/lib/VoiceShortcut.svelte`: "Count as a tap under", 0.1 s to 0.5 s, described "A shorter press is a tap: tap twice to lock.", or "A shorter press adds nothing." with the lock off (Q48).
- `src/lib/ShortcutButton.svelte`: a sided keycap shows a small L or R, and the button's `title` is the spoken name, so hovering shows "Right Option" (Q49). This is the recorder button on Listen, onboarding and Meeting notes. The Listen header's summary keycaps (StagePath) and onboarding's last step don't show the mark.
- `src/routes/onboarding/+page.svelte`: always the Hold wording (C411). `src/lib/recorder.svelte.ts` uses `modsOnly` in place of the inline check (C421).
- Tests: `tests/voice.spec.ts` (AC50 with the mark and the title, AC51, AC55, AC58, AC62 starting with double-tap only on, C402), `tests/onboarding.spec.ts` (AC60, a new C411 test with `mode: "tap"`).
- `README.md` and the Dictation wiki page: the L or R mark, the lock at the second release with a key starting its own shortcut, "Count as a tap under" and its range, two new decisions (Q47, Q48), and "ends the dictation silently and hides the pill" for a discard (C434). The Meeting notes and onboarding pages don't describe any of this. `GLOSSARY.md` doesn't either.
- Exhibits retaken: every `settings-listen-*` and `settings-voice-*` shot, and `onboarding-key-modifier-only-*` (now `LCtrl+RAlt`, with its marks).

The ruling says the lock takes hold when the second press is let go. A second press held long still locks at its release (round 5 kept it locked too), where Hex treats it as a hold. AC31 says so.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `hotkey::Processor` answered `Lock` at the second press (`Tapped` → `Locked`). Now `Tapped` → `Second` at the second press (no answer), and `Second` → `Locked` with `Lock` at its release (`nonmatching`); in `Second` any other key, modifier (`nonmatching`) or click (`click`) resets dirty and answers `Discard`. In `shortcuts::decide` the active slot's `Discard` already hands the same event to the other slots (`feed_all`), which is how ⌥D's cleanup slot starts; the meeting key is checked apart, so ⌥M answers `[Discard, ToggleMeeting]`. Before, `fnkey::stream(app)` spawned a thread that sleep-polled for the managed `Shortcuts` and then looped on `step`, which woke every 50 ms. Now `fnkey::stream()` returns `(send, rx)`, `lib.rs` manages `Shortcuts` with `send` and then calls `fnkey::answer(app, rx)`, whose thread loops on `step`; `step` asks `wait(now)` under the Shortcuts lock and blocks on `rx.recv()` or calls `recv_timeout`. `voice::get` clamps `voice_min_key_ms`; `voice::set` refuses outside 100..=500. In the UI, `ShortcutButton` renders each `+` token as a `kbd` with `keycaps(k)[0]` and a `small.side`, and sets `title={spoken(key)}`.
2. **Why this approach:** For Q47 the other option was a flag on `Tapped`; a separate state keeps each answer in one match arm and lets `end` and `held_key` name it. For C424 the judge suggested blocking unless `Tapped`; I found that a quick release enters `Tapped` without sending anything, so a loop blocked in `recv()` would never wake to drop it. Polling only while a press is held (`Hold`) covers that without a new wake message in `Do`. For Q48 I clamp on read rather than rewrite, as the ruling says, and parse as `i64` so a negative stored value clamps to 100 too. For C401/C402 I kept the trial's exact assertions. For C400 I ran each loop scenario in `within`, a thread with a 5 s limit, plus at most 10 turns, because a mutation that makes `wait` block forever couldn't be bounded by a turn count alone.
3. **Assumptions:** That every silent transition into `Tapped` starts from `Hold`; if another path entered `Tapped` while the loop blocks, its drop would wait for the next answer. That a 50 ms wake while a key is held is fine: it lasts only as long as a press. That WebKit keeps the `kbd` with `grid-auto-flow: column` on one line; the screenshots show it does. That nobody outside this branch stored a minimum key time outside 0.1 to 0.5 s; if they did, it reads as the nearest bound.
4. **Races & failure:** `wait` and `tick` take the Shortcuts lock beside the tap thread and the commands; neither calls anything that waits while holding it. Between `wait` returning `None` and `recv()` blocking, a press can start: its `Start` is sent and wakes `recv()`. A press that starts and ends in that gap enters `Tapped` after a `Start` was sent, so the loop wakes, ticks, and then sees `Tapped`. If the loop's thread died, no answer would run, as before. An older build doesn't read `voice_min_key_ms`, and this build never rewrites it on reading.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib`: 691 passed, 12 ignored. Red first: 10 failing after the new Q47 tests (6 in `hotkey`, 4 in `shortcuts`), 1 for Q48 (`the_three_hold_settings…`), 9 UI tests for Q48, Q49, C402 and C411. Mutation S8 (`Out::Drop` out of the discard check): `the_tick_drops_a_quick_tap…` fails with `([Drop], false)` against `([Drop, Start { clean: true }], true)`. Mutation S6 (no `self.tick(now())` in `step`): `the_streams_loop…` fails in 0.01 s with `[Start]` against `[Start, Drop]`, no hang. Mutation U5: AC62 fails with `double_tap_only: true` against `false`. UI tests on port 1438.
6. **Blast radius:** `State` gained `Second`: `shortcuts::State::end`, `held_key` and the property test's `busy` (any non-idle) read it. `fnkey::stream`'s one caller is `lib.rs`. `ShortcutButton` serves Listen's four keys, onboarding's key and Meeting notes' key; meeting keys have no side, so they only gain the hover title. `voice::MAX_MIN_KEY_MS` is gone; nothing else used it.
7. **Not tested:** The real loop thread's wakeups in the app (no `sample` run), and the second-release lock, ⌥ then ⌥D and the mark on a real keyboard: the checklist below. The hover tooltip is pinned by its `title` attribute only; a headless screenshot doesn't show tooltips.

Keyboard checklist for the owner (Q43 to Q45, Q47 to Q49):
- [ ] Settings › Listen shows no Activation setting and no side choices.
- [ ] Record Dictate by pressing right ⌥ alone: it saves, the keycap shows ⌥ with a small R, and hovering it shows "Right Option". Left ⌥ then starts nothing.
- [ ] Tap ⌥ twice quickly: one start sound, it keeps recording after you let go, and a third press stops and pastes.
- [ ] Tap ⌥ once quickly: no second sound, nothing pastes, and the pill says "Didn’t hear anything".
- [ ] With cleanup on ⌥D: tap ⌥, then press ⌥D at once: cleanup starts, no ∂ is typed, and nothing stays locked. The same with meeting notes on ⌥M starts meeting notes.
- [ ] "Count as a tap under" offers 0.1 s to 0.5 s only, and its description changes when Double-tap to lock is turned off.

### Gate

- app builds: pass (176s)
- Rust tests: pass (202s)
- clippy: pass (116s), no warning in this job's files (13 warnings, the same count as round 5, in `agent.rs`, `ai.rs`, `echo.rs`, `markdown.rs` and others on `main`)
- frontend types: pass (30s)
- unit tests: pass (77s)
- extension tests: pass (1s)
- UI tests: fail on the first run (279s), pass on the rerun (122s). Run as `playwright test` on port 1438 with `.scratch/pw1438.config.ts`, because port 1430 is held by job 506's dev server. The first run failed three tests this round doesn't touch: `calls.spec.ts:14` and `coverage.spec.ts:5`, each the first test of a worker while the dev server warmed up, and `meeting.spec.ts:238`, a clock test (timer read 1:13 against 1:05). All three passed alone, and the whole check then passed: 489 passed.

Tests: Rust 688 → 691 passed (12 ignored), UI 488 → 489, unit 66, extension 30.

<details><summary>build output</summary>

```
   Compiling objc2-osa-kit v0.3.2
   Compiling global-hotkey v0.8.0
   Compiling osakit v0.3.1
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 34s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>rust output</summary>

```
test voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys ... ok
test vad::tests::the_model_and_its_licence_are_bundled ... ok
test vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave ... ok
test voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 691 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 37.56s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

</details>

<details><summary>clippy output</summary>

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 54s
```

</details>

<details><summary>frontend types output</summary>

```

failed to load config from factory/dashboard/vite.config.ts
1796812900175 START "."
1796812900176 COMPLETED 302 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests output</summary>

```
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (2015.163166ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 76643.467042
```

</details>

<details><summary>extension tests output</summary>

```
✔ the tap worklet mixes to mono and posts 4096-sample batches (4.871875ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 350.313459
```

</details>

<details><summary>UI tests output (first run, then the rerun)</summary>

```

    Error Context: test-results/meeting-the-recording-pill-7d8cc-live-and-goes-when-it-stops/error-context.md

  3 failed
    tests/calls.spec.ts:14:1 › a detected call offers Start notes, which starts it ─────────────────
    tests/coverage.spec.ts:5:1 › a normal UI test run loads code that is not instrumented ──────────
    tests/meeting.spec.ts:238:1 › the recording pill shows Recording, the timer and Mic live, and goes when it stops 
  486 passed (4.6m)
---
  ✓  486 tests/pill.spec.ts:199:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (270ms)
  ✓  487 tests/pill.spec.ts:212:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (379ms)
  ✓  488 tests/pill.spec.ts:237:1 › a new dictation clears the question (281ms)
  ✓  489 tests/pill.spec.ts:246:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (474ms)

  489 passed (2.0m)
```

</details>

### Left running

None.

## Round 5

### What changed

- `spec.md`, `design.md`, `context.md`: the owner's rulings Q43 to Q45. *What changes* items 2, 4, 5, 7, 8, 9, 11 and 14, *Must never happen* items 2, 3 and 9 and a new item 11 (a double tap plays two start sounds), criteria AC2, AC3, AC17, AC26, AC27, AC29 to AC31, AC34, AC37, AC46 to AC48, AC50 to AC52, AC55, AC58, AC60, AC62, AC71, AC82, AC84, AC85, and *Out of scope*. AC40 is removed with Tap mode: 88 criteria. The design gains a fifth place where Myna differs from Hex's code (the quick tap and the lock), `tick`, `Drop`, and `Shortcuts::step`.
- `src-tauri/src/hotkey.rs`: a press starts at once (Q44). A release after the minimum key time is `Stop`. A quicker release moves to the new state `Tapped(at)`, still recording: a matching press within 0.3 s answers `Lock` with no second `Start`, and any event or `tick` after that answers `Drop`. In `Tapped`, another key, another modifier or a click answers `Discard`. With the lock off, a quick release is `Drop` at once. The 0.3 s floor stays for interruptions of a modifier-only press (`least`). `Out::Up` goes; `Out::Drop` is new. Tests rewritten for AC2, AC3, AC17, AC29 to AC31, AC34, plus a new one for a key, modifier or click after a quick tap.
- `src-tauri/src/shortcuts.rs`: Tap mode goes (Q45): no `tap` field, no `Do::Toggle`, Esc cancels whenever a press is in progress or the session records. `Do::Drop` is new. `Shortcuts::tick` drops a quick tap whose window is over and frees the other keys. `Shortcuts::step` is the stream's loop: one answer, `act`, `ran`, then `tick` (C300). Tests: the stored `tap` mode works as the one mode (AC47), the tick (AC2, AC31), the loop (C300), a quick tap at a change (AC46), and the property test (AC71) with the lock off and ticks in place of Tap mode.
- `src-tauri/src/fnkey.rs`: `stream`'s thread runs `Shortcuts::step` (C300). The catch-up test: a missed release under the minimum key time now waits and drops.
- `src-tauri/src/session.rs`: `Do::Drop` ends with no sound and shows "Didn’t hear anything" (Q44). `Do::Discard` ends with no sound and hides the pill. The "nothing heard" hint reads the trace's mode, so a dictation from the menu gets "Talk, then stop it from the menu bar". The C111/C130 ordering test uses `shortcuts::tests::with` and `took` (C320). Tests: AC26 without Tap mode, AC29 (one start sound), AC48.
- `src-tauri/src/voice.rs`: `mode` stays, read and written back as stored, and nothing else reads it (Q45). Test for AC47.
- `src/lib/recorder.svelte.ts`: each modifier is saved with the side of the key pressed, from `KeyboardEvent.code`; a modifier held before the recorder opened has no side; the first side pressed of a kind is kept (Q43). The meeting notes check for modifiers alone reads sided names too.
- `src/lib/VoiceShortcut.svelte`: no Activation row and no side choices. The three settings always show; "Ignore presses shorter than" says "A quicker tap adds nothing, unless you tap again to lock."
- `src/lib/StagePath.svelte`, `src/routes/settings/+page.svelte`: Listen's value is always Hold, and the pill preview is the Hold form.
- Tests: `tests/voice.spec.ts`, `tests/onboarding.spec.ts`, `tests/stage-path.spec.ts`.
- `README.md` and the Dictation wiki page (`docs/wiki/product/stories/04-dictation.md`): no Tap mode, sides from the key pressed, the new start rules, three new decisions. `GLOSSARY.md` has no mention of Tap mode, sides or the start rules, so it is unchanged. The Meeting notes and onboarding pages don't mention them either.
- Exhibits retaken: `settings-voice-modifier-key-*` (AC82, `LCtrl+RAlt`), `settings-listen-input-warning-*` (880 and 640), `settings-listen-no-ax-*`, `settings-voice-hyper-key-*`, `settings-voice-lock-off-*`, `settings-voice-recorder-before-*` and `-open-*`. New: `settings-voice-right-option-*`. Removed, since the screens are gone: `settings-voice-tap-mode-*`, `settings-voice-sides-hyper-*` (880, 640 and second key) and `settings-voice-left-option-*`.

Tests removed because their behaviour is gone:
- Rust: `tap_mode_toggles_at_the_release_of_a_long_enough_press` and `tap_mode_with_a_modifier_only_key_needs_0_3_s` (old AC47, AC48), `in_tap_mode_a_key_in_the_first_moments_of_the_set_toggles_cleanup_on` (AC40), and the Tap-mode parts of `esc_with_nothing_recording_and_nothing_held_is_left_alone`. `in_tap_mode_esc_with_the_set_held_cancels_and_letting_go_starts_nothing` became `esc_with_the_set_held_cancels_and_letting_go_starts_nothing`. The session's Tap-mode tests now drive the menu item, which keeps its toggle and its limit, and are renamed for it.
- UI: "Tap saves, says how it stops, and the preview follows", "Trial 3 C230: the side description shows once…", "Trial 2 C150: each modifier's side choice stays inside the list…", the Tap part of AC62 and the side-choice part of C151 (trial 3 C201).

The start sound of a press that another key, a click or another modifier interrupts has already played when the dictation is dropped: ⌥E plays the start sound and types ´, and the drop itself is silent. *Out of scope* says so (Q44).

"Ignore presses shorter than" (`min_key_ms`, 0.2 s at first) is now the quick tap: a press let go sooner is dropped, unless a second press within 0.3 s locks it. It applies to every key. The spec's item 4 says so.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `hotkey::Processor` answered `Out::Up(bool)` at a release and locked at the second release; `shortcuts::State` mapped outputs per mode (`acts`, `tap`), and `fnkey::stream`'s thread ran `crate::act` then `Shortcuts::ran`. Now `Processor` has the state `Tapped(at)`: `process` and `click` first call `tick(now)`, a quick release enters `Tapped`, a matching press in it answers `Lock`, and the expiry answers `Drop`. `shortcuts::acts` is a free function with one mapping. `Shortcuts::tick(now)` takes the lock, ticks the active slot, frees it and resets the others, and `put`s the answers. `Shortcuts::step(rx, act, now)` is the stream thread's loop (`recv_timeout` 50 ms, `act`, `ran`, `tick`). `fnkey::stream` waits for the managed `Shortcuts` and loops on `step`. `Session::run` maps `Do::Drop` to `end(false, Pill::Error "Didn’t hear anything")` and `Do::Discard` to `end(false, Pill::Idle)`. In the UI, `Recorder.#seen` is a `Map` of kind to token, filled from `KeyboardEvent.code`. State lives where it did: presses in the Shortcuts lock, recording in the session's slot and `live`.
2. **Why this approach:** For Q44 I could lock at the second release (Hex's place) or at the second press. The owner's words say the second press locks, and a second press held long then stays locked rather than becoming a second hold; I took the literal reading, and auto-repeats never reach the processor, so they can't stop it. For the drop with no event, a timer thread per tap was the other option; the stream's loop already runs on its own thread, so it ticks there every 50 ms and that also gives C300 its seam. For Q45 I kept `Voice.mode` and its read and write rather than dropping the field, so `voice_mode` stays exactly as stored with no new rule in `set`.
3. **Assumptions:** That the stream thread finds `Shortcuts` managed soon after it's made (lib.rs manages it on the line that makes the stream); if it never were, no answer would run. That 50 ms of tick lag after the 0.3 s window is fine: the drop comes 0.3 to 0.35 s after a quick release. That the lock row `voice_double_tap_lock` was never written for a user who had Tap mode, so its default (on) gives Q45's "lock on"; a user of this unreleased branch who turned it off keeps it off. That WebKit gives `AltRight` and the like as `KeyboardEvent.code` for modifier keys, as Playwright's WebKit does; if a keyboard sent no side code, the modifier would be saved with no side, which matches either.
4. **Races & failure:** The stream thread now takes the Shortcuts lock in `tick`, beside the tap thread, the check thread and command threads. `tick` calls only `put` (a channel send) under the lock, so it never waits on the session. A Drop and a new Start can come from one event (a press after the window, before a tick); they're ordered ends first, so the session ends the old dictation before the new one starts. If the session isn't recording when the Drop arrives (its start failed), `end` returns early and shows nothing. An older build reads `voice_mode` as it was left, so a Tap user going back keeps Tap mode; it never reads the new rows.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml`: 688 passed, 12 ignored. Red first: 7 failing after the new tests and before the fixes (the lock sequences, the tick freeing the other keys, the catch-up drop). Mutation for C300: with `self.ran(d)` deleted from `Shortcuts::step`, `the_streams_loop_runs_each_answer_reports_it_and_ticks` fails (36 passed, 1 failed in `shortcuts`). The hotkey tests pin `Lock` with no `Start` at the second press (`a_quick_tap_and_a_second_press_lock_the_same_dictation_with_no_second_start`), and the session test pins one start sound (`a_locked_dictation_keeps_the_hold_pill_and_no_time_limit`). UI: 488 passed; AC50 presses `ControlLeft`/`ControlRight` and so on and expects `LCtrl` and `RCtrl`. `pnpm check`: 0 errors.
6. **Blast radius:** `Do` lost `Toggle` and gained `Drop`: `lib.rs::act` passes both to `Session::run`. `Session::toggle` stays for the menu items `dictate` and `dictate-clean`. `StagePath` lost its `mode` prop; its one caller is the settings page. The recorder serves Listen, onboarding and Meeting notes; meeting notes still refuses modifiers alone, and a keyed shortcut gets no sides. Traces still store `hold` or `tap` (`tap` only from the menu now).
7. **Not tested:** The real tick on the stream thread and the real `KeyboardEvent.code` of a right-hand modifier in the app's WebView: both need the app and a keyboard (the checklist below). The 50 ms tick lag is not measured. UI tests ran on port 1438 with `.scratch/pw1438.config.ts`, because port 1430 is held by job 506's dev server (pid 42790, not this job's).

Keyboard checklist for the owner (Q43 to Q45):
- [ ] Settings › Listen shows no Activation setting and no side choices.
- [ ] Record Dictate by pressing right ⌥ alone: the key saves, and then left ⌥ starts nothing while right ⌥ does.
- [ ] Record left ⌃ with right ⌥, then check that only that pair starts it.
- [ ] Press the key: the start sound plays at once. Hold it a second and let go: the words paste.
- [ ] Tap it quickly once: no second sound, nothing pastes, and the pill says "Didn’t hear anything".
- [ ] Tap it twice quickly: one start sound, it keeps recording with nothing held, and a third press stops and pastes.
- [ ] With Dictate on ⌥, type ⌥E: ´ appears (the start sound plays, and nothing else).
- [ ] Turn Double-tap to lock off: a quick tap drops, and two taps never lock.
- [ ] If an older build had Tap mode on, the key now holds to talk and taps twice to lock.

### Gate

- app builds: pass (37s)
- Rust tests: pass (95s)
- clippy: pass (38s), no warning in this job's files (the warnings are on `main`, such as `markdown.rs`)
- frontend types: pass (12s)
- unit tests: pass (38s)
- extension tests: pass (2s)
- UI tests: pass (168s), run as `playwright test` on port 1438 (1430 held by another job's dev server)

Tests: Rust 685 → 688 passed (12 ignored), UI 491 → 488 (three tests of removed screens gone), unit 66, extension 30.

<details><summary>build output</summary>

```
.svelte-kit/output/server/chunks/utils.js                                38.07 kB │ gzip: 10.99 kB
.svelte-kit/output/server/remote-entry.js                                55.31 kB │ gzip: 12.11 kB
.svelte-kit/output/server/entries/pages/main/_page.svelte.js            107.69 kB │ gzip: 25.01 kB
.svelte-kit/output/server/chunks/server.js                              120.06 kB │ gzip: 31.49 kB
.svelte-kit/output/server/entries/pages/settings/_page.svelte.js        131.71 kB │ gzip: 28.20 kB
.svelte-kit/output/server/index.js                                      131.83 kB │ gzip: 33.23 kB

✓ built in 2.87s

Run npm run preview to preview your production build locally.

> Using @sveltejs/adapter-static
  Wrote site to "build"
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.48s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>rust output</summary>

```
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave ... ok
test voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 688 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 12.11s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

</details>

<details><summary>clippy output</summary>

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.30s
```

</details>

<details><summary>frontend types output</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json

failed to load config from factory/dashboard/vite.config.ts
1796806162409 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-505-modifier-only-shortcuts-for-voice"
1796806162411 COMPLETED 302 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit output</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.102208ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.134167ms)
✔ a record from before #463 has no minutes text (0.084125ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1652.197ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (586.506ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1194.337458ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1702.789125ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (1678.557084ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (891.498917ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (2126.33775ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (2537.320416ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (739.830792ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 36989.494833
```

</details>

<details><summary>extension output</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.174959ms)
✔ the constants are the fixture's (1.772625ms)
✔ every message matches the fixture (0.652875ms)
✔ what the add-on doesn't understand is ignored (0.130625ms)
✔ frames match the fixture (0.205209ms)
✔ the bundled file is valid (1.605708ms)
✔ a good remote file is taken, and a numeric version is allowed (0.22225ms)
✔ anything off is refused (0.442042ms)
✔ a selector the page can't compile is refused when the caller can check (0.393208ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.225667ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.142209ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.588666ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 1709.531042
```

</details>

<details><summary>UI output</summary>

```
  ✓  471 tests/voice.spec.ts:566:3 › AC50: Shift pressed and let go is saved alone, with the side pressed (Q43) (975ms)
  ✓  472 tests/voice.spec.ts:566:3 › AC50: Meta pressed and let go is saved alone, with the side pressed (Q43) (940ms)
  ✓  473 tests/voice.spec.ts:577:1 › AC51: Hyper is saved as LCtrl+LAlt+LSuper+LShift, in whatever order the keys go down (1.4s)
  ✓  474 tests/voice.spec.ts:587:1 › AC52: every modifier held since the recorder opened is saved, once all are let go (828ms)
  ✓  475 tests/voice.spec.ts:605:1 › AC53: modifiers and a key are saved at the key press, letting go saves nothing more, and a typing key alone is refused (863ms)
  ✓  476 tests/voice.spec.ts:620:1 › AC54: Esc while modifiers are held cancels, and letting go after saves nothing (816ms)
  ✓  477 tests/voice.spec.ts:632:1 › AC55: fn from the backend joins the modifiers held, alone or with a key (1.0s)
  ✓  478 tests/voice.spec.ts:652:1 › AC56: the second Dictate key and both cleanup keys take a modifier-only key too (984ms)
  ✓  479 tests/voice.spec.ts:666:1 › AC58: no side choice shows, and a key stored with no side keeps its keycaps (Q43) (1.9s)
  ✓  480 tests/voice.spec.ts:677:1 › AC59: a screen reader hears a key by its names, sides and fn included (1.2s)
  ✓  481 tests/voice.spec.ts:684:1 › AC62: the lock, double-tap only and the minimum key time show; turning the lock off turns double-tap only off (840ms)
  ✓  482 tests/voice.spec.ts:697:1 › AC81: Input Monitoring has a row under voice typing; while the warning shows, only the warning has a button (Q41) (770ms)
  ✓  483 tests/voice.spec.ts:708:1 › Trial 3 C231: in a narrow window the Input Monitoring warning's button sits under its text (741ms)
  ✓  484 tests/voice.spec.ts:717:1 › AC88: while Input Monitoring isn't allowed, Listen warns that Myna can't hear the shortcut, with a button to System Settings (Q38) (748ms)
  ✓  485 tests/voice.spec.ts:725:1 › AC81: with Input Monitoring allowed, its row says Allowed and its reason, and no warning shows (763ms)
  ✓  486 tests/voice.spec.ts:733:1 › AC89: Listen shows Accessibility beside Input Monitoring, for the shortcut (Q40) (1.0s)
  ✓  487 tests/voice.spec.ts:744:1 › Trial 2 C151: opening the recorder on a modifier-only key moves no row (717ms)
  ✓  488 tests/voice.spec.ts:753:1 › AC82: the Settings page with a modifier-only key and Input Monitoring missing (2.1s)

  488 passed (2.8m)
```

</details>

### Left running

None.

## Round 4

### What changed

- `src-tauri/src/shortcuts.rs`: `Shortcuts` keeps the count of Starts it sent that haven't run (`starting`), and the stream reports each answer it ran with `ran` (C221). `event` reads that count first and the session's flag second, both under the module's lock, through the new pure `recording(live, starting)` (C200, C221). `Env` now carries a reader of the session's flag (`live`) instead of a value. `event` returns only whether the event is stopped; `sync_voice` and `pause` return nothing. Every answer goes out through `send` only (C220). Tests: a `Rec` helper whose `send` records the answers (and marks them run, as the stream does), a test for `recording`, and the C200 test, which runs the queued Start inside the read of `live`.
- `src-tauri/src/fnkey.rs`: `STARTING` and `env` are gone. The tap and `catch_up_app` pass `Env { live, input }`, so the module reads the flag under its lock and the gap in `catch_up_app` closes too (C200). `stream` calls `Shortcuts::ran` after each answer runs. `callback` and `catch_up` return only what the tap reads. Tests use `Rec`.
- `src-tauri/src/session.rs`: tests build the module with `Rec`; `drive` runs what the module sent.
- `src/lib/Permissions.svelte`: while the Input Monitoring warning shows (Listen, Meeting notes), the Input Monitoring row has no button. The warning's button is the one (Q41). The warning row is `wide`, so a narrow page puts its button under its text (C231).
- `src/lib/VoiceShortcut.svelte`: "Pick which side's key counts." shows on the first side row of each key only (C230).
- Tests: `tests/voice.spec.ts` (AC81 per Q41, C230, C231, and the C201 `toBeDisabled()` check in the C151 test; `open` can set `key2`), `tests/meeting.spec.ts` (AC81 per Q41), `tests/onboarding.spec.ts` (onboarding's row keeps its button).
- `spec.md`: AC81 per Q41. `design.md`: the module's `event` signature, the Starts count and `ran`. Wiki `04-dictation.md`: the Input Monitoring row has no button while the warning shows.
- Exhibits retaken: `settings-listen-input-warning-*` (880 and 640), `settings-meeting-input-warning-640-*`, `settings-meeting-ax-row-*`, `settings-voice-sides-hyper-{880,640}-*`, `settings-voice-sides-hyper-second-key-880-*`, `settings-voice-modifier-key-*` (AC82).

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `fnkey::env(app)` read the session's `live` flag, then the static `STARTING` in fnkey, before `Shortcuts::event` took its lock; `stream` incremented `STARTING` on send and decremented it after `crate::act`. Methods returned a `Vec<Do>` that only tests read. Now `Shortcuts` owns `starting: AtomicUsize`. `Shortcuts::put` increments it for each `Do::Start` before calling `send`. `fnkey::stream`'s thread calls `Shortcuts::ran(d)` after `crate::act(&app, d)`, which decrements for a Start. `Shortcuts::event(e, now, Env { live, input })` takes the lock, loads `starting`, then calls `live()` (`fnkey::live`: `Session::recording`), and passes `recording(live, starting)` to `decide`. The tap callback (`fnkey::run`) and `catch_up_app` (from `run` and `check`) both go through `event`. `event` returns `bool`, `sync_voice` and `pause` return `()`. In the UI, `Permissions.svelte` drops the row's button for `input` when `shortcut` is set and it isn't allowed. The warning row has class `wide`. `VoiceShortcut.svelte`'s `sides` snippet renders the description for index 0 only.
2. **Why this approach:** The ruling allowed swapping the loads in `env`. That fixes the tap's order but leaves `catch_up_app` reading before the lock, and it keeps `STARTING` untestable (C221). Reading both inside `event`, under the lock, closes both gaps in one place, and the `live` closure is the seam the ruling asked for. I kept the reader per call rather than a constructor argument, so tests still pick the session's state per event (`ENV`, `REC`). For C220, tests record through `send` (`Rec`) instead of keeping a second output. For C231, I reused the token's `.row.wide` rule rather than adding CSS.
3. **Assumptions:** That `Session::start` sets `live` before it returns (session.rs:266), so the stream's `ran` comes after `live` is true. If `start` set `live` later on another thread, a lock could look stale between `ran` and that store. That every Start reaches `ran` exactly once: a Start sent and never run (app quit) needs no fix, but a `ran` without its `put` would wrap the count to `usize::MAX` and keep every lock forever. Only the stream calls `ran`, once per answer it got from `put`. That `try_state::<Shortcuts>()` in the stream thread always finds the module: answers only exist once it's managed.
4. **Races & failure:** The tap thread, the check thread (`catch_up_app`) and command threads take the Shortcuts lock. The stream thread doesn't, but it changes `live` and `starting`. With `starting` loaded first: if it reads more than 0, recording is true. If it reads 0, every Start sent has run, and `live` was stored before `ran` (SeqCst), so `live` is current. A Start whose `start` returned early leaves `live` false and the count at 0, so its lock is stale and dropped, as C110 wants. The `live` closure calls `Session::recording`, an atomic load, so no lock is taken while the Shortcuts lock is held. Nothing stored changes this round.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml`: 685 passed, 12 ignored. Red first: `a_lock_whose_start_runs_while_the_module_reads_stays` failed with `left: ([Start { clean: false }], false) right: ([Stop], false)` while `event` read `live` before `starting`, and passed after the swap. Mutation: `live || starting > 0` cut down to `live` fails that test and `a_dictation_counts_as_recording_while_the_session_records_or_a_start_is_on_its_way` (C221's experiment, 683 passed before). Mutation: `send` removed from `sync_voice` fails `a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_mode_changes` and the session test (C220's experiment). UI: the Q41, C230 and C231 tests were red (4 failed) before the Svelte changes. The C201 assertion passes and fails under U30 (`disabled` removed): `Expected: disabled Received: enabled`. UI 491 passed.
6. **Blast radius:** `Shortcuts::event`, `sync_voice` and `pause` are called by `fnkey` (`callback`, `catch_up`) and `lib.rs` (`voice_set`, `voice_pause`, `meeting_set`, `sync_shortcut`, setup), which read no return value but `consumed`. `Permissions.svelte` serves Listen, Write, Meeting notes and onboarding: only Listen and Meeting notes pass `shortcut`, so only they lose the row's button. Onboarding keeps it (test). The `.row.wide` class applies only the narrow-page stacking and the `> .end` rule, which the warning row doesn't have.
7. **Not tested:** The race itself on a real tap: the test runs the Start inside the `live` read, and the real interleaving needs the app. `fnkey::stream`'s `ran` call and `fnkey::live` run only in the app. C231 is tested on Listen; Meeting notes uses the same component (exhibit `settings-meeting-input-warning-640-*`). The real keyboard rows (AC84 to AC86) wait on the owner. UI tests ran on port 1438 with a config in `.scratch/` (`pw1438.config.ts`), because port 1430 is held by job 506's dev server (pid 42790, not this job's).

### Gate

- app builds: pass (33s)
- Rust tests: pass (37s)
- clippy: pass (16s), no warning in this job's files (the warnings are on `main`, such as `markdown.rs` and `lib.rs:1201`)
- frontend types: pass (5s)
- unit tests: pass (33s)
- extension tests: pass (0s)
- UI tests: pass (97s), run as `playwright test` on port 1438 (1430 held by another job's dev server)

Tests: Rust 683 → 685 passed (12 ignored), UI 489 → 491, unit 66, extension 30. The first gate run this round failed UI tests: 5 older tests in `tests/voice.spec.ts` saw `key2: null`, which the fixture had started to send. The fixture now sends `key2` only when a test sets it, and the whole gate ran again.

<details><summary>build output</summary>

```
   Compiling objc2-osa-kit v0.3.2
   Compiling global-hotkey v0.8.0
   Compiling osakit v0.3.1
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.90s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>rust output</summary>

```
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy output</summary>

```

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib) generated 9 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.54s
```

</details>

<details><summary>check output</summary>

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
1796802440987 START "."
1796802440988 COMPLETED 302 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests output</summary>

```
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (1226.747041ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1581.41575ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1508.599042ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (804.07875ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 32927.403167
```

</details>

<details><summary>extension tests output</summary>

```
✔ a selector the page can't compile is refused when the caller can check (0.083958ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.159ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.098ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.409125ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 196.205875
```

</details>

<details><summary>ui tests output</summary>

```
  ✓  486 tests/pill.spec.ts:171:1 › hold mode never counts down (9.6s)
  ✓  487 tests/pill.spec.ts:187:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (288ms)
  ✓  488 tests/pill.spec.ts:199:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (266ms)
  ✓  489 tests/pill.spec.ts:212:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (369ms)
  ✓  490 tests/pill.spec.ts:237:1 › a new dictation clears the question (270ms)
  ✓  491 tests/pill.spec.ts:246:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (455ms)

  491 passed (1.6m)
```

</details>

## Round 3

### What changed

- `src-tauri/src/shortcuts.rs`: `Shortcuts::new` takes a `send` function, and `event`, `sync_voice` and `pause` send every answer through it while they hold the lock (C111, C130). The decision moved to `decide`, unchanged. A lock the session no longer records is dropped at the next event (C110). New tests: the backslide key press is consumed (C101), a press ended by another voice key leaves it dirty (C102), a stale lock is dropped (C110). Tests that drive a lock now say the session records (`REC`).
- `src-tauri/src/fnkey.rs`: `stream` makes the one channel and the thread that runs it in order, and counts Starts not yet run, so a lock decided before its dictation opened the mic isn't stale. `PORT` is a `Mutex<usize>`: `check` holds it across `CGEventTapIsEnabled` and `CGEventTapEnable`, and `run` takes it to clear the port before freeing it (C112). `callback` decides Input Monitoring with `permissions::input_from` (C131), with a test.
- `src-tauri/src/lib.rs`: the commands (`voice_set`, `voice_pause`, `meeting_set`, `sync_shortcut`) no longer run answers themselves; the module is built with `fnkey::stream`.
- `src-tauri/src/session.rs`: tests for C110 (the menu stops a lock, a start that returns early) and C111 (a command's Stop after the tap's queued Start, for the recorder opening, voice off, a key change and a mode change).
- `src-tauri/src/permissions.rs`: `input_from` is public to the crate. `src-tauri/src/voice.rs`: the unused `is_clean` is gone (a new clippy warning since round 2).
- `src/lib/Permissions.svelte`: `shortcut` prop: Accessibility's reason is "So Myna can hear your shortcut.", and while Input Monitoring isn't allowed a warning row "Input Monitoring is required so Myna can hear your shortcut." with "Open Input Monitoring Settings" (Q38, Q40). The Input Monitoring row says "Switch Myna on in System Settings, then come back." when not allowed (C163).
- `src/lib/VoiceShortcut.svelte`: Listen shows Accessibility (Q40); "Ignore presses shorter than" shows in Tap mode too (Q39); one row per modifier's side, kept while the recorder listens and disabled meanwhile (C150, C151).
- `src/lib/MeetingNotes.svelte`: its permission rows take `shortcut`. `src/routes/onboarding/+page.svelte`: the Allow access lead names Input Monitoring (C163).
- Tests: `tests/voice.spec.ts` (AC62 for Tap, AC81, AC88, AC89, C150 at 880 and 640 px, C151), `tests/meeting.spec.ts` (AC88, AC89), `tests/onboarding.spec.ts` (C163), `tests/dictation.spec.ts` (Listen now shows Accessibility).
- `spec.md`: *What changes* items 1, 7 and 12, AC62 and AC81 changed, AC88 and AC89 added, *Out of scope* on Accessibility (Q38, Q39, Q40). `design.md`: the one ordered stream.
- Exhibits retaken: `settings-voice-modifier-key-*` (AC82), `settings-listen-no-ax-*`, `settings-meeting-ax-row-*`, `settings-voice-sides-hyper-{880,640}-*`, `settings-voice-recorder-{before,open}-*`, `settings-voice-tap-mode-*`, `onboarding-perms-input-*`; new `settings-listen-input-warning-*`.
- Docs: `README.md`, wiki `04-dictation.md`, `05-meeting-capture.md`, `02-onboarding.md`.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, the tap callback sent its answers on an mpsc channel to a consumer thread, while `voice_set`, `voice_pause`, `meeting_set` and `sync_shortcut` ran `act` on their own thread with the answers `Shortcuts::pause`/`sync_voice` returned. Now `fnkey::stream(app)` makes the one channel and its thread, which runs `crate::act` in order; `Shortcuts` holds the sending end (`send`) and calls it for each answer inside `event`, `sync_voice` and `pause` before the lock is dropped. The commands only call the module. The returned `Vec<Do>` is kept for tests. `fnkey::env` reports `recording` as the session's `live` flag or a Start still in the stream (`STARTING`). At each event `decide` drops a `Locked` press when `recording` is false. `PORT` is a `Mutex<usize>` shared by `run` (set, clear) and `check` (use).
2. **Why this approach:** C111's ruling named it: one ordered stream, with the module sending under its lock, because the module's lock already orders the tap and the commands. An alternative was to have the session report back to the module when it ends a dictation itself (menu, early return); I took the ruling's `Env.recording` check instead, as it needs no back channel. For C112 I took the lock the ruling offered rather than moving the check into the tap's run loop (a CFRunLoopTimer), which needs more FFI. For the C150 layout I took one row per modifier over wrapping `.end`, since wrapped controls still squeezed the text to nothing.
3. **Assumptions:** That `CGEventTapEnable` and `CGEventTapIsEnabled` from the check thread never wait on the tap's thread; if they did, `check` holding `PORT` while the tap thread waits on the same lock in `Real::enable` would stall both (`Real::enable` only runs in the callback, and the tap thread clears `PORT` only after its run loop has stopped). That the session's `live` flag is set before `Session::start` returns: `STARTING` drops only after `act` returns, so a slow mic open keeps a new lock. If `start` set `live` later on another thread, a lock could be dropped while its dictation still records, and only Esc or the next press would end it. That `std::sync::mpsc::Sender` is `Sync` (Rust 1.72 and later).
4. **Races & failure:** The tap thread and command threads both take the Shortcuts lock and send under it, so the stream holds their answers in lock order. `send` only queues; it never runs `act` under the lock, so no lock is held while the session opens the mic. `run` clears `PORT` under the lock before it invalidates the port and drops the tap, so a `check` mid-call finishes first and a later one sees 0. A dictation stopped from the menu while locked leaves the module Locked until the next event, which then drops it. An app quit mid-stream drops queued answers, as before. Nothing stored changes this round, so an older build reads the same data as round 2.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml`: 683 passed, 12 ignored. Red first: `a_lock_the_session_isnt_recording_is_dropped` failed with `([Cancel], true)` before the C110 fix; `a_commands_stop_never_overtakes_the_taps_start` failed with an empty queue before `pause` sent under the lock. Mutation S20 fails `a_backslide_key_press_answers_nothing_and_is_consumed` (and the C102 test); S15 fails `a_press_ended_by_another_voice_key_leaves_that_key_dirty_until_everything_is_let_go`. Disabling the C110 block fails the shortcuts and the session test. Mutation M2 (callback with `env.input` only) fails `after_a_key_press_reached_the_tap_no_input_monitoring_hint_shows`. UI: 489 passed; the 9 new or changed tests were red before the Svelte changes (C150 at 880 px, C151 474 → 414). The gate below.
6. **Blast radius:** Every shortcut answer now runs on `fnkey::stream`'s thread, including those from Settings saves; `voice_set` and `meeting_set` return before their Stop runs. `Permissions.svelte` serves Listen, Write, Meeting notes and onboarding; only Listen and Meeting notes pass `shortcut`. Intended: Listen gains an Accessibility row and, without Input Monitoring, a warning row; the sides take a row each.
7. **Not tested:** C112 has no test: the race needs a real tap and a wake; the lock makes it impossible by construction (`check` uses the port only while holding `PORT`, and `run` takes `PORT` before freeing it). `fnkey::stream`, `env` and `STARTING` run only in the app. The real keyboard rows (AC84 to AC86) wait on the owner. UI tests ran on port 1438 with a config in `.scratch/` because port 1430 is held by job 506's dev server (pid 42790, not this job's).

### Gate

- app builds: pass (31s)
- Rust tests: pass (38s)
- clippy: pass (15s), no warning in this job's files; `is_clean`'s dead-code warning from round 2 is gone
- frontend types: pass (5s)
- unit tests: pass (30s)
- extension tests: pass (1s)
- UI tests: pass (91s), run as `playwright test` on port 1438 (1430 held by another job's dev server)

Tests: Rust 677 → 683 passed (12 ignored), UI 484 → 489 (484 counted as 489 less the five new tests), unit 66, extension 30. An earlier run this round failed UI tests on `tests/dictation.spec.ts` (Listen now shows Accessibility, Q40); fixed and the whole gate run again.

<details><summary>build output</summary>

```
   Compiling objc2-audio-toolbox v0.3.2
   Compiling objc2-app-kit v0.3.2
   Compiling coreaudio-rs v0.14.2
   Compiling cpal v0.18.2
   Compiling objc2-web-kit v0.3.2
   Compiling muda v0.20.0
   Compiling tao v0.37.2
   Compiling window-vibrancy v0.8.1
   Compiling objc2-osa-kit v0.3.2
   Compiling global-hotkey v0.8.0
   Compiling osakit v0.3.1
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.28 (src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.17s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>rust output</summary>

```
test voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys ... ok
test vad::tests::the_ranges_are_the_ones_the_whisper_rs_build_gave ... ok
test voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 683 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 7.25s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-c449a72c0afb524f)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

</details>

<details><summary>clippy output</summary>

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

warning: `myna` (lib) generated 9 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.64s
```

</details>

<details><summary>check output</summary>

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
1796798154593 START "myna.factory-505-modifier-only-shortcuts-for-voice"
1796798154595 COMPLETED 302 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit output</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.3055ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.288042ms)
✔ a record from before #463 has no minutes text (0.055958ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (674.786666ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (483.524ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (883.731458ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1389.316292ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (918.915209ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (716.452708ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1363.819083ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1204.266917ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (525.66575ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30149.121792
```

</details>

<details><summary>extension output</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.227167ms)
✔ the constants are the fixture's (1.670291ms)
✔ every message matches the fixture (0.51425ms)
✔ what the add-on doesn't understand is ignored (0.195792ms)
✔ frames match the fixture (0.21275ms)
✔ the bundled file is valid (2.108208ms)
✔ a good remote file is taken, and a numeric version is allowed (0.225958ms)
✔ anything off is refused (0.406167ms)
✔ a selector the page can't compile is refused when the caller can check (0.581917ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.439041ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.267375ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.862709ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 228.558833
```

</details>

<details><summary>ui output</summary>

```
  ✓  473 tests/voice.spec.ts:655:1 › AC56: the second Dictate key and both cleanup keys take a modifier-only key too (382ms)
  ✓  474 tests/voice.spec.ts:669:1 › AC58: a modifier-only key shows Either, Left and Right for each modifier, and a pick saves its side (542ms)
  ✓  475 tests/voice.spec.ts:683:1 › AC59: a screen reader hears a key by its names, sides and fn included (528ms)
  ✓  476 tests/voice.spec.ts:690:1 › AC62: Hold shows the lock, double-tap only and the minimum key time; turning the lock off turns double-tap only off; Tap keeps the minimum key time (Q39) (347ms)
  ✓  477 tests/voice.spec.ts:705:1 › AC81: Input Monitoring has a row under voice typing that asks macOS (311ms)
  ✓  478 tests/voice.spec.ts:714:1 › AC88: while Input Monitoring isn't allowed, Listen warns that Myna can't hear the shortcut, with a button to System Settings (Q38) (312ms)
  ✓  479 tests/voice.spec.ts:722:1 › AC81: with Input Monitoring allowed, its row says Allowed and its reason, and no warning shows (282ms)
  ✓  480 tests/voice.spec.ts:730:1 › AC89: Listen shows Accessibility beside Input Monitoring, for the shortcut (Q40) (393ms)
  ✓  481 tests/voice.spec.ts:741:1 › Trial 2 C150: each modifier's side choice stays inside the list at the window's default and smallest widths (427ms)
  ✓  482 tests/voice.spec.ts:753:1 › Trial 2 C151: opening the recorder on a modifier-only key moves no row (301ms)
  ✓  483 tests/voice.spec.ts:762:1 › AC82: the Settings page with a modifier-only key and Input Monitoring missing (428ms)
  ✓  461 tests/pill.spec.ts:161:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  484 tests/pill.spec.ts:171:1 › hold mode never counts down (9.6s)
  ✓  485 tests/pill.spec.ts:187:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (287ms)
  ✓  486 tests/pill.spec.ts:199:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (262ms)
  ✓  487 tests/pill.spec.ts:212:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (357ms)
  ✓  488 tests/pill.spec.ts:237:1 › a new dictation clears the question (269ms)
  ✓  489 tests/pill.spec.ts:246:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (453ms)

  489 passed (1.5m)
```

</details>

### Left running

None.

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
