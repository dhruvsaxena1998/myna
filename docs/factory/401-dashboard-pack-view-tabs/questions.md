## Open

## Answered

### Q1: Which gate does the builder run?

config.md's gate is the whole app's (Tauri build, cargo test, clippy, app UI tests), but this job only touches `factory/dashboard`.

Answer: dashboard only: `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check`, as #400's Testing Decisions say. The app checks are skipped and `build.md` says so. (user)

### Q2: What happens to the Exhibits tab?

The job sheet has one today; #401's fixed tab list leaves it out.

Answer: keep it as the last tab, after Timeline, shown only when the pack has PNGs, with today's grid. (user)

### Q3: How do several research files show?

Answer: one Research tab; each `research/*.md` is a `##`-level block named after the file, listed in the sidebar. (user)

### Q4: What does the Timeline tab show until #406?

Answer: today's newest-first event list from the parsed events. #406 replaces it. (user)

### Q5: What happens to `#` headings and text before the first `##`?

Every #258 file opens with a `#` title, and `migration.md` has a `Built:` line above it.

Answer: they show as written, unfolded, and stay out of the sidebar, which lists only `##` (AC10). The spec says files render as written, and #400 only gives `##` and `###` a role. (enrich)

### Q6: What are unknown-file tabs, research blocks and trial folds called, and in what order?

Answer: the file name without `.md` (`migration`, `trial-3`). Unknown tabs and research blocks go in file-name order, trials by `n` as a number (AC2, AC13, AC15). Tests need an exact label, and #401 only says "named after it". (enrich)

### Q7: Loading, error and missing-pack states

Answer: a loading line while the view loads, the error text if the request fails, and the empty message when the pack folder doesn't exist yet, which is the case for a job still in spec (AC7, AC8). Today the sheet stays blank on a failed request. (enrich)

### Q8: Does a live update reset the owner's tab and folds?

Answer: no. The update keeps the current tab and every part's open or folded state, a new part gets its default, and a tab that disappears falls back to the first tab (AC22). `events.md` changes on every milestone, so a reset would fold the sheet back while the owner reads it. *Out of scope* only rules out remembering state across reloads. (enrich)

### Q9: Check tags inside code

Answer: tags inside inline code or code blocks stay code, not chips (AC16). This spec writes them in backticks, and code is shown as written. (enrich)

### Q10: Clicking a sidebar heading inside a folded part

Answer: the part opens first, then the heading scrolls into view (AC9), as #400 asks of search results ("expands around it, scrolls"). Without this, a click on a heading in a folded round or trial does nothing visible. (enrich)

### Q11: Sanity checks with no change

Answer: frontmatter-only files counting as empty matches the server, which already strips frontmatter before rendering. Opening on the first tab works for every job, because the tab list is never empty when there are tabs (AC6, AC7). Showing the Questions count at 0 matches #401 ("shows the open-question count") and today's `Exhibits (n)`; AC18 now names the label. (enrich)

### Q12: What does the sidebar list in the Trials and Research tabs?

Each file is its own block there; a flat list would repeat "4. Charges", "6. Ruling" and "7. Verdict" for every trial.

Answer: one entry per file, with that file's `##` headings indented under it. Both tabs work the same way. (user)

### Q13: Spec updated for Q12

Answer: Behaviour 4 and 9, AC9 and AC23 now say the Trials and Research sidebar lists one entry per file, titled as the file's block, with its `##` headings indented under it, and that clicking a file entry scrolls to its block. AC15 already lists each file in the sidebar. (enrich)

### Q14: Expand all and Collapse all on tabs with nothing to fold (trial 1, X1 and U2)

The buttons showed on every tab, and did nothing on tabs like #258's Context.

Answer: show them only on tabs with at least one foldable part. Behaviour 7 and AC14 are updated. (user)

### Q15: A failed live refresh (trial 1, X2)

AC8 replaced the whole sheet with the error, even during a live refresh of a view you're reading.

Answer: only the first load shows the error in place of the tabs. A failed live refresh keeps the current view and shows the error as a line above it until the next successful refresh. AC8 is updated. (user)
