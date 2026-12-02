# Trial 2 (retrial): #258

Target: `1ac6695..cf490e7` (build round 2) on `factory/258-move-scratch-tracker-to-github`, plus the charges still open from [trial-1.md](trial-1.md). Spec: [spec.md](spec.md), amended by the owner's Q20-Q23 (AC35 exception, AC38-AC40). Factory mode, tier high (unchanged: apply.sh still deletes local files).

Scope (SKILL.md, *Retrial*): the blocking charges C-corr-1, C-corr-2, C-corr-3, plus the new diff. Standing precedents P1 and P2 apply to `apply.sh` and `migration/`.

Foreman check before the retrial: `gh api repos/anomalyco/hex` resolves (public), and issues 630, 632, 633, 678, 877 and 1032 there have titles matching the topics of R208, R203, R220, R208, R139 and R221.

## 4. Charges

### Correctness (retrial)

### C-corr2-1: the stale-lock takeover has a real window, and two runs can both hold the lock (L5, P1)
- prosecutor: correctness
- class: correctness
- where: apply.sh:43-46
- evidence: by reading. `apply.sh:43-46` reads the pid, calls `alive(pid)`, then `fs.rmSync(LOCK, {recursive:true})`: not one atomic step. A and B both read the dead pid. A removes the stale lock, loops, and `renameSync(t, LOCK)` succeeds, so A holds the lock. B then runs its own `rmSync(LOCK)`, which deletes A's live lock; B's rename succeeds too. Neither sees the other. The marker scan (`apply.sh:120`) was read once, before the creates, so each run creates all 121 issues. The `shortcut:` comment names the race but understates the cost. Needs a SIGKILL or power loss followed by two near-simultaneous re-runs, but P1 and C-corr-1 were about exactly this duplicate outcome. Secondary, low: a reused pid held by an unrelated process makes `alive()` true (EPERM counts as alive), so every run exits 2 forever; the message names the lock path but doesn't say to delete it if no apply is running.
- experiment: in the stub, a lock folder holding a dead pid, two `--apply` runs with no delay, ~50 times; any `issue create` count above 121 confirms it.
- precedent: P1
- fix (prosecutor's): make the takeover atomic: `renameSync(LOCK, LOCK + '.stale.' + process.pid)` has one winner; the loser gets ENOENT and retries; remove the renamed folder afterwards. Add the "delete it if no apply is running" hint.

### C-corr2-2: the live re-check is permanent, so a Q22 re-run after the first apply can be blocked or re-edit GitHub (L1, P1)
- prosecutor: correctness
- class: correctness
- where: apply.sh:101-109 (checks run unconditionally, before `comments` is read at :115), apply.sh:128 (`msEdits`)
- evidence: by reading. A twin is a live open issue; after apply it has the merge comment, and its body keeps changing (ticked task lists, edits). Any body or title edit makes `twinHash` differ from `twins.sha256`, and the re-run stops with "twin #N's title or body changed", deleting nothing, so Q22's cleanup re-run is blocked. `gen.mjs` regenerates the whole pack, so there's no light way to unblock. Comments alone don't block (not hashed). The `msEdits` loop compares the live milestone with the target: if the owner later moves #250, #251 or #252, a re-run moves it back, a GitHub write on a Q22 re-run, which Q22 says makes none. A close row whose title was edited after it was closed fails the same way.
- experiment: run the stub apply to completion; change one merge twin's body; re-run `--apply` and check for exit 2 before any delete. Then change #250's milestone, re-run, and check for an `issue edit` call.
- precedent: P1
- fix (prosecutor's): skip the hash check for a twin whose `marker(Row)` comment already exists, and the title check for a close row already CLOSED or carrying the close marker (move the `comments` read above the re-check); skip `msEdits` for a parent whose `Part of` children all exist.

### C-corr2-3: wiki links for stories 02, 06, 08, 09, 11, 12, 13, 15 and 17 will say "no milestone yet" after apply
- prosecutor: correctness
- class: quality
- where: gen/gen.mjs `tracked()` (uses `msAll`, the milestones that exist at build time)
- evidence: apply creates 14 new milestones (`migration.md:528-541`), none named "NN · …", so no story page matches today; the wording is true, and Q20 accepted it. The prosecutor lists it so the judge can dismiss it.
- experiment: none

Trial-1 blocking charges, by reading:
- C-corr-1: doubt. Released on every normal path (`exit` handler covers `main().catch`, `process.exit`, thrown errors; SIGINT, SIGTERM, SIGHUP handled during the awaited pause; a signal during `spawnSync` is deferred until it returns). Open: the takeover race and the pid-reuse lockout (C-corr2-1).
- C-corr-2: doubt. The first apply is guarded correctly (close titles compared against `r.Title`; a gone twin or issue exits 2 before any write). But the check is permanent and breaks the re-run path (C-corr2-2).
- C-corr-3: fix holds by reading. R139, R203, R208, R220, R221 carry full `anomalyco/hex/issues/N` URLs; every remaining bare `#N` in `migration/R*.md` is this repo's (all below #258). The "line names Hex" rule is narrow (another upstream, or the next line), acknowledged; no current text hits it.

Leads closed by correctness, no charge: a twin that already has the milestone is skipped (`apply.sh:128`; #70 skipped); the three edits come after before.json (`:111-114` then `:128`, self-test AC39); a repeat edit is skipped when the milestone matches (moved-parent case → C-corr2-2); missing milestones are created before use (`:126-127`); the lock is released on an exception inside the awaited pause (`main().catch` → `process.exit(2)` → exit handler); a reused live pid blocks rather than taking over wrongly (lockout noted in C-corr2-1); `twinHash` gives no false pass (gen and apply hash the same `title\nbody` field; a gone twin fails; 48 hashes for 48 merge rows); the ~35-minute hash-to-delete window is what P1 asks; R038, R084, R129 evidence (#231, #254, #253: merged PRs matching each map); the Q20 links (every milestone and issue number in the nine story pages matches gh; local-ai → milestone 7); no bare `#N` points at the wrong repo. Not run: the stub experiments.

### Evidence (retrial): experiments and verify

All against Evidence's own stub `gh` in mktemp throwaways.

- C-corr-1: **holds.** Two runs 2 s apart (`APPLY_PAUSE_MS=100`): A 121 creates, 0 duplicate titles, exit 0; B `another apply is running (pid N, .../sd/lock); stopped before any call`, exit 2; lock gone afterwards. Two at the same instant: A exit 0, 121 creates, 0 duplicates; B exit 2. SIGTERM mid-run: exit 143, 14 creates so far, lock released, 187/187 scratch files kept, no body file left; re-run exit 0, 121 creates, 0 duplicates. SIGKILL mid-run: exit 137, lock left with a dead pid; re-run printed `stale lock from pid N (not running) removed`, 121 creates, 0 duplicates, lock released. One body file stayed after SIGKILL (no handler can run).
- C-corr-2: **holds** for the first apply. Each seed gave exit 2, 0 write calls, 187/187 files kept, the row named: #189 retitled (`C189: #189 is now titled "unrelated"...`), #240 gone (`C240: #240 is gone`), twin #172 title or body changed (`R001: twin #172's title or body changed since the table was built`), #172 absent (`R001: twin #172 is gone`), parent #250 absent (`R130: twin #250 is gone`).
- C-corr-3 and P2: **holds.** 27 distinct bare refs in `migration/R*.md`, every one resolves here; none next to Hex or another upstream name. The six Hex refs are `https://github.com/anomalyco/hex/issues/N`, each resolves, titles match.
- C-corr2-1: **confirmed, 1 in 50.** A dead-pid lock and two runs with no delay, 50 times: 49 had exactly one run proceed; 1 had both pass the lock (each would then create all 121). Not run on to count the doubled creates. A live unrelated pid: 3/3 runs exit 2 before any call; the message doesn't say how to clear the lock.
- C-corr2-2: **confirmed.** A clean re-run: 0 writes. Re-run after changing twin #172's body (five scratch files restored): exit 2, 0 writes, 5/5 files kept. Re-run after moving #250 to another milestone: `issue edit 250 --milestone "Meetings for your agents (MCP)"`, a hand-made change reverted.

Regressions: `./apply.sh --self-test` and `sh apply.sh --self-test` 41/41 PASS, no temp file left; `leak-check.sh` clean (260 files), `--self-test` PASS; dry run (real pack, read-only gh) exit 0, 0 writes, planned 1 label, 14 milestones, 3 `issue edit` (#250, #251, #252 only, after before.json), 121 creates, 73 comments, 72 closes; `node gen/gen.mjs` in a temp clone: exit 0, no PROBLEMS, a second run changes only the `Built:` line; the wiki: 0 `Status` lines, 54 pages with one `Tracked in GitHub:` each, no "All stories are draft" or "Next up", no nested rewrite, 215 relative links, 0 broken.

**verify.md: 38 of 40 proved, 0 fail** (AC19 now passes; AC38-AC40 pass; AC36, AC37 after apply). Lead: build.md Round 2 says 70 comments and 69 closes; the dry run shows 73 and 72 (wording).

### C-ev2-1: stale-lock takeover can let two runs both proceed
- prosecutor: evidence
- class: correctness
- where: `apply.sh` `lock()`, the stale-takeover branch (the `shortcut:` comment)
- evidence: 1 of 50 trials with a dead-pid lock and two simultaneous `--apply` runs had both runs pass the lock. Each would create all 121 issues, and the duplicates are permanent because apply never deletes an issue.
- fix: take the stale lock over atomically. For example, `renameSync` the stale `lock` to `lock.stale.<pid>` first (only one run's rename succeeds), then retry the normal `mkdir`/rename. Or have the owner delete the lock by hand and refuse automatic takeover.
- spec-change: no

### C-ev2-2: re-running `--apply` reverts a milestone moved by hand on #250, #251 or #252
- prosecutor: evidence
- class: behaviour (low)
- where: `apply.sh`, the twin-parent edit loop (`byNum[n].milestone?.title !== m`)
- evidence: with #250 moved elsewhere in the stub, the re-run made `issue edit 250 --milestone "Meetings for your agents (MCP)"`. The Q22 re-run is documented as "no GitHub write", but it can edit.
- fix: apply the edit only if no marker comment or issue proves a previous run, or skip it on a re-run. At minimum, change the Q22 line to say a re-run may re-set those three milestones.
- spec-change: no

Non-blocking note: the lock message should say how to clear the lock.

## 5. Rebuttal (author witness: the builder, evidence only)

- C-corr2-1: no rebuttal. `apply.sh:43-46` reads the pid, checks it and removes the lock in separate steps, and Evidence saw both runs get through in 1 of 50 trials. My `shortcut:` comment at `apply.sh:45` names the race but says "fine for a one-owner, one-shot script", which understates it: the result is permanent duplicate issues. I also agree that the refusal message at `apply.sh:44` (`another apply is running (pid ${pid}, ${LOCK}); stopped before any call`) doesn't say to delete the lock when no apply is running.
- C-corr2-2: no rebuttal. The re-check at `apply.sh:101-109` runs on every run, including re-runs. Evidence confirmed it with the stub: a changed twin body blocks the re-run with exit 2, and a moved #250 gets an `issue edit` back. My own build.md Round 2, oath item 4, already admits the blocked re-run and offers no workaround short of regenerating `twins.sha256`.
- C-corr2-3: rebuttal; this is not a defect, it matches the accepted Q20 wording. The "To create" table in `migration.md` has 0 milestones titled `NN · …`: `awk '/^## To create/,0' migration.md | grep -cE 'milestone \| [0-9]{2} · '` prints `0`. So for stories 02, 06, 08, 09, 11, 12, 13, 15 and 17, no milestone exists before apply and none is created by it. "No milestone yet" stays true after apply. The line comes from `gen/gen.mjs:346`, and the choice is listed for the owner at `migration.md:519` ("docs/wiki status (Q20)" in *Calls for the owner*).
- C-ev2-1: no rebuttal. It is the same defect as C-corr2-1 (stale-lock takeover at `apply.sh:43-46`), confirmed in 1 of 50 trials.
- C-ev2-2: no rebuttal. The loop `if (byNum[n].milestone?.title !== m) await w([... 'issue','edit' ...])` runs on every run, so a re-run reverts a hand-moved #250, #251 or #252. That contradicts the Q22 line I added to `AGENTS.md` ("makes no GitHub write").
- Verify lead (70/69 vs 73/72): build.md Round 2 took those counts from a dry run before the Q21 change; Q21 turned three rows into `create-closed`, adding 3 comments and 3 closes. build.md is wrong, no rebuttal.

## 6. Ruling (judge agent, opus; verbatim)

The judge checked the citations in the worktree: `apply.sh:38-49`, `:101-109`, `:126-128`, `gen/gen.mjs:340-346`, `migration.md:519` and its "To create" table, Q22 (`questions.md:78-79`), `AGENTS.md:24`.

### C-corr2-1: the stale-lock takeover has a race, and two runs can both hold the lock (merged with C-ev2-1)
ruling: guilty | class: correctness | blocking: yes | escalate: no
reason: The takeover is three separate steps: `apply.sh:43` reads the pid, `:44` checks `alive(pid)`, and `:46` runs `fs.rmSync(LOCK)`. A second run's `rmSync` can delete the lock the first run has just renamed into place. Evidence's experiment reproduced it: in 1 of 50 runs with a dead-pid lock and two simultaneous `--apply` runs, both got past the lock. Each would then create all 121 issues, and apply never deletes an issue, so the duplicates would be permanent. The builder doesn't dispute it, and its own `shortcut:` comment at `:45` names the race. C-ev2-1 is the same defect at the same lines, so I merged it here. The secondary point is also confirmed (3/3 runs): when the pid has been reused by an unrelated live process, every run exits 2, and the message at `:44` doesn't say how to clear the lock.
fix: Take the stale lock over atomically with `renameSync(LOCK, LOCK + '.stale.' + pid)`. Only one run's rename succeeds; the other gets ENOENT and retries the normal mkdir/rename. Remove the renamed folder afterwards. Add "delete <LOCK> if no apply is running" to the exit-2 message.

### C-corr2-2: the live re-check runs on every run, so a Q22 re-run can be blocked or can write to GitHub (merged with C-ev2-2)
ruling: guilty | class: correctness | blocking: yes | escalate: no
reason: Lines `apply.sh:101-109` check twin hashes and close titles on every run, and they come before `comments` is read at `:115`. Lines `:126-128` re-apply `msEdits` whenever the live milestone differs from the target. Evidence's stub showed both: after a twin's body changed, the re-run exited 2 with 0 writes, so the cleanup re-run was blocked; after #250 was moved to another milestone, the re-run called `issue edit 250 --milestone "Meetings for your agents (MCP)"`. The owner accepted Q22 (`questions.md:79`, `AGENTS.md:24`) as "re-running clears it with no GitHub write", and both results contradict it. C-ev2-2 is the `msEdits` half of this defect, so I merged it here. This is not a spec change. The fix makes the code match Q22 as written. The weaker option in C-ev2-2, rewording the Q22 line instead, would change behaviour the owner accepted, so it is rejected.
fix: Move the `comments` read above the re-check. Skip the hash check for a twin whose merge-marker comment already exists. Skip the title check for a close row that is already CLOSED or has its close marker. Skip the `msEdits` edit for a parent whose `Part of` children already exist (that proves a previous run).

### C-corr2-3: the wiki links for stories 02, 06, 08, 09, 11, 12, 13, 15 and 17 will still say "no milestone yet" after apply
ruling: acquitted | class: quality | blocking: no | escalate: no
reason: The "To create" table in `migration.md` has no milestone named `NN · …`; I read its 14 milestone rows. So no story milestone exists for these stories before or after apply, and the wording at `gen/gen.mjs:346` stays true. The owner accepted this as the Q20 choice, recorded at `migration.md:519`.

### Trial-1 blocking charges
- **C-corr-1: still open (narrowed).** Evidence showed the lock works on every normal path: runs 2 s apart, runs started at the same instant, SIGTERM, and a SIGKILL followed by one re-run all ended with 0 duplicates and the lock released. The duplicate outcome this charge was about is still reachable through the stale-lock takeover race, now tracked as C-corr2-1; this charge closes when C-corr2-1 does.
- **C-corr-2: cleared.** Five seeded experiments on the first apply (#189 retitled, #240 gone, twin #172 changed, #172 absent, parent #250 absent) each exited 2 with 0 writes, 187/187 files kept, and the row named. The re-check is now too broad and blocks re-runs: a new defect, ruled guilty as C-corr2-2.
- **C-corr-3: cleared.** 27 distinct bare refs in `migration/R*.md`, every one resolves in this repo. The six Hex refs are full `anomalyco/hex/issues/N` URLs, each resolves, titles match.

## 7. Verdict

Blocking: C-corr2-1 and C-corr2-2 (guilty correctness); C-corr-1 stays open through C-corr2-1. Nothing to the owner: neither needs a spec change, neither is security or compatibility. Both go to the builder for round 3, the last; anything still open after it goes to the owner. Precedent hit: **P1** (C-corr2-1): hits 2. Remark: build.md Round 2's 70 comments and 69 closes should read 73 and 72 (Q21's three create-closed rows); non-blocking.
