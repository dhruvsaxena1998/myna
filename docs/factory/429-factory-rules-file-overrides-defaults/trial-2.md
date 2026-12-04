# Trial 2: job 429, factory rules file that overrides the factory's defaults

Target: `b99e425..HEAD` on `factory/429-factory-rules-file-overrides-defaults`. Spec: `spec.md`. Factory mode.

## 1. Tier

**Low.** No row of `risk.md` matches the changed lines:

- `.claude/agents/*.md`, `.claude/factory/config.md`, `.claude/skills/factory/SKILL.md`, `AGENTS.md`, `docs/adr/0004-software-factory.md`: docs and agent instructions.
- `.gitignore`: one ignore entry.
- `factory/dashboard/server.mjs`, `server.test.mjs`: the dashboard reads a second config file. It isn't app code, IPC, a store or `extension/`.

Panel: architecture, security (general list only: neither *Agent sandbox* nor *Permissions & signing* matched), evidence. Precedent P3 (`factory/dashboard/**`) applies.

## 2. Testimony

### Author witness

The oath answers in `build.md`, Rounds 1 and 2.

### Fresh witness

Answered from the code, the issue and `spec.md` alone. Summary of its answers, one per oath question:

1. **Architecture:** a gitignored `.claude/factory/config.local.md` in the main checkout sits on top of `config.md`, with its merge rules in `config.md` *Local overrides*: a key replaces its value, a Models or Gate row replaces the row with the same name, an unmatched Gate row runs last, an unmatched Models row is ignored, and sentences change nothing. Model order: `--model` flag, local row (pins the stage, reason "pinned by config.local.md"), router, default. The only code is `readConfig(root, localRoot)` in `factory/dashboard/server.mjs`, which reads four keys, once, at start.
2. **Why:** a deterministic local file in `config.md`'s own format. The rejected options were free-text rules in `CLAUDE.md`, editing the committed `config.md`, overriding the skill's other rules and dropping rows.
3. **Assumptions:** every brief carries the local file's absolute path, and if one leaves it out, the builder or router silently ignores the file. The dashboard's multiline `^key:` regex runs over the whole local file, so a prose line or a fenced example starting `port:` would be read as a key. A pinned model need not be in *Allowed*. `mainRoot()` must resolve to the main checkout.
4. **Races & failure:** a model already in `state.md` stays. The dashboard needs a restart to see a change. A missing local file reads as empty. A malformed file falls back in the dashboard and is left to the agents' judgement elsewhere. Nothing Myna stores is touched.
5. **Proof:** the dashboard tests for AC3–AC7 and AC24 (not run by the witness), and `git check-ignore`. The agent rules have only a manual check.
6. **Blast radius:** `readConfig` is called from `start`. The edited files are the agent and skill files, `config.md`, `AGENTS.md`, ADR 0004 and `.gitignore`. A local Gate row can weaken the gate, and only the disclosure line shows it.
7. **Not tested:** the agent behaviour, the regex edge cases (prose `port:` line, quoted values, a key in a fenced example), `mainRoot()` from a worktree, CRLF line endings, and an invalid pinned model.

## 3. Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree |
| 3 Assumptions | **L1:** the author says keys are read only as `key: value` at the start of a line. The fresh witness points out that a prose line or a fenced example in the local file starting `port:` / `tracker:` would also be read, against "sentences change nothing". **L2:** the rules reach the router and builder only if every brief carries the path; a brief without it silently ignores the file. **L3:** a pinned model is not checked against *Allowed*. |
| 4 Races & failure | agree |
| 5 Proof | agree (the author ran the dashboard tests, 80 pass) |
| 6 Blast radius | **L4:** a local Gate row can weaken a check, and only the disclosure line shows it. Is that line carried everywhere the gate result is shown (`build.md`, PR body, the step 7.3 issue)? |
| 7 Not tested | **L5:** the agent-facing rules have no automated test (both witnesses). **L6:** `mainRoot()` when the dashboard starts from a worktree. **L7:** CRLF line endings and quoted values in the local file. |

## 4. Charges

### Phase zero: Verify

25 of 25 criteria proved (`verify.md`); none failing or waiting, no manual rows. Evidence notes AC3 and AC6 are regression guards that don't bite (no mutation turns them red), and filed no charges.

### Phase one: security

P3 checked first. The diff doesn't touch `listen`, `Host` handling or error responses, so there's no P3 charge.

### C1: A local `auto_merge` (or `merge`, `max_rounds`) override can silently widen the merge policy, and nothing discloses it
- prosecutor: security
- class: security
- where: .claude/factory/config.md:73 (merge rules); .claude/factory/config.md:77 (disclosure covers only Gate rows); .claude/skills/factory/SKILL.md step 6.2/7
- evidence: none yet (reading only). The "Saying that a local row changed the gate" rule names only Gate rows. A gitignored local file with `auto_merge: [low, medium, high]` makes the foreman merge high-risk PRs with no approval. The PR body, build.md and the main-check issue say nothing about it. The same applies to `merge:` and to `max_rounds`. An invisible local file weakens a control, and a reviewer reading the PR can't tell.
- experiment: Read the merged-config rules and step 6.4/7 of SKILL.md, and confirm that no record carries a line like `config.local.md overrides: auto_merge` into the PR body or the pack. If none exists, the charge stands. Suggested fix: make the foreman name any overridden key of `auto_merge`/`merge` in the PR body, or ignore widening values.
- spec-change: yes, since it adds a disclosure to what the user sees and the acceptance criteria cover only Gate rows.

Security on the leads: L1 no charge (quality, not security). L2 no charge (a missing path falls back to the committed defaults). L3 no charge (the user's own file, not reachable from the webview, an extension or a model). L4 covered by C1. L5 no charge (quality). L6 no charge (a read path only). L7 no charge (a regex miss falls back to the default).

### Phase one: architecture

Its charges are renumbered C2 and C3 here.

### C2: Merge rules for the local config are prose that five agent files each re-implement, and only the dashboard's four keys are code
- prosecutor: architecture
- class: architecture-debt
- where: .claude/factory/config.md (Local overrides); .claude/skills/factory/SKILL.md steps 2-7; .claude/agents/factory-router.md; .claude/agents/factory-builder.md; factory/dashboard/server.mjs:23
- evidence: none yet. The row-replace, key-replace, unmatched-Gate-row-runs-last and unmatched-Models-row-ignored rules have no code or test. Each brief (router at intake, router after enrich, builder) has to carry the absolute path, and a brief that leaves it out silently ignores the file (L2, L5). Deeper fix: one small merge function (a script or `readConfig` extended to Models and Gate rows) that the foreman calls and whose merged output it passes to subagents, so no agent re-reads or re-interprets the rules.
- experiment: none (debt, not a defect in this change)

### C3: The "gate rows from config.local.md" line can be missing from the PR body when the foreman's own gate run is the one that used a local row
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md step 6.2 (the PR body line is carried only "when `build.md` has it") and steps 6.1 and 7.1 (the foreman's own gate reruns)
- evidence: none yet. The builder writes the line only for its own round. If `config.local.md` was edited after the last build round, the foreman's reruns at 6.1 and 7.1 use a different set of rows, and the PR body then omits the disclosure. Step 7.3 does cover its own run, and only step 6.2 depends on `build.md`.
- experiment: read steps 6.1, 6.2 and 7.1 against the "Saying that a local row changed the gate" rule in config.md. Confirm the PR line follows the gate run that actually produced the PR's gate results, not `build.md`.

Architecture on the leads: L1 no charge (an unlikely edge; AC4 uses a yaml fence on purpose). L2, L5 covered by C2. L3 no charge (a pin outside *Allowed* is documented as intended). L4 covered by C3. L6 no charge (AC7 tests that `start` reads from `root`). L7 no charge (`[\w-]+` stops before `\r`; a quoted value falls back). P3 no charge.

### Phase two: Evidence

**C1:** the charge stands as filed.
- `config.md:73` makes `auto_merge`, `merge` and `max_rounds` overridable.
- `config.md:81` is the only disclosure rule, and it names Gate rows only.
- `SKILL.md:175` (step 6.4) uses the merged `auto_merge` without any disclosure, and step 7 has none either.
- `spec.md:140` (*Out of scope*) excludes recording "any other local setting (models, `auto_merge`)" in `build.md`, the PR or the issue. So the code meets the spec, and the fix needs a spec change.

**C3:** the charge stands.
- `SKILL.md:173` (6.2) carries the gate-rows line into the PR "when `build.md` has it", while the PR's gate results come from the foreman's own run at 6.1 (`SKILL.md:172`).
- 7.1 (`SKILL.md:183`) has no disclosure rule.
- `spec.md:70` (AC23) says the same "when `build.md` has it", so the code meets the spec, and the gap is in the spec.

Own checks: none apply beyond phase zero. Dashboard tests 80/80. No new charges. Nothing left running by Evidence.

## 5. Rebuttal

The author witness is `build.md`, so the fresh witness rebuts.

**C1:** partial rebuttal.
- `spec.md:140` (*Out of scope*) excludes recording "any other local setting (models, `auto_merge`)"; only check names are recorded (Q14, Q21).
- Q1 (`questions.md:147`): the file is local, for "one person on one machine", the same person who runs the factory.
- No evidence against the claim that a widened `auto_merge` goes undisclosed: `SKILL.md` 6.4 uses the merged value silently.

**C2:** Q10 (`questions.md:137-141`), the user chose that all four readers read the file; Q7 and Q12 settled the merge rules. The dashboard's four keys are tested (AC3–AC7, AC24). No test for the prose merge rules: no rebuttal on that part.

**C3:** no rebuttal on the facts. `SKILL.md:173` and AC23 (`spec.md:124`) both say "when `build.md` has it"; the foreman's reruns at 6.1 and 7.1 have no disclosure rule.

## 6. Ruling

The judge's rulings, verbatim:

**C1: guilty (security)**
- why: I read the cited lines and they say what the charge claims. `config.md:73` lets a local file replace `auto_merge`, `merge` and `max_rounds`. The only disclosure rule (`config.md:81`) covers Gate rows only. Step 6.4 (`SKILL.md:175`) uses the merged `auto_merge` and says nothing. So a local file with `auto_merge: [low, medium, high]` gets a high-risk PR merged without approval, and nothing on record shows it. The rebuttal agrees that no disclosure exists. It argues only that the spec allows this (`spec.md:140`, Out of scope) and that the file is a single user's own.
- next: make the foreman name any overridden `auto_merge`, `merge` or `max_rounds` key in the PR body, for example `config.local.md overrides: auto_merge`. Or refuse a value that widens the policy. Either fix changes `spec.md:140` Out of scope.
- spec-change: yes
- escalate: yes

**C2: unproven (architecture-debt)**
- why: the evidence is "none yet" and there is no experiment. Nobody disputes the facts: the prose merge rules have no code or test, and every brief has to carry the path. But no run shows that a brief which drops the path makes the factory ignore the file. The user chose this design in Q10, Q7 and Q12. The dashboard's four keys are tested (AC3–AC7, AC24).
- next: record it as debt; it does not block. To settle it, start the router or builder with a brief that leaves out the `config.local.md` path and check whether a local Models or Gate row gets applied.
- escalate: no

**C3: guilty (quality)**
- why: the input is a `config.local.md` edit made after the last build round that adds or replaces a Gate row. The foreman's rerun at 6.1 (`SKILL.md:172`) then uses that row. But 6.2 (`SKILL.md:173`) writes the `gate rows from config.local.md` line only "when `build.md` has it", and `build.md` doesn't have it, so the PR body reports gate results from a local row without saying so. The rebuttal agrees with the facts.
- next: in 6.2, take the line from the foreman's own 6.1 gate run, not from `build.md`. Do the same if 7.1's run differs.
- spec-change: yes. The fix rewrites AC23 (`spec.md:124`, "when `build.md` has it"), which changes what the user sees in the PR body.
- escalate: yes

Remarks: none.

C1 and C3 go to the user (`spec-change: yes`).

Architecture debt: C2 filed as #430 (`needs-triage`, Architecture follow-ups). Precedents: none proposed; P3 was checked and not hit.

## 7. Verdict

Tier low. Blocking: C1 (guilty, security). C3 (guilty, quality) doesn't block, but the user ruled to fix it with C1. The user ruled both as spec changes (questions.md Q27, Q28): spec.md AC23 rewritten, AC26 added. No manual checks. Issue filed: #430. Next: build round 3, then a retrial of C1 and C3.
