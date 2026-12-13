---
frozen: 967704b8c5e53c3bfb68115992770cbd9002432e
signed: reviewer
---

19 `[test]` criteria: 19 tests red, 0 `already true`. No row needs the owner.

Each test is red because a script it runs is a stub that throws `not built`. To check that the tests themselves are right, they also ran against a throwaway build written from `design.md`, which is not committed. Against it, every test passed twice in a row except the `package.json` checks in AC1 and AC18, which are the builder's to add. Mutations of that build were caught too: a prompt's text written to a line, a raw model name, and an error message printed with the input each failed AC15. After the sign-off check, five tests were made stricter, and each new check failed a mutation of that build: a claim that keeps its old start time when the job's `session` file is missing (AC2), an agent start that moves the agent's start time (AC9), a hook that reads `agent_transcript_path` before it checks the agent id, in sync or not (AC15), and a prices script that trusts a table dated today with no `format: 1` (AC20). After the second sign-off check, two more tests were made stricter, and each new check failed a mutation of that build: a claim that also refuses `enrich`, or `pr` (AC3), and a hook that writes `other` for a user line with no `turnOrigin` and keeps the first origin it sees for each prompt (AC8).

What the builder needs to know:

- **The seams.** The claim and prices tests run `node scripts/factory-claim.mjs <id>` and `node scripts/factory-prices.mjs <id>` in a temporary git repository with a space in its path. AC1 and AC18 also check the two `package.json` scripts. The hook tests run `.claude/hooks/factory-log.mjs` directly, with the hook input on stdin and `CLAUDE_PROJECT_DIR` set. AC16 runs the wrapper, `.claude/hooks/factory-log.sh`, as Claude Code does. AC15 runs the script without the wrapper, so the script itself must print nothing (design step 1). A hook test claims its job through the claim script.
- **Fault injection uses the design's paths.** The tests write `factory/state/sessions/<hash>/lock`, `main.json` and `claim`, `factory/state/agents/<agent16>.lock` and `<agent16>.json`, `factory/state/<id>/session` and `factory/state/prices.md.tmp-<n>` to force the failure states. Transcripts are `<project>/<session id>.jsonl`, and an agent's are `<project>/<session id>/subagents/agent-<agent id>.jsonl`.
- **Environment.** The prices tests set `FACTORY_PRICES_URL` to a local server, `FACTORY_PRICES_TIMEOUT_MS=300`, `FACTORY_PRICES_BACKOFF_MS=10`, `MYNA_CAFFEINATED=1` and `TZ`. AC18 runs in `Pacific/Kiritimati` (UTC+14) and `Pacific/Pago_Pago` (UTC-11): at any hour, one of the two local dates differs from the UTC date. Every run drops the `CLAUDE_*` and `FACTORY_*` variables of the session that runs the tests.
- **Files an agent id names.** AC15 puts FIFOs where an agent id that is a path points, `agent_transcript_path` and the path with its `../` resolved, and while the hook runs it opens each one to write without blocking, which succeeds only while a reader has it open. A hook must not open them.
- **The canary.** AC15 looks for the canary's first 8 characters, `ZZCANARY`, in every file under `factory/state/` and on stdout and stderr. A V8 parse error quotes only the first 10 characters of a bad input, so a check on the whole canary would miss a printed error.
- **Time.** AC2, AC6, AC9 and AC24 date a call "before the claim" a minute back, and a call "after" at the time the claim returned. AC7 uses seeds 1 to 6, so a failing case can be run again.

The stubs are not registered in `.claude/settings.json`, so no session runs them. AC17 registers the real hook.

## Tests

| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `tests/factory-claim.node-test.mjs`, `AC1: a claim from a worktree maps the session to the job in the main checkout and logs one claim line` | `scripts/factory-claim.mjs` is a stub (`not built`), and `package.json` has no `factory:claim` |
| AC2 | [test] | `tests/factory-claim.node-test.mjs`, `AC2: claiming twice is safe and a claim of another job moves the session` | the claim is a stub. The test also claims the job again after its `session` file was removed and after it was made unreadable, and checks that the next `stop` counts only calls from that claim |
| AC3 | [test] | `tests/factory-claim.node-test.mjs`, `AC3: a claim of a missing, finished or unsafe job writes nothing and clears the session` | the claim is a stub: the claim of a job at `spec`, the first of the seven stages the test claims and expects to succeed, fails |
| AC4 | [test] | `tests/factory-log.node-test.mjs`, `AC4: with no claim or no state folder, no hook writes anything` | the claim and the hook are stubs: the claimed session's `Stop`, the check that the harness drives the hook, writes no line |
| AC5 | [test] | `tests/factory-log.node-test.mjs`, `AC5: each line has the stage at that moment, and a finished job gets nothing` | the claim and the hook are stubs |
| AC6 | [test] | `tests/factory-log.node-test.mjs`, `AC6: a stop line has the foreman's new calls per model, each message id once` | the claim and the hook are stubs |
| AC7 | [test] | `tests/factory-log.node-test.mjs`, `AC7: across lagging transcripts and overlapping stops, every call is counted exactly once` | the claim and the hook are stubs |
| AC8 | [test] | `tests/factory-log.node-test.mjs`, `AC8: a prompt line says whether the owner typed it, and a later stop gives its origin` | the claim and the hook are stubs. A user line with no `turnOrigin`, whose prompt has no other line, must be left out of `origins`, and a stop that takes in only such a line must have no `origins` field |
| AC9 | [test] | `tests/factory-log.node-test.mjs`, `AC9: an agent's start and stop lines carry its type, hashed id and new tokens` | the claim and the hook are stubs. A call dated between the agent's stop and its next start must count, since the agent's calls are measured from its first start |
| AC10 | [test] | `tests/factory-log.node-test.mjs`, `AC10: an agent that stops again counts only its new calls, and one with no start record writes nothing` | the claim and the hook are stubs |
| AC11 | [test] | `tests/factory-log.node-test.mjs`, `AC11: an agent's lines go to the job it started under` | the claim and the hook are stubs |
| AC12 | [test] | `tests/factory-log.node-test.mjs`, `AC12: concurrent hooks append whole lines to their own job's log only` | the claim and the hook are stubs |
| AC13 | [test] | `tests/factory-log.node-test.mjs`, `AC13: calls above a price tier are summed apart` | the claim and the hook are stubs |
| AC14 | [reading] | – | – |
| AC15 | [test] | `tests/factory-log.node-test.mjs`, `AC15: no canary text reaches any file or output in any fault` | the claim and the hook are stubs: no line names an unsafe agent type `other` or an unsafe model `unknown`. The test also checks that a start or stop of an agent id that is a path opens none of the FIFOs that id names |
| AC16 | [test] | `tests/factory-log.node-test.mjs`, `AC16: every hook fault exits 0 in silence within 5 s` | the wrapper is a stub that prints `not built` and exits 1, and the claim is a stub |
| AC17 | [reading] | – | – |
| AC18 | [test] | `tests/factory-prices.node-test.mjs`, `AC18: a first fetch writes the day's table and pins it in the job's state` | `scripts/factory-prices.mjs` is a stub (`not built`), and `package.json` has no `factory:prices` |
| AC19 | [test] | `tests/factory-prices.node-test.mjs`, `AC19: a second job on the same day uses the day's table without a fetch` | the prices script is a stub: its first run exits 1 |
| AC20 | [test] | `tests/factory-prices.node-test.mjs`, `AC20: a failed fetch or a bad state file never damages the table or the job's state` | the prices script is a stub: a failed fetch exits 1, not 0. The bad tables with no `format: 1`, with `format: 2` and with no row all say `fetched` today |
| AC21 | [reading] | – | – |
| AC22 | [reading] | – | – |
| AC23 | [reading] | – | – |
| AC24 | [test] | `tests/factory-claim.node-test.mjs`, `AC24: a claim takes the job from every other session` | the claim is a stub. After S2's claim, S2's `Stop`, `UserPromptSubmit` and a new agent's `SubagentStart` must each add a line to the job's log |
| AC25 | [reading] | – | – |
| AC26 | [reading] | – | – |

## Stubs

- `scripts/factory-claim.mjs`: the whole script, `throw new Error("not built")`.
- `scripts/factory-prices.mjs`: the whole script, `throw new Error("not built")`.
- `.claude/hooks/factory-log.mjs`: the whole script, `throw new Error("not built")`.
- `.claude/hooks/factory-log.sh`: the wrapper, `echo "not built" >&2; exit 1`.

`tests/factory-log-fixtures.mjs` is not a stub: it holds the fixtures the three test files share (temporary repository, jobs, script runs, transcript lines). Its name doesn't end in `.node-test.mjs`, so `pnpm test:unit` doesn't run it as a test.
