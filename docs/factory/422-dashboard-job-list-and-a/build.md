# Build: #422

## Round 1

### What changed

- `factory/dashboard/pack.mjs` (new): the pack view renderer, moved out of `server.mjs` (AC59). `packView(pack, state)` returns `{ tabs, overview }`: tabs in AC21's order with counts (AC22) and a `more` flag for the divider (AC23); per-file fold rules (`RULES`, AC37 to AC43, AC47); `#` title dropped, other `#` as a label (AC49); check-tag chips everywhere, verdict-word chips on Evidence and Trials only (AC50); `trialStatus` (AC45, AC46) feeding trial cards (AC43) and the Overview; the Overview blocks (AC27 data, AC29 to AC33, AC35, AC36) and the `issue` link (AC20). `frontmatter` and `parseEvents` moved here unchanged.
- `factory/dashboard/server.mjs`: imports `pack.mjs`, no `markdown-it`; `column` now returns the list section of AC1 (`needs-you`, `in-progress`, `done`, or null); `/api/jobs` drops the footer-only `feed`; `/view` passes the job's state.
- `factory/dashboard/CONTRACT.md` (new): the one statement of the renderer/Svelte contract (AC60): response shape, HTML vs text fields, id scheme, fold markup, chips, tab scope. `pack.mjs`, `api.ts`, `JobSheet.svelte`, `Overview.svelte` and `app.css` point to it.
- `factory/dashboard/src/lib/list.ts` (new): list logic shared by the Svelte side and the tests (Node strips the types): the needs table, sections and Done cut (AC5, AC6), second line (AC9), stage bar (AC10), defensive `readStored`.
- `factory/dashboard/src/App.svelte`: the board becomes the list (AC2 to AC7, AC13, AC16): sections with remembered folds, density switch, header counts, Show all, drop on *In progress*, notifications only for *Needs you*; the activity footer is gone.
- `factory/dashboard/src/lib/JobRow.svelte`, `StageBar.svelte` (new), `JobCard.svelte` (deleted): one row per job in three densities, stalled marker, review chips, no copy button (AC8, AC11, AC12, AC14, AC15, AC17).
- `factory/dashboard/src/lib/JobSheet.svelte`, `Overview.svelte` (new): wider, resizable sheet with a `Resize` separator and remembered width (AC18, AC19); header (AC20); tabs with divider and counts; opens on Overview (AC24); live updates keep tab, folds and scroll (AC26); trial cards; sticky table of contents with Open all / Fold all when more than two entries (AC48); Overview banner with Copy, two columns over 880px (AC25, AC27, AC28, AC34).
- `factory/dashboard/src/app.css`: global chip colours; reading styles (15px/1.72 body, 17px `##` with a rule, 13px tables, smaller inline code) and Overview/trial-card styles (AC51).
- `factory/dashboard/src/lib/Backlog.svelte`: names *In progress* as the drop target (AC16).
- `factory/dashboard/pack.test.mjs`, `list.test.mjs` (new), `server.test.mjs`, `package.json`: the old `packView` tests (which pinned #401's fold rule and tab order) are replaced by per-criterion tests in `pack.test.mjs`; `test` runs all three files.
- `.claude/skills/factory/format.md`: the fold rule per file and the *Needs you* section rule (AC72).
- No `README.md` change (it has no dashboard section), no `GLOSSARY.md` term, no ADR: the module split and contract file are #414's ask, recorded in `CONTRACT.md`.

### Oath

1. **Architecture:** Before: `server.mjs` rendered each pack file to html inside `packView`; `App.svelte` drew a kanban from `job.column` (a stage or `needs-you`); `JobSheet.svelte` rendered tab html. After: `GET /api/jobs` → `loadJobs` → `column(state)` gives the list section; `App.svelte` groups and filters with `list.ts`. `GET /api/jobs/<id>/view` → `packView(job.pack, job)` in `pack.mjs` → `{ tabs, overview }` (CONTRACT.md) → `JobSheet.svelte` / `Overview.svelte`. State: job state in `.scratch/factory/<id>/state.md` (read only); browser `localStorage` keys `factory.density`, `factory.folds`, `factory.sheetWidth` (new), `theme` (unchanged); folds the owner toggled live in a per-sheet `Map`.
2. **Why this approach:** Parsing on the server with markdown-it tokens (not in the browser like the prototype) keeps every `[test]` rule importable by `node --test` and keeps one escape point. Alternatives: render Overview and cards as html in the renderer (rejected: text fields as text is simpler to keep safe, AC58); a separate `.js` file for list logic (rejected: Node 22.18+/24 strips types, so `list.ts` is typed for svelte-check and still testable). Kept the shadcn Sheet and Tabs, so Escape and click-outside behave as today.
3. **Assumptions:** Node runs `.ts` by type stripping (true for Node 24 LTS and the 26 used here); on an older Node `pnpm test` fails to import `list.ts`. Pack headings follow today's shapes; a pack writing ids with characters outside `[A-Za-z0-9-]` gets no charge rows. `#402`'s `trial-1.md` counts 1 blocking where the record means 2 (`context.md`, accepted limit). `state.md` `verify` is read as a string `n/m`; anything else is "no count". The CSS `@container` rule needs a browser with container queries (all current ones).
4. **Races & failure:** A live update and an open fetch can interleave; only the newest request's answer is used (`request` counter, unchanged), and scroll is restored after the re-render. A pack file half-written during a read renders whatever is on disk; the next change event re-renders. An invalid YAML frontmatter in `spec.md` throws as today (500 on `/view`, the sheet shows its error line). Bad `localStorage` values or a refused storage fall back to defaults. No Myna data is written; older builds are unaffected (the dashboard is a dev tool).
5. **Proof:** `pnpm --dir factory/dashboard test` → `tests 58, pass 58, fail 0`; `pnpm --dir factory/dashboard check` → `0 ERRORS 0 WARNINGS`; `pnpm --dir factory/dashboard build` → `✓ built`. By hand, a throwaway root under `/tmp` with six `state.md` files pointing at this worktree's real packs, served on port 4399 and driven with Playwright (Chromium): the list in all three densities, dark and light; the sheet's Overview (banner, two columns), Spec, Questions, Trials and Build tabs; a drag of the `Resize` edge to 700px stored and restored after reload, double-click reset to 1288px in a 1400px window; 520px in a 540px window; *What changes* link switched to Spec and scrolled the heading to the top; bogus `factory.density` and `factory.folds` values fell back to the defaults. Those screenshots were not committed.
6. **Blast radius:** `server.mjs` routes `/api/jobs` (no `feed` field now, `column` values changed) and `/api/jobs/<id>/view` (new shape); the only reader of both is this dashboard's Svelte app. `parseEvents` and `frontmatter` moved to `pack.mjs` with identical code; `server.mjs` imports them. The analytics and OTLP code is untouched. `format.md` gains the fold table and the *Needs you* wording.
7. **Not tested:** No automated UI test exists for the dashboard; the `[screenshot]` criteria were checked by eye only as listed in Proof, not against `exhibits/` pixel by pixel. Not checked by hand: drag from the Backlog to *In progress* (needs the GitHub backlog), the notification change (needs browser permission), AC26 live refresh with a file edited while the sheet is open, the `Show all <n>` row (the fixture had two done jobs; the logic is covered by `list.test.mjs`). At a window narrower than about 600px the list row's title column collapses (the prototype's fixed grid); no criterion covers it.

### Gate

The app checks in `.claude/factory/config.md` are skipped: this job changes only `factory/dashboard/` and `format.md`, no app code, and #421 Q9 / this pack's Q1 set the gate to the dashboard's three commands.

| Check | Result | Duration |
|---|---|---|
| `pnpm --dir factory/dashboard test` | pass | 1s |
| `pnpm --dir factory/dashboard check` | pass | 2s |
| `pnpm --dir factory/dashboard build` | pass | 2s |

Tests: 43 before, 58 after (the old `column` and `packView` tests removed from `server.test.mjs`, which keeps 26; 26 in `pack.test.mjs`, 6 in `list.test.mjs`).

<details><summary>test</summary>

```
✔ board: Host must be 127.0.0.1 or localhost at its port (6.375417ms)
factory dashboard: http://localhost:57404
✔ receiver: Host must be 127.0.0.1 or localhost at its port (2.081333ms)
✔ receiver: a 500 holds no part of the root path (1.757083ms)
ℹ tests 58
ℹ suites 0
ℹ pass 58
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
```
</details>

<details><summary>check</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
COMPLETED 657 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```
</details>

<details><summary>build</summary>

```
dist/assets/index-Dis_x1zA.css                              74.05 kB │ gzip: 12.74 kB
dist/assets/index-4j8QyIm0.js                              241.90 kB │ gzip: 79.68 kB

✓ built in 722ms
```
</details>

### Left running

None. The throwaway fixture server on port 4399 was stopped.
