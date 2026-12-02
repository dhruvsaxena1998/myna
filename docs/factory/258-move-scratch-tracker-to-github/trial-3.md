# Trial 3 (second retrial): #258

Target: `3066c7a..0abc307` (build round 3, the last) on `factory/258-move-scratch-tracker-to-github`. Open charges from [trial-2.md](trial-2.md): C-corr2-1 (and C-corr-1 through it), C-corr2-2. Factory mode, tier high. After this trial, anything still open goes to the owner (SKILL.md, *Retrial*; config `max_rounds: 3`).

The author flags one step beyond the ruling's wording: for the 47 `nothing newer` merge twins (which never get a merge comment), the twin check is skipped once any create marker exists on GitHub, because an earlier run passed the full check before its first write.

## 4. Charges and experiments (Evidence and correctness, combined)

All in mktemp throwaways with a stub gh built from apply.sh's own self-test harness.

- **C-corr2-1: holds.** A dead-pid lock, random per-run `APPLY_TEST_LOCK_DELAY_MS` 0-300 ms plus staggered starts 0-40 ms, 50 times: 2 runs, exactly one past the lock 50/50 (`e1 hist {"1":50}`); 3 simultaneous runs, 50/50 (`e2 hist {"1":50}`). Leftover `lock.stale.*` or `lock.<pid>` folders with no lock: the next run proceeds and finishes (284 writes). A leftover `lock.stale.*` beside a dead lock: takeover works and logs "stale lock". The exit-2 message says "If no apply is running, delete <LOCK> and re-run." The natural 4-run case was not run.
- **C-corr2-2: holds.** After a completed apply: a changed twin body, a retitled closed issue, #250 moved by hand, a retitled `nothing newer` twin. The re-run made 0 writes and 0 `issue edit` calls and deleted the files. A second re-run with `nothing newer` and text twins deleted from the stub: 0 writes, files deleted. A first apply is still fully guarded: close title changed, twin title changed, twin body changed, twin gone, `nothing newer` twin body changed, text-merge twin gone each gave exit 2, 0 writes, all files kept.
- **The builder's extension: unsound after a crashed first run, mildly.** 3 creates, a crash, the twin deleted or replaced, a re-run: the re-run skipped the twin check, made 264 writes and deleted the scratch file whose only live copy was that twin. Not lost for good: `before.json` is written before the first write and kept on a re-run, so the twin's text survives there. A completed apply is fine.

### C-r3-1: lock put-back is not atomic; with 3 or more runs, two can hold the lock
- prosecutor: evidence, correctness
- class: correctness
- where: `apply.sh` `lock()`, the put-back after a takeover
- evidence: `lock()` renames `LOCK` to `lock.stale.<pid>`; if the pid inside isn't the dead one, a live lock was swapped in and the run renames it back. Between the two renames `LOCK` is absent, and another run can take it, so two runs hold the lock. Run C's put-back `renameSync(s, LOCK)` fails silently while the other run holds `LOCK`; C leaves `lock.stale.<pid>` behind, and the real holder's exit deletes the other run's lock. Reproduced with the put-back window widened to 800 ms in a copy (a stale lock; A and B at 0 ms; C with a 300 ms delay after its pid check; a late D at 0.7 s): two runs past the lock in 4 of 5 rounds. The natural window is microseconds and needs 4 runs. Minor: a leftover `lock.stale.<pid>` whose pid is reused makes `renameSync` fail with ENOTEMPTY; the run loops 5 times and exits 2 with "could not take", without the delete hint.
- experiment: done (widened window)
- precedent: P1
- fix (prosecutor's): serialise takeovers with an `mkdir <LOCK>.takeover` mutex, or never move a lock aside that the pid check has not first proved dead.

### C-r3-2: the `nothing newer` extension skips the twin check after a crashed first run
- prosecutor: evidence, correctness
- class: correctness
- where: `apply.sh` preflight, `ranBefore`
- evidence: `ranBefore` is any create marker, so a crashed first run sets it too. A twin deleted or replaced between the crash and the re-run is not caught, and the re-run deletes the matching scratch file (byte-identical to the twin's old body). `before.json` is the only remaining copy. Reproduced: 3 creates, crash, twin deleted, re-run → 264 writes, the file deleted.
- experiment: done
- precedent: P1
- fix (prosecutor's): set `ranBefore` only when every create row already has its marker (a complete apply), or when a re-run finds the twin equal to its hash in `before.json`.

Regressions: `./apply.sh --self-test` and `sh apply.sh --self-test` 44/44 PASS; `leak-check.sh` clean (261 files); dry run exit 0, 0 writes, 1/14/3/121/73/72; no `apply258-*` left in $TMPDIR. **verify.md: 38 of 40 proved** (AC36, AC37 after apply), round-3 section appended.

## 6. Ruling (judge agent, opus; verbatim)

The judge checked the cited lines in `apply.sh`: `lock()` at 38-54, `ranBefore` at 114 and 117, `before.json` at 126-129, the delete at 210.

### C-corr2-1: a stale-lock takeover let two runs past the lock
ruling: cleared | class: correctness | blocking: no | escalate: no
reason: The takeover by rename (`apply.sh:47-51`) holds in the case it was charged with. Experiments with random 0-300 ms delays: 2 runs gave exactly one past the lock 50/50 times, and 3 simultaneous runs did too (`e1`/`e2 hist {"1":50}`). The self-test passes 30/30, and round 2's code fails it 15/30. The race that remains is a new defect in the fix's put-back, ruled under C-r3-1.

### C-corr2-2: later edits block a Q22 re-run after a completed apply
ruling: cleared | class: correctness | blocking: no | escalate: no
reason: Experiments after a completed apply: a changed twin body, a retitled closed issue, #250 moved by hand, a retitled `nothing newer` twin, and deleted twins. Each re-run made 0 writes and 0 `issue edit` calls, then deleted the files. A first apply is still checked in full: all six seeds gave exit 2, 0 writes and every file kept. The way the builder widened the skip goes past a completed apply, which is C-r3-2.

### C-r3-1: the lock put-back is not atomic; with 3 or more runs, two can hold the lock
ruling: guilty | class: correctness | blocking: yes | escalate: owner
reason: `apply.sh:49-50` renames `LOCK` aside, then renames it back if the pid inside is not the dead one. Between the two renames `LOCK` does not exist. A new run's `renameSync(t, LOCK)` at :43 can land in that gap. The put-back's `catch {}` then hides the failure, and the displaced holder's exit handler at :34 deletes the other run's lock. With the window widened to 800 ms this reproduced in 4 of 5 rounds, along the cited path. On reachability, I'd weigh it as very low. It needs a crashed run, then at least 3 runs started within microseconds of each other. apply.sh is a one-shot script one person runs by hand, so this almost never happens. But the rule (high tier, correctness, guilty) makes it block, and two runs at once on the public repo means duplicate issues that can't be undone. The ENOENT/ENOTEMPTY loop that ends in "could not take" without the delete hint is minor, and the same fix covers it.
fix: When the lock's pid is dead, exit 2 with the existing "delete <LOCK> and re-run" hint, and drop the automatic takeover (the cost is one manual delete after a crash). Alternatively, serialise takeovers with an `mkdir <LOCK>.takeover` mutex.

### C-r3-2: the `nothing newer` extension skips the twin check after a crashed first run
ruling: guilty | class: correctness | blocking: yes | escalate: owner
reason: `apply.sh:114` sets `ranBefore` from any create marker, so a crashed first run with 3 creates sets it too. Line 117 then skips the `nothing newer` twin check. The experiment: 3 creates, a crash, the twin deleted, a re-run. The re-run made 264 writes and unlinked (`:210`) the scratch file whose only live copy had been that twin. The text survives in `before.json` (written once at :128 and kept on re-runs), so recovering it takes manual work but nothing is lost for good. Reachability is low: it needs a crash plus someone deleting or replacing a twin before the re-run. It still deletes the owner's local data on a check the spec meant to guard (P1), so it blocks under the rule. Q22 only needs a re-run after a *completed* apply to pass, so the narrower condition still meets Q22.
fix: `const ranBefore = creates.every(r => num[r.Row]);` (skip the twin check only after a complete apply).

## 7. Verdict

**Blocking:** C-r3-1 and C-r3-2 (guilty correctness, tier high). C-corr2-1 and C-corr2-2 cleared. The last build round is spent, so both go to the owner: take each fix line or accept the risk. Spec change: none. **P1 hits:** both (C-r3-1 the lock half, C-r3-2 the re-check half): hits 4. Remark: build.md Round 3 already admits C-r3-1's gap and flags the `ranBefore` extension as beyond trial 2's ruling.
