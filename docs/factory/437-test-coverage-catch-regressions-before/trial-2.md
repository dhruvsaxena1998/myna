---
tier: high
blocking: [C50, C52, C53]
charges:
  C2: cured
  C3: cured
  C4: cured
  C5: cured
  C10: cured
  C11: cured
  C12: cured
  C13: cured
  C30: cured
  C32: cured
  C33: cured
  C34: cured
  C40: cured
  C41: guilty
  C50: guilty
  C51: guilty
  C52: unproven
  C53: guilty
---
## Verdict

High tier. Blocking: C50, C52, C53. All 13 trial-1 charges are cured.

- C50 (correctness, guilty): an app call with a variable command name and a literal arguments object gets no argument check.
- C52 (quality, unproven, blocks at high tier): the wrapper sets its signal handlers after `fork`, and `stop` never cancels the alarm.
- C53 (security, reclassified, guilty): `install-hook.sh` says "installed" when another `core.hooksPath` makes git skip the hook; goes to the user (guilty security at high tier).

## Tier

High, unchanged from trial 1. Retrial of the round 2 diff (`811f9fa..34e8b06`) on C2, C3, C4, C10, C11, C40 (blocking) and C5, C12, C13, C30, C32, C33, C34 (quality).

## Testimony

Author: `build.md` Round 2. No fresh witness in a retrial (trial skill, step 8 reruns steps 4 to 7).

## Charges from trial 1

Evidence (opus) reran each trial-1 experiment against the new code in `myna.trial-437` at `ed0e85c`; the security and correctness prosecutor (opus) read the diff. Both found every charge fixed.

| Charge | Result | Proof |
|---|---|---|
| C2 | fixed | Temp repo: `git mv src/app.ts docs/app.ts` pushed to `main` ran the gate, `push refused`. Removing `--no-renames` turns the test red. |
| C3 | fixed | A commit during a `sleep 2` check: "the pass is not recorded: a commit changed the tree while the checks ran", no record. |
| C4 | fixed for helpers | Renaming `folder_rename`'s `name` to `label`: `pnpm test:unit` fails, `src/lib/Meetings.svelte: act("folder_rename") passes name…`. Gap left: C50. |
| C5 | fixed | Column renamed, `apple.rs`, `voz.rs`, `who.rs` in Medium. Note misplaced: C41. |
| C10 | fixed | Real `pnpm test:ui` with a 0.3 min deadline: stopped at the deadline, port 1430 free, no vite or playwright left. |
| C11 | fixed | INT, TERM, HUP to the real gate during `sleep 307`: nothing left running. |
| C12 | fixed | The ruling's method-form probe reports "fake meeting_renamed is not a command". |
| C13 | fixed | Pointing `get_summary` at the transcript reader fails the new test. |
| C30 | fixed | Sentence under config.md's *Gate* table. |
| C32 | fixed | "step 4 (Build)" at 6.1 and 7.1. |
| C33 | fixed | A new method-form fake and an `invoke("meeting_rename", args)` each fail AC33. |
| C34 | fixed | Importing `test` from `@playwright/test` fails the walk. |
| C40 | fixed | Temp repo after `install-hook.sh`: branch `evil`'s `post-checkout` and changed `pre-push` did not run on checkout or push; main's hook refused the push. `core.hooksPath` unset. |

Tests: `node --test tests/*.node-test.mjs` 55 pass; `cargo test mcp::` 9 pass. The shared repo's `.git/config` and `.git/hooks` were left untouched.

## New charges

### C41: the note explaining nyc's "Uncovered lines" sits under the Unit tests heading, not under the UI table it describes
- prosecutor: evidence
- class: quality
- where: docs/wiki/testing/coverage.md:159-165
- evidence: the UI column (line 85) is "Uncovered lines (nyc)"; the note is at line 161 under `## Unit tests`, above the unit table whose column is "Lines not run".
- experiment: none

### C50: an app call with a variable command name and literal argument keys gets no argument check
- prosecutor: correctness
- class: correctness
- where: tests/commands.node-test.mjs:170-174; src/lib/Fixes.svelte:13; src/lib/Correct.svelte:34
- evidence: Evidence: `check()` with `specs: []` and Fixes.svelte's call changed to `invoke<Fix[]>(cmd, { keyy })` gives `[]`. On the real tree, renaming `fix_add`'s `key` is caught only by a Playwright fake that reads `key`, not by the app call. *What changes* item 4 promises an app call with an unknown argument name fails.
- experiment: done (above)

### C51: the HELPERS list is kept by hand, and a new helper in a file already in VARIABLE goes unnoticed
- prosecutor: correctness
- class: quality
- where: tests/commands.node-test.mjs:19-22, :170-174
- evidence: Evidence added `const go = (cmd, a) => invoke(cmd, a); go("meeting_rename", { id: 1, nope: 2 });` to Meetings.svelte: pass 14, fail 0, no findings.
- experiment: done

### C52: the perl wrapper sets its signal handlers only after fork, and `stop` never cancels the alarm
- prosecutor: correctness
- class: quality
- where: scripts/gate.sh:32; .claude/agents/factory-builder.md:32
- evidence: read from the code. Evidence: INT 0.5 s after the deadline exits 130 (not misreported); the fork window could not be hit from a non-interactive shell.
- experiment: done (partial)

### C53: install-hook.sh says "installed" when another core.hooksPath makes git ignore the hook
- prosecutor: security
- class: quality
- where: scripts/install-hook.sh:7, :21
- evidence: Evidence, sandboxed HOME with a global `core.hooksPath`: "push hook: installed", then a code push to `main` with a failing gate went through, gate never ran. Same with a local hooksPath of another value, and with a `--worktree`-scope `.githooks`, which is not removed and still runs branch hooks. The user's machine has none set.
- experiment: done

## Rebuttal

No rebuttal for C41, C50, C51, C52, C53: the builder has not seen them.

## Ruling

By the judge agent (opus), verbatim.

C2, C3, C5, C10, C11, C12, C13, C30, C32, C33, C34: cured.
C4: cured. The case AC64 names (renaming `folder_rename`'s `name`) now fails the test. The remaining gaps are ruled under C50 and C51.
C40: cured. The default install is fixed. A variant with another `core.hooksPath` setting survives under C53.

C41: guilty (quality)
- why: The UI column at docs/wiki/testing/coverage.md:85 is "Uncovered lines (nyc)", but the note explaining it sits at :161 under `## Unit tests`, where the column is "Lines not run". Nobody rebutted it.
- next: Move the note under the UI table, next to line 85.

C50: guilty (correctness)
- why: The experiment changed src/lib/Fixes.svelte:13 to `invoke<Fix[]>(cmd, { keyy })`, and `check()` returned `[]`. AC27 and *What changes* item 4 apply to any app call with a literal arguments object, whether or not the command name is literal. Renaming `fix_add`'s `key` is caught only by a Playwright fake.
- next: For a call whose command name comes from the VARIABLE list and whose arguments are an object literal, run the AC27 and AC28 checks against each command the list allows for that file. Add a test: `invoke(cmd, { keyy })` in a VARIABLE file fails and names the file, the command and the key.

C51: guilty (quality)
- why: The new helper `go("meeting_rename", { id: 1, nope: 2 })` in Meetings.svelte gave pass 14, fail 0. HELPERS is a list kept by hand, and the VARIABLE entry lets the helper's own `invoke(cmd, a)` through unnoticed. AC64 is still met for the existing helpers.
- next: Make each VARIABLE entry name the functions allowed to forward a variable command. A non-literal `invoke` anywhere else, including inside a new helper in a listed file, then fails. Add the `go` case from the record as a test.

C52: unproven (quality, blocking at high tier)
- why: The charge comes from reading the code. The only experiment does not reach the fork window or a leftover alarm, so nothing settles it.
- next: Set the signal handlers before `fork` in scripts/gate.sh:32 and call `alarm(0)` in `stop`, which settles the charge. Otherwise settle it by experiment (a `sleep 1` between `fork` and the handler setup, INT inside that window; and `stop` well before the deadline, then wait past it and check no SIGALRM fires).

C53: guilty (security, reclassified from quality, blocking)
- why: With a `core.hooksPath` at global scope or a different local value, scripts/install-hook.sh:21 prints "push hook: installed", and a push to `main` with a failing gate goes through. With a `.githooks` value at worktree scope, the setting stays and branch hooks still run. That breaks AC20 and reopens C40's path. The user's machine has none set, which lowers the urgency but doesn't clear the defect.
- next: In install-hook.sh, remove a `.githooks` value at every scope it can be set in, including `--worktree`. If `git config core.hooksPath` still prints anything afterwards, fail with a message naming the scope and the value. Never print "installed" in that case. Add a test for each of the three cases in the record.

Remarks: a guilty security charge at high tier goes to the user, so C53 goes to the user. None of the rulings has spec-change: yes.
