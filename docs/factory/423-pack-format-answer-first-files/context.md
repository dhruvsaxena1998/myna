## Decisions

- [Issue #423](https://github.com/dhruvsaxena1998/myna/issues/423): the job. It is the second half of #421 and closes #408.
- [`questions.md`](questions.md): Q1 to Q3 are the owner's answers and the spec's authority. Q3 removes every old-pack fallback from the taken criteria. Q4 is the owner's answer on the stage of a line written after a job ends. Q5 to Q11 are enrich's fixes.
- [Issue #408](https://github.com/dhruvsaxena1998/myna/issues/408) and its first comment: the section names of the new format and the answer-first rules (AC19 to AC28).
- #421's pack, on branch `origin/factory/421-dashboard-job-list-and-a`, folder `docs/factory/421-dashboard-job-list-and-a/`: the source of the criteria (its AC29 to AC31, AC38 to AC40, AC44, AC52, AC53, AC56, AC57, AC62 to AC78). Its `questions.md` Q1 to Q21 give the reasons: Q8 (the verdict stays in `trial-<n>.md` until #409), Q9 (the dashboard-only gate), Q12 (the six stage words), Q13 (*Must never happen* starts open), Q19 (what `proved` and `failing` count), Q20 (the writer lines).
- [`docs/factory/422-dashboard-job-list-and-a/`](../422-dashboard-job-list-and-a/): the first half, merged as #427. It built the renderer module and `CONTRACT.md` on today's packs. Its spec holds the criteria for the trial card, the fold behaviour and the chips that this job leaves as they are.
- [`docs/factory/429-factory-rules-file-overrides-defaults/`](../429-factory-rules-file-overrides-defaults/): added `config.local.md`. Its lines in `factory-builder.md`, `factory-router.md` and `SKILL.md` stay (AC33).
- [Issue #409](https://github.com/dhruvsaxena1998/myna/issues/409), open, not this job: trial rounds as folders. AC26 keeps `tier`, `blocking` and `charges` stable for it.
- [Issue #406](https://github.com/dhruvsaxena1998/myna/issues/406), not this job: the Timeline that draws the stage this job parses.
- [ADR 0004](../../adr/0004-software-factory.md): the pack is committed and the dashboard is read-only. It writes no job file, so the format is the only link between the writers and the board.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility* and *Factory*: the add-only habit that AC29 applies to pack fields from here on. A pack is not data Myna stores, so Q3 breaks no rule there. The factory and trial skills have no `SOURCE.md`, so they are edited directly.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the rows behind the spec's *Risk*.
- [`.claude/factory/config.md`](../../../.claude/factory/config.md): the app gate that this job replaces with the dashboard's three commands.

## Glossary

`GLOSSARY.md` defines no factory terms. These are the words this pack uses.

| Word | Meaning |
|---|---|
| Owner | The person who reads the dashboard and approves merges. |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/`. |
| New format | The pack format that AC19 to AC29 define. |
| Old pack | A pack file that is not in the new format. Every pack of a job before #423 is one. |
| Writer | Whatever writes a pack file: a factory agent, the foreman or the trial skill. |
| Reader | The dashboard's renderer, `factory/dashboard/pack.mjs`. |
| Field | One value the reader takes from a pack: a frontmatter key, a named section or a part of a line. |
| Absent | A field that is missing or malformed. |
| Empty state | What the dashboard shows for an absent field. AC3 and AC8 list them. |
| Lead | The text above a file's first `##`: counts and the items that need the owner. |
| Round | One build and its review. `## Round <n>` in `build.md` and `verify.md`. |
| Stage tag | The `[<stage>]` part of an event line. |
| Check tag | `[test]`, `[reading]`, `[screenshot]` or `[after apply]` in the *Check* column of a criterion. |
| Charge, ruling, verdict, blocking, tier | The trial skill's words, as `.claude/skills/trial/SKILL.md` uses them. |

## Code

- [`factory/dashboard/pack.mjs`](../../../factory/dashboard/pack.mjs): the reader. `parseEvents`, `frontmatter`, `RULES`, `question()`, `trialStatus`, `failingRows` and the Overview block of `packView` are what this job changes or removes.
- [`factory/dashboard/pack.test.mjs`](../../../factory/dashboard/pack.test.mjs): its tests. `fixturePack` builds an old-format pack in a temp folder. The tests named AC29, AC30, AC31, AC45 and AC54 pin old-pack rules that Q3 removes.
- [`factory/dashboard/CONTRACT.md`](../../../factory/dashboard/CONTRACT.md): the one place that states the reader's HTML and JSON contract with the Svelte side, and which fields are HTML (AC15).
- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): calls `parseEvents` for each job row and `packView(job.pack, job)` for the sheet. It shares `frontmatter` with the reader for `state.md`.
- [`factory/dashboard/server.test.mjs`](../../../factory/dashboard/server.test.mjs) and [`list.test.mjs`](../../../factory/dashboard/list.test.mjs): hold unstaged event lines in their fixtures.
- [`factory/dashboard/fixtures/`](../../../factory/dashboard/fixtures/): holds the usage fixture. The new-format fixture pack goes beside it (AC11).
- [`factory/dashboard/src/lib/Overview.svelte`](../../../factory/dashboard/src/lib/Overview.svelte): shows *The problem* and the *What changes* list today (AC1, AC2).
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): the client's types for `Event`, `Overview` and `TrialCard`.
- [`factory/dashboard/src/lib/JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte): draws the trial cards and the Timeline list from the reader's values.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the format to rewrite. Its fold table is already out of date for `questions.md` since commit `67fc7ef`.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): *Status of one job* (changes `verify.md` rows and has an event example), *Every step* › Events, step 2 (the interview and what `factory-spec` writes), step 3 (the high-risk check), step 5 (manual rows), step 6 (the PR body takes the matrix).
- [`.claude/agents/factory-spec.md`](../../../.claude/agents/factory-spec.md), [`factory-enrich.md`](../../../.claude/agents/factory-enrich.md), [`factory-builder.md`](../../../.claude/agents/factory-builder.md), [`factory-router.md`](../../../.claude/agents/factory-router.md): the writers. Each holds a literal event line without a stage.
- [`.claude/skills/trial/SKILL.md`](../../../.claude/skills/trial/SKILL.md): *Factory mode* and step 7 *Verdict* (AC35). [`prosecutors/evidence.md`](../../../.claude/skills/trial/prosecutors/evidence.md), *Verify* (AC36). [`judge.md`](../../../.claude/skills/trial/judge.md): the four ruling words that `charges` holds.
