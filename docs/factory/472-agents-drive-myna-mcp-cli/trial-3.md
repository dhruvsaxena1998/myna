---
tier: medium
blocking: []
charges:
  C8: closed
  C9: closed
  C11: closed
---

## Verdict

Medium. No blocking charges. Round 3 closes C8, C9 and C11, the open findings of round 2. C6 and C10 stay unproven and don't block.

## Tier

Medium, as in rounds 1 and 2. The round 3 diff (`ff7d7e9..09508c4`) moves and rewrites one test, from `src-tauri/src/ability.rs` to `src-tauri/src/meeting.rs`. It changes no production code, so it matches no High or Medium row.

## Panel

Evidence alone, on the three charges it rechecked, and a judge. The diff is one test, so no other prosecutor had lines to read.

## Charges

### Round 2 charges, rechecked

Evidence ran these in its own worktree at 09508c4 (`trial-472-r3`, removed afterwards).

- **C8 fixed.** Baseline: `cargo test --lib every_meetings_lines` → `ok. 1 passed`.
  - `ORDER BY meeting, start_ms, id` changed to `ORDER BY meeting, id` → `panicked at src/meeting.rs:3512:13: assertion left == right failed: #1`. Id 10 (start 3000) was listed before id 11 (start 1000).
  - `keep.entry(id)` changed to `keep.entry(0i64)` → `assertion left == right failed: #2`. Meeting 2's muted line 12 came back as "meet secret" with `hidden: false`.
  - With both changes reverted: `ok. 1 passed`, and the tree is clean.
  - The fixture has two meetings. Meeting 1 is from Teams with `keep_teams` on; meeting 2 is from Meet with `keep_meet` off. Each has one muted line. The ids run against start order: 10@3000, 11@1000, 12@2000, 13@500.
- **C11 fixed.** It is the same test, turned red by the same `keep.entry(0i64)` change.
- **C9 fixed.** The test sits at the foot of `meeting.rs`'s test module, at line 3498. Its name is found nowhere else in `src-tauri/src/`.
- **Locks.** The test uses its own `storage::open` connection and holds no `Mutex`.

No new charges.

## Rebuttals

None needed. `build.md` Round 3 reports the same two changes turning the test red.

## Rulings

From the judge, verbatim:

- C8: closed. Guilty in round 2, fixed by 09508c4. The test `every_meetings_lines_in_one_read_are_each_meetings_lines` now lives at src-tauri/src/meeting.rs:3498. Its fixture has ids that run against start order (10@3000, 11@1000, 12@2000, 13@500) and two meetings with different keep settings (teams keep_teams true, meet keep_meet false). The prosecutor's recheck turned it red under both mutations: `ORDER BY meeting, id` failed the first assertion, and `keep.entry(0i64)` failed the second (line 12 came back hidden:false). With both reverted it passes again. ; blocking: no
- C9: closed. The test is now in meeting.rs's test module, the module of the function it tests. The prosecutor found the name only at meeting.rs:3498, and my grep of src-tauri/src finds it only there, so it is gone from ability.rs and R7 holds. ; blocking: no
- C11: closed. It was merged into C8, and the second assertion at meeting.rs:3523-3524 pins the per-meeting keep rule. The `keep.entry(0i64)` mutation turns it red. ; blocking: no

No blocking charges.

## Retro

None. Round 3 has no guilty charge. R10, from round 1, is still pending.
