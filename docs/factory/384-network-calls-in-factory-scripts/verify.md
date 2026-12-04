# Acceptance matrix, job 384

Docs-only change (agent definitions): no tests apply. Proof is the text of the lines, plus running the wrapper.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `factory-enrich.md` check 7 (Network calls) | read: timeout, bounded retries with backoff, re-run skips done work | pass |
| AC2 | `factory-enrich.md` check 7 | read: 60 s, at most 3 retries, 2/4/8 s, skip done work, other numbers only with a stated reason | pass |
| AC3 | `factory-enrich.md` check 7, last paragraph | read: a retry or re-run of a writing call first finds out whether the earlier attempt landed | pass |
| AC4 | `factory-enrich.md` check 7, last sentence | read: no script or no network calls passes with no change | pass |
| AC5 | `factory-builder.md`, *Network calls* bullets 1-3 | read: spec numbers or defaults; exit non-zero, name failed call, say a re-run continues | pass |
| AC6 | `factory-builder.md`, last bullet and code block | read: no `timeout` on macOS; `spawnSync`/`execFileSync` timeout, `curl --max-time`; the process-group wrapper (TERM to the group, 2 s, KILL, exit 124) is the one the spec names (Q7); bare perl wrapper named as not stopping `gh`. Ran the wrapper byte for byte in round 2 (below) | pass |
| AC7 | enrich check 7 ("Every run ... `caffeinate -i`, whatever its length"); builder bullet 4 with the `MYNA_CAFFEINATED` guard line | read; ran the guard snippet as a script's first line: one run under caffeinate, no re-exec loop (round 2) | pass |
| AC8 | `git diff --stat` | outside the pack, only `.claude/agents/factory-builder.md` and `factory-enrich.md` changed | pass |

## Wrapper run (AC6), round 2

The wrapper extracted from `factory-builder.md`, deadline 1 s.

| Command under the wrapper | Seen |
|---|---|
| `sh -c 'trap "" TERM; sleep 30'` | exit 124 after 3 s, no orphan |
| `sh -c 'sleep 30 & wait'` | exit 124 after 3 s, no orphan |
| `sh -c 'exit 3'` | exit 3 |
| `true` | exit 0 |

## Caffeinate guard (AC7), round 2

The `MYNA_CAFFEINATED` line as the first line of a script that appends its pid to a file: one run line, exit 0, no re-exec loop.
