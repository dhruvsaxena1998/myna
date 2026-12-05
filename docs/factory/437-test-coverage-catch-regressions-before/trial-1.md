---
tier: high
blocking: [C2, C3, C4, C10, C11, C40]
charges:
  C1: acquitted
  C2: guilty
  C3: guilty
  C4: guilty
  C5: guilty
  C10: guilty
  C11: guilty
  C12: guilty
  C13: guilty
  C30: guilty
  C31: acquitted
  C32: guilty
  C33: guilty
  C34: guilty
  C35: acquitted
  C36: acquitted
  C40: guilty
---

## Verdict

High tier. Blocking: C2, C3, C4, C10, C11, C40. C4 and C40 need the user's ruling (spec-change).

- C2: renaming a code file into `docs/` or to `.md` pushes to `main` with no gate run.
- C3: a commit during a gate run is recorded as passed.
- C4: the command check doesn't check the argument names of calls through a variable command name (spec contradicts itself).
- C10: a UI-tests timeout leaves vite on port 1430, and the next gate fails.
- C11: Ctrl-C or TERM to the gate leaves the running check alive with no deadline.
- C40: the shared relative `core.hooksPath` runs hooks from any checked-out branch of a public repo.

## Tier

High. Rows of `.claude/skills/trial/risk.md` that matched:

- **Permissions & signing (high):** the diff touches `src-tauri/src/permissions.rs` (decisions moved into `asks`, `audio_from`, `mic_from`, `pane_after_ask`, `pane_url` and tests added).
- **IPC (medium):** the diff changes the bodies of `#[tauri::command]` functions in `lib.rs`, `mcp.rs`, `notify.rs`, `permissions.rs`.
- **Low:** `scripts/gate.sh`, `.githooks/pre-push`, `scripts/worktree-setup.sh`, the skills, `AGENTS.md`, `README.md`, the wiki, tests, `package.json`, `mise.toml`, `vite.config.js`.

Concurrency did not match by the author's oath (no lock moved); the correctness prosecutor checks it. No `.svelte`, `src/routes/` or `extension/` file changed, so ui and ux are off.

Panel: correctness, compatibility, architecture, security, evidence. Precedents: P1 and P3 (`scripts/**`), P4 (`**`).

## Testimony

### Author witness

The oath in `build.md`, *Round 1*, *Oath*.

### Fresh witness

1. **Architecture.** #438: `scripts/gate.sh` (`pnpm gate`) parses `config.md` `## Gate` with awk (first backticked command, `N min` deadline), runs each row under a perl `deadline` wrapper (own process group, TERM then KILL, exit 124), stops at the first failure, and on a pass with a clean `git status --porcelain` writes `HEAD^{tree}` to the per-worktree `$(git rev-parse --git-path gate-passed)`. `.githooks/pre-push` acts only on `refs/heads/main`, skips deletes; a push of only `docs/` or `*.md` passes; a new or unknown remote sha counts as code; a recorded tree passes; else, when `local_sha == HEAD` on a clean tree, it strips `GIT_*` and runs `scripts/gate.sh`; otherwise it refuses and names `pnpm gate`. Installed by `git config core.hooksPath .githooks` (shared config) from `scripts/worktree-setup.sh` and the `prepare` script. Factory `SKILL.md` 6.1, 6.3, 7.1 and a new paragraph on a failing gate; release `SKILL.md` step 4; `AGENTS.md` *Tests* and *Worktrees*. #439: `tests/commands.node-test.mjs` reads source text only (`commands()`, `registered()`, `fakes()`, `defaults()`, `calls()` with a hand-kept `VARIABLE` list, `check()`); `tests/models.spec.ts` refactored so its handlers parse. #440: `coverage:rust` (`cargo llvm-cov`, pinned `aqua:taiki-e/cargo-llvm-cov` 0.9.2), `coverage:ui` (`MYNA_COVERAGE=1` adds `vite-plugin-istanbul`; the `tests/coverage.ts` auto fixture dumps `window.__coverage__` on `beforeunload` and at test end; `nyc report`), `coverage:unit` (node `--experimental-test-coverage`); report `docs/wiki/testing/coverage.md`. #441: pure helpers pulled out of command bodies with tests in `lib.rs`, `permissions.rs`, `notify.rs`, `mcp.rs` (new `Reader.dir`). Locks stay in the command bodies.
2. **Why this approach.** CI, a coverage threshold and Q2 (c) were out of scope. The gate record is keyed on the tree, so a rebase with the same content still matches; why not a commit sha: don't know. Regex instead of a parser: no new dependency, at the cost of a hand-kept `VARIABLE` list and skipped handler shapes (`reads: null`). Istanbul because built-in coverage is Chromium-only (Q4). Helpers instead of mocking Tauri keeps signatures (Q7).
3. **Assumptions.** `/usr/bin/perl` exists. The *Gate* table keeps its shape: the parenthetical conditions are lost, so UI tests always run, and clippy's "no warnings beyond those on `main`" is not enforced (`cargo clippy` without `-D warnings` exits 0 on new warnings). The remote's `main` commit exists locally (else the push counts as code: safe). No command uses `rename_all`. `MYNA_COVERAGE` is never set in a normal environment; if it is, `pnpm build` and `release.sh` ship instrumented code and `tests/coverage.spec.ts` is skipped. Port 1430 is free. The node version supports `--test-coverage-include`. Shared `core.hooksPath` replaces any `.git/hooks`. Any `.md` file is not code, so skills and `AGENTS.md` push with no gate (AC17).
4. **Races and failure.** A commit in the same checkout during a 15-30 minute gate run gets its tree recorded as passed, though the gate tested the older tree (`HEAD^{tree}` and `git status` are read at the end). Two gate runs in one worktree race on `gate-passed` and on ports. A child that starts its own process group (maybe Playwright's webServer) survives the deadline kill: don't know. A crash writes no record. A refused push changes nothing. `notify.rs`'s test sets a process-global `OnceLock`. Nothing stored changes; `mcp.rs` reads `MYNA_DIR`/`HOME` once in `run()` now.
5. **Proof** (inferred, nothing run). `pnpm test:unit` (commands, gate, worktree-setup tests), `cargo test` (new tests; `state_serialises_as_the_ui_reads_it`), `pnpm test:ui` (`tests/coverage.spec.ts`), `git ls-files -s .githooks/pre-push` shows `100755` (checked), `grep -rl __coverage__ build/` after `pnpm build` prints nothing, `git config core.hooksPath` prints `.githooks`, AC56's signature diff.
6. **Blast radius.** Every push to `main` from any checkout, including the release push and local merges. `pnpm install` and worktree setup rewrite shared `core.hooksPath` for all worktrees, including old branches without `.githooks`, which then have no hooks. Every Playwright spec imports from `./coverage`. `vite.config.js` is on every build path. Rust callers of the moved code (`model_event`, `open_link`, `permission_ask`, `model_download`/`model_delete`, `meeting_set`, `meeting_audio_scheme`, the add-on handler, the menu builders, `mcp::run`/`Server::answer`).
7. **Not tested.** Window or hardware paths in `notify.rs` and `permissions.rs`, menus, `open_link`'s spawn. The mid-run commit race. Clippy's no-new-warnings rule. Whether the deadline kill reaches Playwright's webServer. Whether `coverage:ui` gives sane numbers and catches every navigation. The skill's control-flow prose. `mcp.rs` `each_tool_reaches_its_reader` is a weak assertion. The command check skips handlers it can't parse; return shapes are out of scope.

## Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree. L12: why the record is keyed on the tree, not the commit (fresh: don't know). |
| 3 | L1: the gate drops the table's conditions; clippy's "no new warnings" is not enforced (fresh only). L4: `MYNA_COVERAGE` set in the environment ships an instrumented build (fresh only). L5: shared `core.hooksPath` leaves branches without `.githooks/` with no hooks and replaces `.git/hooks` (fresh; author says older commits run no hook). L6: any `.md` skips the gate (AC17; P4). L7: `/usr/bin/perl` is required. |
| 4 | L2: a commit during a gate run records an untested tree (fresh only; author: "both write the tree they ran on"). L3: the deadline may not kill a child in its own process group (fresh: don't know; author: kills the whole group). L10: `notify.rs` test sets a global `OnceLock`. |
| 5 | agree |
| 6 | agree |
| 7 | L8: the command check skips handlers it can't parse, silently (fresh). L9: `mcp.rs` `each_tool_reaches_its_reader` is weak (fresh). L11: `model_download` cancel flag replaced by a second start (author; outside the change's behaviour). Both: no real push through the hook; the UI collector's `beforeunload` path unchecked. |

## Charges

### Evidence (phase zero)

Verify: 59/63 proved (`verify.md`, *Round 1*). AC17 fails (C2). AC49, AC50, AC51 wait for the apply step. Run in worktree `myna.trial-437` on `811f9fa`. Done-checks on the restored tree: `cargo test` 474 passed, 10 ignored; clippy exit 0, its only warning in a changed file (`lib.rs:1180`) is `main`'s line 1100; `pnpm check` 0 errors; `test:unit` 49/49; `test:extension` 30/30; `test:ui` 407 passed. Every author proof (oath q5) reproduced. Coverage numbers rerun and match the report. Notes: AC62's missing-config guard and AC39 are weak but covered by other proofs.

### C1: `pnpm gate` and the hook don't enforce clippy's "no warnings beyond those on `main`", so code with new clippy warnings can reach `main`
- prosecutor: evidence
- class: correctness
- where: scripts/gate.sh:11-20; .claude/factory/config.md *Gate* row "clippy"
- evidence: gate.sh runs only the backticked command and judges its exit code; a clippy run with warnings gave `EXIT 0`. Must-never-happen 1 and AC7 say every check of the gate runs before a push. Same as L1.
- experiment: none

### C2: moving or renaming a code file into `docs/` or to `.md` pushes to `main` without running the gate
- prosecutor: evidence
- class: correctness
- where: .githooks/pre-push:15-16
- evidence: `git diff --name-only` detects renames and prints only the new path (`docs/app.ts`); `--no-renames` prints both. End to end with the real hook and a gate that always fails: `git push origin main` printed `605390a..87aecce main -> main`, gate log empty, `src/app.ts` gone from the remote's `main`. Breaks AC17 and Must-never-happen 1.
- experiment: none

### C3: a commit made during a gate run gets recorded as passed, though the gate tested the older tree
- prosecutor: evidence
- class: correctness
- where: scripts/gate.sh:49-53
- evidence: temp repo, one check `sleep 2`, commit during the run: `gate passed / the pass is recorded for tree 5335667`; tested tree `ac25565`. The hook then passes that tree (AC16). Confirms L2.
- experiment: none

### C4: the command check never checks the arguments of calls made through a wrapper with a variable command name
- prosecutor: evidence
- class: correctness
- where: tests/commands.node-test.mjs:157-161; src/lib/Meetings.svelte:27; src/lib/Meeting.svelte:182
- evidence: renaming `folder_rename`'s `name` to `label` in `lib.rs`: `437 AC33` `pass 1 fail 0`. The same rename of `meeting_rename`'s `title` is caught (direct `invoke`). The 8 + 3 commands in the `VARIABLE` lists get no argument check. AC27 and AC28 hold as written; *What changes* item 4 promises an app call with an unknown argument name fails.
- experiment: none

### C5: the coverage report's UI column and its ranking can mislead a reader
- prosecutor: evidence
- class: quality
- where: docs/wiki/testing/coverage.md, *UI* table and *Least covered modules that matter most*
- evidence: "Lines not run" holds nyc's "Uncovered Line #s", which includes lines with an untaken branch (`Pill.svelte | 100% | 35-38,…`). The ranking leaves out `apple.rs` 35.71%, `voz.rs` 58.33%, `who.rs` 58.82% (model loading, *Background work*).
- experiment: none

### Compatibility

No charges. Stored data, IPC shapes and names a build looks up are unchanged: `storage.rs` not in the diff; no serde attribute or derive changed (only `Asks`, internal, `Debug, PartialEq`); `model_payload` is the same body moved; `audio_from`/`mic_from` keep the same arms; error strings identical; `dir_from` keeps `MYNA_DIR`, then `HOME` + `Myna Dev`/`Myna`; reading it once in `run()` changes nothing for a stdio server. P1 and P3 don't apply (no external writes, no listener).

- L4: no charge. vite-plugin-istanbul 9.0.1 instruments only under `serve` (`dist/index.mjs:155`) and is off for production builds without `forceBuildInstrument` (line 172); `release.sh:41` runs `vite build`. Read from the plugin source, not built.
- L5: no charge. Only `*.sample` hooks existed, so none was replaced; a branch without `.githooks/` runs no hook and still pushes. A gap in enforcement on older branches, not breakage.

### Security

### C40: The shared relative `core.hooksPath=.githooks` runs hook scripts from whatever branch is checked out, so checking out an untrusted PR branch of this public repo runs its code on the maintainer's Mac
- prosecutor: security
- class: security
- where: package.json:10 (`prepare`), scripts/worktree-setup.sh:8, .githooks/pre-push:1
- evidence: Git resolves a relative `core.hooksPath` against the working tree running the hook, from the files that tree holds. Before, hooks were the untracked `.git/hooks` (only `*.sample`); tracked files never ran on a git operation. Now any hook name in `.githooks/` comes from the tree: a PR branch adding `.githooks/post-checkout` runs on `gh pr checkout` / `git checkout`; a changed `.githooks/pre-push` or `scripts/gate.sh` runs on any push, since the ref filter is inside the attacker's script. The repo is public. The setting is shared, so it applies to every checkout. Exposed: `.secrets/` signing keys, `.env.local`, the Keychain session, push credentials for `main`.
- experiment: temp repo with `core.hooksPath .githooks`; branch `evil` adds `.githooks/post-checkout` that touches `/tmp/pwned-c40`; switch away and back; expect the file. Then the same with `core.hooksPath` unset: no file.
- precedent: P4 (AC20, AC21 pin the setting; this shows a case the user didn't foresee)
- spec-change: yes. Install an untracked `$(git rev-parse --git-common-dir)/hooks/pre-push` that runs the main checkout's committed hook, or point `core.hooksPath` at an absolute, untracked copy.

Leads: L4 no charge (the plugin loads only with `MYNA_COVERAGE`; even then only counters, no new command or secret). Moved code: no widening (`web_link` keeps its `http(s)://` check; `pane_url` takes `&'static str` anchors only; `meeting_of` binds its SQL parameter; `audio_from` maps integer codes; `deletable` keeps its guards; `dir_from` reads the process env only). The `deletable` temporary lock is released before the next `lock()`. `gate.sh` runs commands from the committed `config.md` only: covered by C40's fix. New dev dependencies pinned, no install scripts. P1, P3 not triggered.

Coordinator action: on reading C40, the coordinator unset `core.hooksPath` in the shared git config (the builder's `prepare` run had set it), restoring the state before the job. No hook ran from it: `main` has no `.githooks/`.

### Architecture

### C30: `pnpm gate` now machine-reads the *Gate* table in `config.md`, but `config.md` doesn't say so or describe the shape it relies on
- prosecutor: architecture
- class: quality
- where: scripts/gate.sh:11-21; .claude/factory/config.md *Gate*
- evidence: gate.sh runs the first backtick span of cell 2 and reads "N min" from cell 3. `config.md` names only the factory's readers. The UI tests row holds three backtick spans; a reordered span would run a note as the command, with no parse failure.
- experiment: none

### C31: the perl deadline wrapper is now copied word for word in two places
- prosecutor: architecture
- class: quality
- where: scripts/gate.sh:30; .claude/agents/factory-builder.md:32
- evidence: identical one-line perl programs; design.md says gate.sh runs commands "under the process-group wrapper that `.claude/agents/factory-builder.md` gives". A fix to one won't reach the other.
- experiment: none

### C32: in the factory skill, "go to step 4" at 6.1 and 7.1 is ambiguous, and at 7.1 the wrong reading is `wt remove`
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md:183, :195, :199
- evidence: inside section 7's numbered list, item 4 is `wt remove …`. Fix: "step 4 (Build)".
- experiment: none

### C33: the command check skips what it can't parse without saying so, so its coverage can shrink unseen
- prosecutor: architecture
- class: quality
- where: tests/commands.node-test.mjs:85, :147, :164
- evidence: on the real tree 3 of 371 fakes return `reads: null`, and 2 of 203 app calls have no readable keys (`AiProviders.svelte` `ai_decide`, `PillLook.svelte` `pill_look_set`); none is reported. Fix: assert the skipped entries match a pinned list.
- experiment: none

### C34: nothing makes a spec import `test` from `./coverage`, so a new spec on the default import silently drops out of `coverage:ui`
- prosecutor: architecture
- class: quality
- where: tests/coverage.ts:11; tests/*.spec.ts line 1
- evidence: `@playwright/test` is the default import; a spec using it passes `test:ui` and is missing from the report. The AC33 walk can assert each spec imports from `"./coverage"`.
- experiment: none

### C35: `errors_only` is a named function plus a test for `Option::unwrap_or(false)`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/lib.rs:401 (test :1960-1962)
- evidence: the test exercises the standard library, not a Myna decision; AC53 allows pass-through.
- experiment: none

### C36: the model-download decisions went into the 2,031-line `lib.rs`, not `models.rs`, and `find_model` is one more model-by-id lookup
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/lib.rs:146-196, :248-268; src-tauri/src/models.rs:130-136, :217
- evidence: `models.rs` already owns `needs`, `select`, `find`, `get`. design.md pins "a plain function in the same file" (P4).
- experiment: none
- precedent: P4

Leads: L6 no charge (AC17, Q9 choice 1; P4; the rename hole is C2). L7 no charge (perl from PATH, as `factory-builder.md`; missing perl fails loudly with 127). L8: C33. L12 no charge (keyed on content, so an identical rebase doesn't rerun; the race is C3).

### Correctness

### C10: The deadline kill misses Playwright's webServer. `vite dev --port 1430` outlives a UI-tests timeout, and the next gate run fails on the busy port
- prosecutor: correctness
- class: correctness
- where: scripts/gate.sh:29; playwright.config.ts (webServer `vite dev --port 1430`, `reuseExistingServer: false`)
- evidence: `deadline` kills only its child's process group. Playwright's `launchProcess` spawns the webServer `detached` (new group; coreBundle.js:10026-10030), with no `handleSIGTERM` (runner/index.js:870-884); on TERM node dies without firing `exit`, so `killSet` never runs and vite keeps port 1430. Later `pnpm test:ui` runs fail on the port. AC11 says the gate stops "the command and its child processes"; its test covers only a same-group child.
- experiment: gate table with one row `| UI tests | \`pnpm test:ui\` | 0.3 min |`; run `scripts/gate.sh` (expect a deadline fail); `lsof -nP -iTCP:1430 -sTCP:LISTEN` still lists vite; a second run with 10 min fails at once on the port.
- spec-change: no

### C11: Ctrl-C (or a TERM/HUP to the gate) during `pnpm gate` or a gated `git push` kills only the perl wrapper. The running check keeps going in the background with no deadline
- prosecutor: correctness
- class: correctness
- where: scripts/gate.sh:28-30; .githooks/pre-push:27
- evidence: the child's `setpgrp` leaves the terminal's foreground group; Ctrl-C reaches git, the hook, gate.sh and perl only; perl handles only ALRM, dies, and never kills the child's group. The check runs on with no limit, holding the cargo lock and port 1430. Breaks AGENTS.md *Tests* (always a time limit).
- experiment: gate table `| s | \`sleep 300\` | 10 min |`; `bash scripts/gate.sh &` under `set -m`; `kill -INT -<pgid>`; after 1 s `pgrep -f "sleep 300"` still prints a pid in another group. Repeat with `kill -TERM <gate.sh pid> <perl pid>`.
- spec-change: no

### C12: The command check silently ignores fake handlers written as methods, `function` expressions or references to named functions
- prosecutor: correctness
- class: quality
- where: tests/commands.node-test.mjs:80-97
- evidence: `fakes()` on `{ meeting_renamed() {…}, meeting_gone: function (a) {…}, meeting_x: handler, meeting_y: ((a) => a.zz), meeting_z: async ({ who }) => null }` returned only `meeting_y` (`reads: null`) and `meeting_z`. No spec uses those shapes today.
- experiment: add `meeting_renamed() { return null }` to a fixture spec; expect `[]` findings.
- spec-change: no

### C13: `each_tool_reaches_its_reader` would pass if `get_summary` or `get_transcript` were sent to the wrong reader
- prosecutor: correctness
- class: quality
- where: src-tauri/src/mcp.rs (tests, `each_tool_reaches_its_reader`)
- evidence: `get_transcript` asserts only `.is_ok()`; `get_summary` only that the text lacks "no tool".
- experiment: swap the `get_summary` and `get_transcript` arms in `Server::answer`; `cargo test --manifest-path src-tauri/Cargo.toml mcp::` all pass.
- spec-change: no

Leads: L3: C10, C11. L8: C12. L9: C13. L10 no charge (`CLICKED` set only through `keep` in one test). L12 no charge (tree key is right; the hole is C3). #441 extraction: every moved branch matches the old body; lock scope unchanged; `deletable`'s temporary guard drops before the next lock. Hook ref handling (deletes, tags, unknown shas, `HEAD:main`): no charge. P1, P3, P4: no charge.

### Evidence (phase two): experiment results

Run in `myna.trial-437` at `811f9fa` and in temp repos; restored clean; nothing left running.

- C10: gate table `| UI tests | \`pnpm test:ui\` | 0.3 min |` → `UI tests: fail (20s, stopped at the deadline of 0.3 min)`; then `lsof` listed `node 10180 … TCP 127.0.0.1:1430 (LISTEN)`, `ps`: `10180 PPID 1 PGID 10180 … vite.js dev --port 1430`. Second run at 10 min: `Error: http://127.0.0.1:1430/settings is already used … UI tests: fail (1s, exit 1)`. **Proven.**
- C11: `| s | \`sleep 300\` | 10 min |`. `kill -INT -<gate pgid>` → gate gone, `10443 PPID 1 PGID 10443 sleep 300` still running after 1 s. `kill -TERM <gate.sh> <perl>` → `10474 PPID 1 PGID 10474 sleep 300` still running. **Proven.**
- C12: fake for a non-command `meeting_renamed` as a method, a `function` expression and a reference → `[]` each; as an arrow → `["tests/x.spec.ts: fake meeting_renamed is not a command"]`. **Proven.**
- C13: full swap of the `get_summary`/`get_transcript` arms → `bad_calls_say_what_is_wrong` FAILED (caught by argument validation, not the routing test). Only `get_summary` → `agent_read::transcript(…)` → `8 passed; 0 failed`. **Proven in the narrower form:** no test checks that `get_summary` reaches the summary reader.
- C40: temp repo, `core.hooksPath .githooks`, branch `evil` with executable `.githooks/post-checkout` touching `/tmp/pwned-c40`: `git switch main && git switch evil` created the file; with `core.hooksPath` unset, no file. Shared repo config untouched (unset). **Proven.**

## Rebuttal

By the fresh witness (no author present), with evidence only.

- **C1:** The spec pins this behaviour. design.md:50: "A note in the command cell is not read. So the script always runs the UI tests, and clippy fails it only on a non-zero exit. The comparison of clippy warnings with `main` stays with whoever reads the output." gate.sh:16-17 does exactly that. AC9 and AC10 define pass and fail by exit code only. The rule is in *#438: the gate*, not among the seven choices of Q9, so P4 applies only through the design pack.
- **C2:** no rebuttal
- **C3:** no rebuttal
- **C4:** AC27 and AC28 (spec.md:90-91) cover only a call "whose arguments are an object literal". The calls named are `invoke(cmd, args)` (Meetings.svelte:27, Meeting.svelte:182). For a variable command name, AC29 asks only that each listed name is a command, which commands.node-test.mjs:157-161 enforces. design.md:84 asks for "a list of file to command names", no argument names. P4.
- **C5:** no rebuttal
- **C10:** no rebuttal
- **C11:** no rebuttal
- **C12:** design.md:81 pins the handler forms: "a handler is `name: (…) =>` or `name: async (…) =>`". No spec uses other shapes today, and AC33 holds.
- **C13:** no rebuttal
- **C30:** Partial. design.md:47 pins the parse shape, and *Outputs* (design.md:5-20) gives `config.md` no edit. A wrong command isn't silent: gate.sh:35 prints `gate: $name: $cmd`. Nothing rebuts the missing note in `config.md`.
- **C31:** design.md:51 pins it: "Each command runs under the process-group wrapper that `.claude/agents/factory-builder.md` gives". gate.sh:30 is that wrapper.
- **C32:** AC1 and AC2 say word for word the foreman "goes to step 4 with the failing check's name and output as the blocking charge". SKILL.md:175 already uses "step 4" for Build. P4.
- **C33:** no rebuttal
- **C34:** no rebuttal. Today every spec imports from `./coverage` (`grep -L 'from "./coverage"' tests/*.spec.ts` prints nothing), but the charge is about a future spec.
- **C35:** design.md:103 and Q7 ask that each branch move into a plain function a test calls. The default sat inside `ai_log_list`, a `spawn_blocking` command taking `tauri::State` (lib.rs:395-397), which no test could reach. build.md:279-280 records it. Rests on reading `unwrap_or(false)` as a branch; AC53 permits but doesn't require that.
- **C36:** Choice 6 (Q9: "#441 stays inside its four files") and design.md:103 ("a plain function in the same file"). P4.
- **C40:** AC20 and AC21 pin `core.hooksPath` = `.githooks` and the `prepare` line; design.md:64 pins the relative shared path. The builder did what these say (P4). No rebuttal to the attack itself: the experiment proved it.

## Ruling

By the judge agent (opus), verbatim.

C1: acquitted
- why: AC9 and AC10 (spec.md:65-66) define pass and fail by exit code only, and design.md:50 says outright that clippy fails the gate only on a non-zero exit and that comparing warnings with `main` is left to whoever reads the output. gate.sh:16-17 does exactly that. The case was foreseen (P4).
- next: none

C2: guilty
- why: .githooks/pre-push:15-16 uses `git diff --name-only`, which detects renames and prints only the new path. The end-to-end run pushed `src/app.ts` → `docs/app.ts` to `main` with an always-failing gate, and the gate log was empty. Under Q9's own definition (a deleted `src/app.ts` is a code change), that breaks Must-never-happen 1.
- next: add `--no-renames` to the `git diff` in pre-push:15. Add a hook test where a code file is renamed into `docs/` and the push runs the gate or is refused.

C3: guilty
- why: gate.sh:51-54 reads `HEAD^{tree}` only after the checks finish. The temp-repo run tested tree `ac25565` and recorded `5335667`, a tree committed during the run, and per AC16 the hook then lets that tree through untested.
- next: capture `HEAD^{tree}` and `git status --porcelain` before the first check. Record that start tree only if the tree is clean both at the start and at the end and HEAD's tree hasn't changed. Add a test that commits during a `sleep` check and expects no record.

C4: guilty
- why: commands.node-test.mjs:157-161 only checks that each name in the VARIABLE list is a command. Renaming `folder_rename`'s `name` passed `437 AC33`, which contradicts spec.md *What changes* item 4 ("fails when … an app call … uses an argument name the command doesn't take"). AC27, AC28 and AC29 hold as written, so the spec contradicts itself here.
- next: the user picks one. Either extend AC29 so the VARIABLE list also gives each call's argument keys and the check validates them against every listed command, or narrow item 4 to calls with literal names and object-literal arguments.
- spec-change: yes

C5: guilty
- why: In coverage.md:117 the "Lines not run" column lists lines 35-38,… for `Pill.svelte`, which has 100% line coverage. That column holds nyc's "Uncovered Line #s", which includes lines with a branch never taken. The ranking (coverage.md:169-191) puts `runtime.rs` under "Medium: Background work (model loading)" but leaves out `voz.rs` (58.33%), `who.rs` (58.82%) and `apple.rs` (35.71%), whose module docs say they download or load models. AC45's ranking is incomplete.
- next: rename the column, or say under the table what nyc's list contains. Add `apple.rs`, `voz.rs` and `who.rs` to the Medium group, or give the reason each is left out.

C10: guilty
- why: Experiment: after a deadline fail on `pnpm test:ui`, vite (PPID 1, its own PGID) was still listening on 1430, and the next run failed at once on the busy port. gate.sh:30 TERMs only the child's process group, so AC11 ("the command and its child processes") fails for Playwright's detached webServer.
- next: at the deadline, kill every descendant of the child, not just its group: walk `ps -A -o pid=,ppid=` from `$p` before the TERM, or at least kill whatever listens on 1430 after a UI-tests timeout. Add a test whose command starts a detached (`setsid`/new-group) grandchild and expect it gone after the deadline.

C11: guilty
- why: Experiment: after `kill -INT` to the gate's group, and again after TERM to gate.sh and perl, `sleep 300` was left running with PPID 1 in its own group. The perl at gate.sh:30 handles only ALRM, so the check runs on with no time limit, against AGENTS.md *Tests*.
- next: in the perl wrapper, set `$SIG{INT}=$SIG{TERM}=$SIG{HUP}` to a handler that TERMs `-$p`, waits 2 s, KILLs, and exits 130/143. Add a test that sends INT to the wrapper and finds no child left.

C12: guilty
- why: Experiment: a fake for a non-command written as a method, a `function` expression or a reference returns `[]`, while the arrow form is reported. fakes() at commands.node-test.mjs:80-97 drops those shapes without a word. design.md:81 was written by the spec agent, not the user, so P4 does not cover it.
- next: match those shapes too, recording them as `reads: null`, so the command name is still checked. Add the method-form fixture from the charge, expecting the "is not a command" finding.

C13: guilty
- why: Experiment: with only the `get_summary` arm pointed at `agent_read::transcript`, `cargo test mcp::` gave 8 passed, 0 failed. `each_tool_reaches_its_reader` checks only `.is_ok()` and the absence of "no tool".
- next: give the test database a known summary and a known transcript, and assert that `get_summary` returns the summary text and `get_transcript` returns the transcript text.

C30: guilty
- why: gate.sh:11-21 runs the first backtick span of cell 2 and reads the minutes from cell 3. Nothing in config.md (*Gate*, :41-53, or the reader list at :80) says a script parses the table. The UI tests row (:53) already has three backtick spans, so a harmless-looking edit can change what runs. The rebuttal concedes the note is missing.
- next: one sentence under config.md's *Gate* table: `scripts/gate.sh` runs the first backtick span of *Command* and reads "N min" from *Deadline*, and the command must come first in its cell.

C31: acquitted
- why: design.md:51 tells gate.sh to use the wrapper from factory-builder.md, and gate.sh:30 is that wrapper. The charge shows duplication but no wrong output.
- next: none

C32: guilty
- why: Inside section 7's numbered list, item 4 (SKILL.md:199) is `wt remove`, so "go to step 4" at :195 can be read as that item. Writing "step 4 (Build)" keeps AC1's and AC2's words, so P4 does not apply.
- next: write "step 4 (Build)" at SKILL.md:183 and :195.

C33: guilty
- why: On the real tree, 3 of 371 fakes return `reads: null` and 2 of 203 app calls have no readable keys (commands.node-test.mjs:85, :147, :164). None is reported, so coverage can shrink without anyone seeing it. There is no rebuttal.
- next: pin the skipped entries in a list inside the test and assert the live skips equal it, so a new unreadable fake or call fails the test until someone adds it to the list.

C34: guilty
- why: The fixture lives in tests/coverage.ts:11. A new spec that imports `test` from `@playwright/test` passes `test:ui` and drops out of `coverage:ui` without any message. There is no rebuttal. Every spec imports from `./coverage` today, but the code path is concrete.
- next: in the AC33 walk, assert that every `tests/*.spec.ts` imports `test` from `"./coverage"`.

C35: acquitted
- why: The default sat inside the command `ai_log_list` (lib.rs:395-397), which no test can reach. Q7 (user) and design.md:103 ask for branches to move into a plain function, and AC53 allows it. The charge shows no wrong output.
- next: none

C36: acquitted
- why: Q9 choice 6 (user: "#441 stays inside its four files") and design.md:103 ("a plain function in the same file") pin where the code goes (P4).
- next: none

C40: guilty
- why: Experiment: in a repo with `core.hooksPath .githooks`, checking out branch `evil` ran its `.githooks/post-checkout`, and with the setting unset nothing ran. With AC20 and AC21's shared relative path, checking out a PR branch of this public repo runs that branch's code. The user did not foresee this case (P4 escalation).
- next: change AC20, AC21 and design.md *Installing the hook*: install an untracked `$(git rev-parse --git-common-dir)/hooks/pre-push` that runs the main checkout's committed hook, or point `core.hooksPath` at an absolute, untracked copy. Then repeat the experiment and expect no file.
- spec-change: yes

### Remarks

- C11's fix changes gate.sh's wrapper, so the copy in factory-builder.md:32 keeps the Ctrl-C bug unless the fix is ported there too. The duplication C31 named is acquitted, but this is its real cost.
- C40 covers only checkout-time hooks. Any push still runs the branch's own `scripts/gate.sh` and test commands. That is inherent to running tests, but the user should know when ruling on C40.
- Blocking for the builder: C2, C3, C5, C10, C11, C12, C13, C30, C32, C33, C34. For the user: C4 and C40 (spec-change).

Coordinator note: by the trial's *Verdict* rule, guilty quality charges (C5, C12, C13, C30, C32, C33, C34) don't block; they are cheap, so they go to the builder in round 2 with the blocking ones. No architecture debt was filed (C36 acquitted). No precedent proposed. P4 was applied in C1 and C36 without a guilty charge, so its hit count stays.
