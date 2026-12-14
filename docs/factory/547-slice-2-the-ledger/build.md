# Rounds

## Round 1

The gate passes, and the 19 frozen tests pass. The allow rule of AC22 in `.claude/settings.json` was added after the round, on the owner's approval (see *Not done* below).

### What changed

- `scripts/factory-ledger.mjs`: replaces the stub with the whole script. It finds the job, reads the stage minutes from the trailers, does one walk of the log for owner wait, machine time and `unknown`, computes tokens and cost at the pinned prices, reads the pack counts and the size, and writes the file. The write uses its own `writeFileSync` to `factory/state/<id>/ledger.md.tmp-<pid>`, then `renameSync` into the pack, and removes only that file when either call fails (builder note; `writeAtomic` is not used). The commits come from one `git log -z --name-only` call, so a long branch needs no `diff-tree` call per commit (AC20).
- `package.json`: `"factory:ledger": "node scripts/factory-ledger.mjs"`.
- `tests/factory-ledger-edges.node-test.mjs`: two more tests. A renamed file counts once in the size, so the script passes `-M` and does not depend on the user's `diff.renames` setting. A merge of `main` into the job branch changes no path of its own, so it does not mark `stage_minutes` partial.
- `.claude/skills/factory/formats/ledger.md`: new. It gives the keys, units, `partial`, the body's tables, the stale rule (applied to the PR's commits, not to `main`) and the add-only rule.
- `.claude/skills/factory/format.md`: a `ledger.md` row in *Pack*. *A failed hook* now separates a loss the log shows from a loss it can't show.
- `.claude/skills/factory/SKILL.md`: *Commit and push* now gives every commit the trailer `Factory-Stage: <stage>`, the freeze commit included. *Abandoning* now says an abandoned job gets no ledger.
- `.claude/skills/factory/stages/7-merge.md`: the ledger step between 7.1 and 7.2. 7.2 merges with `--match-head-commit <sha>` after a pushed ledger commit. Before each retry it checks `state`, and before the second try it waits up to about 10 s for `headRefOid` (builder note). The steps keep their numbers.
- `docs/wiki/factory/overview.md`, `pack.md`, `stages.md`: the entries `context.md` lists.
- `GLOSSARY.md`: ledger, step commit, machine time and partial are new. Owner wait now ends with a message the owner typed, a claim or an owner's `!` command. Partial reads "may not all be recorded" (builder note).
- `docs/adr/0007-factory-ledger-committed-at-the-merge.md`: new ADR, number 0007 (builder note).
- The branch merged `origin/main` (1b84a59b) before any edit, as the foreman asked.

### Not done

- **Added after the round:** the owner approved the allow rule on 2026-12-14, and the foreman committed it.
- **AC22's allow rule `Bash(git push --force-with-lease origin factory/:*)` in `.claude/settings.json`.** The Claude Code auto mode classifier refused the commit that added it. A builder may not change its own permission settings, so I took the line out again. The owner has to add the line to the `allow` list by hand. Until then, the ledger step's push asks for permission.

### Notes

- AC9's last clause, as the frozen test checks it, passes for seeds 1 to 12. One case is still open: when the only `agent-start` of a subagent is lost, the run lasts past the end of the foreman's turn, and the owner then types a message before the run's `agent-stop`. Owner wait then counts time that the full log puts in the run. The design gives the lost start's `agent-stop` no effect on time before it, and the random logs never make this case, so the script follows the design.
- `stage_minutes` is marked partial for a commit with no trailer only when that commit changes at least one path, every path is in the pack, and the commit is not the oldest. So a merge commit with no paths does not mark it.

### Gate

- app builds: pass (164 s)
- Rust tests: pass (131 s)
- clippy: pass (121 s), with no warning beyond those on `main`
- frontend types: pass (5 s)
- unit tests: pass (64 s)
- extension tests: pass (0 s)
- UI tests: pass (95 s). The diff touches `tests/`.

Tests before: 1429 passing and 19 failing (the frozen tests against the stub). Rust 808, unit 91 of 110, extension 30, UI 500. Tests after: 1450 passing, 0 failing. Rust 808, unit 112, extension 30, UI 500.

<details><summary>Last lines of each check</summary>

```
app builds:
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 39s
       Built application at: src-tauri/target/debug/myna
app builds: pass (164s)

Rust tests:
test result: ok. 808 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out; finished in 39.58s
   Doc-tests myna_lib
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (131s)

clippy:
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 59s
clippy: pass (121s)

frontend types:
COMPLETED 303 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)

unit tests:
ℹ tests 112
ℹ pass 112
ℹ fail 0
unit tests: pass (64s)

extension tests:
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (0s)

UI tests:
  500 passed (1.6m)
UI tests: pass (95s)
gate passed
```

</details>

### Left running

None.
