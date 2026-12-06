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
