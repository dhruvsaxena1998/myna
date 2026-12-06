---
tier: medium
blocking: []
charges:
  C8: guilty
  C9: guilty
  C10: unproven
  C11: guilty
---

## Verdict

Medium. No blocking charges. Round 1's blocking charge C2 is fixed and closed. C1 is closed under the owner's ruling (Q41, AC38). C3, C4, C5 and C7 are closed. C6 stays unproven.

The new charges don't block. C8 and C11 are guilty quality charges about one test gap: no test pins `lines_by_meeting`'s line order or the per-meeting keep setting. The code is correct by reading. C9 is a guilty `should` standards charge (R7). C10 is unproven. Acceptance: 38/38 proved (`verify.md`, Round 2).

## Tier

Medium, as in round 1. The round 2 diff (`9ce930f..HEAD`) matches no High or Medium row. `meeting.rs` changes how lines are read for the search index, not the meeting session lifecycle. No lock, spawn, migration, setting key, `Command::new` or Tauri command was added.

## Panel

Correctness, architecture, security, evidence and standards, on round 1's open charges and the round 2 diff. Security filed no charges. Architecture found C4, C5 and C7 fixed, and filed nothing new.

## Charges

## Round 1 charges, rechecked

- C1 fixed: `search -- --force` → "Nothing found for "--force"." exit 0; `search -- the --json flag --json` → JSON hits for `the --json flag`; without `--`, `search --force` still errors (AC19). Help names the separator.
- C2 fixed: relative `CLAUDE_CONFIG_DIR=rel` on the release binary → exit 0, not-found line, only `~/.agents/skills/myna/SKILL.md` written; removing `is_absolute() &&` turns `a_relative_claude_config_dir_is_not_found` red.
- C3 fixed: 400 × 300 lines, release build: `search foo` 0.24 s, `list` 0.09 s.
- C4 fixed: `ID.kind` → "string" turns 10 tests red including `the_tools_are_as_before_the_cli`; a description edit turns it red.
- C5 fixed: a `LIST` entry without `answer` fails to compile (E0063).
- C6 unproven in round 1; not asked for; unchanged.
- C7 fixed: `a_query_with_a_dash_dash_word_gets_the_tools_answer` compares CLI and MCP; ignoring the separator turns it red.

Verify round 2: 38/38 proved; 539 passed, 0 failed.

## New charges

### C8: `lines_by_meeting`'s line order and per-meeting keep setting are not pinned by any test
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting.rs `lines_by_meeting` (`ORDER BY meeting, start_ms, id`; the `keep` cache keyed by meeting id)
- evidence: with `start_ms` dropped from the ORDER BY, or every meeting given one keep value (`keep.entry(0i64)`), `cargo test --lib` gives 539 passed, 0 failed. `every_meetings_lines_in_one_read_are_each_meetings_lines` uses one source site and lines whose ids are in start order. Search ranks by bm25 and the transcript uses `lines`, so impact is small; a Teams and a Meet meeting with different `keep_*` settings could differ from `lines` unnoticed. The code is correct today (correctness and security prosecutors, by reading).
- experiment: run (above).

### C9: The test for `meeting::lines_by_meeting` lives in `ability.rs`, not `meeting.rs`
- prosecutor: standards
- class: standards
- where: src-tauri/src/ability.rs:~409 (`every_meetings_lines_in_one_read_are_each_meetings_lines`)
- rule: R7 (should)
- evidence: the test calls `crate::meeting::lines_by_meeting` and `crate::meeting::lines`; R7 says a test lives at the foot of the file it tests. It sits in `ability.rs` because it uses `ability::tests::fixture`.
- experiment: none

### C10: `lines_by_meeting` holds every line of every meeting in memory, not-done meetings included
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting.rs `lines_by_meeting`; src-tauri/src/agent_read.rs:333 (`Index::fresh`)
- evidence: by reading. Before, `fresh` read one done meeting's lines at a time; now the whole `segment` table is loaded, then not-done meetings are discarded. In `myna mcp`, a transient spike on each rebuild.
- experiment: not run (peak RSS of `myna search foo` on a 1M-line fixture at 9ce930f vs HEAD; charge only if more than about 3×).

### C11: No test pins the per-meeting keep rule in `lines_by_meeting`
- prosecutor: correctness
- class: quality
- where: src-tauri/src/ability.rs `every_meetings_lines_in_one_read_are_each_meetings_lines`; src-tauri/src/meeting.rs `lines_by_meeting`
- evidence: Evidence's mutation (`keep.entry(0i64)`) left all 539 tests green (see C8).
- experiment: run (C8).

## Other

- With `is_absolute()` removed, the C2 test writes `src-tauri/src/skills/myna/SKILL.md` into the source tree and leaves it, so the next run fails until it is deleted. Happens only on a failing run. (Evidence, noted, not charged.)

## Rebuttals (defence witness; the author was not available)

- C8: no rebuttal on the test gap. Code right by reading: meeting.rs:1583 `ORDER BY meeting, start_ms, id`; meeting.rs:1587 keys `keep` by the row's meeting id through `keeps_muted` (meeting.rs:1553-1558). The fixture (ability.rs:297-309) has one muted line and one source. Impact small: the index ranks by bm25; the transcript uses `lines`.
- C9: partial. R7 is "should" (CODE_STANDARDS.md:45-46). The test is in ability.rs:408-417 because it needs `ability::tests::fixture`; moving it costs a small fixture duplicate.
- C10: the charge is by reading and its experiment was not run. `fresh` rebuilds only when `built != Some(mark)` (agent_read.rs:323-325), so the spike happens after data changes, not per query. No measurement; no rebuttal that extra memory exists.
- C11: no rebuttal; same gap as C8.

## Rulings

From the judge, verbatim:

- C8: guilty, reclassified to quality: no wrong output. The evidence reproduces only a test gap. Dropping `start_ms` from the ORDER BY or using one keep value for every meeting leaves all 539 tests green. Both sides read the code as correct today (meeting.rs:1583, 1587, 1553-1558); blocking: no. next: extend `every_meetings_lines_in_one_read_are_each_meetings_lines` (or a test in meeting.rs) with two meetings, each with a different source and `keep_*` setting, and lines whose ids are not in start order, so that both mutations turn it red.
- C9: guilty, per the words of R7. The test calls `meeting::lines_by_meeting` but sits in ability.rs:408-417, not at the foot of meeting.rs. R7 is `should` (CODE_STANDARDS.md:45), so it never blocks; blocking: no. next: move it to meeting.rs when the C8 test is written there, or leave it with the fixture reason.
- C10: unproven. The charge rests on reading alone. Its RSS experiment was not run, and the defence shows the rebuild happens only after the data changes (agent_read.rs:323-325). Class is quality; blocking: no. next: measure peak RSS of `myna search foo` on a 1M-line fixture at 9ce930f and at HEAD. Charge only if the ratio is above about 3x.
- C11: guilty, the same gap as C8 shown by the same mutation (`keep.entry(0i64)`, 539 green). It merges into C8 and the C8 test fixes both. Quality; blocking: no.
- C1: closed. The recheck matches AC38 (the owner's ruling).
- C2: closed. This was the blocking charge and it is cleared.
- C3: closed. Release build on 400 meetings x 300 lines: `search` 0.24 s, `list` 0.09 s.
- C4: closed. Mutations of the schema and of a description turn `the_tools_are_as_before_the_cli` red.
- C5: closed. A `LIST` entry with no `answer` fails to compile (E0063).
- C6: open. Still unproven, not blocking.
- C7: closed.

Judge's remark: with `is_absolute()` removed, the C2 test leaves `src-tauri/src/skills/myna/SKILL.md` in the source tree, so the next run fails until it is deleted. This happens only on a failing run.

No architecture debt to file. No precedent proposed.

## Retro

None. C8 and C11 are a missing test case, not a pattern of how code is written here. C9 applies an existing rule. Round 1 already proposed R10, which covers tests that pin outside contracts.
