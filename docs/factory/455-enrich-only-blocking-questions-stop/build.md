## Round 2

Fixes trial 1's two quality charges, C1 and C2. Nothing else changed.

### What changed

- `.claude/skills/factory/trackers/github.md`, *Cut scope*: before `gh issue create`, list open issues in the same milestone whose body starts `Cut from #<n>`. When one exists, use its link and create nothing (C1).
- `.claude/skills/factory/SKILL.md`, step 3, *The owner approves the cut*: "create one issue, or use the one an earlier session already made" (C1).
- `.claude/skills/factory/SKILL.md`, *Every step*, *Moved to blocking*: one line. When the entry already has a `**Taken for the build:**` line, the owner's answer goes through *An overridden default* (step 7), and the line stays as the record of what was built (C2).
- `docs/wiki/factory/stages.md`: both points, in the two lines that describe the cut and the override.

C2 trace: the job is at `waiting: approve`, and Q<n> has a `**Taken for the build:**` line. The owner moves Q<n> to blocking, so *Moved to blocking* rewrites the label and recounts, which gives `blocking_questions` 1. The owner then answers with a different option. *An overridden default* covers it, because it applies "from the start of the first build round until the merge" to any question whose default the builder took. It moves the entry to `## Answered`, updates `spec.md`, and goes to step 4 with a `spec-change: yes` charge. At step 4 the recount gives 0 blocking, because the entry is answered, so the builder starts. The `**Taken for the build:**` line stays: format.md says the entry keeps it until the owner answers, and nothing removes it after that. That matches AC35 (only the builder writes the line, and it writes no `**Answer:**`) and AC47 (an open entry shows both lines). The route existed already, and the new line names it.

### Oath

1. **Architecture:** Only text that agents read changed. The foreman reads `trackers/github.md` *Cut scope* at step 3 when the owner approves a cut. It now runs `gh issue list` before `gh issue create`. The *Moved to blocking* bullet in `SKILL.md` now sends an answer on an entry with a taken default to *An overridden default*. No code, state file or dashboard path changed.
2. **Why this approach:** For C1, I search by the `Cut from #<n>` marker that the body already starts with. A new marker would mean a format change. For C2, I point to the existing override path, because a new path would repeat it. Removing the `**Taken for the build:**` line was the other option, but it would lose the record of what was built and break format.md's rule that lines are only added.
3. **Assumptions:** that `gh issue list --search "\"Cut from #<n>\" in:body"` finds a fresh issue. GitHub's search index can lag a few seconds behind a create. If a session dies and resumes within that window, a second issue can still be made. The body-starts check filters out issues that only mention the phrase.
4. **Races & failure:** C1 is about a crash between `gh issue create` and the `questions.md` write. On resume the foreman finds the issue and records its link. Two sessions that approve the same cut at the same moment could both create one. The factory runs one session per job, so I left that open.
5. **Proof:** by reading. `grep -n "Cut from" .claude/skills/factory/trackers/github.md` shows the search before the create. `grep -n "Taken for the build" .claude/skills/factory/SKILL.md` shows the new line in *Moved to blocking*. The C2 trace above walks SKILL.md line by line.
6. **Blast radius:** every later factory job's cut-scope step and its handling of moved questions. No code reads these files. `.claude/hooks/factory-resume.sh` names `SKILL.md` only in a comment.
7. **Not tested:** I ran neither `gh issue list` command against GitHub, and I took no real job through the C2 path. Both are text for agents to follow.

### Gate

gate skipped: no code changed. This round touches only `SKILL.md`, `trackers/github.md` and a wiki page. No test or script reads them (`git grep` over `*.mjs`, `*.ts`, `*.js`, `*.rs`, `*.sh` finds only a comment in `factory-resume.sh`). Tests 84 -> 84 (dashboard, from round 1).

### Left running

None.

## Round 1

### What changed

- `factory/dashboard/pack.mjs`: `question()` adds `<span class="chip chip-red">blocking</span>` to the `<h3>` of an open entry whose paragraph starts with `**Blocking:** yes`. The `bold()` helper now takes the label it looks for (AC45 to AC48).
- `factory/dashboard/pack.test.mjs`: four tests, one per AC45, AC46, AC47 and AC48.
- `factory/dashboard/CONTRACT.md`: the chip in *Chips* and *Not folds*.
- `.claude/skills/factory/format.md`: the `**Blocking:**` label and the labelling rule, the `**Taken for the build:**` line with an example, a sentence on packs from before #455, `### Defaults taken` in *Rounds*, and `blocking_questions` in the `state.md` example. Lines are only added (AC1, AC2, AC8, AC13, AC34, AC35).
- `.claude/agents/factory-spec.md`: labels the questions it writes, and `needs` names only the blocking ones (AC3).
- `.claude/agents/factory-enrich.md`: check 10 *Labels*, the split and cut labels, the last cycle and its `Cut scope: …?` question, an approved cut, the new `events.md` lines and *Return* (AC4 to AC7, AC9 to AC12, AC24, AC30, AC31, AC53).
- `.claude/agents/factory-builder.md`: the *Defaults* bullet and `### Defaults taken` (AC33 to AC36).
- `.claude/skills/factory/SKILL.md`: the `approve` row, the question counts, *Notify*, asking and moving a question to blocking, *Receipts*, steps 2, 3, 4 and 6, and *An overridden default* (AC14 to AC23, AC25 to AC28, AC32, AC37 to AC40, AC42 to AC44, AC49, AC50, AC52, AC53).
- `.claude/skills/factory/trackers/github.md`: the *Cut scope* row (AC29).
- `AGENTS.md`: a low-risk job with defaults taken waits for `/factory approve <id>` (AC41).
- `docs/adr/0004-software-factory.md`: one new consequence (AC51).
- `docs/wiki/factory/stages.md`, `pack.md`, `dashboard.md`: what #455 changes on each.

### Defaults taken

None.

### Oath

1. **Architecture:** Most of the change is text that agents read. `factory-spec` and `factory-enrich` write a `**Blocking:**` line on each open question in `questions.md`. The foreman (`SKILL.md`) counts `open_questions` and `blocking_questions` into `factory/state/<id>/state.md` after each change to `questions.md`, and starts no builder or PR while `blocking_questions` is above 0. `factory-builder` writes `**Taken for the build:**` lines and `### Defaults taken` in `build.md`, and the foreman copies the list into the PR body (step 6.2). The dashboard's code change is in `question()` of `factory/dashboard/pack.mjs`, called by `packView()`, which the server's `GET /api/jobs/<id>/view` returns. It reads the entry's markdown-it tokens, and keeps no state.
2. **Why this approach:** I reused the existing `bold()` token check for `**Answer:**` and made it take the label as an argument. A regex over the rendered HTML would match a `**Blocking:**` in the middle of a paragraph. Everything else follows `design.md`.
3. **Assumptions:** that agents write `**Blocking:** yes` with the label in bold and as a paragraph of its own (format.md says so). If one writes `Blocking: yes` without bold, the dashboard shows no chip, but the foreman still counts the question as blocking because it has no valid label. That is the safe side.
4. **Races & failure:** none in the code. `packView()` is pure, and runs again on each file change. An older dashboard build shows the `**Blocking:**` line as plain body text. Old packs have no label, so they get no chip (AC48).
5. **Proof:** `pnpm --dir factory/dashboard test`: 84 pass, 0 fail, including `#455 AC45` to `#455 AC48`. Before the code change, AC45 failed (1 failing). `pnpm --dir factory/dashboard check`: 0 errors. `git diff $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md | grep -c '^-[^-]'` prints `0` (AC8). The `[reading]` criteria are checked by reading the files above.
6. **Blast radius:** `pack.mjs` is used only by the dashboard server and its tests. The Svelte side shows the chip through the existing `{@html}` and `.chip-red`. The agent and skill text changes how every later factory job handles questions and when a low-tier PR merges.
7. **Not tested:** the agent and skill text is not run by any test: it is checked by reading (49 `[reading]` criteria). I did not look at the chip in a browser.

### Gate

Test counts before -> after: Rust 475 -> 475, unit 62 -> 62, extension 30 -> 30, UI 407 -> 407, dashboard 80 -> 84. No app code changed.

Gate runs: the fourth run passed. The first three each failed on a different timing test in code this job does not touch, while the machine's load average was about 16 from Playwright runs in other sessions. The failures were `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, then `session::tests::a_dictation_during_the_idle_time_restarts_the_wait` (Rust tests), then `connect.node-test.mjs` (extension tests). Run on its own, each passed every time (5 of 5 and 3 of 3).

- app builds: pass (73s)

<details><summary>app builds: last lines</summary>

```
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.26 (src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 55.61s
       Built application at: src-tauri/target/debug/myna
app builds: pass (73s)
```

</details>

- Rust tests: pass (45s)

<details><summary>Rust tests: last lines</summary>

```
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok

test result: ok. 475 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 4.01s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (45s)
```

</details>

- clippy: pass (23s)

<details><summary>clippy: last lines</summary>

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.13s
clippy: pass (23s)
```

</details>

- frontend types: pass (16s)

<details><summary>frontend types: last lines</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796479730525 START "."
1796479730528 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (16s)
```

</details>

- unit tests: pass (40s)

<details><summary>unit tests: last lines</summary>

```
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (1.29425ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.315208ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1802.654ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (910.170375ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (1798.960542ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (3338.470167ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (1124.004375ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (969.292417ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (2312.448792ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1788.19025ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (1259.598625ms)
ℹ tests 62
ℹ suites 0
ℹ pass 62
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 39052.858
unit tests: pass (40s)
```

</details>

- extension tests: pass (1s)

<details><summary>extension tests: last lines</summary>

```
✔ the constants are the fixture's (1.735709ms)
✔ every message matches the fixture (0.410833ms)
✔ what the add-on doesn't understand is ignored (0.116833ms)
✔ frames match the fixture (0.166333ms)
✔ the bundled file is valid (2.134959ms)
✔ a good remote file is taken, and a numeric version is allowed (0.332625ms)
✔ anything off is refused (0.617625ms)
✔ a selector the page can't compile is refused when the caller can check (0.566125ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.392791ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.233958ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (5.821916ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 278.053584
extension tests: pass (1s)
```

</details>

- UI tests: pass (119s)

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 7:41:24 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  400 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (517ms)
  ✓  401 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (570ms)
  ✓  402 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (507ms)
  ✓  391 tests/pill.spec.ts:160:1 › hold mode never counts down (9.7s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (350ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (379ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (680ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (735ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (923ms)

  407 passed (2.0m)
UI tests: pass (119s)
the pass is recorded for tree da34b58
```

</details>

- dashboard tests (`pnpm --dir factory/dashboard test`, run by hand per design.md *Checks*): pass (2s)

<details><summary>dashboard tests: last lines</summary>

```
✔ AC6: an empty local config, or one with only a sentence and a Models table, changes nothing (13.483125ms)
✔ AC24: readConfig with one argument reads no local config (3.241083ms)
factory dashboard: http://localhost:60198
✔ AC7: start reads the local config from root and config.md from its own checkout (16.500458ms)
ℹ tests 84
ℹ suites 0
ℹ pass 84
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 3430.714959
```

</details>

- dashboard check (`pnpm --dir factory/dashboard check`, by hand): pass (5s)

<details><summary>dashboard check: last lines</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796479926484 START "factory/dashboard"
1796479926489 COMPLETED 657 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

### Left running

None.
