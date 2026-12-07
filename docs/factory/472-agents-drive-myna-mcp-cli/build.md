## Round 3

The gate passed, every check including the UI tests. Rust tests stay at 539: the test moved from `ability.rs` to `meeting.rs` and was rewritten, so none was added. This round closes the test gap from trial-2's non-blocking C8, C9 and C11, at the owner's request. No production code changed.

### What changed

- `src-tauri/src/meeting.rs`: `every_meetings_lines_in_one_read_are_each_meetings_lines` now sits at the foot of the test module with its own fixture. It has two meetings: one mirrored from Teams, one from Meet, with `keep_teams` on and `keep_meet` off. Each has a muted line, and the line ids run against start order. It compares `lines_by_meeting` with `lines` for each meeting, and checks the order and which line is left out (C8, C11).
- `src-tauri/src/ability.rs`: the old copy of the test, built on the AC fixture, is removed (C9).

**Mutations.** I made each change to `lines_by_meeting` for one run, then reverted it:

| Mutation | Result |
|---|---|
| `ORDER BY meeting, start_ms, id` changed to `ORDER BY meeting, id` | red: `#1` came back as lines 10, 11 instead of 11, 10 |
| `keep.entry(id)` changed to `keep.entry(0i64)` | red: meeting 2 was given meeting 1's keep setting |

Both were green again after the revert, and `git diff` showed only the test changes.

### Defaults taken

None.

### Oath

1. **Architecture.** No production code changed. The test opens a fresh database with `storage::open` in a temp folder. It inserts meetings, `mute_event` rows (`teams` for meeting 1, `meet` for meeting 2) and segments, and sets the switches with `meeting::set`. Then it calls `lines_by_meeting` and `lines` on that connection. Nothing is shared with `ability::tests`.
2. **Why this approach.** The ruling asked for a test in `meeting.rs` that both mutations turn red. The AC fixture in `ability.rs` has one meeting with lines, inserted in start order, and no mute events, so no mutation could change its answer. I rewrote the test rather than extending that fixture, since other `ability` tests depend on it.
3. **Assumptions.** `keeps_muted` reads the latest `mute_event` source for each meeting, and `get` reads `meeting_keep_teams` and `meeting_keep_meet`. If either changes, the explicit asserts on `hidden` fail and show it.
4. **Races & failure.** None. The test holds a plain `Connection`, not the app's `Mutex`, and calls nothing that takes a lock. Nothing that Myna stores changes, so an older build is unaffected.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml --lib every_meetings_lines`: 1 passed. Under each mutation in the table above it failed, then passed again after the revert. The full gate is below: 539 passed, 0 failed, 11 ignored.
6. **Blast radius.** Test code only. `ability::tests::fixture` is still used by the other `ability` and `mcp` tests and is unchanged.
7. **Not tested.** An `echo` line and an `included` muted line in the one-read path. Both go through the shared `line` function, which the meeting tests already cover. A third call page (`other`), which keeps nothing, is also untested here.

### Gate

- app builds: pass (33 s)
- Rust tests: pass (32 s)
- clippy: pass (15 s). No warning in a file this job changed. The warnings are in other files, as on `main`.
- frontend types: pass (5 s)
- unit tests: pass (32 s)
- extension tests: pass (1 s)
- UI tests: pass (81 s), 413 passed. The diff doesn't touch `src/` or `tests/`, so this check isn't required. `pnpm gate` ran it anyway as its last row, and it passed now that the branch has 26780cc.

Tests before and after: Rust 539 -> 539 (11 ignored both times). Unit, extension and UI (413) unchanged.

<details><summary>app builds</summary>

```
   Compiling tauri-runtime-wry v2.12.3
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.18s
       Built application at: src-tauri/target/debug/myna
app builds: pass (33s)
```

</details>

<details><summary>Rust tests</summary>

```
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 539 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.01s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (32s)
```

</details>

<details><summary>clippy</summary>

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

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.19s
clippy: pass (15s)
```

</details>

<details><summary>frontend types</summary>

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
1796612187140 START "."
1796612187141 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests</summary>

```
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.052083ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.072333ms)
✔ a record from before #463 has no minutes text (0.042042ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1437.389917ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (529.677375ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (993.415958ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1463.355542ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (993.088292ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (903.909333ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1672.820666ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1297.086917ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (563.555958ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 32700.70025
unit tests: pass (32s)
```

</details>

<details><summary>extension tests</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.283458ms)
✔ the constants are the fixture's (0.792ms)
✔ every message matches the fixture (0.191916ms)
✔ what the add-on doesn't understand is ignored (0.056167ms)
✔ frames match the fixture (0.080709ms)
✔ the bundled file is valid (1.199333ms)
✔ a good remote file is taken, and a numeric version is allowed (0.154791ms)
✔ anything off is refused (0.319125ms)
✔ a selector the page can't compile is refused when the caller can check (0.4655ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.276708ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.122834ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.688125ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 216.366333
extension tests: pass (1s)
```

</details>

<details><summary>UI tests</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 8:28:01 am [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  405 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (281ms)
  ✓  406 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (325ms)
  ✓  407 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (305ms)
  ✓  404 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  408 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  409 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (302ms)
  ✓  410 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (271ms)
  ✓  411 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (378ms)
  ✓  412 tests/pill.spec.ts:226:1 › a new dictation clears the question (269ms)
  ✓  413 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (454ms)

  413 passed (1.4m)
UI tests: pass (81s)
```

</details>

### Left running

None.

## Round 2

The gate passed. Every required check passed. The UI tests aren't required, because the diff touches nothing under `src/` or `tests/`. They failed only on the two night-time clock specs that 26780cc fixed on `main`, as in round 1. Rust tests went from 534 to 539. This round fixes C2 (blocking), C3, C4, C5 and C7, and builds AC38 from the owner's ruling on C1. `myna search` on 120,000 lines went from 1.49 s to 0.25 s on a release build.

### What changed

- `src-tauri/src/skill.rs`: a relative `CLAUDE_CONFIG_DIR` counts as Claude Code not found: nothing is written for it, and the not-found line is printed (C2). New test `a_relative_claude_config_dir_is_not_found`.
- `src-tauri/src/ability.rs`: `--` ends the options. Every word after it is the query or the positional argument, and `--json` sets the format only before it. `myna help` names the separator (AC38). Each `LIST` entry holds its own `answer` function, so `run` is a lookup by tool name and an entry can't exist without its dispatch (C5). `Ability` compares by tool name, since a fn pointer can't be compared. New tests: `after_the_separator_every_word_is_the_argument` (AC38) and `every_meetings_lines_in_one_read_are_each_meetings_lines` (C3).
- `src-tauri/src/mcp.rs`: new test `the_tools_are_as_before_the_cli`. It compares `tools()` with a literal copy of `tools/list` from 1c78416 (C4). New test `a_query_with_a_dash_dash_word_gets_the_tools_answer`: CLI and MCP give the same answer for `the --json flag`, `--force` and `--json reservations` after `--` (C7, AC38).
- `src-tauri/src/meeting.rs`: `lines` and the new `lines_by_meeting` share one row-to-line function (`line`) and one keep rule (`keeps_muted`), so the left-out rule has one copy. `lines_by_meeting` reads every meeting's lines in one query (C3).
- `src-tauri/src/agent_read.rs`: `Index::fresh` reads the lines with `lines_by_meeting` instead of once per meeting (C3).
- `README.md` and `docs/wiki/product/stories/10-ai-providers.md`: the `--` separator, and a relative `CLAUDE_CONFIG_DIR`.

**C3, timed.** The fixture had 400 done meetings of 300 lines each (120,000 lines), and each command ran in a fresh process on the release build (`cargo build --release --bin myna`). Two runs each:

| Command | Before | After |
|---|---|---|
| `myna list` | 0.34 s, 0.08 s | 0.56 s, 0.08 s |
| `myna search foo` | 1.49 s, 1.49 s | 0.25 s, 0.25 s |
| `myna search schema reservations` | 1.48 s, 1.47 s | 0.24 s, 0.24 s |
| `myna search zebra` (no hit) | 1.47 s | 0.24 s |

On the debug build, `search foo` went from 4.29 s to about 0.8 to 2.1 s. The cause wasn't FTS5: `sqlite3` indexes the same 120,000 lines in 0.22 s. `segment` has no index on `meeting`, so reading the lines once per meeting scanned the whole table 400 times. One read sorted by meeting removes that, with no index stored and no migration. For each of the four searches, the `--json` output of the new binary is byte for byte the same as the old binary's. The first `list` run of each pair was a cold start.

### Defaults taken

None.

### Oath

1. **Architecture.** The CLI and MCP flows are as in round 1, with three changes. (a) `ability::cli` finds the first `--`. Only the words before it are checked for `--json`, and `read_args` treats every word after it as bare (positional). (b) `ability::run` checks the switch, finds the `LIST` entry whose `tool` matches, and calls its `answer` fn. The four closures in `LIST` hold what the old `match` arms did, with `text`, `limit`, `time` and `id` as free functions. (c) `Index::fresh` (called from `search_data`, on the CLI and in `myna mcp`) calls `meeting::lines_by_meeting` once. It runs `SELECT … FROM segment ORDER BY meeting, start_ms, id` and maps each row with `meeting::line`, the same function `meeting::lines` uses, with `keeps_muted` worked out once per meeting. `skill::run` sets `found = claude.is_absolute() && claude.is_dir()`. State: the in-memory FTS index, as before. Nothing is stored.
2. **Why this approach.** For C3, the brief's example (search the database directly, with no FTS) would lose BM25 ranking and FTS snippets, so the answers would differ from MCP's. Building the index with an `INSERT … SELECT` over an attached database would need the left-out rule written again in SQL. A stored FTS table or an index on `segment(meeting)` needs a migration. Timing showed the cost was the 400 table scans, so one read with the shared mapping fixes it and keeps the answers equal. For C5, a fn field was chosen over a test that calls each entry's dispatch: with the field, a missing handler doesn't compile. For C2, the one condition on `found` was chosen over a new error, as the ruling asked (AC26 line, nothing written).
3. **Assumptions.** (a) `segment` has no index on `meeting`, in this schema and on users' databases. If one is added later, the per-meeting read gets fast too, and one read is still no slower. (b) `lines_by_meeting` keeps every meeting's lines in memory at once: about 120,000 `Line`s for the fixture. The old code also held them, one meeting at a time, inside the FTS index. A library many times larger would use more memory for the moment of the build. (c) The C2 test assumes cargo runs tests with `src-tauri` as the current folder, where `src/` exists. It asserts that first. Without the fix, the test writes `src/skills/myna/SKILL.md`. I saw that and removed the folder.
4. **Races & failure.** Nothing new. The read is one statement on the read-only connection, in the same place as before. The `Mutex` and `spawn_blocking` in `mcp.rs` are unchanged, and no new lock is taken. An error partway through the read returns "Couldn't read the meeting: …", as `lines` does. Nothing is written, so an older Myna sees nothing new.
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml`: 539 passed, 0 failed, 11 ignored. The new tests went red first: AC38 and C7 failed before the separator existed, the C3 test didn't compile before `lines_by_meeting`, and the C2 test failed with `found = claude.is_dir()` put back for one run. C4's snapshot passes on purpose: it pins what the job must not change. The release timings are in the table above, and `cmp` of the `--json` outputs of the old and new binaries showed no difference.
6. **Blast radius.** `meeting::lines` is used by the meeting page, Copy, summaries, Chat and `agent_read`. Its query text and mapping are the same, only moved into `LINE`, `line` and `keeps_muted`, and every existing `meeting` test passes. `lines_by_meeting` has one caller, `Index::fresh`, so `myna mcp` search gets faster too. `ability::run` is called by `mcp::Server::answer` and `cli`, and the "Myna has no tool called …" sentence is unchanged. `read_args` changes only for a `--` word, which was an error before. AC19 still holds without `--` (tested).
7. **Not tested.** The timings used one synthetic fixture (one speaker, short lines, no summaries, no mute events) on one Mac. A real library may differ. `lines_by_meeting` against `lines` is tested on the AC fixture (one left-out muted line). Echo and `keep_teams` and `keep_meet` cases go through the shared `line` and `keeps_muted`, not a separate test. The `--` separator was run in tests, not by hand in a terminal.

### Gate

- app builds: pass (21 s)
- Rust tests: pass (41 s)
- clippy: pass (15 s). No warning in a file this job changed. The 14 warnings are in other files, as on `main`.
- frontend types: pass (5 s)
- unit tests: pass (31 s)
- extension tests: pass (0 s)
- UI tests: not required, because the diff touches nothing under `src/` or `tests/`. It ran anyway as the last row of `pnpm gate`: fail (83 s), 411 passed and 2 failed (`history.spec.ts:34`, `traces.spec.ts:76`, "Mail · Yesterday"). This is #453's night-time clock bug, fixed on `main` by 26780cc. For one run I applied 26780cc's test changes, and the two specs passed (31 passed). Then I reverted the changes.

Tests before and after: Rust 534 -> 539 (11 ignored both times). Unit 66 and extension 30, unchanged. UI 413, unchanged.

<details><summary>app builds</summary>

```
  ✔ done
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.73s
       Built application at: src-tauri/target/debug/myna
app builds: pass (21s)
```

</details>

<details><summary>Rust tests</summary>

```
whisper_vad_segments_from_probs: Final speech segments after filtering: 3
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)

test result: ok. 539 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.63s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (41s)
```

</details>

<details><summary>clippy</summary>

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.70s
clippy: pass (15s)
```

</details>

<details><summary>frontend types</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from factory/dashboard/vite.config.ts
1796590480682 START "."
1796590480683 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.073667ms)
✔ a record from before #463 has no minutes text (0.043083ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1230.812334ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (401.453083ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (816.6065ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1195.045208ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (821.868292ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (557.645958ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1335.751209ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (995.964709ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (453.373791ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30228.456542
unit tests: pass (31s)
```

</details>

<details><summary>extension tests</summary>

```
✔ the constants are the fixture's (0.976209ms)
✔ every message matches the fixture (0.370291ms)
✔ what the add-on doesn't understand is ignored (0.08925ms)
✔ frames match the fixture (0.10675ms)
✔ the bundled file is valid (1.918625ms)
✔ a good remote file is taken, and a numeric version is allowed (0.366375ms)
✔ anything off is refused (0.476083ms)
✔ a selector the page can't compile is refused when the caller can check (0.520292ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.269625ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.25325ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.79575ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 238.455666
extension tests: pass (0s)
```

</details>

<details><summary>UI tests</summary>

```
      82 |   await expect(rows.nth(0)).toContainText("Slack · Today");
      83 |   await expect(rows.nth(0)).toContainText("Pasted");
    > 84 |   await expect(rows.nth(1)).toContainText("Mail · Yesterday");
         |                             ^
      85 |   await expect(rows.nth(4)).toContainText("Didn’t hear anything");
      86 |   await expect(rows.nth(5)).toContainText("Nothing heard");
      87 |   await expect(rows.nth(5)).toContainText("Failed");
        at tests/traces.spec.ts:84:29

    Error Context: test-results/traces-lists-traces-newest-4b567--title-app-time-and-outcome/error-context.md

  2 failed
    tests/history.spec.ts:34:1 › lists what was said, newest first; dictations that left no text aren't there 
    tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome ────────
  411 passed (1.4m)
[ELIFECYCLE] Command failed with exit code 1.
UI tests: fail (83s, exit 1)
gate failed: UI tests
[ELIFECYCLE] Command failed with exit code 1.
gate exit 1
```

</details>

### Left running

None.

## Round 1

The gate passed. Every required check passed; the UI tests are not required for this diff, which touches nothing under `src/` or `tests/`, and their two failures are the night-time clock bug that #453 fixed on `main` after this branch was cut. Rust tests went from 506 to 534.

### What changed

- `src-tauri/src/ability.rs` (new): the abilities list (`LIST`), the one function that runs an ability (`run`), the shared read-only open (`open`), the start reading of AC13 (`start`), `myna help`, and the CLI with its argument reading and `--json`. Tests for AC5, AC7 to AC17 and AC19.
- `src-tauri/src/skill.rs` (new): `myna skill setup`, the skill's text from the list, and where it writes. Tests for AC20 to AC29 and the no-home case.
- `src-tauri/src/mcp.rs`: `tools()` is built from `LIST`; `Server::answer` keeps its lock and calls `ability::open` and `ability::run`; `data_dir` is `pub(crate)`. The `Mutex`, its `.lock()` line, `spawn_blocking`, `data_dir`'s and `dir_from`'s bodies are unchanged. New tests for AC1, AC2 and AC3; the old tests are untouched.
- `src-tauri/src/agent_read.rs`: each reader gives data (`Meetings`, `Hits`, `Transcript`, `Summary`, with `Meeting` for the meeting line), and its text is the data's `Display`. `transcript` and `summary` keep their signatures for Chat; `list` and `Index::search` keep theirs for the old tests, behind `#[cfg(test)]` since nothing else reads the text alone. The old tests are untouched.
- `src-tauri/src/main.rs`: acts on `ability::start`: the app, the MCP server, or a terminal command.
- `src-tauri/src/lib.rs`: `pub mod ability;` and `mod skill;`.
- `README.md`: one entry under *What works today*.
- `docs/wiki/product/stories/10-ai-providers.md`: two entries under *How it works today*, three under *Requirements*, three under *Decisions*.

### Defaults taken

None.

### Oath

1. **Architecture.** Before: `main.rs` checked for `mcp`, else started the app; `mcp.rs` held the four tools and dispatched by name to `agent_read.rs`, which wrote text. After: `main.rs` calls `ability::start(args)`. `App` runs `myna_lib::run()`, `Mcp` runs `mcp::run()` as before, `Command` goes to `ability::terminal`, which reads `data_dir()`, `HOME`, `CLAUDE_CONFIG_DIR` and the canonical `current_exe()`, and calls `act`. `act` prints help, runs `cli` (read the words into the tool's JSON arguments, `open` read-only, `Index::new`, `run`, print the text or the data), runs `skill::run`, or prints the "no command" error. The MCP side: `call_tool` → `spawn_blocking` → `Server::answer` (lock, `ability::open` on first use) → `ability::run`, and sends `Answer.text`. `run` checks the switch, then matches the tool name to `agent_read::*_data`; `Answer` holds the data's `Display` text and its `serde_json` value. No state outside the MCP server's `Reader`, as before; the CLI holds none.
2. **Why this approach.** The design fixed the shape. Within it: the text is a `Display` impl on the data structs, so `--json` and the text come from one value; the alternative, writing text and data separately in each reader, could drift. The old string-returning readers stay as thin wrappers because Chat and the old tests call them with those signatures. `skill::run` checks the words after `skill` and the home folder itself instead of `main.rs`, so both are tested; the design put the no-home sentence in `main.rs`. The skill's text is written from `LIST` so a new ability reaches it too.
3. **Assumptions.** (a) `std::env::args_os` with lossy conversion: a non-UTF-8 argument becomes U+FFFD instead of a panic; before, `args().nth(1)` panicked on one. (b) macOS starts the app with no argument or a `-psn_…` one; both still start the app. If macOS passed a bare word, the app would print "no command" and not start. (c) `serde_json::Map` keeps keys sorted, so `tools()` builds the same schemas as the old `json!` literals; AC2 and the old `four_read_only_tools…` test check names and required lists, not the descriptions' bytes. The descriptions are copied character for character. (d) An existing `SKILL.md` that is a symlink is written through, to its target; replacing the link would need a remove, which AC30 forbids. (e) Claude Code is "found" when its config folder is a directory; an empty `CLAUDE_CONFIG_DIR` is treated as unset.
4. **Races & failure.** The MCP server's lock and `spawn_blocking` are unchanged. The CLI is one thread and opens the database read-only with a 5 s busy timeout, like the server, so it can run beside the app. `skill setup` writes each file with `fs::write`, not atomically: a crash mid-write leaves a partial `SKILL.md`, which the next run replaces. A folder that fails is reported and the next is still written (AC28). Nothing is stored, so an older Myna reads nothing new; an older Myna given `myna list` starts the app (spec, out of scope, Q26).
5. **Proof.** `cargo test --manifest-path src-tauri/Cargo.toml`: 534 passed, 0 failed, 11 ignored. The new tests are `ability::tests::*` (AC5, AC7 to AC17, AC19), `mcp::tests::the_tools_and_the_commands_are_the_abilities_list` (AC1), `a_tool_and_its_command_take_the_same_arguments` (AC2), `the_cli_prints_what_the_tool_answers` (AC3), and `skill::tests::*` (AC20 to AC29). By hand on the debug binary: `myna help` printed the four commands, `--json` and `skill setup`, exit 0; `myna lst` printed `myna has no command "lst". Run: myna help`, exit 2; `MYNA_DIR=<empty folder> myna list --json` printed `{"error":"Myna's data isn't on this Mac at …/myna.sqlite."}`, exit 1; `HOME=<temp> myna skill setup` wrote `.agents/skills/myna/SKILL.md` and printed the Claude Code not-found line, exit 0.
6. **Blast radius.** `agent_read::transcript`, `summary` and `lookup` are called by Chat (`chat.rs`); `lookup` is unchanged and the other two give the same text (the old `agent_read`, `mcp` and `chat` tests pass unedited). `mcp.rs` is reached by `myna mcp` from an agent; its tool names, schemas, `HOW` and server name are unchanged. `main.rs` decides whether the app starts, so a mistake in `start` would stop the app opening; `the_first_argument_picks_what_starts` covers no argument and a `-psn_` one. Intended side effects: `skill setup` makes folders and writes `myna/SKILL.md` under the home folder. No `Command::new`, Tauri command, event, migration, setting key or `.svelte` change.
7. **Not tested.** The real `main.rs` wiring (`terminal` with the real environment and streams, `std::process::exit`) is checked by hand only, not by a test. The app opening through Finder after the `main.rs` change is not tried; the app-builds check only builds it. Whether Codex, OpenCode, Pi and Claude Code load the written `SKILL.md` was not tried with the agents. The JSON error object is compact (`{"error":"…"}`); tests compare it as JSON, not as bytes.

### Gate

- app builds: pass (103 s)
- Rust tests: pass (57 s)
- clippy: pass (119 s). No warning in a file this job changed; the 14 warnings are in other files, as on `main`.
- frontend types: pass (6 s)
- unit tests: pass (30 s)
- extension tests: pass (1 s)
- UI tests: not required (the diff touches nothing under `src/` or `tests/`). Run anyway: fail (89 s), 411 passed and 2 failed: `history.spec.ts:34` and `traces.spec.ts:76` expected "Mail · Yesterday" and got a date. That is #453's night-time clock bug, fixed on `main` by 26780cc, which this branch does not have yet. With 26780cc's two test changes applied for one run, both specs passed (31 passed), and the changes were reverted.

Tests before and after: Rust 506 -> 534 (11 ignored both times); unit 66 and extension 30, unchanged; UI 413, unchanged.

<details><summary>app builds</summary>

```
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-macros v2.7.4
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 37s
       Built application at: src-tauri/target/debug/myna
app builds: pass (103s)
```

</details>

<details><summary>Rust tests</summary>

```
whisper_vad_detect_speech: props size: 938
test vad::tests::silence_has_no_speech_and_no_error ... ok
whisper_vad_detect_speech: chunk_len: 256 < n_window: 512
whisper_vad_detect_speech: vad time = 309.18 ms processing 480000 samples
whisper_vad_segments_from_probs: detecting speech timestamps using 938 probabilities
whisper_vad_segments_from_probs: Merged 1 adjacent segments, now have 3 segments
whisper_vad_segments_from_probs: Final speech segments after filtering: 3
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test result: ok. 534 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.05s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (57s)
```

</details>

<details><summary>clippy</summary>

```
267 +             for (i, <item>) in out.iter_mut().enumerate().take(((a + d) * SR as f32) as usize).skip((a * SR as f32) as usize) {
    |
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 58s
clippy: pass (119s)
```

</details>

<details><summary>frontend types</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯
failed to load config from factory/dashboard/vite.config.ts
1796587631249 START "."
1796587631250 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)
```

</details>

<details><summary>unit tests</summary>

```
✔ without the meeting's length only the minutes sent show (AC45) (0.379333ms)
✔ a record from before #463 has no minutes text (0.154042ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1483.076041ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (617.50675ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1165.595709ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1588.587208ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (902.876667ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (588.017125ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1401.918291ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1075.415625ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (513.939875ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30358.639333
unit tests: pass (30s)
```

</details>

<details><summary>extension tests</summary>

```
✔ the constants are the fixture's (1.4535ms)
✔ every message matches the fixture (0.303625ms)
✔ what the add-on doesn't understand is ignored (0.077958ms)
✔ frames match the fixture (0.113708ms)
✔ the bundled file is valid (1.260875ms)
✔ a good remote file is taken, and a numeric version is allowed (0.208458ms)
✔ anything off is refused (0.446375ms)
✔ a selector the page can't compile is refused when the caller can check (0.382208ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.194375ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.121875ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.241666ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 244.035625
extension tests: pass (1s)
```

</details>

<details><summary>UI tests</summary>

```
        14 × locator resolved to <button class="row svelte-uh6e79">…</button>
           - unexpected value "Send the deck to Priya before…Mail · 5 Dec 19:38 · Tap 1.71 s · 0 edits Pasted"
      82 |   await expect(rows.nth(0)).toContainText("Slack · Today");
      83 |   await expect(rows.nth(0)).toContainText("Pasted");
    > 84 |   await expect(rows.nth(1)).toContainText("Mail · Yesterday");
         |                             ^
      85 |   await expect(rows.nth(4)).toContainText("Didn’t hear anything");
      86 |   await expect(rows.nth(5)).toContainText("Nothing heard");
      87 |   await expect(rows.nth(5)).toContainText("Failed");
        at tests/traces.spec.ts:84:29
    Error Context: test-results/traces-lists-traces-newest-4b567--title-app-time-and-outcome/error-context.md
  2 failed
    tests/history.spec.ts:34:1 › lists what was said, newest first; dictations that left no text aren't there 
    tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome ────────
  411 passed (1.5m)
[ELIFECYCLE] Command failed with exit code 1.
UI tests: fail (89s, exit 1)
gate failed: UI tests
[ELIFECYCLE] Command failed with exit code 1.
GATE EXIT 1
```

</details>

### Left running

None.
