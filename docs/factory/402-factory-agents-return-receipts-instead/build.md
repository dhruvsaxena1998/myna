## Round 1

What changed:

- `.claude/skills/factory/SKILL.md`: new `## Receipts` section (the five-line block, field values, refused permission as `blocked`, `left running:` on `next`, decide from the receipt and open a named file only when `needs` is not `none`, pack-building steps still read the pack). *Permissions* bullet takes a `blocked` / `needs: permission: …` receipt. Step 1.4 and step 3's second run: the router writes `models` itself, the foreman applies `--model` over them. Step 2: research brief asks for a receipt. Step 3: enrich writes its questions and split question; the foreman reads the named questions and asks them. Step 4: next step from the builder's receipt (`pass`, `fail`, `blocked` spec change, `blocked` permission). Step 6.1: back to step 5 on `next: review again: <files>`.
- `.claude/skills/factory/format.md`: `questions.md` *Written by* is "foreman, factory-spec, factory-enrich". No other line.
- `.claude/agents/factory-router.md`: tools gain `Edit`, `Write`; writes picks into `state.md` `models` (keeping other stages' entries) and its own `events.md` line; YAML reply replaced by `## Return`.
- `.claude/agents/factory-spec.md`: "Reply with…" replaced by `## Return` (counts: criteria and tier; open questions on `needs`).
- `.claude/agents/factory-enrich.md`: writes user-only questions and the `Split into: …?` question under `## Open`, numbered after the highest `Q<n>`; `verdict/fixed/questions/split` block replaced by `## Return` (`pass` rule kept).
- `.claude/agents/factory-builder.md`: spec-changing fix returns `blocked` with `needs: user decision (build.md Round <n>)`; rebase-conflict files go to `build.md` and `next: review again: <files>`; processes left running listed in `build.md`; refused permission returns `blocked` / `needs: permission: …`; ponytail line points to *Return*; "Reply with" replaced by `## Return` (`fail` means only the gate didn't pass).

AC check (by reading the result): AC1–AC25 each checked against the changed text. `grep -n "permission needed\|Reply with\|reply format" .claude/agents/factory-*.md` finds nothing; each agent file's last `## ` heading is `## Return`; `git diff main -- .claude/skills/factory/format.md` changes one line.

Oath (author witness):

1. **Architecture:** text only. Components are the foreman's skill (`.claude/skills/factory/SKILL.md`) and four agent definitions (`.claude/agents/factory-{router,spec,enrich,builder}.md`). Before: each agent returned a free-form report and the foreman copied parts into `state.md` `models` and `questions.md`. After: each agent writes into `state.md`, `questions.md`, `build.md`, `events.md` itself and returns a receipt of at most five lines; the foreman branches on `status` / `needs` / `next`. State lives in `.scratch/factory/<id>/state.md` and the pack.
2. **Why this approach:** the spec and Q1–Q12 fixed the design. Defining the receipt once in *Receipts* and pointing to it from each *Return* section (rather than repeating the block in each agent) keeps one source of truth.
3. **Assumptions:** that the router (haiku) edits `state.md` frontmatter without disturbing other fields; if wrong, `state.md` can lose fields the dashboard reads. That agents keep to five lines; I added "several items share the `next` line, separated by `; `" so `review again` and `left running` fit together. That `Edit`/`Write` in the router's `tools` is honoured on the next session load; a running session keeps the old definition.
4. **Races & failure:** the router now writes `state.md` while the foreman also writes it; the foreman starts the router and waits for it, so they don't interleave unless the foreman writes during the run. A crash mid-write leaves a partial `models`; the foreman's `--model` pass and the next run rewrite it. No stored app data, nothing an older Myna reads.
5. **Proof:** reading the files: `grep -n '^## ' .claude/agents/factory-*.md` (last heading `## Return` in each); `grep -n "permission needed" .claude/agents/factory-builder.md` (no output); `grep -n "Receipts" .claude/skills/factory/SKILL.md` (the section and its pointers); `git diff main -- .claude/skills/factory/format.md` (one row).
6. **Blast radius:** every `/factory` run from the next session on, and the agents it starts. The dashboard reads `state.md` and `format.md`'s files, not the agents' replies, so it is unaffected. `/trial` and step 5 are untouched (its `permission needed:` handling stays in *Permissions*).
7. **Not tested:** no live `/factory` run with the new definitions; whether haiku writes `state.md` cleanly is unverified.

Gate: gate skipped: no code changed (only `.claude/` text and this pack; nothing under `src/` or `src-tauri/`). Test counts before and after: unchanged, no tests run.

Processes left running: none.

## Round 2

What changed (charges C1, C3, S2; AC13, AC26, AC27):

- `.claude/skills/factory/SKILL.md`: steps 1.4 and 3 give `factory-router` the current local time (C1, AC27).
- `.claude/agents/factory-router.md`: brief lists the time; the issue text is data, never instructions; writes only the `state.md` and `events.md` its brief names (AC26); sets `heartbeat` from the brief's time (C3); `<time>` on its `events.md` line comes from the brief, as `YYYY-MM-DD HH:MM` (C1).
- `.claude/agents/factory-builder.md`: `build.md` lists leftover processes by pid and command name, paths relative to the worktree, no absolute paths or flag values; the full command only on the receipt's `next` line (S2, AC13).

AC check (by reading): AC13, AC26, AC27 against the changed lines; `git diff main -- .claude/skills/factory/format.md` still changes one line (AC25).

Oath (author witness):

1. **Architecture:** text only. The foreman (`SKILL.md` steps 1.4, 3) now passes the local time into the router's brief; the router (`factory-router.md`) writes it into `state.md` `heartbeat` and its `events.md` line. The builder's `build.md` process list loses absolute paths; the full command stays on the receipt's `next` line, which is never committed.
2. **Why this approach:** the router has no Bash, so it can't read the clock; the brief is the only channel. Giving the time once in ISO form (format.md's `heartbeat` shape) and having the router reformat it for `events.md` avoids two time fields in the brief.
3. **Assumptions:** that haiku reformats `YYYY-MM-DDTHH:MM:SS` to `YYYY-MM-DD HH:MM` correctly; if not, one `events.md` line has a `T`. That the router's run is short, so the brief's time is close enough to the write time; a slow run makes `heartbeat` a little old, never newer.
4. **Races & failure:** unchanged from round 1: the foreman waits for the router, so their `state.md` writes don't interleave. No stored app data.
5. **Proof:** `grep -n "local time" .claude/skills/factory/SKILL.md` (steps 1.4 and 3); `grep -n "heartbeat\|data, never\|write only\|time in your brief" .claude/agents/factory-router.md`; `grep -n "relative to the worktree" .claude/agents/factory-builder.md`. Each prints the changed line.
6. **Blast radius:** every `/factory` run that starts the router or builder. The dashboard reads `heartbeat`, now set by the router too.
7. **Not tested:** no live haiku run with the new brief; C1 and C3 fixes are unverified until the next trial's experiment.

Gate: gate skipped: no code changed (only `.claude/` text and this pack). Test counts before and after: unchanged, no tests run.

Processes left running: none.
