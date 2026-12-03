# Verify

## Round 1

Tests: `pnpm --dir factory/dashboard test` 38 pass; `pnpm --dir factory/dashboard check` 0 errors, 0 warnings. Bite: 32 mutations of `server.mjs`, each restored (`git status` clean afterwards). T = `factory/dashboard/server.test.mjs`, test names abbreviated.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | T `receiver: stores each record...appending` | mutated reply body to `{ok:1}` → red; restored → green | pass |
| AC2 | same test | dropped `resource` from the stored line → red | pass |
| AC3 | same test | `appendFileSync` → `writeFileSync` → red | pass |
| AC4 | T `receiver: missing or unsafe session ids...` | session regex replaced by `true` → red | pass |
| AC5 | T `receiver: refuses other routes, types and bad JSON...` | removed content-type check → red; 400 → 200 → red | pass |
| AC6 | T `receiver: listens on 127.0.0.1 at otlp_port...` | default 4318 → 4319 → red; listen without host → red; `config.md` has `otlp_port: 4318`, `port: 4317` | pass |
| AC7 | T `receiver: a taken port still serves the board...` | message text changed → red | pass |
| AC8 | `format.md` diff read | state.md block gains `sessions`, `steps` (appended, never edited), the `otel/<session>.jsonl` section; no existing field changed | pass |
| AC9 | T `analytics: a state.md without sessions or steps`, `loadJobs reads sessions and steps as written`; the 21 earlier tests | only change to old tests is the import line; all pass | pass |
| AC10 | `SKILL.md` *Every step* diff read | intake, every `/factory <id>` and `approve`, free-text session, and the `steps` append with `done`/`abandoned` all stated | pass |
| AC11 | T `analytics on the fixture` + HTTP test | unknown id 200 instead of 404 → red; key list asserted | pass |
| AC12 | T `analytics on the fixture` | `total` without cache_creation → red; totals asserted against foreman + steps | pass |
| AC13 | T `analytics on the fixture` | `done` included in steps → red | pass |
| AC14 | T `analytics: a running job's window...` and fixture test | window end for running job changed → red | pass |
| AC15 | T `analytics on the fixture` | foreman = all requests → red | pass |
| AC16 | T `analytics: only the job's sessions inside its window count` | extra session read → red. Boundary: `t <= win.to` and `t > win.from` stay green | weak (see C1) |
| AC17 | T `analytics on the fixture` (relay's request after Review r1 stays in Build r1) | step chosen by record time → red | pass |
| AC18 | T `analytics: nested agents join their root's step` | lookup by agent not root → red; parent chain not followed → red | pass |
| AC19 | T `analytics: agent names and models`, fixture test | model join `,` → red; name fallback removed → red | pass |
| AC20 | T `analytics on the fixture` (`subagents` 2 = sum of `agents`) | non-request records counted → red | pass |
| AC21 | T `analytics on the fixture`, `no records...` | `agents: 0` instead of null → red | pass |
| AC22 | T `analytics: no records means measured false and nulls` | `measured` always true → red | pass |
| AC23 | T `analytics: a state.md without sessions or steps` | `measured` always true → red | pass |
| AC24 | T `analytics: shared sessions with overlapping windows` | overlap test removed → red | pass |
| AC25 | HTTP test (marker in `tool_input`, `tool_parameters`, `user.email`; checks dash and receiver routes) | receiver echoing the body → red | pass |
| AC26 | `SKILL.md` *Usage* read | five env keys, settings.local.json once per machine, restart, tool inputs, stays local, only while dashboard runs | pass |
| AC27 | `grep -c '"env"' .claude/settings.json` → 0 | | pass |
| AC28 | `fixtures/otel/d80562d5-....jsonl` (32 lines), `build.md` says stored lines, version, command | fixture has main-session, `fixture-relay` custom agent, nested `general-purpose`; tests use it. Not re-recorded (needs `claude`) | pass |
| AC29 | `grep` of fixture: only `/Users/user`-free paths, only `user@example.com` (32), no user name | | pass |
| AC30 | T analytics tests (AC13, 15, 16, 17, 18, 21, 22, 23, 24) | each case went red under its mutation above | pass |
| AC31 | T `HTTP: post the fixture...` | ports 0, tmp dir, `close()`; `node --test` exits by itself | pass |
| AC32 | test and check runs above | | pass |
| AC33 | T `receiver: refuses...` (`{}` and `{"resourceLogs":[]}` → 200 `{}`, no files) | reply body change → red | pass |
| AC34 | T `analytics: a cut-short last line is skipped` | parse without try/catch → red | pass |
| AC35 | `git log --name-only` on the branch: the fixture is in one commit, no raw or `otel` store elsewhere; `build.md` says raw files deleted | the unredacted content cannot be seen from the history; only file names checked | pass |
| AC36 | T `fixture: no personal data` | appended `/Users/bob/x` → red; appended `bob@corp.com` → red; restored → green | pass |
| AC37 | manual run in a throwaway repo under `/tmp`: `worktree-setup.sh` (mise/pnpm lines stripped) | worktree got `.scratch/factory/7/state.md`, no `otel/` | pass |
| AC38 | the `pre-remove` command from `.config/wt.toml`, run in a throwaway pair | newer `state.md` copied back; main `otel/a.jsonl` unchanged (still `a`), `b.jsonl` not added; handoff exclude still in the command | pass |
| AC39 | ADR 0004 diff read | second exception named, "It writes no job file" | pass |

AC37 and AC38 have no committed test (build.md says so); they were run by hand here.

No manual rows.

## Weak proof

- AC16 / AC14 boundaries: no test has a record exactly at the window's start or end, or at a step's start. Mutations `<` → `<=` on the window end, `>=` → `>` on the window start, and `<=` → `<` on a step span start all pass the suite.
- AC15: "parent of the earliest record that has one" is not told apart from "latest": no fixture has an agent with two different parents.
