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
