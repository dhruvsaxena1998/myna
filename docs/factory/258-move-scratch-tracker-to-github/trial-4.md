# Trial 4 (owner-approved short check): #258

Target: `d38a4a1..e9fb6eb` (build round 4, approved by the owner in Q26). Scope (Q26): Evidence re-runs the experiments behind C-r3-1 and C-r3-2 and the self-test; nothing else. Factory mode, tier high.

## Evidence (own mktemp harness: a copy of the pack, a throwaway git main with read-only scratch copies, a stub gh)

- **C-r3-1 (Q24): holds.** A dead-pid lock, 3 runs of `--apply`: each exit 2 with "a lock is left by a run that is not running (pid N); stopped before any call. If no apply is running, delete <lock> and re-run.", 0 gh calls, lock kept. A leftover `lock.99999` temp folder plus the dead lock: exit 2, neither blocked differently nor changed the message. After deleting the lock: one run completed, 284 write calls, 121 creates, 121 unique; a re-run made 0 writes. No lock, simultaneous runs, 30 iterations each: N=2 bad=0/30, N=3 bad=0/30; exactly one past the lock every time, no lock left behind.
- **C-r3-2 (Q25): holds.** Crashed first run (`STUB_FAIL=create:3`, 2 creates), then `nothing newer` twin #172 deleted: re-run exit 2, 0 writes, "R001: twin #172 is gone", all 222 files kept. Completed apply, then #172 and the text twin edited, files restored: re-run 0 writes, files deleted (222 → 35; the 35 are wiki rows the fixture can't put on origin, so those runs exit 1, as C-corr-5 requires).
- **Regressions:** `./apply.sh --self-test` and `sh apply.sh --self-test` 47/47 PASS; no `apply258-*` left; `leak-check.sh` clean (262 files); dry run (real, read-only gh) exit 0, 0 writes, 1/14/3/121/73/72.
- **New charges:** none. Not checked: a run killed mid-rename; a lock with an unreadable or empty pid file beyond the dead-pid case.

## Verdict

No blocking charges. C-r3-1 and C-r3-2 cleared. The job's risk is **high** (User data loss). verify.md: all pre-apply criteria proved; AC36 and AC37 wait for the apply.
