# Build

## Round 1

### What changed

- `factory/dashboard/server.mjs`: `readConfig(root, localRoot)` takes each key from `localRoot`'s `.claude/factory/config.local.md` first, then `config.md`, then the built-in default. With one argument it reads no local config. `start` passes `root` (the main checkout) as the second argument.
- `factory/dashboard/server.test.mjs`: six new tests, named by AC (AC3, AC4, AC5, AC6, AC24, AC7). The tests already on `main` are unchanged (AC8).
- `.gitignore`: ignores `.claude/factory/config.local.md` (AC1).
- `.claude/factory/config.md`: the *Models* section gives the order of the four sources, the pin and when a pin applies; a new `## Local overrides` section holds the file, its format, the merge rules, when it is read and the `gate rows from config.local.md` line. No key, row or value changed (AC12).
- `.claude/skills/factory/SKILL.md`: *Read first* names the local config and the merged config; steps 1.4 and 3 give the router the local config's path and start it on the merged `router` model; step 4 gives the builder the path; step 6.2 carries the gate rows line; step 7.3 runs the merged gate and puts the line in the `needs-triage` issue; *Usage* covers a changed `otlp_port`.
- `.claude/agents/factory-router.md`: pinned stages. `.claude/agents/factory-builder.md`: the merged gate and the gate rows line.
- `AGENTS.md`: one line in *Factory*; the local config is in the *Worktrees* not-copied list. `docs/adr/0004-software-factory.md`: the *Models per stage* line gives the new order.
- `README.md` and `scripts/worktree-setup.sh` are unchanged (spec Behaviour 17, AC2).

### Oath (author witness)

1. **Architecture:** One code path changed. `start` in `factory/dashboard/server.mjs` used to call `readConfig` on its own checkout's `config.md`; now it also passes `root` (the main checkout from `git worktree list`, or the test's temp folder), and `readConfig` looks up each of its four keys (`port`, `otlp_port`, `tracker`, `stall_minutes`) in `config.local.md` there first. `cfg` then feeds the ports and `loadJobs`' stall time as before. The rest is markdown that agents read: the merge rules live once, in `config.md` *Local overrides*, and `SKILL.md`, `factory-router.md` and `factory-builder.md` point to them. State: the local config is a hand-written file in the main checkout, read on each run; nothing writes it.
2. **Why this approach:** Running the same `^key:` regex over the local text first is the smallest change, and it gives the "a key replaces the whole value" rule for free. Parsing both files into a structure was rejected: the server reads four scalar keys only, and tables are read by agents, not code. A second argument, instead of reading the first root's local config, is what Q16 asked for, so the repo-port test on `main` keeps passing on a machine with a local `port`.
3. **Assumptions:** (a) A person writes keys as `key: value` at the start of a line, as `config.md` does; an indented key is not read, the same as in `config.md` today. (b) `mainRoot()` is the main checkout; if `git worktree list` changed its first-line format, the local config would be read from the wrong folder, as job state already would be. (c) A local value the server can't use (`port: abc`) gives `NaN`, as the same value in `config.md` does today; the spec puts checking out of scope.
4. **Races & failure:** `readConfig` reads the file once at `start`; an edit while the dashboard runs takes effect on restart (spec Behaviour 5). A missing local file reads as empty (the existing `read` helper checks `existsSync`), so it can't throw; a file removed between the check and the read would throw at start, as a missing `config.md` already does. No app data is touched, so no older Myna build is affected; an older factory ignores `config.local.md`.
5. **Proof:** `pnpm --dir factory/dashboard test`: 80 pass, 0 fail (74 before). `git check-ignore -q .claude/factory/config.local.md` exits 0 and `git ls-files .claude/factory/` lists only `config.md` (AC1). `git diff --quiet main -- scripts/worktree-setup.sh` exits 0 and `grep -c config.local scripts/worktree-setup.sh` prints 0 (AC2). `git diff main -- .claude/factory/config.md | grep '^-'` shows only two prose lines removed (AC12). `grep -rn push_main` over the AC20 files finds nothing; `git diff --name-only main` lists only the AC20 files.
6. **Blast radius:** `readConfig` is called by `start` and by tests (including `backlog(root, readConfig(root).tracker)` at the end of `server.test.mjs`); one-argument calls behave as before. The markdown changes steer the foreman, router and builder on the next job: a machine with no local config sees no change in behaviour.
7. **Not tested:** The agent-facing rules (router pins, the builder's merged gate, the foreman's gate rows line and step 7.3 issue line) have no automated test; they are checked by reading (AC9-AC23, AC25). No local config exists on this machine, so this round's gate came wholly from `config.md` and the gate rows line is absent.

### Gate

The gate came from `config.md` alone: the main checkout has no `config.local.md`, so no gate rows line.

- app builds: pass, 173 s
- Rust tests: **fail**, 106 s. The test binary aborts before any test runs: `dyld: Library not loaded: @rpath/libswift_Concurrency.dylib`. This round changes no Rust code, so the same source on `main` builds the same binary. The cause is the build toolchain on this machine: test binaries in the main checkout built on Dec 1 link `/usr/lib/swift/libswift_Concurrency.dylib` by absolute path, while today's link `@rpath/libswift_Concurrency.dylib` with no `LC_RPATH` entry (`otool -L`, `otool -l`). The gate stopped here.
- UI tests: skipped by the gate's own rule (the diff touches neither `src/` nor `tests/`).

Not part of the gate, run after the failure to show the rest of it (diagnostic only):

- clippy: pass, 118 s (no Rust changed, so no new warnings)
- frontend types: pass, 6 s (0 errors, 0 warnings)
- unit tests: pass, 4 s (24 pass)
- extension tests: pass, 0 s (30 pass)
- Rust tests with `/usr/lib/swift` added to the rpath (`RUSTFLAGS` link arg, separate target folder, deleted after): pass, 215 s, 447 passed, 0 failed, 10 ignored
- dashboard tests (`pnpm --dir factory/dashboard test`, which the spec asks for besides the gate): pass, 80 pass, 0 fail

Test counts: dashboard 74 -> 80. Rust 447 (diagnostic run), unit 24, extension 30, all unchanged by this job.

<details><summary>Rust tests, last lines</summary>

```
warning: `myna` (lib test) generated 1 warning
warning: `myna` (lib) generated 1 warning
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1m 43s
     Running unittests src/lib.rs (src-tauri/target/debug/deps/myna_lib-563f4ca25c4b720a)
dyld[9744]: Library not loaded: @rpath/libswift_Concurrency.dylib
  Referenced from: <7D499AFD-8BD0-3FD3-8A3F-46AB2E7CF5F5> src-tauri/target/debug/deps/myna_lib-563f4ca25c4b720a
  Reason: tried: 'src-tauri/target/debug/build/whisper-rs-sys-…/out/build/libswift_Concurrency.dylib' (no such file), … (every build folder, the rustup toolchain, ~/lib, /usr/local/lib), '/usr/lib/libswift_Concurrency.dylib' (no such file, not in dyld cache)
error: test failed, to rerun pass `--lib`

Caused by:
  process didn't exit successfully: `src-tauri/target/debug/deps/myna_lib-563f4ca25c4b720a` (signal: 6, SIGABRT: process abort signal)
```
</details>

<details><summary>app builds, last lines</summary>

```
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 48s
       Built application at: src-tauri/target/debug/myna
```
</details>

<details><summary>Diagnostic checks, last lines</summary>

```
clippy:          warning: `myna` (lib test) generated 13 warnings (9 duplicates)
                     Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 58s
frontend types:  COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
unit tests:      ℹ tests 24  ℹ pass 24  ℹ fail 0
extension tests: ℹ tests 30  ℹ pass 30  ℹ fail 0
Rust (rpath):    test result: ok. 447 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 11.23s
dashboard:       ℹ tests 80  ℹ pass 80  ℹ fail 0
```
</details>

### Left running

Nothing. The gate runs and the diagnostic runs have exited.

## Round 2

### What changed

- No code changed. The one blocking charge was environmental: the Rust test binary had no `LC_RPATH` entry for the Swift runtime. The user ruled (Q26) to fix it on `main`, done in b99e425 (`src-tauri/build.rs`).
- The branch is rebased on `origin/main` (b99e425). The rebase was clean, with no conflicts.

### Oath (author witness)

1. **Architecture:** Unchanged from Round 1. This round adds no change of its own; the branch now sits on b99e425, whose `src-tauri/build.rs` adds the Swift runtime to the test binary's rpath.
2. **Why this approach:** The user chose it (Q26): fix the toolchain problem once on `main` instead of in this job's diff. Changing no code here keeps the diff to what the spec asks for.
3. **Assumptions:** That b99e425 is all the Rust test fix needs on this machine. The gate run below shows it is. Another machine with a different Xcode may still differ. Don't know.
4. **Races & failure:** Unchanged from Round 1.
5. **Proof:** The gate below, from the worktree: all six checks pass, and Rust shows `test result: ok. 447 passed; 0 failed; 10 ignored`. `pnpm --dir factory/dashboard test` (not a gate row) shows 80 pass, 0 fail.
6. **Blast radius:** Unchanged from Round 1. The rebase brings in `main`'s commits up to b99e425; none touch this job's files.
7. **Not tested:** As in Round 1: the agent-facing rules have no automated test. No `config.local.md` exists on this machine, so the gate again came wholly from `config.md`.

### Gate

The gate came from the main checkout's `config.md` alone (no `config.local.md`, so no gate rows line).

- app builds: pass, 83 s
- Rust tests: pass, 87 s (447 passed, 0 failed, 10 ignored)
- clippy: pass, 17 s (lib 10 warnings, lib test 13, the same as Round 1 and `main`; no Rust changed)
- frontend types: pass, 5 s (0 errors, 0 warnings)
- unit tests: pass, 3 s (24 pass)
- extension tests: pass, 1 s (30 pass)
- UI tests: skipped by the gate's own rule (the diff touches neither `src/` nor `tests/`)

Test counts, before and after: Rust 447 -> 447 (Round 1 could only count them in a diagnostic run), unit 24 -> 24, extension 30 -> 30, dashboard 80 -> 80.

<details><summary>app builds, last lines</summary>

```
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 18s
       Built application at: src-tauri/target/debug/myna
```
</details>

<details><summary>Rust tests, last lines</summary>

```
whisper_init_with_params_no_state: backends   = 3
whisper_model_load: loading model
whisper_model_load: invalid model data (bad magic)
whisper_init_with_params_no_state: failed to load model
test models::tests::a_path_that_loads_is_added_in_place_and_one_that_doesnt_isnt ... ok

test result: ok. 447 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 9.06s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```
</details>

<details><summary>clippy, last lines</summary>

```

warning: returning the result of a `let` binding from a block
    --> src/lib.rs:1101:9
     |
1100 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1101 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1100 ~         
1101 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.93s
```
</details>

<details><summary>frontend types, last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
START ""
COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```
</details>

<details><summary>unit tests, last lines</summary>

```
✔ an unchanged line has nothing marked, and words only taken out don't show (0.090209ms)
✔ a word cleanup added is marked with nothing heard (0.077041ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.161959ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.069584ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.171791ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.090875ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (818.289834ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (277.566583ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (545.709ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (734.15975ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (720.403959ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (393.219ms)
ℹ tests 24
ℹ suites 0
ℹ pass 24
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 3642.29625
```
</details>

<details><summary>extension tests, last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.158666ms)
✔ the constants are the fixture's (1.265833ms)
✔ every message matches the fixture (0.3345ms)
✔ what the add-on doesn't understand is ignored (0.079042ms)
✔ frames match the fixture (0.111125ms)
✔ the bundled file is valid (1.046083ms)
✔ a good remote file is taken, and a numeric version is allowed (0.173416ms)
✔ anything off is refused (0.359333ms)
✔ a selector the page can't compile is refused when the caller can check (0.056625ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.219167ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.12325ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.91725ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 214.712959
```
</details>

### Left running

Nothing. The gate runs have all exited.

## Round 3

Fixes the two charges trial 2 escalated and the user ruled as spec changes (Q27, Q28). Only markdown that agents read changed.

### What changed

- `.claude/skills/factory/SKILL.md` step 6.2: the PR body's `gate rows from config.local.md: <checks>` line now comes from the foreman's own gate run in step 6.1, not from `build.md` (C3, AC23). The PR body also carries `config.local.md overrides: <keys>` for each of `auto_merge`, `merge` and `max_rounds` that came from the local config, keys only, absent when none did (C1, AC26).
- `.claude/skills/factory/SKILL.md` step 7.1: when that run's set of checks from local *Gate* rows differs from the one the PR body names, the foreman adds the run's line to the PR as a comment (`gh pr comment`) before merging (C3, AC23). When the set has become empty, the comment reads `gate rows from config.local.md: none`, so the PR doesn't go on naming a local check that no longer ran. The spec says the line is absent when no check came from a local row; that sentence is about `build.md` and the PR body, and a comment saying "none" is the only way to correct one that named checks.
- `.claude/factory/config.md` *Local overrides*: the gate-line bullet says where the PR body's line comes from and when a comment is added; a new bullet, *Saying that a local key changed merging*, describes the `config.local.md overrides: <keys>` line (AC26).

### Oath (author witness)

1. **Architecture:** no code changed. The foreman (`SKILL.md`) reads `config.md` plus the main checkout's `config.local.md` before each gate run. Before: the PR body copied the gate-rows line from `build.md`. After: it builds the line from its own 6.1 run, adds a `config.local.md overrides:` line from which merge keys the local config set, and in 7.1 comments on the PR when its run's set of local checks differs.
2. **Why this approach:** the trial's own `next` for each charge, as the user ruled. Alternatives: re-running the builder to refresh `build.md` (more work, still stale by 7.1), or editing the PR body in 7.1 instead of commenting (the spec says a comment, and a comment keeps the history).
3. **Assumptions:** the foreman knows which merged keys and gate rows came from the local file because it does the merge itself (`config.md`, *How it merges*). If it merges silently without tracking origin, the lines would be missing; the skill text names them as required in the PR body, which the trial reads.
4. **Races & failure:** the local config can change between 6.1 and 7.1, which is the case the 7.1 comment covers. A change after 7.1's run and before the merge is not caught; that window is one command. No stored Myna data is touched, so older builds are unaffected.
5. **Proof:** `grep -n "config.local.md overrides" .claude/skills/factory/SKILL.md .claude/factory/config.md` shows the line in step 6.2 and in *Local overrides*. `grep -n "own gate run in step 6.1" .claude/skills/factory/SKILL.md` shows step 6.2; `grep -n "gh pr comment" .claude/skills/factory/SKILL.md` shows step 7.1. `pnpm --dir factory/dashboard test`: 80 pass, 0 fail.
6. **Blast radius:** only the foreman reads steps 6.2 and 7.1. `config.md`'s keys and rows are unchanged, so the dashboard server and the router read it as before.
7. **Not tested:** a real factory run through steps 6 and 7 with a local config that sets `auto_merge` or a gate row. That needs a PR and a local config in the main checkout, which this job must not write (Q15).

### Gate

Gate skipped: no code changed. This round changed only markdown (`SKILL.md`, `config.md`, this pack). As a spot check, the dashboard tests, which round 2 added and which read `config.md`, were run once:

- dashboard tests (`pnpm --dir factory/dashboard test`): pass, 1s. Tests 80 -> 80.

<details><summary>dashboard tests, last lines</summary>

```
ℹ tests 80
ℹ suites 0
ℹ pass 80
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 864.183042
```
</details>

### Left running

Nothing.
