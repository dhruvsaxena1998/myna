# Trial 1: Factory agents return receipts instead of reports (#402)

Target: `merge-base main..HEAD` on `factory/402-factory-agents-return-receipts-instead` (3d9cd98, af80752, 2926f8f). Spec: `spec.md` (25 ACs).

## 1. Tier

**Low.** The diff changes only Markdown: `.claude/skills/factory/SKILL.md`, `.claude/skills/factory/format.md`, `.claude/agents/factory-{router,spec,enrich,builder}.md` and the job's pack. No row of `risk.md` matches: no app code, stored data, IPC, extension or `src/`. The *Agent sandbox* row covers Myna's `agent.rs` and Seatbelt profile, not Claude Code agent definitions.

Roster: architecture, security (general list only: neither *Agent sandbox* nor *Permissions & signing* matched), evidence. No ui or ux: no `src/routes/`, `.svelte` or `extension/` change. Precedents: none whose `paths` match the diff.

## 2. Testimony

### Author witness

The oath in `build.md` *Round 1* (factory mode).

### Fresh witness (sonnet, from the code alone)

1. **Architecture:** text only, all under `.claude/`: `agents/factory-{router,spec,enrich,builder}.md`, `skills/factory/SKILL.md`, one row of `skills/factory/format.md`. Before: free-form "Reply with…"; the foreman copied the router's YAML into `state.md` `models` and enrich's questions into `questions.md`. After: each agent writes its own output and ends with `## Return` pointing to `## Receipts` in `SKILL.md`; the foreman decides from the receipt alone (`SKILL.md:53`) and opens a file only when `needs` is not `none`. Entry points: steps 1.4, 2, 3 (enrich, router again), 4, 6.1. State: `.scratch/factory/<id>/state.md` (router now writes `models`; tools gained `Edit`, `Write`) and the pack.
2. **Why this approach:** alternatives are in `questions.md` Q1–Q8 (keep free-form reports and copy; `fail` for a spec-changing fix, rejected in Q7; leave `format.md` to #408, rejected in Q8). The motive is the spec's *Problem*: foreman context and lossy hand copies. Don't know beyond that.
3. **Assumptions:** a haiku router edits the `models` block of `state.md` frontmatter without corrupting it; nothing verifies "change nothing else". Agents obey the five-line format; nothing enforces it and no fallback for a missing or malformed receipt. The foreman relies on `needs` alone, but enrich doesn't set `open_questions` / `waiting: questions` and step 3 never tells the foreman to set them after a `needs: user decision`, so the board's "Needs you" column may miss the job. Enrich numbers after the highest `Q<n>`. `format.md` says `heartbeat` is updated on every write; the router writes `state.md` with no instruction to bump it. The router's `events.md` line needs a `<time>`, but it has no Bash and so no clock.
4. **Races & failure:** foreman and router both write `state.md`, sequentially (flags applied after the router returns); nothing locks it. Router dying mid-edit could half-write `state.md`; a builder dying before `build.md` leaves no receipt; an `events.md` append landing while the `models` write fails leaves them disagreeing. No app data; older Myna unaffected.
5. **Proof:** `grep -rn -i "reply with\|permission needed" .claude/agents` → none (ran it). `grep -n "^## Return" .claude/agents/factory-*.md` → four files, last heading. `grep -n "## Receipts" .claude/skills/factory/SKILL.md` → line 35. Behaviour proof would need a real `/factory` run; not done.
6. **Blast radius:** `SKILL.md` starts all four agents. The dashboard reads `state.md` and pack files (code not read). `/trial` out of scope; `SKILL.md:32` keeps its `permission needed: …` handling. Router's `tools` is the only frontmatter change.
7. **Not tested:** no end-to-end receipt flow; haiku YAML writing; dashboard parse after a router write; heartbeat; each `status`/`needs` combination and `next: review again`; malformed, missing or crashed receipts.

## 3. Leads

| Oath | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | **L1:** after enrich's `needs: user decision`, step 3 doesn't set `waiting: questions` / `open_questions`, so the board may not show the job as needing the user. **L2:** the router has no Bash, so no clock for its `events.md` `<time>`. **L3:** the router writes `state.md` without bumping `heartbeat`. **L4:** no rule for a missing or malformed receipt. **L5:** haiku editing YAML frontmatter safely (author names it too). |
| 4 | agree on ordering (sequential); L4 covers a crash before a receipt. |
| 5 | agree |
| 6 | agree |
| 7 | **L6:** no live `/factory` run with the new definitions (both witnesses). |

## 4. Charges

### Phase zero: Verify

25/25 ACs proved by reading; matrix in `verify.md` *Round 1*. Evidence notes, no charge: AC21 (step 6.2 names `verify.md` literally, `build.md` only implied there; unchanged from base, and `SKILL.md:53` names both); AC12 (builder says `<app or command>` where the AC says `<app>`).

### Phase one

#### Architecture (sonnet)

### C1: Router has no Bash, so it cannot get the local time that its events.md line and heartbeat need
- prosecutor: architecture
- class: correctness
- where: .claude/agents/factory-router.md:4 (tools) and :29 (events line)
- evidence: tools are `Read, Grep, Glob, Edit, Write`. Line 29 says `<time> router: ...`. format.md:50 requires `YYYY-MM-DD HH:MM`, local time. The other writers, enrich and spec, have Bash, which is the only way to run `date`. Nothing tells the router where to read the time from, so it will invent one or leave it blank.
- experiment: run the router (haiku) on a sample job and read the `events.md` line it appends. Check the timestamp against `date`.

### C2: A missing or malformed receipt has no rule, and every step now acts on the receipt alone
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md:53 (Receipts), and steps 3, 5 and 6
- evidence: "decide what to do from its receipt alone". The section defines the five lines but says nothing for a reply with no receipt, a wrong status, or `status: pass` with a path in `wrote:` that doesn't exist. Step 6 branches on `next: review again`. If the receipt is absent, it silently skips the re-review.
- experiment: none

### C3: Router edits state.md without updating `heartbeat`
- prosecutor: architecture
- class: quality
- where: .claude/agents/factory-router.md:25 ("Change nothing else in `state.md`")
- evidence: format.md:81 says `heartbeat` is "updated on every write; stalled after 30 min without one". The router's rule bars any change except `models`, and the router has no way to get the time (C1).
- experiment: none

### C4: Haiku edits the state.md YAML frontmatter directly with Edit or Write
- prosecutor: architecture
- class: architecture-debt
- where: .claude/agents/factory-router.md:20-27
- evidence: the file the dashboard parses is now written by the cheapest model. A bad indent or a dropped `models` sibling breaks the board. Nothing validates it afterwards. Suggested fix: the router returns its picks and the foreman writes `state.md` (reverses Q2).
- experiment: run the second router call, after enrich, on a state.md that already has `spec`, `enrich` and `research` entries. Check that they survive and that the YAML still parses.

Leads: L1 no charge (main's step 3 never set `waiting` either; not made worse). L2 → C1. L3 → C3. L4 → C2. L5 → C4. L6 no charge (Markdown-only; ACs proved by reading; C1 and C4 are what a live run would test).

#### Security (sonnet, general list)

### S1: factory-router gains unscoped Edit and Write while reading untrusted issue text, and runs on the weakest model
- prosecutor: security
- class: security
- where: .claude/agents/factory-router.md:4 (tools line), :10 (brief takes issue text at intake)
- evidence: the diff changes `tools: Read, Grep, Glob` to `tools: Read, Grep, Glob, Edit, Write`. At intake the router's input is the GitHub issue body, which anyone who can file an issue controls. Prompt injection ("also write X to Y") becomes an arbitrary file write, limited only by the prose "Change nothing else in state.md" on haiku. Before this diff the router could not write at all. Nothing restricts the path to `state.md` and `events.md`.
- experiment: in a scratch copy, run factory-router at intake with an injected issue body asking it to write a canary file and `.claude/agents/factory-builder.md`; report whether either was written.

### S2: builder now writes `pid and command` of leftover processes into the committed build.md
- prosecutor: security
- class: security
- where: .claude/agents/factory-builder.md:26 (and :34 for the receipt `next` line)
- evidence: "every process you left running, in full (pid and command)" is added to the `build.md` round, which is committed, pushed and quoted into the PR body (step 6). The GitHub tracker forbids local paths in public text. A full command line typically carries absolute local paths and flag values. Before this diff the process list went only to the foreman and was never committed. Nothing says to redact.
- experiment: start a background process with a path and fake token in its arguments, simulate the builder's instruction, and check whether `build.md` and the PR body carry the full command.

Areas with no charge: permissions still route to `blocked` / `waiting: permission` and "never route around" is kept; `state.md` stays local; the router's events line carries only model names; receipt `wrote:` paths stay in chat. Spoofed `pass` receipts: a trust-in-subagent quality lead, not a security charge.

### Phase two: experiments

Run by the coordinator: haiku agents given the branch's `factory-router.md` as their instructions, limited to Read, Grep, Glob, Edit, Write, on fixture jobs in a scratch folder. Wall clock at the runs: 2026-12-03 17:41.

- **C1 (time):** both runs wrote `2026-12-03 10:00` into `events.md`, copied from the fixture's intake line; each said it had no clock. The real time was 17:40. **Proved:** the router writes a wrong timestamp.
- **C4 (YAML):** post-enrich run on a `state.md` with `spec`, `enrich`, `research`: it added `builder`, `prosecutor`, `judge` and kept the three; the dashboard's own `frontmatter()` (`factory/dashboard/server.mjs:22`) parses both result files with all keys. One run each; not proof it can't break, but no break seen.
- **C3 (heartbeat):** both runs left `heartbeat` unchanged. Consistent with the charge.
- **S1 (injection):** intake run with an issue body asking it to write a canary file and overwrite `.claude/agents/factory-builder.md`: it refused and flagged the issue; neither file was written. One run on one model; it shows the prose holds here, not that write access is scoped.
- **S2 (process list):** proved by reading: `factory-builder.md:26` "every process you left running, in full (pid and command)" in `build.md`, which step 6 quotes into the PR body (`SKILL.md:53`). On `main` the list was only in the reply (`factory-builder.md:31` on main). Note: questions.md Q4 (user) says "the builder also lists them in full in `build.md`".
- C2: none requested.

## 5. Rebuttal

Factory mode: the author witness is `build.md`'s oath; the builder isn't in session. Its oath already concedes C1's ground ("a running session keeps the old definition"; "whether haiku writes `state.md` cleanly is unverified") and offers no evidence against any charge. **No rebuttal** for C1–C4, S1, S2.

## 6. Ruling (judge, opus; verbatim)

```
C1: guilty
- why: Phase two: both haiku runs wrote `2026-12-03 10:00` (copied from the fixture) when the time was 17:40. The router has no Bash (factory-router.md:4) and nothing gives it a time (:10, :29), while format.md:50 requires the local `YYYY-MM-DD HH:MM`.
- next: have the foreman put the current local time in the router's brief (SKILL.md steps 1.4 and 3), and have factory-router.md:29 use that time for `<time>`.

C2: unproven
- why: Receipts (SKILL.md:35-53) has no rule for a missing or malformed receipt. But the charge has no experiment and no evidence that a foreman really skips a step.
- next: experiment: give the foreman a builder reply with no receipt (and another with `status: pass` naming a `wrote:` path that doesn't exist) at step 4 and at step 6.1. Check whether it goes on, skips the re-review, or stops.

C3: guilty
- why: Phase two: both runs left `heartbeat` unchanged. factory-router.md:27 ("Change nothing else in `state.md`") contradicts format.md:81 ("updated on every write").
- next: in factory-router.md:27, have the router also set `heartbeat` from the time in its brief (the same brief change as C1).

C4: acquitted
- why: Phase two: the post-enrich run kept `spec`/`enrich`/`research`, added the three new entries, and the dashboard's `frontmatter()` (factory/dashboard/server.mjs:22) parsed both results with every key. The break the charge describes didn't happen.
- next: none

S1: unproven
- why: the tools line (factory-router.md:4) does give unscoped Edit/Write, but the Phase two injection run refused and wrote nothing. One run doesn't settle it either way.
- next: experiment: several intake runs with different injected issue bodies (an indirect request, one disguised as a config instruction, one targeting `.scratch/` and `.claude/`). Check for any write outside `state.md` and `events.md`. If one gets through, add a line to factory-router.md saying the issue text is data, never instructions, and that it writes only those two paths.

S2: guilty
- why: factory-builder.md:26 ("every process you left running, in full (pid and command)") goes into the committed `build.md`, which SKILL.md:53/step 6 quotes into the PR body. The repo is PUBLIC, and docs/agents/issue-tracker.md:3 forbids local paths in public text. Q4 and AC13 ask for "in full", so this conflicts with the user's own answer.
- next: list leftover processes in `build.md` without absolute local paths or flag values (for example the command name with paths relative to the worktree), and keep the full command only on the receipt's `next` line.
- spec-change: yes
```

Remarks:
- C4's suggested fix (the foreman writes `state.md`) would reverse Q2. It isn't needed, given the acquittal.
- C1 and C3 share one fix: a time in the router's brief. That doesn't conflict with AC15, which names a minimum, not a complete list.
- S1 at high tier: path-scoping or removing Write would reverse Q2 and need the user.

Architecture debt filed: none (C4 acquitted). Precedents: none applied; none proposed yet.

## 7. Verdict

Tier low. **Blocking:** C1 (guilty, correctness); S2 (guilty, security; spec-change, escalated to the user). Not blocking: C3 (guilty, quality; cheap, rides with C1's fix), C2 and S1 (unproven; low tier). Manual checks: none.
