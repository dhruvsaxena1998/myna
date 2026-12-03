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

## Round 2

Fixes trial 1's blocking charges C1 to C7, C8/C18, C11, C20 (as ruled in Q6), C22, C23, C24, and the non-blocking C12, C13, C14, C17, C19, C25. Left: C9 (#425), C10 (Q7, #423), C15 (optional, AC14 met), C16 (unproven).

### What changed

- `factory/dashboard/pack.test.mjs`: eight tests, one per charge: C1 (three failing rows at most; `3/5` → `2 waiting`, `5/5` → `Every criterion proved`, `6/5` is not; `3/5x` → `—` / `No matrix yet`), C2 (`## Behavior` starts open), C3 (an `Answer:` mid-paragraph is not the answer), C4 (non-round build sections keep file order), C5 (1150 words → `5 min` on Full record), C6 (`### C1: withdrawn` parsed), C7 (`[after apply]` chip), C8/C18 (`issue: [unclosed` renders without the link).
- `factory/dashboard/server.test.mjs`: C22 (`loadJobs` drops an unknown stage with null `waiting`, keeps a waiting one); C23 and C24 over HTTP (`/api/jobs` `lastEvent` is the newest event; `/view` for a job with `verify: 3/5` gives Evidence `3/5`).
- `factory/dashboard/pack.mjs`: C8/C18: the `issue` read is in a `try`, so frontmatter YAML that doesn't parse drops only the issue link.
- `factory/dashboard/src/lib/list.ts`, `list.test.mjs`, `JobSheet.svelte`: C6: the charge row's ruling chip colour moves to `rulingChip` (withdrawn, acquitted, dismissed green) and is tested.
- `factory/dashboard/src/lib/Backlog.svelte`: C20 (a): the Backlog closes right after `dragstart` (`setTimeout`, since closing inside `dragstart` removes the source and cancels the drag), so the drop reaches *In progress*.
- `factory/dashboard/src/lib/Overview.svelte`: C20 (b): a refused clipboard write is caught; the Copy button reads `Couldn't copy` for 4s (`Copied` for 1.5s), no unhandled rejection. It shows the failure on the button the owner pressed, not in *Start*'s toast, which lives in `App.svelte`.
- `factory/dashboard/src/lib/JobRow.svelte`: C11: `focus-visible:outline-none` replaced by an inset 2px `outline-ring` outline; Space opens the sheet too (default prevented). C14: `title=` on the title and the second line. C12: the age cell at full `text-muted-foreground`. C25: below a 640px list width the row drops the verify and age columns.
- `factory/dashboard/src/App.svelte`: C25: the header's controls wrap; the section card is a `@container` for the row rule.
- `factory/dashboard/src/lib/JobSheet.svelte`: C17: tab divider `aria-hidden` instead of `role="separator"`. C19: a tab the owner picks (trigger, Overview card, What-changes jump) resets the scroller to the top; a live update doesn't change `current`, so it keeps the scroll (AC26); the jump then scrolls to its anchor.
- `factory/dashboard/src/app.css`: C12: `.md .hint`, `.md .empty-sec span` at full muted. C13: `.chip-red` text `red-700`, `.chip-amber` `amber-800` in light. C17: the 881px container rule moved after the base `.ov` rules, so it needs no `!important`.
- No `README.md`, `GLOSSARY.md` or ADR change: no new feature, term or decision beyond Q6, which is in `spec.md` and `questions.md`.

### Oath

1. **Architecture:** Unchanged from round 1. `packView` (`pack.mjs`) now catches a frontmatter parse error around the `issue` read only. `rulingChip` joins `list.ts`, called by `JobSheet.svelte`. Backlog → `dragstart` sets `text/factory-issue` and schedules `open = false`; `App.svelte`'s *In progress* `ondrop` → `start(id)` → `POST /api/start?issue=<id>` as before. `JobSheet.svelte` gains `show(tab)` (sets `current`, `scrollTop = 0`) and an `onValueChange` reset on Tabs.Root. No new stored state.
2. **Why this approach:** Backlog: closing in a `setTimeout` from `dragstart` rather than making the dialog non-modal (that would change the shared shadcn Dialog) or hiding it with `pointer-events-none` (more code). Closing synchronously inside `dragstart` was not tried; deferring is the documented safe way, and the run below shows the drop lands. Copy failure on the button, not a toast: Overview has no access to `App.svelte`'s toast and the button is where the owner looks. Narrow list: a container query on the card, not a window media query, so the rule follows the list's width.
3. **Assumptions:** WebKit and Chromium keep a drag alive when its source node is removed after `dragstart` returned (seen in WebKit; Chromium not run). `onValueChange` fires only on a user tab change (bits-ui), not when `current` is set by code; if it also fired on a live update's fallback to Overview (a vanished tab), that reset is harmless. The contrast fixes were not re-measured with a tool; `red-700`, `amber-800` and full `muted-foreground` are the shades the trial named or darker.
4. **Races & failure:** A drag cancelled with Escape closes the Backlog all the same (the close is scheduled at `dragstart`); the owner reopens it. Two quick Copy clicks: each schedules its own reset; the label settles to `Copy`. A spec with bad YAML: the view renders, only the issue link is gone. No Myna data is touched.
5. **Proof:** `pnpm --dir factory/dashboard test` → `tests 69, pass 69, fail 0`. Each new test was red against the trial's one-line mutation (`slice(0, 4)`, `n >= m`, dropped `$`, `Behaviour` only, `includes("Answer:")`, reversed non-round sections, `/200`, no `withdrawn`, no `after apply`, `.filter(stage !== "abandoned")`, `events[0]`, `packView(job.pack)`) and green without it; the C8/C18 test and `list.test.mjs` (no `rulingChip`) were red before the fix. `pnpm --dir factory/dashboard check` → `0 ERRORS 0 WARNINGS`; `build` → `✓ built`. By hand, a throwaway root under `/tmp` with two `state.md` files (one this pack, one with no pack) served on port 4399, driven by Playwright WebKit with `/api/backlog` and `/api/start` stubbed: a mouse drag from the Backlog fired `dragstart`, `dragover`, `drop` on *In progress* with `999`, sent `POST /api/start?issue=999`, Backlog gone; a focused row has a 2px solid outline; Space opened the sheet; with `writeText` rejecting, Copy read `Couldn't copy` and the page logged no error; Spec scrolled to 1500 then Build → `scrollTop` 0; no `role=separator` in the tablist; at 600px `scrollWidth` 600 and the theme toggle on screen.
6. **Blast radius:** `pack.mjs`'s `packView` (only `server.mjs` `/view` calls it); `Backlog.svelte`'s drag; `JobSheet.svelte` tab switches; list row grid and focus style; global `.chip-red`/`.chip-amber` text in light (every chip of those colours in the dashboard gets darker). Nothing outside `factory/dashboard/`.
7. **Not tested:** Drag in Chromium or Safari proper (WebKit via Playwright only); the narrow layout in compact and relaxed densities (comfortable only); dark-mode contrast after the change; the drag from a real GitHub backlog (stubbed). No automated UI test exists for the dashboard; the checks above were a throwaway script, not committed.

### Gate

As round 1: the dashboard's three commands (Q1); the app checks are skipped, no app code changed.

| Check | Result | Duration |
|---|---|---|
| `pnpm --dir factory/dashboard test` | pass | 1s |
| `pnpm --dir factory/dashboard check` | pass | 1s |
| `pnpm --dir factory/dashboard build` | pass | 2s |

Tests: 58 before, 69 after (8 in `pack.test.mjs`, 2 in `server.test.mjs`, 1 in `list.test.mjs`).

<details><summary>test</summary>

```
✔ AC1 (C22): loadJobs drops an unknown stage with null waiting, keeps a waiting one
✔ AC9, AC31 (C23, C24): lastEvent is the newest event; /view uses the job's state
ℹ tests 69
ℹ suites 0
ℹ pass 69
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
dist/assets/index-D3KALTSH.css                              73.90 kB │ gzip: 12.77 kB
dist/assets/index-1Nq7f7LW.js                              242.34 kB │ gzip: 79.85 kB

✓ built in 808ms
```
</details>

### Left running

None. The throwaway server on port 4399 was stopped.

## Merge with main

`git merge origin/main` (not a rebase) to take #424 (31dfdd6: factory state moves from `.scratch/factory/` to `factory/state/`, the scratch tracker branch of `backlog` goes). `format.md` merged cleanly. Two files conflicted:

- `factory/dashboard/server.mjs`: kept this job's `ACTIVE` and its move of `packView`, `md` and `COLUMNS` into `pack.mjs`; added #424's `STATE` constant; took #424's `export function backlog(root)` (no scratch branch); `/api/jobs` reads `main.md` from `STATE` and keeps this job's response (no `feed`). The rest of #424's `STATE` paths (`readStates`, otel, `rewatch`, receiver) merged cleanly.
- `factory/dashboard/server.test.mjs`: this job's imports (`parseEvents`, `frontmatter` from `pack.mjs`) plus #424's `backlog`; kept this job's trial-1 tests (C22, C23, C24) with their fixtures moved to `factory/state/`, and #424's three state-folder and backlog tests after them.

No behaviour changed beyond the two sides; no resolution needed new code.

Gate: `pnpm --dir factory/dashboard test` pass (1s), `tests 69 -> 72, pass 72, fail 0`; `check` pass (2s), `0 ERRORS 0 WARNINGS`; `build` pass (1s), `✓ built`.
