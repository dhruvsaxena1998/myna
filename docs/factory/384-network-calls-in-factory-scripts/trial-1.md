# Trial 1: job #384, network calls in factory scripts

## Tier

**Low.** The diff touches `.claude/agents/factory-builder.md`, `.claude/agents/factory-enrich.md` and the pack. These are agent definitions and docs: no row of `risk.md` above *Low* matches. No `.svelte`, `src/routes/` or `extension/` file, so no ui or ux.

Panel: architecture, security (general list only: neither *Agent sandbox* nor *Permissions & signing* matched), evidence. No precedent's `paths` match the diff.

## Author testimony

The builder's oath in `build.md`, Round 1.

## Fresh witness

1. **Architecture:** two prompt files changed, no runtime flow. Enrich gains check 7 (timeout 60 s, ≤3 retries at 2/4/8 s, skip-done re-run, write calls check whether the earlier attempt landed, every run under `caffeinate -i`, other numbers only with a reason, no-script specs pass). The builder gains a block applying the same, with an exit rule, self-`caffeinate`, and a perl SIGTERM wrapper since macOS has no `timeout`.
2. **Why:** a shared library was dropped by #382; a harness and the foreman's own calls are out of scope. The script wraps itself because the foreman, not the builder, runs it.
3. **Assumptions:** `caffeinate` and `perl` exist. `gh` ignores SIGALRM (not verified by the witness). The wrapper kills only the direct child; grandchildren could survive. The numbers are guesses from #258. Agents follow prose, and nothing enforces it. Self-wrapping needs a loop guard, which the text doesn't give. "Find out whether the earlier attempt landed" gives no method for `gh issue create`.
4. **Races & failure:** a child that ignores TERM would hang `waitpid` (no KILL escalation). A write that times out may have landed; the idempotence rule covers it. Exit codes 124, 128+sig and 127. No Myna data touched.
5. **Proof:** ran the wrapper: `1 sleep 5` gives 124 at the deadline, `exit 3` gives 3, a missing command gives 127, `true` gives 0. Only the two agent files change outside the pack (AC8). AC1–AC8 map to text.
6. **Blast radius:** every future /factory job's enrich and builder. A no-network spec passes unchanged.
7. **Not tested:** agents on a real network-script spec; real `gh` under the wrapper (grandchildren); the self-caffeinate guard; write-then-timeout idempotence.

## Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | **L1:** self-`caffeinate` needs a re-exec guard; the builder text says "when it isn't already running under it" but gives no way to tell. **L2:** no method for checking whether a write landed. **L3:** the wrapper kills only the direct child. |
| 4 | **L4:** no KILL escalation if the child ignores TERM. |
| 5 | agree (both ran the wrapper; the author ran it on real `gh`) |
| 6 | agree |
| 7 | **L5:** agents following the text on a real job is unverified (both witnesses). |

## Acceptance matrix

`verify.md`: 8/8 proved.

## Charges

Security: no charges (prose only; the wrapper's `exec @ARGV` is list form, no shell).

### C1: The self-caffeinate rule gives no way to tell "already running under caffeinate", so a builder will write a re-exec loop or skip the check
- prosecutor: architecture
- class: quality
- where: .claude/agents/factory-builder.md (the `caffeinate -i` bullet)
- evidence: see C10
- experiment: done, see C10

### C2: The wrapper can hang forever on a child that ignores TERM, and orphans grandchildren
- prosecutor: architecture
- class: quality
- where: .claude/agents/factory-builder.md (perl one-liner)
- evidence: see C11
- experiment: done, see C11

### C3: "Find out whether the earlier attempt landed" names no method, so the idempotence rule is only a wish
- prosecutor: architecture
- class: quality
- where: .claude/agents/factory-builder.md:22; .claude/agents/factory-enrich.md:24
- evidence: see C12
- experiment: done, see C12

### C4: The same defaults are written out in two agent files and can drift
- prosecutor: architecture
- class: architecture-debt
- where: .claude/agents/factory-enrich.md check 7; .claude/agents/factory-builder.md network-calls block
- evidence: 60 s, 3 retries, 2/4/8 s, skip-done and caffeinate stated in both files
- experiment: none
- spec-change: yes (moving the defaults to config.md changes where the ACs say the numbers live)

### C10: The self-caffeinate rule, applied literally, loops forever; no guard is given and none can be detected without one
- prosecutor: evidence
- class: correctness
- where: .claude/agents/factory-builder.md:24
- evidence: `echo run $$ >> out.txt; exec caffeinate -i "$0" "$@"` ran 6 times on the same pid until a test cap stopped it. caffeinate execs the command, so the process tree shows no caffeinate to detect. Guarded form `[ -z "$X" ] && { X=1; export X; exec caffeinate -i "$0" "$@"; }` ran once under caffeinate; the env var survives.
- experiment: none

### C11: The wrapper hangs past its deadline on a child that ignores TERM, and leaves grandchildren running
- prosecutor: evidence
- class: correctness
- where: .claude/agents/factory-builder.md:25-31
- evidence: wrapper as written, 1 s deadline, on `sh -c 'trap "" TERM; sleep 30'`: still blocked at 10 s (killed by the test cap, rc 137), orphans left. On `sh -c 'sleep 30 & wait'`: rc 124 at 1 s, orphaned `sleep 30` (ppid 1). Variant with `setpgrp` in the child, TERM to the group, 2 s grace, then KILL: rc 124 in 3 s with no orphans on both; `exit 3` gives 3, `true` gives 0.
- experiment: none

### C12: The "did the earlier attempt land" rule names no mechanism, so enrich can't tell a real idempotency key from a hopeful sentence
- prosecutor: evidence
- class: quality
- where: .claude/agents/factory-builder.md:22; .claude/agents/factory-enrich.md:24
- evidence: grep for marker, search, list in both files: none in this context.
- experiment: none

Leads: L1 → C1, C10. L2 → C3, C12. L3, L4 → C2, C11. L5: no charge, only a real job can show agents follow the text.

## Rebuttal

The author witness is `build.md`. Its oath offers no evidence against C1–C4 or C10–C12 (it tested the wrapper only on a child that stops on TERM). No rebuttal for any charge.

## Rulings

- **C1: guilty (quality).** factory-builder.md:24 says "when it isn't already running under it" and gives no way to tell; C10's run shows caffeinate execs the command, so there's no caffeinate in the process tree to look for. Next: add an env-var guard to the rule, the same fix as C10.
- **C10: guilty (correctness).** The naive `exec caffeinate -i "$0" "$@"` ran 6 times before the test cap stopped it; with the env-var guard it ran once. Line 24 leaves the builder with a rule it can't check. Next: add the guarded snippet to line 24; AC7's wording still holds.
- **C2: escalated (quality), spec-change: yes.** Duplicates C11; same decision.
- **C11: escalated (correctness), spec-change: yes.** Reproduced with the wrapper exactly as written at lines 25-31: blocked at 10 s on a child that ignores TERM; an orphaned `sleep` with `sleep 30 & wait`. The setpgrp, group TERM, 2 s grace, KILL variant returned 124 in 3 s with no orphans. AC6 requires that exact perl string, so the fix changes an acceptance criterion: for the user.
- **C3: guilty (quality).** builder:22 and enrich:24 name no way to find out whether the earlier attempt landed; grep finds no marker, search or list. Next: one line naming the method (look up a marker the script writes into the title or body, list or search before creating again). Adds detail without changing AC3.
- **C12: guilty (quality).** Duplicates C3; same evidence, same fix.
- **C4: escalated (architecture-debt), spec-change: yes.** The defaults are in both files (builder:21, enrich:20-21), but the spec puts them there on purpose ("a rule in two agent files… no shared library"), and AC2 and AC5 need them. The judge recommends keeping the duplication: moving them to config.md would contradict AC2, AC5 and AC8.

**Blocking:** C10. C11 would block too, but is escalated because its fix changes AC6.

## User rulings on escalations

- **C11, C2:** the fix is taken. AC6 now names the process-group wrapper (questions.md Q7). C11 blocks.
- **C4:** rejected. The defaults stay in both files (questions.md Q8).

## Verdict

Tier low. Blocking: C10, C11 (correctness). Quality, cheap, fixed in round 2: C1, C2, C3, C12. Architecture debt: none filed (C4 rejected by the user). Precedents: none proposed.
