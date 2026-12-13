## Round 1

Gate passed. The 19 frozen tests pass, and 3 new helper tests were added. No frozen test changed.

### What changed

- `scripts/factory-state.mjs` (new): the shared helpers. It finds the main checkout, makes the 8 and 16 character hashes, reads the `state.md` frontmatter (`stage`, `waiting`, `prices`), appends a log line and writes a file through a temporary file and a rename. It drops `GIT_*` variables when it asks git for the main checkout. Without that, a hook test run by the pre-push gate, which sets `GIT_DIR`, could write into the real repository's `factory/state/`.
- `scripts/factory-claim.mjs`: the claim (AC1 to AC3, AC24, AC25), in the write order of design step 3 to 7.
- `.claude/hooks/factory-log.mjs` and `factory-log.sh`: the hook script and its wrapper (AC4 to AC17), as design *The hooks* says. Nothing runs after stdin is read except synchronous code, so the 3 s timer guards only a stdin that never closes. Claude Code's 10 s `timeout` covers the rest.
- `scripts/factory-prices.mjs`: the day's prices and the pin (AC18 to AC21). It prints one line: the pinned date, the kept table, or the failed call. An error it doesn't expect, such as a folder it can't write, prints one line and exits 1, with no stack trace.
- `.claude/settings.json`: `factory-log.sh` on `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop`, `timeout` 10. The `SessionStart` entry stays.
- `package.json`: `factory:claim` and `factory:prices`.
- `tests/factory-state.node-test.mjs` (new): the main checkout comes from the folder asked about even with `GIT_DIR` set (red with the guard removed), the frontmatter reader, and a failed write leaves no temporary file.
- `.claude/skills/factory/SKILL.md` (*Every step*: *Claim*, going on after an exit 1, and *State* keeps the `prices` line), `stages/1-intake.md` (step 5: claim, then prices), `format.md` (*Ids* rows, the `prices` field and its shape, `## Job log`), `.claude/factory/config.md` (`## Prices`): AC22, AC26.
- `docs/wiki/factory/overview.md`, `pack.md`, `stages.md`, `GLOSSARY.md` (`## Factory`: job log, claim, owner wait, event, and a note on **Step**), `docs/adr/0006-factory-numbers-from-hooks-and-transcripts.md`: AC23.
- `README.md` is unchanged: the job log is dev tooling, not a feature of the app.

### Gate

- app builds: pass (177 s)
- Rust tests: pass (144 s)
- clippy: pass (157 s). The diff changes no Rust file, so its warnings are those of `main`.
- frontend types: pass (6 s)
- unit tests: pass (31 s)
- extension tests: pass (1 s)
- UI tests: pass (110 s)

Unit tests before: 88, of which the 19 frozen tests failed (their scripts were stubs). After: 91, all pass. Rust 753 passed, 13 ignored; extension 30; UI 497, all unchanged. The pass is recorded for tree `404390e0`.

<details><summary>Last lines of each check</summary>

```
app builds:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 50s
       Built application at: src-tauri/target/debug/myna
app builds: pass (177s)

Rust tests:
test result: ok. 753 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 23.88s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (144s)

clippy:
warning: `myna` (lib) generated 9 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 36s
clippy: pass (157s)

frontend types:
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)

unit tests:
ℹ tests 91
ℹ pass 91
ℹ fail 0
unit tests: pass (31s)

extension tests:
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (1s)

UI tests:
  497 passed (1.8m)
UI tests: pass (110s)
gate passed
the pass is recorded for tree 404390e0
```

</details>

### Left running

None.
