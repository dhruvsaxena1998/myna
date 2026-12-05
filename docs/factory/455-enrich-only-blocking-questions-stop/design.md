# Design

The job changes text that agents read, one line of ADR 0004, three wiki pages and one function of the dashboard's pack renderer. It writes no script and makes no network call. The one `gh` call it describes (AC29) is run later by a foreman, by hand, for a job that cuts its scope.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `.claude/skills/factory/format.md` | *`questions.md`*: the `**Blocking:**` line, the labelling rule, the `**Taken for the build:**` line. *Rounds*: `### Defaults taken`. *Runtime state*: `blocking_questions`. One sentence on packs before #455. | AC1, AC2, AC8, AC13, AC34, AC35 |
| `.claude/agents/factory-spec.md` | One sentence in the paragraph on open questions. | AC2, AC3 |
| `.claude/agents/factory-enrich.md` | The labels, the `Cut scope: …?` question, the approved cut, the `events.md` lines, *Return*. | AC2, AC4 to AC7, AC9 to AC12, AC24, AC30, AC31 |
| `.claude/agents/factory-builder.md` | One bullet under *How you work*, and `### Defaults taken` in the list of round entries. | AC33 to AC36 |
| `.claude/skills/factory/SKILL.md` | *Commands* (the `approve` row), *Every step* (*State*, *Notify*, *Questions*), *Receipts*, steps 2, 3, 4 and 6, and one new paragraph, *An overridden default*. | AC14 to AC23, AC25 to AC28, AC32, AC37 to AC40, AC42 to AC44, AC49, AC50 |
| `.claude/skills/factory/trackers/github.md` | One row, *Cut scope*. | AC29 |
| `AGENTS.md` | One clause in *Factory*. | AC41 |
| `docs/adr/0004-software-factory.md` | One new consequence. | AC51 |
| `factory/dashboard/pack.mjs` | The `blocking` chip in `question()`. | AC45 to AC48 |
| `factory/dashboard/pack.test.mjs` | Tests for AC45 to AC48. | AC45 to AC48 |
| `factory/dashboard/CONTRACT.md` | The chip, in *Chips* and *Not folds*. | AC45 |
| `docs/wiki/factory/stages.md`, `pack.md`, `dashboard.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | the trial's wiki check |

Not changed: `.claude/skills/trial/`, `.claude/factory/config.md`, every other ADR, `GLOSSARY.md`, `README.md`, every `.svelte` file, `factory/dashboard/src/`, `factory/dashboard/fixtures/` (AC48), all app code.

## Rules for the builder

- Write `SKILL.md`, the agent files, `AGENTS.md` and the tracker row with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md): say what to do, and keep each rule in one place. Write `format.md`, `CONTRACT.md` and the wiki pages with [`writing-for-humans`](../../../.claude/skills/writing-for-humans/SKILL.md).
- The labelling rule lives only in `format.md`, *`questions.md`* (AC2). The agent files and `SKILL.md` point to it.
- The `**Blocking:**` line keeps the form the owner chose in Q4, with its dash: `**Blocking:** yes — <reason>`. Do not replace the dash.
- In `format.md`, add lines only. The sentence "An open entry has no answer paragraph: the question, the options and the recommendation." stays, and the new lines come after it.
- Change no sentence of `SKILL.md` that these steps do not name.
- AC20, AC40 and AC41 follow the owner's answers to Q10 and Q9. Both are option (a), the option the rows were written with.

## Order of steps

### 1. `format.md`

Under *`questions.md`*, after the list that ends with the superseded tag, add:

- The line. From #455 on, an open entry has `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` as the first line under its heading. The reason is one line. A label the owner set ends with `(user)`.
- The rule, in the words of AC2.
- What the line means for a reader: an open entry with no `**Blocking:**` line counts as blocking.
- The `**Taken for the build:** <the option taken>` line: the builder adds it under the `**Blocking:**` line of a non-blocking entry when it takes the recommended option. The entry stays under `## Open`, with no answer paragraph, until the owner answers it.
- Each of the two lines is a paragraph of its own, with an empty line after it, as `**Answer:**` is. Without the empty line, GitHub and the dashboard join the lines into one.
- An example entry with both lines.
- One sentence: a pack from before #455 has no `**Blocking:**` lines and no `### Defaults taken` entry.

Under *Rounds*, add `### Defaults taken` to the list of a build round's entries, after `### What changed`: one line per default, `Q<n>: <title>: <the option taken>`, or `None.`

In the `state.md` example, add `blocking_questions: 0` on the line after `open_questions: 0`.

### 2. `factory-spec.md`

In the paragraph "Don't decide anything the user didn't", add one sentence: give each open question you write its `**Blocking:**` line, by the rule in `format.md` (*`questions.md`*). In *Return*: `needs` names only the blocking questions, and is `none` when you wrote no blocking question (AC3).

### 3. `factory-enrich.md`

- A new check 10, **Labels**: every entry under `## Open` has a `**Blocking:**` line that matches the rule of `format.md`. Correct a wrong label and add a missing one. Leave a `yes` line that ends with `(user)` as it is. A non-blocking entry names one recommended option. An entry with none is blocking.
- In "Only the user can decide it": the entry gets its `**Blocking:**` line.
- The split sentence: a `Split into: …?` question is `**Blocking:** yes`.
- A new paragraph, the cut. The brief names the cycle as `cycle <n> of <max_rounds>`. In the last cycle, when a blocking question stays open, write one more open question titled `Cut scope: …?`, labelled `**Blocking:** yes`. It names the criteria and the parts it would drop, and the blocking questions that the cut removes.
- A new paragraph, an approved cut. The answer of a `Cut scope: …?` entry starts with `Approved` or `Declined` (step 5). When a `Cut scope: …?` entry under `## Answered` is approved and `spec.md` still holds the criteria it names: remove those criteria from `spec.md`, remove what serves them from `design.md`, add the dropped part to `## Out of scope` with the issue link from the entry, update the counts in `## Summary`, and keep the ids of the other criteria. Move each open question about a dropped part to `## Answered` with `**Answer:** Not needed. Its part was cut (Q<n>). (enrich)`.
- The `events.md` lines of AC12.
- *Return*, as AC9, AC10 and AC11 say.

### 4. `factory-builder.md`

One new bullet under *How you work*, **Defaults**:

- At the start of each round, read `## Open` in `questions.md`. For each entry labelled `**Blocking:** no`, the recommended option is the choice for the build.
- Add `**Taken for the build:** <the option taken>` under the entry's `**Blocking:**` line, once. Leave the entry under `## Open` and write no `**Answer:**` paragraph.
- List every default in `### Defaults taken` of this round, in every round.

Add `### Defaults taken` to the list of round entries, after `### What changed`, with its line format and `None.`

### 5. `SKILL.md`

- **Commands.** The row of `/factory approve <id>` reads "Merge a medium or high PR, or a PR with defaults taken, after the user's review (step 7)." (AC40).
- **Every step, State.** After each change to `questions.md`, set `open_questions` and `blocking_questions` (AC14).
- **Every step, Notify.** The `<need>` of `questions` and the example message (AC15).
- **Every step, Questions.** The foreman never asks the owner to confirm a label and never waits on a non-blocking question (AC17). Moving a question to blocking (AC18).
- **Receipts.** After the sentence "Open a file it names only when `needs` is not `none`…", add that the foreman reads `## Open` of `questions.md` also when `needs` is `none`, to count the questions and to list the non-blocking ones (AC49).
- **Step 2.** After `factory-spec` returns (AC19). The sentence on a deferred interview answer stays: such an entry has no label, so it counts as blocking and the job still pauses.
- **Step 3.**
  - The brief names the cycle (AC23).
  - On `fail`, the foreman asks the blocking questions and lists the others (AC16). It reads all of `## Open` for this, not only the entries the receipt names.
  - On `pass`, when the receipt's `counts` shows open questions, the foreman reads `## Open` and lists them in chat (AC20).
  - Replace "After `max_rounds` failed cycles, set `waiting: questions` and tell the user what's left." with the cap rule (AC25, AC26), the two ways on (AC27, AC28) and the wait (AC32). A cycle is failed when enrich returns `fail`. A fresh set starts the count at 1. The foreman starts the `**Answer:**` paragraph of the `Cut scope: …?` entry with `Declined` (AC27) or `Approved` (AC28), so that enrich can tell the two apart.
  - An answer to a non-blocking question after `pass` and before the first build round (AC50). It applies also while the job is at `waiting: high-risk-start`.
  - *Done when* (AC21).
- **Step 4.** The count before each round (AC22), as the step's first sentence.
- **Step 6.** The count before the PR (AC39), the `Defaults taken` list and its check in step 6.2 (AC37, AC38), and the merge rule in step 6.4 (AC40).
- **An overridden default.** One new paragraph after *A failing gate at step 6.1 or 7.1*, written like it (AC42, AC43, AC44). It applies from the start of the build until the merge. An answer that is the default taken changes neither `stage` nor `waiting` (AC44). When the rounds are used up, the job stops at `waiting: rounds-exhausted` with the override as the open charge, as for every other charge.

### 6. The tracker row, `AGENTS.md` and the ADR

- `trackers/github.md`: the *Cut scope* row after *Split into child jobs* (AC29). Add *Cut scope* to the sentence that names the issue bodies written with `writing-for-humans`.
- `AGENTS.md`, *Factory*, first bullet: after "Low risk merges itself", add the clause of AC41.
- `docs/adr/0004-software-factory.md`, *Consequences*: one new bullet after "Each round is limited", in the words of AC51, ending with `(#455)`. Change no other sentence.

### 7. The dashboard

In `question()` of `factory/dashboard/pack.mjs`:

- Find the label the way `bold()` finds `Answer:`: a paragraph whose first inline tokens are a bold `Blocking:`, followed by text that starts with ` yes`.
- Add `<span class="chip chip-red">blocking</span>` to `chips` only when `sec === "Open"` and that paragraph exists. `chip-red` is already in `src/app.css`, so no style and no `.svelte` file changes.
- Leave the body as it is. An open entry already shows its whole body, so the `**Blocking:**` and `**Taken for the build:**` lines show (AC47).

Write the tests first, in `pack.test.mjs`, with the `qhtml` and `questions` helpers that file already has. Name the AC in each test name. Do not edit the fixture pack (AC48).

Update `CONTRACT.md`: the chip in *Chips*, and in *Not folds* that an open entry's `<h3>` holds it.

### 8. The wiki pages

Update the three pages of [`context.md`, *Wiki pages*](context.md#wiki-pages) in the commits that change what they describe, in the format of `docs/wiki/README.md`, *Page format*. Each new line links this pack.

## Checks

- The gate of `.claude/factory/config.md` runs as for every job that changes code. It does not run the dashboard's tests.
- Run `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` yourself, and record both in `### Gate` of `build.md` as two more lines, with the test counts before and after.
- For AC8, read `git diff $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md` and confirm that every removed line comes back with the same field or format.
