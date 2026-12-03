## Open

## Answered

### Q1: One job or two?

#389 (resizable panel), #391 (needs-you banner) and #408 (new pack format) already cover parts of this request. #408 defines the spec sections decided in #396 and the stage-tagged events from #398.

Answer: First two jobs (this dashboard job, and #408 widened with the answer-first rules), then changed: do #408 and #421 together, so the pack writer and the dashboard that shows it land in one change instead of two jobs going back and forth over field names. This job closes #389, #391 and #408. (user)

### Q2: Where #408's format and the answer-first additions differ, which wins?

Answer: #408's section names and rules (Summary, Problem, What changes, Must never happen, AC tables with check tags, `design.md`, `## Round <n>` for every round, stage-tagged events), plus the additions it doesn't cover: a trial's verdict first, questions answer-first with a superseded tag, add-only frontmatter status fields (trial tier, blocking, charges; verify proved, failing), one `#` per file, words in `context.md` › Glossary, newest round first, a lead for big data files. The additions as posted on #408. (user)

### Q3: Which of today's board features does the list keep?

The prototype dropped four.

Answer: Keep the stalled marker (no heartbeat for `stall_minutes`), the per-prosecutor review chips on rows in the review stage, and drag to start (an issue dragged from the Backlog onto the *In progress* section starts a job, as dropping on the Spec column does today). Drop the activity footer. (user)

### Q4: What does the folded Done section hold?

Today the Done column shows the 10 most recently finished jobs, all of them while filtering.

Answer: The 10 most recent, with a *Show all <n>* row at the end; the filter searches all of them, as today. (user)

### Q5: Fold #414 in?

#414 asks to move the pack view renderer out of `server.mjs` and write down the HTML contract between it and `JobSheet.svelte`. This job rewrites both sides.

Answer: Yes. The renderer moves to its own module next to the server, the contract is written down once, and the PR closes #414. (user)

### Q6: Which fold rule holds: #396's or the prototype's?

#396 and #397 decided "`##` is always shown, only `###` folds". The approved prototype folds some `##` sections: the spec's Acceptance criteria, Out of scope and Risk, older rounds, trial records.

Answer: The prototype's per-file rules. What answers "what is it and is it done" is open; history and detail are folded with a preview or a count. `format.md` records the new rule; #396's is superseded. (user)

### Q7: What does the Overview show for a pack in the new format?

#396 says the dashboard never summarises or rewrites a pack. The Overview shows parts of it verbatim.

Answer: The spec's own *Summary* and *What changes*, verbatim. Packs without them fall back to *Problem* and *Behaviour*'s `###` headings. The dashboard summarises nothing: the writer writes the summary. (user)

### Q8: Where does a trial's verdict live, given #409?

#409 (open) will make each trial round a folder in which the judge writes `rulings.md`.

Answer: In `trial-<n>.md` for now: `## Verdict` first, and frontmatter `tier`, `blocking`, `charges`. #409 stays its own job and moves the same fields to `rulings.md`'s frontmatter; the dashboard reads either. (user)

### Q9: Which gate does the builder run?

`config.md`'s gate is the whole app's (Tauri build, cargo test, clippy, app UI tests). This job touches `factory/dashboard` and the factory's skill and agent files, no app code.

Answer: As decided for #401 (its Q1): dashboard only, `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check`, plus `pnpm --dir factory/dashboard build`. `build.md` says the app checks are skipped and why. (foreman, from #401's precedent)

### Q10: Do stage-tagged event lines still parse?

#398 adds `[<stage>]` to each `events.md` line: `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>`. Today's `parseEvents` matches `HH:MM <actor>: <text>` and skips any other line, so every new-format line would vanish from the dashboard.

Answer: The parser accepts both forms and keeps the stage when present; lines without one (older packs) still parse as today. A test covers both. (foreman, from the code: `factory/dashboard/server.mjs` `parseEvents`)

### Q11: Are existing packs rewritten?

Answer: No. Packs already in `docs/factory/` stay as written and render through the fallback parsing; only new jobs write the new format (#408: "Old packs still render as before"). (foreman, from #408)
