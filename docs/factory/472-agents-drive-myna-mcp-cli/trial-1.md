---
tier: medium
blocking: [C2]
charges:
  C1: escalated
  C2: guilty
  C3: guilty
  C4: guilty
  C5: guilty
  C6: unproven
  C7: guilty
---

## Verdict

Medium. Blocking: C2. C1 is escalated to the owner as a spec change.

- C2: a relative `CLAUDE_CONFIG_DIR` makes `myna skill setup` write under the current folder (correctness, guilty).

The rest don't block: C3, C4 and C7 are guilty quality charges, C5 is guilty architecture debt, and C6 is unproven. Acceptance: 37/37 proved (`verify.md`).

## Tier

Medium. Target `1c78416..HEAD` (the merge base with `main` to build round 1).

- **No High row matches by the changed lines.**
  - *Concurrency:* the `Mutex`, its `.lock()` and `spawn_blocking` in `mcp.rs` are unchanged. The only new `.lock()` calls are on stdout and stderr in `ability.rs`.
  - *Names a build looks up:* `data_dir` changes only from private to `pub(crate)`. Its body and the path it returns are the same.
  - *Stored data:* the new `#[derive(Serialize)]` types in `agent_read.rs` and `ability.rs` are `--json` output only. Nothing is saved.
  - *Agent sandbox:* the diff has no `Command::new`, and doesn't touch `agent.rs` or the relay.
  - *User data loss:* `skill.rs` writes only `myna/SKILL.md`, and no meeting data.
- **No Medium row matches.** There is no new `#[tauri::command]`.
- **Set to medium by the owner** (`questions.md` Q37): the CLI is a new way for meeting text to leave Myna.
- **Panel:** correctness, architecture, security and evidence, plus standards (`CODE_STANDARDS.md` has rules). No `.svelte` file changed, so ui and ux don't join.
- **Security brief:** neither the *Agent sandbox* nor the *Permissions & signing* row matched. Security also checks the switch (AC10) and left-out lines (AC17).

## Testimony

### Author witness

The oath in `build.md`, Round 1.

### Fresh witness

Read the diff, the changed files, `chat.rs`, the issue and the spec; ran nothing.

1. **Architecture.** `ability.rs` holds `LIST` (four abilities: tool name, command name, description, args) and `run`, which checks `agent_read::allowed` and dispatches to `agent_read::{list,search,transcript,summary}_data`, returning `Answer { text, data }` from one serializable struct whose `Display` is the text. `open` (read-only, `NO_MUTEX`, 5 s busy timeout) moved from `mcp.rs`. `start` parses the first argument: none or `-…` (except `--help`) starts the app, `mcp` the server, `help`/`--help`/`skill`/an ability the terminal, any other word exits 2. `terminal` builds an `Env` (data dir, `HOME`, `CLAUDE_CONFIG_DIR`, canonical `current_exe`); `cli` strips `--json`, validates with `read_args`, runs, prints text or JSON; errors on stderr or as `{"error"}` with exit 1. `skill.rs` accepts only `setup`, writes `~/.agents/skills/myna/SKILL.md` and Claude Code's when its folder exists, builds the text from `LIST`, rejects an empty or relative `HOME`. `agent_read.rs` answers became `Serialize` structs with `Display`; `list` and `search` are `#[cfg(test)]` wrappers; `transcript` and `summary` stay for `chat.rs`. `mcp.rs` builds `tools()` from `LIST`; `Server::answer` keeps the `Mutex`. State: the read-only SQLite file and an in-memory FTS index, rebuilt on every CLI run.
2. **Why.** One table and one `run` so MCP and CLI can't drift (a test enforces it); data plus `Display` so `--json` is exact; plain `args` match instead of clap; `skill setup` outside `LIST` because it reads no meeting. One-click MCP, a plugin, Pi or Hermes folders, PATH install: not chosen, by the spec.
3. **Assumptions.** `~/.agents/skills` read by Codex, OpenCode and Pi (if wrong, invisible, nothing breaks). Claude Code found by `~/.claude` or `$CLAUDE_CONFIG_DIR` (else silently skipped, with the not-found line). Canonical `current_exe` goes in the skill (stale after a move; spec accepts). **A path containing `"` breaks the quoted command in the skill text; not escaped.** `myna -h` starts the app (spec accepts, for `-psn_`). **`read_args` treats any `--…` word as an option, so a search query starting with `--` errors; every `--json` word is removed, including one inside a search query.** Read-only open of a WAL database needs the `-shm` file, as before. A hung writer makes the CLI wait 5 s.
4. **Races & failure.** The CLI is its own process, read-only, 5 s busy timeout; the MCP `Mutex` is untouched and no new lock nests. **The CLI rebuilds the FTS index on every run, so a large library pays the full build on each `myna search`.** `skill setup` writes with `fs::write` (truncate then write): a crash leaves a truncated `SKILL.md`, fixed by running again; **a symlinked `SKILL.md` is written through to its target, unguarded.** One failing folder is reported and the other still written, exit 1. **Write errors to stdout and stderr are dropped, so a closed pipe doesn't change the exit code.** No schema, settings or stored-type change; an older `myna list` starts the app (spec accepts).
5. **Proof.** `cargo test ability:: skill:: mcp:: agent_read::` and `migrations_only_add` (expected pass), clippy, `pnpm check`. By hand: `myna help` exit 0; `myna list --limit 2 --json` one object; switch off → the switch sentence on stderr, exit 1; `myna lst` exit 2; `HOME=$(mktemp -d) myna skill setup` writes the skill, exit 0; MCP `tools/list` shows the same four tools.
6. **Blast radius.** `chat.rs` calls `transcript`, `summary`, `lookup`, `parse_hms`: same text. `lib.rs` uses `agent_read::ON`. No non-test caller of the `#[cfg(test)]` wrappers. README line and one wiki entry in `10-ai-providers.md`; **AC37 may name more wiki entries than the diff adds.** No `Command::new`, Tauri command, `.svelte` or plist. New exit for meeting text, gated by `allowed()` in `run`; left-out lines excluded through `meeting::lines`.
7. **Not tested.** Nothing run. Real app launch with `-psn_*`; a CLI run while the app writes; FTS build time on a large library; agents loading `SKILL.md`; the symlink and truncated-write paths; `--json` and `--`-query edge cases; the wiki entry against the page format.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | **L1:** `--json` stripped anywhere, including inside a search query, and a query starting with `--` errors (fresh only). **L2:** a binary path containing `"` breaks the command written into `SKILL.md` (fresh only). **L3:** `myna -h` starts the app instead of printing help (fresh only; spec accepts `-…` as the app). |
| 4 Races & failure | **L4:** symlinked `SKILL.md` written through to its target (both; author cites AC30). **L5:** non-atomic skill write (both agree; re-run repairs). **L6:** FTS index rebuilt on every CLI run: cost on a large library (fresh only). **L7:** write errors to stdout/stderr dropped; exit code ignores a closed pipe (fresh only). |
| 5 Proof | agree; author ran the tests (534 pass), fresh ran nothing |
| 6 Blast radius | **L8:** AC37 may require more wiki entries than the one the diff adds (fresh only). |
| 7 Not tested | **L9:** real `main.rs` wiring and launch from Finder untested (both). **L10:** agents loading `SKILL.md` untested (both). **L11:** `--json` and `--`-query edge cases untested (fresh). |

## Charges

### C1: `myna search` rejects or alters a query that holds a `--` word, and `--json` is removed from the query
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/ability.rs:~236 (`cli`, `--json` filtered from every word), ~255-262 (`read_args`, every `--…` word is an option)
- evidence: by reading. `myna search skip --force` ends in `myna search has no option --force. Run: myna help`; `myna search the --json flag` silently searches `the flag`.
- experiment: `myna(dir, "search --force")` and `myna(dir, "search the --json flag")` against the fixture: expect exit 1 with "no option" for the first, and `--json` missing from the query for the second.
- precedent: P4 checked. AC19 pins the unknown-option error for `list --colour`; a fix for `search` changes an acceptance criterion.
- spec-change: yes

### C2: A relative `CLAUDE_CONFIG_DIR` makes `skill setup` write under the current directory
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/skill.rs:~21-24 (absolute-only guard on `home`, none on `claude`); src-tauri/src/ability.rs `terminal`
- evidence: by reading. With `CLAUDE_CONFIG_DIR=cfg` and a `cfg/` folder in the cwd, `./cfg/skills/myna/SKILL.md` is written. The code's comment says "Never a relative path" but applies it to `home` only.
- experiment: with a temp cwd holding `rel/`, run setup with `CLAUDE_CONFIG_DIR=rel`; check whether `rel/skills/myna/SKILL.md` appears.

### C3: The CLI rebuilds the in-memory search index on every `myna search`
- prosecutor: correctness
- class: quality
- where: src-tauri/src/ability.rs `cli` (`Index::new()?`), src-tauri/src/agent_read.rs:322 (`fresh`)
- evidence: none yet. `list`, `transcript` and `summary` pay almost nothing; every search pays the full build.
- experiment: a large fixture; time `myna search foo` against `myna list`. Charge only if a search takes more than about 2 s.

### C4: The AC1 and AC2 tests compare `LIST` with output built from `LIST`; nothing pins the MCP tools' descriptions, argument types or required lists against the schema before the job
- prosecutor: architecture
- class: quality
- where: src-tauri/src/mcp.rs tests `the_tools_and_the_commands_are_the_abilities_list`, `a_tool_and_its_command_take_the_same_arguments`; mcp.rs:49 `tools()`
- evidence: `tools()` is `LIST.iter().map(..)`, so the comparison is true by construction. Only the name literal in AC1 pins anything. AC31 and AC6 say the descriptions, argument names and `required` lists are unchanged.
- experiment: change `ID.kind` to "string" and edit one description; run `cargo test ability:: mcp::`. If both pass, the charge stands. Then check that a literal `tools/list` snapshot from `git show 1c78416:src-tauri/src/mcp.rs` fails on each.
- precedent: P4 checked: enforces AC31 and AC6.

### C5: Dispatch sits outside `LIST`, so a new ability is not "add to the list and both sides get it"
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/ability.rs:92 (`run`, `match tool`)
- evidence: a `LIST` entry with no match arm compiles, appears in `tools/list` and `myna help`, and answers "Myna has no tool called X". Only `the_list_has_four_abilities_and_no_setup_action` catches it.
- experiment: add a fifth `LIST` entry with no arm; run `cargo test`; check that the failure points at the missing arm.
- precedent: P4 checked.

### C6: `read_args` matches argument `kind` as a string and holds the messages of two specific abilities
- prosecutor: architecture
- class: quality
- where: src-tauri/src/ability.rs:240 (`read_args`), :271 (`value`)
- evidence: `kind` is a `&'static str` with `_ =>` fall-throughs. "Which meeting? Give its id." and "Search for some words." assume one integer and one string required argument. An unknown kind is treated as a string. `kind` should be an enum.
- experiment: none
- precedent: P4 checked: the AC19 sentences stay.

### C7: A search query that starts with `--`, or contains `--json`, is mangled, and no test covers it
- prosecutor: architecture
- class: quality
- where: src-tauri/src/ability.rs:205 (`cli`), :240 (`read_args`)
- evidence: `myna search the --json flag` searches for "the flag"; `myna search --foo` fails with "no option --foo". The MCP tool accepts these queries, which breaks AC3's "same answer".
- experiment: run both against the fixture; compare with `search_meetings` for the same query.
- precedent: P4 checked.
- spec-change: yes, only if the fix adds a `--` terminator

## Evidence, phase two (job head 4c4bd94, trial worktree; mutations reverted)

- C1 proved: `search skip --force` → exit 1, "myna search has no option --force. Run: myna help". `search the --json flag` → exit 0, JSON hits; `--json` taken as the flag, query "the flag".
- C2 proved: `skill::run` with cwd holding `rel/`, `claude = Some("rel")` → exit 0, wrote `rel/skills/myna/SKILL.md` relative to the cwd.
- C3 proved: 400 meetings × 300 lines (120k lines), debug build: `myna list` 178 ms; `myna search foo` 3.84 s and 3.80 s in fresh processes. Crosses 2 s.
- C4 proved: `ID.kind` → "string" plus two description edits leave both AC1/AC2 tests passing; description edits alone: 25 passed, 0 failed. Nothing pins descriptions, types or `required` as a schema.
- C5 proved: a fifth `LIST` entry with no arm compiles; 3 tests fail, all count or name checks; nothing points at the missing arm.
- C6 not run: no experiment asked.
- C7 proved: `search --foo` → exit 1 "no option --foo"; MCP `search_meetings` with "the --json flag" returns hits and with "--foo" returns "Nothing found"; CLI and MCP answer the same query differently.
- No new charges. Nothing left running.

## Rebuttals (defence witness; the author was not available)

- C1: Partial. AC19 (spec.md:78) pins `myna list --colour` naming `--colour`, and Q11(a) says every non-required argument is `--<name> <value>`, so rejecting unknown `--` words is specified. Nothing covers a `--` word inside a search query; `--json` is a global flag (spec.md:29). No rebuttal to the experiment. A fix needs a `--` terminator, a spec change.
- C2: No rebuttal. skill.rs:17 guards only `home` with `is_absolute()`; `claude` is used unguarded at skill.rs:22-26. AC21 says only "the value is given and that folder exists". The comment at skill.rs:16 states the intent.
- C3: Mitigation only. No latency criterion in the spec. One index per server process is the code path from before the job (mcp.rs:142 at 1c78416); the CLI is one process per command. No rebuttal to 3.8 s.
- C4: Mostly no rebuttal. AC1 and AC2 ask for tests of the list against each side; AC6 is [test], AC31 is [reading], so descriptions and types are checked by reading. The experiment stands.
- C5: Partial. spec.md:28 requires "a test fails when one side has an ability the other lacks"; 3 tests fail on a fifth entry, which meets the wording. No rebuttal that dispatch sits outside `LIST`.
- C6: No rebuttal.
- C7: Same as C1. AC8 pins "the words after `search` are one query" for plain words only. No rebuttal on the missing test.

## Rulings

From the judge, verbatim:

- C1: escalated — Phase two reproduced it. `search skip --force` exits 1 with "no option --force", and `search the --json flag` searches for "the flag". A fix has to define how a query word that starts with `--` is read. Q11(a) and AC19 make every `--` word an option, and `--json` is a global flag (spec.md:29), so this needs a spec change. blocking: no, until the user rules.
- C2: guilty — Phase two proved it: with `claude = Some("rel")` and a `rel/` folder in the cwd, setup wrote `rel/skills/myna/SKILL.md` relative to the cwd. skill.rs:17 checks `is_absolute()` only for `home`, though the comment says "Never a relative path". AC21 doesn't cover relative values, so a fix needs no spec change. next: treat a relative `CLAUDE_CONFIG_DIR` as Claude Code not found (AC26 line, nothing written) and add a test. blocking: yes
- C3: guilty — Phase two met the charge's own threshold: `search foo` took 3.84 s and 3.80 s, against 178 ms for `list`, on 120k lines. That was a debug build, and the spec has no latency criterion. next: build the index once and reuse it, or search the database directly for the CLI; time it on a release build. blocking: no (quality)
- C4: guilty — Phase two proved it: changing `ID.kind` to "string" and editing descriptions still passes both the AC1 and AC2 tests (25 passed, 0 failed). Nothing in the tests pins what AC31 and AC6 say stays unchanged. next: add a literal `tools/list` snapshot test taken from 1c78416's mcp.rs, so a change to a description, type or `required` list fails. blocking: no (quality)
- C5: guilty — Phase two proved it: a fifth `LIST` entry with no match arm compiles, and only count and name tests fail. The defence concedes that dispatch sits outside `LIST`. The wording of spec.md:28 is still met. next: move the handler into the `LIST` entry, or add a test that calls each entry's dispatch. blocking: no (architecture debt)
- C6: unproven — The charge rests on reading alone. It names no `CODE_STANDARDS.md` rule and shows no input that gives a wrong result, and phase two ran no experiment. next: name the rule the cited lines break, or show an argument `kind` that misbehaves with the string match. blocking: no (quality)
- C7: guilty — Same defect as C1, proved again by phase two: the CLI and MCP `search_meetings` answer "the --json flag" and "--foo" differently, and no test covers it. next: after the user rules on C1, add a test that compares CLI and MCP output for a query that holds a `--` word. blocking: no (quality; the fix follows C1's ruling)

C5 is debt inside this job's own new code (`ability.rs`), so it goes to the builder as a cheap fix rather than to the tracker. No precedent proposed.

## Retro

### R10: A test that pins an outside contract (an MCP schema, CLI output) compares against a literal, never against a value built from the same source as the code
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: a test that derives its expectation from the code under test passes by construction and pins nothing.
- from: C4
- decision: pending

C3 is a performance defect, not style: skipped. C7 follows C1's ruling: skipped.
