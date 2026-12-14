# Build

## Round 1

### What changed

- `scripts/factory-ledgers.mjs`: replaces the stub with `pnpm factory:ledgers [--csv <file>]`, as `design.md` says: it reads each ledger strictly, leaves out a ledger that fails a check with one fixed line, prints the job table (with Total, Median, `*` and the footnote) and the stage table, and writes the CSV through `writeAtomic`. Rounding works in whole tenths, cents and ones, half up on the decimal value. One leading `--` is skipped, and EPIPE on stdout exits 0 quietly (spec review notes). The exit code is set with `process.exitCode`, not `process.exit`, so piped stdout drains on macOS.
- `package.json`: `"factory:ledgers": "node scripts/factory-ledgers.mjs"`, after `factory:ledger` (AC12).
- `docs/wiki/factory/overview.md`: a line under *How it works today* and a decision under *Decisions* (AC12, `context.md` *Wiki pages*).
- Probes: A5 holds. `pnpm factory:ledgers` in the worktree prints one row for 547 (`21.6`, `17.9*`, `3.7*`, `0.0`, `$56.16*`) and leaves out no ledger. A8 holds too: `pnpm factory:ledgers --csv out.csv` typed in `docs/` wrote `docs/out.csv` and no `out.csv` at the root (the file was deleted afterwards).

### Gate

- app builds: pass (159 s)
- Rust tests: pass (131 s), 808 passed, 13 ignored
- clippy: pass (122 s). No Rust changed, so the warnings are the ones `main` has.
- frontend types: pass (5 s), 0 errors, 0 warnings
- unit tests: pass (66 s)
- extension tests: pass (0 s), 30 passed
- UI tests: pass (93 s), 500 passed
- Test counts: unit tests 112 of 124 passed before (the 12 frozen tests were red against the stub), 124 of 124 after. The Rust, extension and UI counts are unchanged.

<details><summary>Last lines of each check</summary>

```
gate: app builds: pnpm tauri build --debug --no-bundle
   Compiling rubato v5.1.0
   Compiling objc2-av-foundation v0.3.2
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 33s
       Built application at: src-tauri/target/debug/myna
app builds: pass (159s)

gate: Rust tests: cargo test --manifest-path src-tauri/Cargo.toml
test result: ok. 808 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 40.56s
     Running unittests src/main.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (131s)

gate: clippy: cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
warning: `myna` (lib) generated 9 warnings
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 02s
clippy: pass (122s)

gate: frontend types: pnpm check
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)

gate: unit tests: pnpm test:unit
ℹ tests 124
ℹ pass 124
ℹ fail 0
unit tests: pass (66s)

gate: extension tests: pnpm test:extension
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (0s)

gate: UI tests: pnpm test:ui
  500 passed (1.5m)
UI tests: pass (93s)
gate passed
```

</details>

### Left running

None.
