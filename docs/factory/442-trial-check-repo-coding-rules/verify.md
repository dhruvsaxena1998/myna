---
proved: 29/29
failing: []
---

29/29 proved. No row fails, and none needs the user. AC8 and AC28 stay weakly proved (see Round 2).

## Round 2

Rechecked against `git diff origin/main...HEAD` at 1c6a6fd (merge base 03ca3d0 after the rebase). The files of AC1 to AC7, AC9 to AC15, AC23 to AC26 are unchanged by the rebase and the round-2 commit apart from main's own changes: `git diff --numstat origin/main...HEAD` still shows `CODE_STANDARDS.md` 62/0, `standards.md` 20/0, `judge.md` 6/0, `risk.md` 3/1, `AGENTS.md` 5/1, `factory-builder.md` 1/1, `precedents.md` 1/1, `api.ts` 1/0, and I reread their added lines. The three rows that moved are below; every other row is as in Round 1.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 to AC7 | `CODE_STANDARDS.md` | re-read; the nine rules still equal `design.md` (script: 9 and 9, identical) | pass |
| AC8 | whole diff | `grep -rn CODE_STANDARDS.local`: hits only in the pack's `spec.md`, `design.md`, `questions.md` as the out-of-scope entry | pass (weak, as in Round 1) |
| AC9 to AC13 | `standards.md`, `risk.md`, trial `SKILL.md` steps 4 and schema | re-read; unchanged | pass |
| AC14, AC15 | trial `SKILL.md` step 7, `judge.md` | re-read; unchanged | pass |
| AC16 | trial `SKILL.md` *Factory mode*, factory `SKILL.md` step 5 | re-read after the rebase: the escalated `standards` bullet is still in step 5 | pass |
| AC17 to AC19 | trial `SKILL.md` step 8 | re-read: retro step, entry form, "never blocks"; the hand-run bullet now defers to step 7.7 *Kept* | pass |
| AC20 | `format.md` *`trial-<n>.md`* | re-read | pass |
| AC21 | factory `SKILL.md` step 7.7 | re-read: after the merge report; *Kept* fetches `origin/main` first and skips a rule already present (`kept as R<m>`); next unused id counting Rules and Retired; ad-hoc docs commit; nothing waits | pass |
| AC22 | trial `SKILL.md` step 8 | re-read: hand-run bullet lists proposals and asks, kept rule as step 7.7 | pass |
| AC23 to AC26 | `factory-builder.md`, `AGENTS.md`, `precedents.md`, `api.ts` | re-read; unchanged | pass |
| AC27 | `factory/format.md` | `git diff --numstat origin/main...HEAD`: 3 added, 0 removed; the added lines are the Retro paragraph, a blank line and `standards: pass` | pass |
| AC28 | `pnpm test` in `factory/dashboard/` | branch: 80 tests, 80 pass; `origin/main`'s `factory/dashboard`: 80 tests, 80 pass. Same count | pass (weak: no test reads `CHIPS`) |
| AC29 | factory `SKILL.md` step 7.7 last bullet; *Status of one job* item 4 | read: unanswered stays `pending`; item 4 asks for each `pending` proposal of a `done` job and handles answers as step 7.7. Renumbering: #443's wiki item stays 3, this job's is 4, *Record* is 5; the two *Done when* lines are merged and name both | pass |

## Round 1

All rows are checked against `git diff f52c952..8074957`. A `[reading]` row has no test to break, so its proof is the lines read.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `CODE_STANDARDS.md` `## Rules` | read; compared the nine `### R<n>` entries with those in `design.md` by script: 9 and 9, identical. Each has severity, paths, optional why; no `evidence:` line | pass |
| AC2 | `CODE_STANDARDS.md` R5 | read: charges `.unwrap()` on input that can fail; excludes `.lock()`, `.read()`, `.write()` unwraps and an unwrap with a why-comment; severity `should` | pass |
| AC3 | `CODE_STANDARDS.md` | read all nine rules: none on tokens, colours, quotes or semicolons | pass |
| AC4 | `CODE_STANDARDS.md` lead, *Severity* | read: `must` blocks; `should` is recorded, fixed if cheap, never blocks | pass |
| AC5 | lead, *Promote* | read: tool takes the rule over, it leaves `## Rules`, no cap | pass |
| AC6 | lead, *Ids*; `## Retired` | read: id never reused; `## Retired` holds `None.` with the line format | pass |
| AC7 | lead, *Which lines* | read: only added or changed lines; a new line follows the rule even when its surroundings don't | pass |
| AC8 | whole diff | `grep -rn CODE_STANDARDS.local`: no hit in `.claude/`, `AGENTS.md`, `CODE_STANDARDS.md`, dashboard. Hits only in the pack's `spec.md`, `design.md`, `questions.md`, as the out-of-scope entry. Read as "not read, named as a feature or described as one" | pass (weak: the criterion's letter, "names", also covers those pack lines) |
| AC9 | `prosecutors/standards.md` | read: reads diff and brief's rules, runs nothing; only the brief's rules; only added or changed lines; matching the surroundings is no defence | pass |
| AC10 | `prosecutors/standards.md`, *Each charge* | read: `class: standards`, `where` an added or changed line, `rule: R<n> (<severity>)` | pass |
| AC11 | `trial/risk.md` | read: "Add **standards** to every panel, at every tier, when `CODE_STANDARDS.md` has at least one rule under `## Rules`"; largest panel 7 to 8 prosecutors, 9 to 10 agents | pass |
| AC12 | `trial/SKILL.md` step 4 | read: brief holds the rules whose `paths` match a changed file; no match: brief says so and no charges | pass |
| AC13 | `trial/SKILL.md` charge schema | read: `standards` in prosecutor and class lists; `- rule: R<n> (must \| should)` line | pass |
| AC14 | `trial/SKILL.md` step 7 | read: all three sentences present | pass |
| AC15 | `trial/judge.md` *Standards charges* | read: guilty, acquitted (line not added or changed), escalate with the readings written down | pass |
| AC16 | `trial/SKILL.md` *Factory mode*, *Ruling*; `factory/SKILL.md` step 5 | read: escalated charge goes to the user at every tier; `waiting: spec-change`, decision in `questions.md`, builder changes the rule text and fixes code if guilty, round runs even with no blocking charge | pass |
| AC17 | `trial/SKILL.md` step 8 | read: proposals only from guilty `quality` style or idiom charges; bugs and races stay precedents; skips what `CODE_STANDARDS.md`, `AGENTS.md` or a tool has | pass |
| AC18 | `trial/SKILL.md` step 8 | read: `## Retro` last `##`; entry form with severity, paths, why, from, `decision: pending`; `None.` when empty | pass |
| AC19 | `trial/SKILL.md` step 8 | read: "A proposal never blocks and is never listed in `blocking`" | pass |
| AC20 | `factory/format.md` *`trial-<n>.md`* | read: Retro section and entries; `decision` is `pending`, `kept`, `kept as R<m>`, `dropped` | pass |
| AC21 | `factory/SKILL.md` step 7.7 | read: asked after the merge report; next unused id counting Rules and Retired; ad-hoc docs commit to `main`; `kept`, `kept as R<m>` or `dropped`; pack pushed; "Nothing here changes the merge" | pass |
| AC22 | `trial/SKILL.md` step 8, hand-run bullet | read: proposals listed with the verdict, user asked, kept rule added as in step 7 | pass |
| AC23 | `.claude/agents/factory-builder.md` | read: `CODE_STANDARDS.md` in *Read first* | pass |
| AC24 | `AGENTS.md` | read: *Code standards* line, and `CODE_STANDARDS.md` in the *Writing* list | pass |
| AC25 | `trial/precedents.md`; `trial/SKILL.md` step 6 | read: *Not a copy of `AGENTS.md` or `CODE_STANDARDS.md`*; style or idiom goes to the retro | pass |
| AC26 | `factory/dashboard/src/lib/api.ts` | read: `["std", "standards"]` in `CHIPS`, between arch and evid | pass |
| AC27 | `factory/format.md` | `git diff --numstat f52c952..8074957`: 3 added, 0 removed; `state.md` example `reviews` gains `standards: pass`. Judged against the merge base, as the brief says | pass |
| AC28 | `pnpm test` in `factory/dashboard/` | ran on the branch: 80 tests, 80 pass. Ran on `f52c952`'s `factory/dashboard`: 80 tests, 80 pass. Same count | pass (weak: no test reads `CHIPS`, so the one-line change has no red-green; only the count is the proof) |
