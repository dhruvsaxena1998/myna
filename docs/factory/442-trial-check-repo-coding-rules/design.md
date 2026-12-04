# Design

One new root document, one new prosecutor, edits to five skill and agent files, and one line of the dashboard. No app code changes, and the gate's Rust and app checks have nothing new to test.

## Outputs

| File | Change |
|---|---|
| `CODE_STANDARDS.md` | New. Lead, `## Rules` (R1 to R9), `## Retired`. |
| `.claude/skills/trial/prosecutors/standards.md` | New prosecutor brief. |
| `.claude/skills/trial/SKILL.md` | Step 4 brief and charge schema, step 6 precedents, step 7 blocking rule, a new retro step, *Factory mode* *Ruling* and *Record*. |
| `.claude/skills/trial/risk.md` | *Roster*: the standards line and the panel count. |
| `.claude/skills/trial/judge.md` | How to rule a `standards` charge. |
| `.claude/skills/trial/precedents.md` | *Not a copy* names `CODE_STANDARDS.md`. |
| `.claude/skills/factory/format.md` | Added text only: `## Retro` in *`trial-<n>.md`*, `standards` in the `state.md` `reviews` example. |
| `.claude/skills/factory/SKILL.md` | Step 5: the escalated rule reading. Step 7: the rule proposals after the merge report. *Status of one job*: the proposals still `pending`. |
| `.claude/agents/factory-builder.md` | *Read first* names `CODE_STANDARDS.md`. |
| `AGENTS.md` | The pointer line, and `CODE_STANDARDS.md` in the *Writing* list. |
| `factory/dashboard/src/lib/api.ts` | One `CHIPS` entry. |

`README.md` describes the app, not the factory or the trial, so it doesn't change. `GLOSSARY.md` has no factory or trial terms, so it doesn't change either.

## `CODE_STANDARDS.md`

Write it with [`writing-for-humans`](../../../.claude/skills/writing-for-humans/SKILL.md) (Q9). One `#` heading, `# Code standards`. The lead, before `## Rules`, says in short paragraphs or bullets:

- What it is: the coding rules of this repo, which a person or an agent must judge because no tool enforces them. Code that any agent or session writes follows them. The trial's standards prosecutor checks each change against them.
- The form of a rule: `### R<n>: <rule>`, then `- severity: must | should`, `- paths: <globs>`, and an optional `- why:`.
- Severity: a guilty charge against a `must` rule blocks the merge. One against a `should` rule is recorded, fixed if cheap, and never blocks (Q4).
- Which lines: only the lines a change adds or changes are checked. Old lines in a touched file are left alone (Q5). A new or changed line follows the rule even when the code around it does not (Q12).
- A disputed reading: when the judge can't tell what a `must` rule means for a charge, the user decides, and the rule's text is made clearer in the same job (Q13).
- New rules: the user writes them, or keeps one that a trial's retro proposed (Q11, Q14).
- Promote: when a formatter, linter or test can enforce a rule, that tool takes it over, and the rule moves out of `## Rules` (Q10). There is no cap on the number of rules.
- Ids: a rule id is never used again, so old trial records still point to the right rule (Q6). A rule that leaves `## Rules` keeps one line under `## Retired`: `- R<n>: <rule, short>. Now enforced by <tool or test>.` The next new rule takes the id after the highest one in `## Rules` and `## Retired`.

Then `## Rules`, with these nine rules, in this order, in exactly this form. Each is R1 to R9 of [`research/starter-rules.md`](research/starter-rules.md) with its `evidence:` line removed (it was the case for the rule, not part of it). R3's and R8's notes that were in their evidence lines are folded in as shown, and R5 is narrowed as Q15 says.

```markdown
### R1: Svelte components use Svelte 5 runes and snippets only: no `export let`, `$:`, stores, `on:` handlers or `<slot>`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.svelte.ts`
- why: mixing the legacy and rune models in one app breaks reactivity in ways svelte-check does not flag.

### R2: A Tauri command returns `Result<T, String>` when it can fail, never another error type
- severity: must
- paths: `src-tauri/src/**/*.rs`
- why: the frontend shows the error as text with `String(e)`; a typed error would arrive as an object and print as `[object Object]`.

### R3: The frontend turns an IPC error into text with `String(e)`, not `e.message`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: a command's `Err(String)` rejects with a string, so `e.message` is `undefined` and the user sees nothing. An error that is not from a command (a thrown `Error`) may use `.message`.

### R4: Tauri command names are `domain_verb` in snake_case; event names are kebab-case
- severity: must
- paths: `src-tauri/src/**/*.rs`, `src/**/*.{ts,svelte}`
- why: the name is the contract between Rust and the webview and the extension's fixtures; a one-off style makes it unsearchable and easy to mistype.

### R5: Non-test Rust code does not call `.unwrap()` on input that can fail
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: an unwrap on a file read, a parse, a command's result or input from the user, the webview or the network is what crashes the app. Not charged: `.lock().unwrap()`, `.read().unwrap()` and `.write().unwrap()` (lock poisoning is a bug), `.expect("<why>")`, and an `.unwrap()` with a comment that says why it cannot fail.

### R6: Fire-and-forget `invoke` calls end in `.catch(() => {})` (or a `then(ok, () => {})`), with a trailing comment saying where the failure shows up when it is not obvious
- severity: should
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: an unhandled rejection from a command is silent and leaves an unhandled-promise warning; the empty catch records that dropping it was chosen.

### R7: Every Rust test names the behavior as a sentence in snake_case, with no `test_` prefix, and lives in a `#[cfg(test)] mod tests` at the foot of the file it tests
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: the test list reads as a spec (`a_failed_write_doesnt_fail_the_caller`); a `test_x` name says nothing.

### R8: A new Rust module or Svelte component opens with a comment saying what it is for and the issue that asked for it
- severity: should
- paths: `src-tauri/src/**/*.rs` (`//!`), `src/lib/**/*.svelte` (`<!-- -->` on line 1)
- why: the files are large single-purpose units, and the header is the index of what is where.

### R9: Svelte `<script>` blocks are TypeScript (`lang="ts"`) and props are typed inline on `$props()`, with no separate `interface Props`
- severity: should
- paths: `src/**/*.svelte`
- why: one props style keeps components readable at a glance.
```

Then `## Retired`, holding `None.`

## The standards prosecutor: `prosecutors/standards.md`

Follow the shape of the other prosecutor files (`architecture.md`, `ui.md`): a `#` heading, then what the prosecutor is for, what it hunts, and how it files charges. Write it with [`writing-for-agents`](../../../.claude/skills/writing-for-agents/SKILL.md). It says:

- You check this change against the repo's rules in `CODE_STANDARDS.md`: only the rules in your brief, which are the ones whose `paths` match a changed file. You read; you run nothing. When your brief says no rule matches, return no charges.
- Charge only lines the diff adds or changes. A line that was there before, in a touched file, is not yours to charge (Q5).
- A new or changed line follows the rule even when the code around it does not. Matching the surrounding style is no defence (Q12).
- Read the rule's text and its `why`. Charge what the text says, not what you think the rule should say. When the text could be read two ways for a line, file the charge and say both readings in `evidence`, so the judge can escalate it (Q13).
- Each charge: `class: standards`, `where:` the added or changed line as `file:line`, `rule: R<n> (<severity>)`, and in `evidence` the line's text and the words of the rule it breaks. `experiment: none`.
- A style problem that no rule covers is not yours: the architecture prosecutor charges it as `quality`, and the retro may propose a rule from it.
- Also check every precedent in your brief (the closing line of every prosecutor file).

## The trial skill: `.claude/skills/trial/SKILL.md`

Keep the skill's numbering and voice. Edit only these places.

1. **Step 4, briefs.** After the sentence that lists what each brief contains, add: the standards prosecutor's brief also holds the rules of `CODE_STANDARDS.md` whose `paths` match a file the diff changes, each copied whole; when none match, the brief says so. It is a phase one prosecutor (it runs nothing).
2. **Charge schema.** Add `standards` to the `prosecutor:` list and to the `class:` list. Add a line after `precedent:`: `- rule: R<n> (must | should), if the charge applies a rule of CODE_STANDARDS.md`.
3. **Step 6, precedents.** Add to the precedents bullet: a pattern about style or idiom goes to the retro as a rule proposal (step 8), not to the precedents. Bugs and races stay precedents (Q14).
4. **Step 7, blocking.** Extend the **Blocking** sentence: a guilty `standards` charge whose rule is `must` blocks. A `standards` charge whose rule is `should` never blocks, whatever its ruling and the tier: fix it if it's cheap. The high-tier rule for unproven charges applies to `must` charges as it does to every other class. In the summary to the user, add the rule proposals to the list of what to tell.
5. **New step 8, Retro.** Insert it after step 7 and renumber *Retrial* to 9 (check every reference to "step 8" in the trial and factory skills; today none exists outside the heading, but check). The step:
   - Draft a rule proposal from each guilty `quality` charge about style or idiom: how code is written here. A charge about a bug or a race is a precedent proposal (step 6), never a rule (Q14). Skip anything already in `CODE_STANDARDS.md` or `AGENTS.md`, already proposed in an earlier `## Retro` of the same job, or that a test, a lint or a formatter could enforce (Q10).
   - Write a `## Retro` section as the record's last `##`. One `###` entry per proposal, in the form below. With no proposals, the section holds `None.`.

     ```markdown
     ### R12: <rule, one line>
     - severity: must | should
     - paths: <globs>
     - why: <one line>
     - from: C3
     - decision: pending
     ```

     The draft id is the next id after the highest in `CODE_STANDARDS.md`'s `## Rules` and `## Retired`.
   - A proposal never blocks and is never listed in `blocking`.
   - Trial run by hand: list the proposals with the verdict, and ask the user to keep or drop each. A kept rule goes into `CODE_STANDARDS.md` on `main` as the factory skill's step 7 says (next unused id, ad-hoc docs commit pushed straight to `main`). Write `kept` or `dropped` in the entry's `decision` line.
   - Factory mode: leave every `decision` at `pending`. The foreman asks after the merge.
   - Done when: every guilty `quality` charge is a proposal or was skipped for a reason in one line, and the `## Retro` section exists.
6. **Retrial** (now step 9): it reruns steps 4 to 7, and step 8 for the new round's record.
7. **Factory mode, Ruling.** Add: an escalated `standards` charge about what a `must` rule means also goes to the user, at every tier. The factory stops for it as for a `spec-change: yes` charge (factory skill, step 5).
8. **Factory mode, Record.** Add: the `## Retro` section is the record's last `##` (`format.md`, *`trial-<n>.md`*).

## `risk.md`, *Roster*

Below the ui and ux line, add: **standards** joins every panel, at every tier, when `CODE_STANDARDS.md` has at least one rule under `## Rules`. Then change the closing count: a high trial with a UI change runs at most 8 prosecutors plus the fresh witness and the judge, 10 agents.

## `judge.md`

Add a short paragraph before *Output*:

- A `standards` charge is **guilty** when the cited line breaks the words of the rule it names. Read the rule's text in `CODE_STANDARDS.md` and the cited line before ruling.
- **Acquitted** when the cited line is not one the diff adds or changes, or the line keeps to the rule's text.
- **Escalate** when you can't tell what a `must` rule means for this line. Write down the readings and which ruling each one gives. The user decides, and the rule's text is made clearer in the same job.

## `precedents.md`

In *Not a copy*, make it read: a rule already in `AGENTS.md` or `CODE_STANDARDS.md`, a test or a lint is enforced there.

## `format.md`

Only add (the file's contract). Change no existing line.

- In *`trial-<n>.md`*, after the paragraph on `## Verdict`, add a paragraph: the last `##` is `## Retro` (trials from #442 on): `None.`, or one `### R<n>: <rule>` entry per rule proposal with the lines `- severity:`, `- paths:`, `- why:`, `- from: C<n>` and `- decision:`. `decision` is `pending`, `kept` or `dropped`; a kept rule whose id changed on `main` reads `kept as R<m>`. The dashboard shows it as one more folded section of the record.
- In the `state.md` example, add the line `  standards: pass` to `reviews`, after `architecture: pass`.

## The factory skill: `.claude/skills/factory/SKILL.md`

1. **Step 5, Review.** Add a bullet after the `spec-change` bullet: an escalated `standards` charge about what a `must` rule means: set `waiting: spec-change` (Q16; no new `waiting` value, so `format.md`, the *Notify* need line and the dashboard stay as they are), show the charge to the user and ask them to rule. Record their decision in `questions.md`. Hand it to the builder in the next round with the other spec-change rulings: the builder changes the rule's text in `CODE_STANDARDS.md` on the job branch to say what the user decided, and fixes the code when the user ruled it guilty. That round runs even when the ruling leaves no blocking charge, because the rule's text must still change in this job (Q13).
2. **Step 7, Merge.** Add a step 7.7 after *Suggest the next job*, so it comes after the merge report:
   - When any of the job's `trial-<n>.md` has proposals in `## Retro` with `decision: pending`, ask the user to keep or drop each one. Show each draft rule and the charge it came from.
   - Kept: in the main checkout, add the rule to `CODE_STANDARDS.md` `## Rules` with the next unused id (after the highest in `## Rules` and `## Retired`, as it is on `origin/main` now). Commit and push straight to `main` as an ad-hoc docs commit (`AGENTS.md`, *Worktrees*: work with no ticket).
   - Write `kept`, `kept as R<m>` when the id changed, or `dropped` in each entry's `decision` line, and push the pack to `main` with it (the pack is on `main` once merged, as *Status of one job* says).
   - Append an `events.md` line per decision, stage `pr`: `<time> [pr] foreman: rule R12 kept`.
   - A proposal the user doesn't answer keeps `decision: pending`; *Status of one job* asks about it later (Q17).
   - Nothing here changes the merge: it has already happened.
3. Update the step 7 *Done when* line to add: the user was asked about every rule proposal, and each is kept, dropped or still `pending`.
4. **Status of one job.** Add a reconcile item after *`verify.md` rows marked `waiting`*: when the job is `done` and any `trial-<n>.md` has a `## Retro` entry with `decision: pending`, ask the user to keep or drop each one and handle each answer as step 7.7 does. A proposal still unanswered stays `pending`. A trial record with no `## Retro` (trials before #442) has nothing to ask. The existing *Record* item appends the `events.md` lines and pushes the pack to `main`. Add to its *Done when*: every `pending` proposal of a `done` job was asked about (Q17).

## `factory-builder.md`

In *Read first*, after `AGENTS.md`, add `CODE_STANDARDS.md` (the rules your code follows from round 1). One clause; no other change.

## `AGENTS.md`

- Under *Agent skills*, after *Writing*, add a `### Code standards` section with one line: code you write or change follows `CODE_STANDARDS.md`; the trial checks the lines a change adds or changes against it. Front-load "Code standards", per `writing-for-agents`.
- In *Writing*, add `CODE_STANDARDS.md` to the list of text for people.

## Dashboard

`factory/dashboard/` reads charges only from a trial's frontmatter (`charges`, `blocking`, `tier`) and the `###` heading titles of charge ids (`pack.mjs`, `trialStatus`). It never reads a charge's class or a prosecutor's name from a record, so the new class needs no change, and `## Retro` shows as a folded section like any other (`format.md`, *How the dashboard folds a pack*). A `### R12: …` heading is not a charge id in `charges`, so the title lookup skips it.

The one place that names prosecutors is `CHIPS` in `src/lib/api.ts`, the list of review chips `JobRow.svelte` shows from `state.md` `reviews`. Add `["std", "standards"]` after `["arch", "architecture"]`. A job whose `reviews` has no `standards` key shows the chip as `off`, as it does for any prosecutor not on the panel. No test names `CHIPS`; the existing dashboard tests must still pass (AC28).

## Rules for the builder

- Write `CODE_STANDARDS.md`, the `format.md` additions and the pack with `writing-for-humans`. Write the skill, prosecutor, judge and agent edits with `writing-for-agents`: state what to do.
- Keep R1 to R9's wording as given above. Don't add, merge or reword rules.
- Don't touch `prosecutors/architecture.md` or `ui.md`.
- Don't add a `CODE_STANDARDS.local.md`, or a lookup of one, anywhere.

## Order of steps

1. Read `questions.md`, the trial skill files, `format.md`, the factory skill, `factory-builder.md`, `AGENTS.md`.
2. Write `CODE_STANDARDS.md`. Read it against AC1 to AC8.
3. Write `prosecutors/standards.md`, then the trial `SKILL.md`, `risk.md`, `judge.md` and `precedents.md` edits. Read them against AC9 to AC19, AC22 and AC25.
4. Edit `format.md`; run `git diff main -- .claude/skills/factory/format.md` and check that no line starts with `-` (AC20, AC27).
5. Edit the factory `SKILL.md` (AC16, AC21, AC29), `factory-builder.md` (AC23), `AGENTS.md` (AC24).
6. Add the `CHIPS` entry (AC26). Run `pnpm test` in `factory/dashboard/` and compare the count with `main` (AC28).
7. Gate: the Rust and app checks see no change. Run the gate as `config.md` says and record it.
