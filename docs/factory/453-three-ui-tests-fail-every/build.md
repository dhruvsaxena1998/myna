## Round 1

Both test files fix the page's clock at 2026-06-15 12:00 local time in a top-level `test.beforeEach`. The night run (AC5) started at 00:23 local on 2026-12-07 and passed all 31 tests. The full gate passed at 00:32, with 413 UI tests passed and none failed.

### What changed

- `tests/history.spec.ts`, `tests/traces.spec.ts`: one top-level `test.beforeEach` each, after the helpers and before the first `test(`, that calls `page.clock.setFixedTime("2026-06-15T12:00:00")` (AC1, AC2). No assertion, fixture or import changed (AC3).
- `docs/wiki/testing/coverage.md`: a paragraph under `## UI` saying that the two files run on a fixed clock and why, linking this pack's `spec.md` (AC7). The coverage numbers are unchanged.
- `build.md`, `events.md`: this round.

### Defaults taken

None. Q5 (a run outside 00:00 to 06:00) was open at the start of the round. Its recommendation was not taken because the run landed in the window, at 00:23.

### Oath

1. **Architecture:** only two Playwright test files change. Before, `ROWS` (`tests/history.spec.ts`) and `SAMPLES` (`tests/traces.spec.ts`) built dictation times from the page's `Date.now()`, and `when` in `src/lib/trace.ts` turned them into "Today" or "Yesterday" against the page's `new Date()`, both on the machine's clock. Now a `beforeEach` fixes `Date` in the page before `fakeTauri` and `page.goto`, so both read 2026-06-15 12:00 local. No app code, no shared helper (`tests/coverage.ts`, `tests/tauri.ts`), no `playwright.config.ts` changed.
2. **Why this approach:** `page.clock.install` would fake the timers too, and the tests would need `runFor`; `setFixedTime` leaves the timers real. A number or a `Z` time would be a UTC instant, so the local hour would depend on the machine's zone; a string with no offset is local time. `TZ` doesn't reach WebKit. A fix in `tests/coverage.ts` or a guard was turned down (Q2).
3. **Assumptions:** that `setFixedTime` called before navigation holds across `page.goto` and reloads in WebKit (the history test "coming back to the window" reloads data, and it passed). That nothing in the two files needs time to move: the design checked for `waitForTimeout`, timers and time moving forward, and all 31 tests pass. If either were wrong, a test in these files would fail, not pass falsely.
4. **Races and failure:** none new. Timers stay real, so the waits behave as before. The job stores no data, so older Myna builds are not affected.
5. **Proof:** `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` before the fix, at 00:22 local: 3 failed (`history.spec.ts:34`, `traces.spec.ts:76`, `traces.spec.ts:98`), 28 passed. The same command after the fix, started at 00:23 local: 31 passed, 0 failed. `pnpm gate`: every check passes, UI tests 413 passed.
6. **Blast radius:** the 31 tests of the two files, which now all see a fixed "now". The test "rebuilding the cleaned text from raw + edits" takes no `page`, so the `beforeEach` opens a blank page for it; it still passes. Nothing else imports these files.
7. **Not tested:** a run at another hour of the window, or with the machine in another time zone. With `Date` fixed in the page, neither changes what the tests see, but I didn't run them.

### Gate

AC5, the night run: `date "+%Y-%m-%d %H:%M"` printed `2026-12-07 00:23`, then `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts`: **31 passed, 0 failed** (9.4 s). Before the fix, at 00:22: 28 passed, 3 failed.

`pnpm gate` on commit `26a87c0`, clean tree, started at 00:24 and passed at 00:32:

- app builds: pass (145 s)
- Rust tests: pass (105 s), 506 passed, 0 failed, 11 ignored
- clippy: pass (117 s), no Rust code changed, so no new warnings
- frontend types: pass (6 s)
- unit tests: pass (31 s), 66 passed
- extension tests: pass (0 s), 30 passed
- UI tests: pass (88 s), 413 passed, 0 failed (AC6)

Test counts: UI tests 410 passed and 3 failed before (spec, 00:10 run), 413 passed and 0 failed after. The other checks' counts are unchanged: this round changes no test outside the two UI files.

<details><summary>app builds: last lines</summary>

```
   Compiling rusqlite v0.41.1
   Compiling parakeet-rs v0.4.4
   Compiling tungstenite v0.30.0
   Compiling text2num v2.8.0
   Compiling rubato v5.1.0
   Compiling objc2-av-foundation v0.3.2
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 19s
       Built application at: src-tauri/target/debug/myna
app builds: pass (145s)
```

</details>

<details><summary>Rust tests: last lines</summary>

```
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.96s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (105s)
```

</details>

<details><summary>clippy: last lines</summary>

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
clippy: pass (117s)
```

</details>

<details><summary>frontend types: last lines</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from factory/dashboard/vite.config.ts
1796583604257 START "<worktree>"
1796583604258 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.073625ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.094542ms)
✔ a record from before #463 has no minutes text (0.330875ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1626.215458ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (556.774417ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1064.002084ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1464.737583ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (961.402542ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (647.551291ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1502.327209ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1017.687125ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (468.621708ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30624.358083
unit tests: pass (31s)
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.340042ms)
✔ the constants are the fixture's (1.528625ms)
✔ every message matches the fixture (0.464041ms)
✔ what the add-on doesn't understand is ignored (0.162042ms)
✔ frames match the fixture (0.213375ms)
✔ the bundled file is valid (1.428375ms)
✔ a good remote file is taken, and a numeric version is allowed (0.214ms)
✔ anything off is refused (0.338958ms)
✔ a selector the page can't compile is refused when the caller can check (0.056542ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.151875ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.094417ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.8265ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 232.201542
extension tests: pass (0s)
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 12:31:45 am [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  405 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (279ms)
  ✓  406 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  407 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (306ms)
  ✓  400 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.1s)
  ✓  408 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  409 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (292ms)
  ✓  410 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (269ms)
  ✓  411 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (379ms)
  ✓  412 tests/pill.spec.ts:226:1 › a new dictation clears the question (274ms)
  ✓  413 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (461ms)

  413 passed (1.5m)
UI tests: pass (88s)
```

</details>

### Left running

None.
