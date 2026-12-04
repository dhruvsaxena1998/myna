# Acceptance matrix, job 384

Docs-only change (agent definitions): no tests apply. Proof is the text of the lines, plus running the wrapper.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `factory-enrich.md` check 7 (Network calls) | read: timeout, bounded retries with backoff, re-run skips done work | pass |
| AC2 | `factory-enrich.md` check 7 | read: 60 s, at most 3 retries, 2/4/8 s, skip done work, other numbers only with a stated reason | pass |
| AC3 | `factory-enrich.md` check 7, last paragraph | read: a retry or re-run of a writing call first finds out whether the earlier attempt landed | pass |
| AC4 | `factory-enrich.md` check 7, last sentence | read: no script or no network calls passes with no change | pass |
| AC5 | `factory-builder.md`, *Network calls* bullets 1-3 | read: spec numbers or defaults; exit non-zero, name failed call, say a re-run continues | pass |
| AC6 | `factory-builder.md`, last bullet and code block | read: no `timeout` on macOS; `spawnSync`/`execFileSync` timeout, `curl --max-time`; SIGTERM wrapper is byte-identical to the spec's; bare perl wrapper named as not stopping `gh` (SIGALRM). Ran the wrapper (below) | pass |
| AC7 | enrich check 7 ("Every run ... `caffeinate -i`, whatever its length"); builder bullet 4 (self-start under `caffeinate -i`, every run) | read | pass |
| AC8 | `git diff --stat` | outside the pack, only `.claude/agents/factory-builder.md` and `factory-enrich.md` changed | pass |

## Wrapper run (AC6)

| Command under the wrapper | Seen |
|---|---|
| `sleep 30`, deadline 2 | exit 124 after 2 s, sleep killed |
| `sh -c 'exit 3'` | exit 3 (passed through) |
| `true` | exit 0 |
| missing command | exit 127 |
| `sh -c 'trap "" ALRM; sleep 30'`, deadline 2 | exit 124 after 2 s (the wrapped sh got SIGTERM; its `sleep` child was orphaned and I killed it) |
| bare `perl -e 'alarm shift; exec @ARGV'`, child ignores ALRM, deadline 2 | exit 0 after 5 s: not stopped, as the file says |
| wrapper with `gh --version` | prints version, runs normally |

A real hanging `gh` was not available; the SIGALRM-ignoring child stands in for it.
