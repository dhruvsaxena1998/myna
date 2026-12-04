## Summary

How the builder carries out [`spec.md`](spec.md). The spec is the contract. This file gives the outputs, the rules, the order of steps and the traps found in the code on `main`.

## Outputs

| Output | File | Criteria |
|---|---|---|
| The format | `.claude/skills/factory/format.md` | AC19 to AC30 |
| The writers | `.claude/agents/factory-spec.md`, `factory-enrich.md`, `factory-builder.md`, `factory-router.md`; `.claude/skills/factory/SKILL.md`; `.claude/skills/trial/SKILL.md`; `.claude/skills/trial/prosecutors/evidence.md` | AC31 to AC36 |
| The fixture pack | `factory/dashboard/fixtures/pack/` | AC11 |
| The reader | `factory/dashboard/pack.mjs`, `pack.test.mjs`, `server.mjs`, `server.test.mjs`, `list.test.mjs` | AC1 to AC14, AC16 |
| The contract and the Svelte side | `factory/dashboard/CONTRACT.md`, `src/lib/api.ts`, `src/lib/Overview.svelte`, `src/lib/JobSheet.svelte` only if it must change | AC1, AC2, AC10, AC15 |
| This job's own records | `build.md` in this pack | Rules below |

## Rules

- **Gate.** Run `pnpm --dir factory/dashboard test`, `check` and `build`, not the app gate of `config.md`. Say in `build.md` that the app checks are skipped because the diff holds no app code (#421 `questions.md` Q9). Apply the *Gate* rows of `config.local.md` as usual.
- **This pack is already in the new format (Q2).** `format.md` on `main` does not have it yet, so take the format from the spec's criteria. Write `build.md` with `## Round <n>`, the newest round first, and the `###` entries `What changed`, `Oath`, `Gate`, `Left running`. Write event lines as `YYYY-MM-DD HH:MM [build] builder: <text>`. Give `build.md` one `#` or none.
- **Earlier packs.** Change no file under `docs/factory/` outside this pack (AC17).
- **Remove, do not keep.** Each old-pack rule in AC16 is deleted with its tests. Do not leave it behind a flag or as dead code.
- **Agent files.** Write `format.md`, the four agent files and the skill files with `.claude/skills/writing-for-agents/SKILL.md`. The agent files point to `format.md` for the format and do not restate it. `judge.md` already uses the four ruling words of AC26, so it stays as it is.
- **No new dependency.** `yaml` and `markdown-it` are already installed.
- **No `README.md` change.** It has no section on the dashboard or the factory.
- **No open question.** The owner answered `questions.md` Q4 with (a), so AC27 stands as written. Q5 to Q11 are enrich's fixes, and each is already in the spec.

## Order of steps

1. **`format.md`.** Rewrite the pack table and add the definitions of AC19 to AC29. Update the fold table (AC30), the opening sentence (AC29) and the sentence that lists the fixed formats (`**Answer:**`, the stage-tagged line). Leave *Ids*, *Runtime state*, *Usage records*, *Handoff*, *`main` health* and *Columns* as they are.
2. **The writers** (AC31 to AC36). Each file states its own event line with its stage tag. `factory-spec` writes `[spec]`, `factory-enrich` writes `[enrich]`. The builder writes `[build]`, or the stage its brief names when the foreman starts it at another stage (the rebase of step 6 is `pr`). The router writes the stage of the `state.md` it is given. The foreman's brief to each subagent names the stage word.
3. **The fixture pack**, `factory/dashboard/fixtures/pack/`: `spec.md`, `design.md`, `context.md`, `questions.md` (one open entry, one answered by `user`, one by `enrich`, one superseded), `build.md` and `verify.md` with two rounds, `trial-1.md` with blocking charges, `trial-2.md` with none, and `events.md` with more than five lines over at least three stages. Keep it small: a few lines per section.
4. **The reader, test first.** For each of AC1 to AC14, write the failing test, then the code. Name the AC in the test name.
5. **`CONTRACT.md`, `api.ts` and the Svelte side**, in the same commit as the field they describe.
6. **Remove the fallbacks** (AC16) and convert the temp-folder fixtures of the remaining tests to the new format.
7. **The gate**, then `build.md`.

## The reader: what changes in `pack.mjs`

| Today | After |
|---|---|
| `parseEvents` matches `<time> <actor>: <text>` | Matches only `<time> [<stage>] <actor>: <text>` and returns `stage` with each event; `time`, `actor` and `what` keep their names (AC9) |
| `overview.problem`: two paragraphs of `## Problem` | `overview.summary`: the rendered content of `## Summary`, HTML or null (AC1) |
| `overview.changes`: a list of `{ text, id }` from `## Behaviour` | The rendered content of `## What changes`, HTML or null (AC2) |
| `RULES.spec.h2` opens `Problem` and `Behaviour` | Opens `Summary`, `Problem`, `What changes`, `Must never happen` (AC4) |
| The answer is the paragraph whose text starts `Answer:` | The paragraph that starts with `**Answer:**`; a plain `Answer:` no longer matches (AC5, AC16) |
| The superseded chip comes from a paragraph | From the end of the heading; the title drops the bracketed part (AC6) |
| `trialStatus` reads prose and ruling headings | Reads frontmatter and `## Verdict` only; charge titles keep today's lookup in `###` and `####` headings (AC7, AC8) |
| Evidence reads `state.verify` and `failingRows` | Reads `verify.md` frontmatter `proved` and `failing` (AC3) |
| `frontmatter` throws on bad YAML | Pack files are read through a helper that returns `{}` on bad YAML and drops a field of the wrong type, a `proved` with more proved than criteria included (AC12) |

`packView(pack, state)` no longer needs `state`. Remove the parameter, the argument in `server.mjs` and the sentence in `CONTRACT.md` that says `verify` is read.

## Traps

- **The answer block.** `question()` rewrites the rendered answer with `.replace(/^<p>Answer:\s*/, …)`. markdown-it renders `**Answer:**` as `<p><strong>Answer:</strong> …`, so that pattern no longer matches. Without a change, the answer loses its `answer` class or shows the label twice. AC5 pins one bold label. The paragraph is found today by its plain text (`textOf`), which drops the bold, so a plain `Answer:` would still match. Look at the paragraph's first inline token instead: it must be the `strong` that holds `Answer:`.
- **`frontmatter` is shared.** `server.mjs` uses the same `frontmatter` function for `state.md` and `main.md`. Add the safe helper for pack files. Do not change what the server gets for `state.md`.
- **`cut(latest.verdict, 180)`** throws when the verdict is null and `blocking` is set. AC8 wants an empty line there.
- **Event fixtures in other tests.** `server.test.mjs` (the `parseEvents` test, the job fixtures near lines 29 and 531) and `list.test.mjs` write unstaged lines. Convert them, or the row tests lose their last event.
- **`TrialCard.charges[].ruling` and the ids** come from YAML and may be numbers or other types. The contract marks them as text, so make them strings before they leave the renderer.
- **The injection test (AC14)** must put markup in the frontmatter values too. A YAML value such as `tier: "<script>"` is not `low`, `medium` or `high`, so it is absent. Use a `charges` id, a `charges` ruling and a `failing` id to carry markup through.
- **A second `#`.** `parse()` drops only a `#` that is the first thing in the file. The new format has one `#` or none, so no code changes here. The fixture pack's files follow that rule.
- **This job's own pack on the board.** After the reader changes, open this pack in the dashboard once (`pnpm factory:dash`). It is the first real pack in the new format. Record what you saw under `What changed`.
