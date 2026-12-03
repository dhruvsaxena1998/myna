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

### Q12: Which words go in an event line's `[<stage>]`?

#398 fixed the line as `YYYY-MM-DD HH:MM [<stage>] <actor>: <text>` with the example `[trial]`, and its timeline has the lanes Spec, Enrich, Build, Trial, Waiting on owner, Apply. `state.md` names the stages `spec`, `enrich`, `build`, `review`, `pr`, `done`. Neither list is said to be the one the writers use. The dashboard keeps whatever word is there (AC52); only `format.md` and the writers depend on this (AC70).

- (a) #398's lanes: `spec`, `enrich`, `build`, `trial`, `pr`, `apply`. A line written during the review stage says `[trial]`; waits on the owner are read from the `user` actor, not a stage.
- (b) `state.md`'s `stage` when the line is written: `spec`, `enrich`, `build`, `review`, `pr`, `done`. One source for the foreman, but `[review]` instead of #398's `[trial]`, and no word for apply.

Recommendation: (a), because #398 is the decision that added the field and #406 will draw its lanes from it. The spec is written with (a).

Answer: (a), #398's lanes: `spec`, `enrich`, `build`, `trial`, `pr`, `apply`. (user)

### Q13: Is the spec's *Must never happen* section open or folded?

Q6 says what answers "what is it and is it done" is open and detail is folded. The prototype had no new-format spec, so it only settled *Problem* and *Behaviour* (open) and *Acceptance criteria*, *Out of scope*, *Expected risk* (folded). The spec maps *Summary* and *What changes* to open and *Risk* to folded; *Must never happen* fits neither side clearly.

- (a) Open: it is a short list and it is what the owner most needs to know before approving.
- (b) Folded, with its item count or preview.

Recommendation: (a). The spec is written with (a) (AC38).

Answer: (a), open. (user)

### Q14: Three things on today's card that Q3 didn't list

Q3 kept the stalled marker, the review chips and drag to start, and dropped the footer. The approved row and header also leave out, or don't place, these:

1. The **copy `/factory <id>` button** on every card. The prototype's row has none; the Overview banner has Copy for a waiting job. Drop it from rows, or keep it?
2. The **notification bell** (browser notifications when a job starts waiting). The prototype's header has none, but it was a static page. Keep it, or drop it?
3. The **review chips**: in which densities? Compact is "one line per row".

Recommendation: drop the row's copy button (AC17), keep the bell (AC7), show the chips in Comfortable and Relaxed only (AC15). The spec is written that way.

Answer: as recommended: drop the row's copy button, keep the bell, review chips in Comfortable and Relaxed only. (user)
