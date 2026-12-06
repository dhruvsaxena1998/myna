## Round 2

Fixes C2 from trial 1: both test files now pin the page's zone to UTC with `test.use({ timezoneId: "UTC" })` and fix the clock at the absolute instant `2026-06-15T12:00:00Z`, so Node's `TZ` no longer moves the fixed time. The two files pass 31/31 with `TZ` unset, `TZ=Pacific/Kiritimati` and `TZ=Etc/GMT+12`, all three runs inside 00:00 to 06:00 local. The full gate passed at 00:43.

### What changed

- `tests/history.spec.ts`, `tests/traces.spec.ts`: a top-level `test.use({ timezoneId: "UTC" })` above the existing `beforeEach`, whose fixed time is now `"2026-06-15T12:00:00Z"` instead of `"2026-06-15T12:00:00"`. The page sees 12:00 local time (its local zone is UTC), as AC1 and AC2 ask. No assertion, fixture or import changed (AC3); `playwright.config.ts`, `tests/coverage.ts` and `tests/tauri.ts` are unchanged (AC4).
- `docs/wiki/testing/coverage.md`: the fixed-clock line now says the page's zone is pinned to UTC and its clock to 2026-06-15 12:00 UTC, so the page sees 12:00 local whatever the machine's zone or `TZ`.
- `questions.md`: Q5's default recorded.
- `build.md`, `events.md`: this round.

### Defaults taken

- Q5: What if the build round runs outside 00:00 to 06:00?: (a) the builder records its run in `build.md`. This round's runs started at 00:38 to 00:39 local, inside the window, so AC5 is proved by them.

### Oath

1. **Architecture:** two Playwright test files change. Before, `setFixedTime("2026-06-15T12:00:00")` was parsed in the Node test process, in Node's zone (`TZ`, else the machine's), and sent to WebKit as an instant; WebKit rendered it in the machine's zone, which it takes from the system and not from `TZ`. With `TZ` exported to a far zone, the page's "now" moved by up to a day and `ago(30)` became "13 Jun 21:30" instead of "Yesterday". Now `test.use({ timezoneId: "UTC" })` sets the browser context's zone, and the `Z` instant means the same moment in any Node zone, so the page reads Mon 15 Jun 2026 12:00 local (UTC). `when` in `src/lib/trace.ts` compares in the page's zone, unchanged.
2. **Why this approach:** setting `timezoneId` in `playwright.config.ts` would apply to every UI test and AC4 keeps that file unchanged (foreman's note). Building the instant from the page's zone (ask the page for its offset, then compute) is more code and still depends on the machine. A `Z` instant without pinning the zone gives 17:30 in IST but 00:00 to 01:00 in zones near UTC+12/13, so a day label could still flip on another machine. UTC plus a `Z` time is two short lines and the same on every machine.
3. **Assumptions:** that Playwright's WebKit honours `timezoneId`. Checked: a throwaway probe spec (deleted) with `timezoneId: "UTC"` and the same fixed time printed `UTC | Mon Jun 15 2026 12:00:00 GMT+0000 (Coordinated Universal Time) | 1781524800000` under `TZ` unset, `Pacific/Kiritimati` and `Etc/GMT+12`. If a future Playwright dropped it, the page would fall back to the machine's zone at 12:00Z, which is still the same day for zones from UTC-11 to UTC+11, and the tests would fail on the far zones, not pass falsely.
4. **Races and failure:** none new. Timers stay real (`setFixedTime`, not `install`). Nothing is stored, so older Myna builds are not affected.
5. **Proof:** `TZ=Pacific/Kiritimati pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` before the fix, 00:38 local: 2 failed (`history.spec.ts:36`, `traces.spec.ts:78`), 29 passed. After the fix, the same two files: TZ unset, started 2026-12-07 00:39:25, 31 passed, 0 failed; `TZ=Pacific/Kiritimati`, started 00:39:34, 31 passed, 0 failed; `TZ=Etc/GMT+12`, started 00:39:44, 31 passed, 0 failed. `pnpm gate`: every check passes, 413 UI tests passed.
6. **Blast radius:** the 31 tests of the two files. `test.use` at the top level applies only to its own file. Any date the two files render (row times such as "13 Jun 21:30", none asserted) now shows in UTC rather than the machine's zone; all 31 pass. Nothing else imports these files.
7. **Not tested:** a run with the machine's system zone changed (needs System Settings or `sudo`); `timezoneId` makes WebKit ignore it, as the probe showed for `TZ`, but I didn't change the system zone.

### Gate

AC5 and C2, three night runs of `pnpm exec playwright test tests/history.spec.ts tests/traces.spec.ts` on 2026-12-07:

- TZ unset, started 00:39:25: **31 passed, 0 failed** (9.5 s)
- `TZ=Pacific/Kiritimati`, started 00:39:34: **31 passed, 0 failed** (9.4 s)
- `TZ=Etc/GMT+12`, started 00:39:44: **31 passed, 0 failed** (9.4 s)

Before the fix, `TZ=Pacific/Kiritimati` at 00:38: 29 passed, 2 failed.

`pnpm gate` on commit `7efeb09`, clean tree, started at 00:40:34 and passed at 00:43:54 (the pass is recorded for the tree):

- app builds: pass (31 s)
- Rust tests: pass (35 s), 506 passed, 0 failed, 11 ignored
- clippy: pass (15 s), no Rust code changed, so no new warnings
- frontend types: pass (5 s)
- unit tests: pass (30 s), 66 passed
- extension tests: pass (0 s), 30 passed
- UI tests: pass (83 s), 413 passed, 0 failed (AC6)

Test counts: UI tests 413 passed before and after with `TZ` unset; with `TZ=Pacific/Kiritimati` the two files went from 29 passed, 2 failed to 31 passed. The other checks' counts are unchanged.

<details><summary>app builds: last lines</summary>

```
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.27 (src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.95s
       Built application at: src-tauri/target/debug/myna
app builds: pass (31s)
```

</details>

<details><summary>Rust tests: last lines</summary>

```
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 5.25s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (35s)
```

</details>

<details><summary>clippy: last lines</summary>

```
    --> src/lib.rs:1181:9
     |
1180 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1181 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1180 ~         
1181 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.15s
clippy: pass (15s)
```

</details>

<details><summary>frontend types: last lines</summary>

```
───╯

failed to load config from factory/dashboard/vite.config.ts
1796584321125 START "."
1796584321126 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.077834ms)
✔ a record from before #463 has no minutes text (0.04675ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1316.166625ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (442.140875ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (824.041667ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1236.273959ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (896.883834ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (606.094375ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1465.445208ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (994.271333ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (469.813167ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30337.74375
unit tests: pass (30s)
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ the bundled file is valid (1.130125ms)
✔ a good remote file is taken, and a numeric version is allowed (0.167416ms)
✔ anything off is refused (0.345458ms)
✔ a selector the page can't compile is refused when the caller can check (0.364333ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.141958ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.094125ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.318917ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 243.909416
extension tests: pass (0s)
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 12:43:35 am [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  405 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (286ms)
  ✓  406 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (328ms)
  ✓  407 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (302ms)
  ✓  401 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  408 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  409 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (305ms)
  ✓  410 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (263ms)
  ✓  411 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (371ms)
  ✓  412 tests/pill.spec.ts:226:1 › a new dictation clears the question (273ms)
  ✓  413 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (447ms)

  413 passed (1.4m)
UI tests: pass (83s)
```

</details>

### Left running

None.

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
