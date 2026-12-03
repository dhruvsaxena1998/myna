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

### Q17: What does a trial show before it has a verdict?

The trial record is appended step by step, and the dashboard is live, so during every review stage the latest trial file has no verdict yet. By AC45 as written its blocking count fell through to "the number of guilty charges", which is 0, so the Overview showed a green `clear` chip and the card `no blocking charges` for a trial still running.

Answer: a trial with neither a frontmatter `blocking` list nor a heading containing `verdict` has no verdict yet: its blocking count is unknown, and the card and the Overview show an amber `in progress` chip (the Overview with `No verdict yet`) instead of a green one (AC32, AC43, AC45). Every trial in `docs/factory/` has a verdict, so no approved screenshot changes. (enrich)

### Q18: Do the old-pack guesses give the right values on the six existing packs?

Checked by running AC40's and AC45's rules over every trial and question file in `docs/factory/`.

Answer: three were wrong or loose, and are tightened. (1) #401's `trial-2.md` says `Blocking: X3 (guilty correctness, AC14)`; counting every id-shaped word gave 2, so a counted id must now be a charge id, one with a `<id>: …` heading in the job's trials, which gives 1 (AC45, pinned in AC54). (2) #403's Q13 says "Q8 is superseded by Q7 and Q11" inside its answer and would have been tagged superseded itself; the old-pack rule now needs a paragraph that starts with `Superseded by Q<n>`, which keeps the chip on every question the approved screenshot shows it on (AC40, pinned in AC54). (3) AC45 now says what an `<id>` is, that the last ruling heading wins for an id, and that `Tier **low**` and `Tier: low` both match. One known limit stays: #402's `trial-1.md` writes `Blocking: C1 (…); S2 (…)`, and the rule stops at the `;`, so that card says 1 blocking where the record means 2. Stopping at the `.` instead breaks #258's `trial-2.md`. It is an older trial of a merged job. (enrich)

### Q19: What do `proved` and `failing` in `verify.md` count?

AC68 defined `proved` as "rows with result `pass` / all rows, newest round". Retrial matrices in the existing packs group and split criteria (#405 round 2 has the rows `AC1-AC15, AC17-AC29, AC31-AC39` and `AC40 board`), so rows would give 5/5 where `state.md` `verify` says 41/41, and AC31's `m − n − failing` sum needs criteria.

Answer: `proved` is acceptance criteria proved as of the newest round over the spec's criteria, the same value as `state.md` `verify` (`format.md`: "acceptance criteria proved / total"); `failing` is the ids of the criteria whose result is fail as of the newest round. Manual checklists stay below each round's matrix, as `format.md` says today (AC68). (enrich)

### Q20: Which writer lines did the criteria miss?

Answer: (1) `factory-spec.md` and `factory-enrich.md` each hold a literal event line (`<time> spec: pack written …`, `<time> enrich: pass`) that AC73 and AC74 did not mention, so they now carry `[spec]` and `[enrich]`. (2) AC70 listed the six stage words but not which one a line gets: it is the job's `state.md` `stage` when the line is written, `review` written as `trial`, and `apply` for an approved apply step, from Q12's answer (a). (3) A job in flight when this merges has a spec with *Expected risk*, so the foreman and enrich read that section when there is no *Risk* (AC74, AC76). (4) SKILL.md step 2 says `factory-spec` writes `spec.md` and `context.md`; it now names `design.md` too (AC76). (enrich)

### Q21: Wording and check fixes

Answer: (1) AC55 was tagged `[test]`, but a test that diffs against `main` passes trivially once merged; it is `[reading]` with the `git diff` command named. (2) AC58 asked that no Overview value hold a raw `<script`, which a plain-text value shown as text rightly does; the contract now marks each field HTML or text, the test covers the HTML fields, and `{@html}` is used only on those. (3) AC31 (b) applies only when the last table has a non-pass row; otherwise an all-pass old pack showed an empty line instead of `Every criterion proved`. (4) A remembered fold, density or width that is missing, unreadable or unknown counts as none (the prototype's `JSON.parse` of a bad value would stop the page). (5) AC18: 520px wins in a window narrower than 568px, as the prototype's CSS does. (6) AC43: the tier chip is lower case (the screenshot shows `low tier` and `Low tier` side by side), and the full record's first sections are the ones whose heading contains `verdict` (`## 7. Verdict` in old packs). (7) AC7 places the bell; AC16 is checked with `/api/start` stubbed; AC20's PR link needs an `http(s)` URL like the issue link; AC57 treats a `tier` outside the three words as absent. (8) The "pending Q<n>" sentence in the spec and "Q12 to Q14 are open" in `context.md` were stale. (enrich)

### Q15: Which text gets the pass, fail, guilty, acquitted and waiting chips?

AC50 turns those whole words into coloured chips in every table cell and every `###` and `####` heading, on every tab, as the prototype did. The prototype never rendered a new-format spec. AC63 puts every acceptance criterion in a table cell, so a criterion such as "the three commands pass" or "a `waiting` row until apply has run" would get a green or amber chip in the middle of its sentence, on the Spec tab of every new job. A question title or a context table that uses one of the words gets the same.

- (a) Chips only on the Evidence and Trials tabs (result cells, charge and ruling headings). Spec, Questions, Build, Context and every other tab show the words as plain text. The approved Trials and Evidence looks are unchanged.
- (b) Chips on every tab, but only in a table cell or heading that starts or ends with the word (`pass`, `pass (after apply)`, `C20: guilty`), never in the middle of a sentence.
- (c) As AC50 says now: every table cell and `###`/`####` heading on every tab.

Recommendation: (a). It is one rule a test can pin, and the words are results only in those two files.

Answer: (a). Chips only on the Evidence and Trials tabs: result cells, charge and ruling headings. Every other tab shows the words as plain text. (user)

### Q16: Split into: the dashboard on today's packs, then the pack format written and read?

Q1 chose one job so that the writer and the reader of each new field land together. The spec that came out has 78 criteria, about twice the largest job so far (#405, 41), in three areas: the list, the sheet with its renderer, and the pack format with its eight writer files. One builder, one trial (about 45 tests to bite-check, about 30 screens in dark and light) and one PR carry all of it, and at low tier that PR merges itself. The criteria do fall into two groups in which every new field still has its writer and its reader in the same job:

- **Child A, "Dashboard: job list and a reading-first job sheet, on today's packs"** (closes #389, #391, #414): AC1 to AC28, AC32 to AC37, AC41 to AC43, AC45 to AC51, AC54, AC55, AC58 to AC61; the old-pack half of AC29, AC30, AC31, AC38, AC39 and AC40; from AC72, the new fold rule and the *Columns* wording. This is the approved prototype exactly, checked against `exhibits/`. It reads no field that does not exist today.
- **Child B, "Pack format: answer-first files, written and read"** (closes #408; blocked by A): AC44, AC52, AC53, AC56, AC57, AC62 to AC71, AC73 to AC78; the new-field half of AC29, AC30, AC31, AC38, AC39 and AC40; from AC72, the add-only sentence. `format.md`, the writers and the dashboard's read of every new field, with the fixture pack, in one PR, so no name can drift between two changes.

- (a) Split as above. B waits for A and adds its reads to A's renderer module.
- (b) Keep one job, as Q1 decided. The spec is buildable as written; expect a long trial and a real chance of a second or third build round.

Recommendation: (a). It keeps Q1's reason (each field's writer and reader in one change) and gives two PRs a reviewer can read, the first of them checkable against the screenshots alone.

Answer: (a), split. Child A (the dashboard on today's packs) first; child B (the pack format, written and read) after A merges. This job stops here; each child is its own /factory job and starts from this pack's spec. (user)
