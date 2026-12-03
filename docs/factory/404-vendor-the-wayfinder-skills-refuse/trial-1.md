# Trial 1: job 404, round 1

Target: `$(git merge-base main HEAD)..HEAD` on `factory/404-vendor-the-wayfinder-skills-refuse`. Spec: `spec.md`. Factory mode.

## 1. Tier

**Low.** No row of `risk.md` matches: the diff adds `.claude/skills/{wayfinder,to-spec,to-tickets}/{SKILL,SOURCE}.md`, edits `.claude/skills/factory/SKILL.md` (Markdown instructions), and the pack. No stored data, IPC, concurrency, sandbox, permissions, extension or frontend files.

Roster: architecture, security, evidence. No ui/ux (no `src/routes/`, `.svelte` or `extension/`). Security hunts the general list only (neither *Agent sandbox* nor *Permissions & signing* matched).

Precedents: none apply (P1 `docs/factory/**/apply.sh, scripts/**`, P2 `docs/factory/**/migration/**, **/*.md sent with gh`: no matching path in the diff).

## 2. Testimony

### Author witness

The oath in `build.md`, Round 1.

### Fresh witness

1. **Architecture.** Changed `.claude/skills/factory/SKILL.md` (prompt text only) and added `.claude/skills/{wayfinder,to-spec,to-tickets}/` with `SKILL.md` and `SOURCE.md`. No Rust, DB or app code. Intake step 1.1 now stops on any label starting `wayfinder:` (map, research, prototype, grilling, task), whatever other labels or state, tells the user to use `/wayfinder`, writes nothing to the tracker. `--yolo` removed from the argument hint, the flags line, the spec step and the high-risk-start condition (now always applies on high risk). State flow unchanged; new skills load only on `/wayfinder` etc. (`disable-model-invocation: true`).
2. **Why this approach.** Alternatives: rely on the user-installed plugin; enforce the refusal in code; keep `--yolo` opt-in. Can't confirm the builder's reasons; `SOURCE.md` says "Vendored so the repo works without user-installed plugins", matching the other vendored skills. Prose refusal matches how `wontfix` is refused; the factory has no code-level intake.
3. **Assumptions.** Intake reads labels via tracker *Read*; if a label name differs (e.g. `wayfinder: map`) the refusal doesn't fire. Names match `docs/agents/issue-tracker.md` 26-29. The refusal is an LLM following instructions, not enforced. 1.3.1 is the intended version. `to-spec` line 9 references `/setup-matt-pocock-skills`, not vendored. Nothing else passes `--yolo` (grep of `.claude/`, `docs/agents/`; other hits only in packs, a wiki research note, the 402 spec).
4. **Races & failure.** No concurrency or stored data. Refusal happens before worktree/`state.md`, writes nothing. An in-flight `--yolo` job at `high-risk-start` now waits for confirmation (intended). A `wayfinder:*` issue also labelled `in-factory`/`ready-for-agent` is refused and keeps its labels.
5. **Proof.** `diff` of each vendored `SKILL.md` against the 1.3.1 cache: empty (run). `SOURCE.md` in all three; `openai.yaml` the only upstream file omitted. `disable-model-invocation: true` in all three. `grep -rn yolo .claude`: nothing. Not run: `/factory <wayfinder:map issue>`.
6. **Blast radius.** Every `/factory` run reads the skill; intake and spec-pass change for all jobs. Every job now gets the interview; high-risk specs always stop before build. Three user-invoked slash commands added. No README change; nothing user-visible in Myna. Not checked: `format.md`/dashboard references to `--yolo` (grep of `.claude/skills/factory` found none).
7. **Not tested.** The refusal itself (needs a live `/factory` on a `wayfinder:*` issue, also via free-text *Create*). The vendored skills running in this repo. Whether `/setup-matt-pocock-skills` resolves. Byte-compare against a canonical remote copy (only the local cache). The label list against `gh label list`.

## 3. Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree (witness's alternatives are consistent with Q1–Q3 in `questions.md`) |
| 3 | **L1:** vendored skills reference `/setup-matt-pocock-skills`, which isn't vendored (all three `SKILL.md` mention it). **L2:** refusal depends on the exact `wayfinder:` prefix; foreman checked `gh label list`: `wayfinder:{map,research,prototype,grilling,task}` exist, all match. **L3:** the plugin's own skills share these names on machines that have it installed (author only). |
| 4 | agree, plus **L4:** a refused `wayfinder:*` issue that already carries `in-factory` keeps it (witness only). |
| 5 | agree |
| 6 | agree |
| 7 | **L5:** no live `/factory` run on a `wayfinder:*` issue (both). **L6:** vendored skills not exercised in this repo (witness). **L7:** only compared to the local plugin cache, not a canonical upstream (both). |

Acceptance matrix: `verify.md` Round 1, 15/15 proved, no weak proofs.

## 4. Charges

Phase zero (Evidence, Verify): 15/15 proved, no charges (`verify.md` Round 1). AC2 and AC10 shown to bite by mutation.

Phase one:

- **architecture:** no charges. L1: fallback pointer ("if not provided"); `docs/agents/issue-tracker.md` already has the section the skills consult; editing upstream text is out of scope. L2: names match `issue-tracker.md` and `gh label list`; prefix rule covers future types. L3: install state on the owner's machine; out of scope. L4: no tracker write by design (Q3). L5: same mechanism as the `wontfix` stop; text matches AC6–AC8. L6: byte-identical, manual-invocation only; exercised by later #400 tickets. L7: AC2 proved byte-for-byte against the 1.3.1 cache the spec names.
- **security:** no charges. L1: dangling reference grants no access, writes nothing. L2: a missed label falls back to existing behaviour; not a security issue. L3: same upstream text, user-invoked only; no new reach. L4: fail-closed, leaks nothing. L5: the refusal can only stop work; removing `--yolo` tightens gates. L6: no shell commands, URLs, local paths or external fetches (grep clean). L7: provenance in `SOURCE.md`; no injected instructions found.

Phase two: no experiments requested; not run.

Foreman check of the open "not checked" item: `git grep -il yolo -- .claude factory/dashboard/src factory/dashboard/*.js factory/dashboard/*.mjs` prints nothing.

## 5. Rebuttal

No charges.

## 6. Ruling

No charges to rule on. No architecture debt filed. No precedents applied or proposed.

## 7. Verdict

**Tier low. No blocking charges.** No manual checks. No issues filed. No Evidence worktree was created; nothing left running.
