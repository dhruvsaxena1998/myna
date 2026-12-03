
## Round 1

Markdown-only change: every proof is a reading of the changed file. `S` = `.claude/skills/factory/SKILL.md`, `B/E/R/Sp` = `.claude/agents/factory-{builder,enrich,router,spec}.md`.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | S:35, 39-45, 47 | `## Receipts` heading, five-line block in order status/wrote/counts/needs/next, "at most these five lines" | pass |
| AC2 | S:49-51 | status values, three `needs` forms, `next` "only when the foreman must act differently" | pass |
| AC3 | S:50, 51 | refused permission = `status: blocked` + `needs: permission: …`; `left running: <pid> <command>` on `next` | pass |
| AC4 | S:53 | decide from receipt alone, open file only when `needs` not `none`, step 6 PR body still reads pack | pass |
| AC5 | B:32-38, E:29-35, R:31-37, Sp:30-36 | `## Return` is the last heading in each (grep `^## `), links `#receipts`, names counts, defines pass/fail/blocked | pass |
| AC6 | grep -niE "reply\|permission needed\|verdict" agents/factory-*.md | only hit is B:13 "ignore its reply-format line" (about ponytail, not a return format); router YAML block at R:21-25 is the state.md write shape, not a reply; enrich verdict/fixed/questions/split gone | pass |
| AC7 | R:4 | `tools: Read, Grep, Glob, Edit, Write` | pass |
| AC8 | R:19-29 | writes `models` in state.md in `{ model, effort, reason }` shape, keeps other entries (spec/enrich/research kept), appends events.md line with actor `router` | pass |
| AC9 | Sp:32 | counts = criteria + tier; `needs: user decision (questions.md Q<n>, …)` | pass |
| AC10 | E:23, 25, 31 | `### Q<n>: <title>` under `## Open`, numbered after highest Q<n>, options + recommendation; split = `Split into: …?`; `needs` example Q4, Q5 | pass |
| AC11 | E:33 | "`pass` only when every check holds and there are no questions" | pass |
| AC12 | B:30; grep "permission needed" agents/factory-builder.md → no hits | `status: blocked` with `needs: permission: <permission> for <app or command>, to <why>`. Wording says "app or command" rather than "app" (minor, AC text satisfied in substance) | pass |
| AC13 | B:26, B:34 | full process list in build.md round; `left running: <pid> <command>` on `next` | pass |
| AC14 | B:13 | points to "*Return* below"; no "your reply format is below" text | pass |
| AC15 | S:60 | gives router state.md path + pack path, router writes `models` itself, then foreman applies `--model` flags; no copy instruction | pass |
| AC16 | S:87 | second router run gets state.md path, writes builder/prosecutor/judge itself, then `--model` flags | pass |
| AC17 | S:70 | research brief "asks it to return a receipt (*Receipts*)" | pass |
| AC18 | S:81, 83-84; grep paste/copy/record shows no enrich-to-questions.md instruction | enrich writes questions itself; foreman reads named questions on `needs: user decision`; split approval keeps tracker *Split* + `abandoned` | pass |
| AC19 | S:97-99 | pass → step 5; fail → step 4 again; blocked + user decision → `waiting: spec-change`, show round's reason | pass |
| AC20 | S:32 | Permissions bullet: receipt `status: blocked` + `needs: permission: …` sets `waiting: permission`; `/trial` clause kept | pass |
| AC21 | S:119, S:53 | PR body "acceptance matrix from `verify.md`"; build.md named at S:53 and the gate/test counts of step 6.2 (build.md is not named literally in 6.2 itself, same as before the diff) | pass |
| AC22 | grep -niE "paste\|copy\|record" S | hits are done-conditions (62, 89), interview records (68), trial bookkeeping (106, 108), `pr` in state.md (120), abandoning (143); none tells the foreman to copy an agent's output | pass |
| AC23 | B:16, B:36-38 | stop, why in `build.md` round, `status: blocked` + `needs: user decision (build.md Round <n>)`; `fail`: "only that the gate didn't pass" | pass |
| AC24 | B:17; S:118 | builder writes files changed beyond the merge to build.md, `next: review again: <files>`; step 6.1 goes back to step 5 on that `next` | pass |
| AC25 | git diff of format.md: one line changed | questions.md row Written by = "foreman, factory-spec, factory-enrich"; no other line changed | pass |
