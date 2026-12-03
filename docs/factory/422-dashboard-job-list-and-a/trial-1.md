# Trial 1: job 422, dashboard job list and reading-first job sheet

Target: `b7f06b7..factory/422-dashboard-job-list-and-a` (factory mode). Spec: `spec.md` (57 criteria). Author testimony: `build.md` Round 1 oath.

## 1. Tier

**low.** No High or Medium row matched:
- No `src-tauri/`, `src/`, `extension/`, stored data, IPC or update path in the diff. Every code change is under `factory/dashboard/` (a local dev tool, not shipped in Myna), plus `.claude/skills/factory/format.md` and this pack.
- *Shared frontend state* names the app's `src/lib/*.ts`; `factory/dashboard/src/lib/*.ts` is not that.

Panel: architecture, security, evidence (low roster), plus ui and ux (`.svelte` files touched). Security brief: neither *Agent sandbox* nor *Permissions & signing* matched; general list only.
Precedents matching the diff: P3 (`factory/dashboard/**`).

## 2. Testimony

### Author witness

`build.md` Round 1, *Oath* (factory mode: the builder's answers, not repeated here).

### Fresh witness

1. **Architecture:** Before, `server.mjs` held the renderer (`packView(pack)` with markdown-it, `renderFile`, tabs, `KNOWN`); `App.svelte` drew a kanban (`COLUMNS`, `JobCard.svelte`). After: `pack.mjs` (new) holds `frontmatter`, `parseEvents`, `trialStatus`, `renderFile`, `packView(pack, state)`; `server.mjs` imports them and drops markdown-it and yaml. `column()` returns `needs-you` (waiting, stage not done/abandoned) / `in-progress` (not waiting, one of the five active stages) / `done` / null. `/api/jobs/<id>/view` returns `{tabs, overview}`, documented in `CONTRACT.md`. Svelte: `list.ts` (`group`, `need`, `secondLine`, `stageBar`, `readStored`), `JobRow`, `StageBar`, `Overview`, reworked `JobSheet` and `App`, `api.ts`, `app.css`; `JobCard` deleted. Flow: pack files → `packView` (markdown-it `html:false`, `parse()` at `##`/`###`, `RULES` per file, `tagChips`, `wordChips`) → JSON → `{@html}` on HTML fields only. State: none on the server; `localStorage` `factory.density`, `factory.folds`, `factory.sheetWidth`; in `JobSheet` an `opened` Map, `current`, `width`, `request` counter. Entry points: `/view`, the SSE `version` bump, resize pointer events, drop on In progress. `format.md` gains the fold table and the Needs-you wording.
2. **Why this approach:** (inferred) renderer and list logic extracted so `node --test` can import them; `list.ts` is erasable TS that Node runs directly; Overview computed server-side from pack text ("dashboard writes no summary"). Rejected alternatives: don't know.
3. **Assumptions:** `events.md` is chronological (`latest` = `events.slice(-5).reverse()`). Trial blocking count parsed from prose (`/Blocking:([^.;]*)/`, "no blocking", else guilty count); other prose gives a wrong number, e.g. a period inside the list ends the match early. Charge headings `### <id>: <ruling>`, titles `###`/`####` `<id>: <title>`; other shapes give no charges. Reading time is words/230. `localStorage` failures fall back via `readStored`/`stored.set`. `wordChips` assumes no nested `td|th|h3|h4` (holds for markdown-it). `failingRows` guarded by `row?.length`.
4. **Races & failure:** `request` counter keeps only the newest answer; a failed refresh keeps the last view with an error line; folds re-applied by id (renaming a heading loses its fold). `read()` does `existsSync` then `readFileSync`: small TOCTOU that could throw, caught as a generic 500. **New failure path:** `packView` now calls `frontmatter(text["spec.md"])` → `YAML.parse` with no try/catch; invalid YAML in `spec.md` now makes `/view` 500 and the sheet shows no tabs. Before, `/view` never called `frontmatter` on `spec.md`. No test seen. Crash/quit: nothing to lose (read-only). Older Myna builds: not applicable.
5. **Proof:** `pnpm test` → tests 58, pass 58, fail 0; `pnpm check` → 0 errors 0 warnings; `pnpm build` → built. AC55 diff-scope check and screenshot ACs not run.
6. **Blast radius:** `column()` consumers: `/api/jobs`, `App.svelte` (counts, notifications, drop target), `JobRow`, `Backlog.svelte`. `server.test.mjs` cut ~200 lines, renderer tests moved. `COLUMNS` removed from `server.mjs`; other importers not grepped. `package.json` test script. `format.md` (AC72 only). Security: `{@html}` only on HTML fields (markdown-it `html:false` or `esc`); `issue`/`pr` links gated by `^https?://`; AC58 test covers `<script>`/`<img>`; verdict, charge titles, stands lines, events rendered as text.
7. **Not tested:** all `[screenshot]` ACs (sections and densities, sheet width/drag/reset, Resize separator, 880px Overview breakpoint, Copy/Copied, divider, AC26 scroll and folds on live update, themes); drag-to-start on In progress and `POST /api/start`; Svelte components (`use:folds`, `go()`/`jump()`, Open/Fold all); malformed `spec.md` YAML; TOCTOU; `Blocking:` prose variants; out-of-order events; `stored.set` throwing; `wordChips` on nested markup; keyboard (Enter opens a row); narrow-window clamping (520px min under 568px).

## 3. Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree (witness: rejected alternatives unknown) |
| 3 | **L1** trial `Blocking:` count parsed from prose: author admits #402's `trial-1.md` reads 1 where it means 2; witness names the period-in-list case. **L2** `events.md` assumed chronological for *latest*. |
| 4 | **L3** disagreement: author says invalid `spec.md` frontmatter "throws as today"; witness says `/view` never parsed `spec.md` frontmatter before, so this is a new way for the whole sheet to fail. **L4** `existsSync`→`readFileSync` TOCTOU. |
| 5 | agree (both: 58/58, check and build clean) |
| 6 | agree; **L5** importers of removed `COLUMNS` / moved `frontmatter` not grepped by the witness. |
| 7 | **L6** `[screenshot]` ACs checked by eye only (author) / not at all (witness). **L7** Svelte behaviour untested: `use:folds`, `go()`/`jump()`, Open/Fold all, AC26 keeps tab/folds/scroll on live update. **L8** drag from Backlog to *In progress* and `POST /api/start`. **L9** notifications limited to *Needs you*. **L10** `Show all <n>` not exercised by hand. **L11** list row's title column collapses under ~600px (author). **L12** keyboard: Enter on a row opens the sheet. **L13** `stored.set` throwing not tested. |

## 4. Charges

### Phase zero: Verify and Exhibits (Evidence)

Acceptance matrix: `verify.md`. 57 criteria: 50 proved, 7 partly proved (main behaviour bites, a sub-claim has no test), 0 failing, 0 manual (two supplementary manual checks listed). Baseline 58/58, check and build clean; ~120 one-line mutations went red except the sub-claims below. 45 exhibits `exhibits/built-*.png`, built dashboard in WebKit; Research tab dark only (synthetic pack). Other notes: AC25 loading and error lines read in code, not run; AC26 state survived an append but the refresh itself not observed separately; AC51 compared by eye for the list and Overview only. Not a charge: initial `empty:` at `pack.mjs:331` is dead (overwritten at :354).

#### C1: AC31 evidence line has untested sub-claims: the first-three cap, `n === m` and the two-number `verify` shape
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:338 (`fails.slice(0, 3)`, `n === m`) and :239 (the `verify` regex)
- evidence: with `slice(0, 4)`, `n >= m` or the regex's `$` dropped, `pnpm --dir factory/dashboard test` stays green
- experiment: none

#### C2: AC38 `Behavior` (US spelling) starting open has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:84
- evidence: the mutation `/^(Problem|Behaviour)$/` stays green
- experiment: none

#### C3: AC39 "answer is the paragraph that starts with `Answer:`" has no mid-paragraph case
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:107
- evidence: `x.startsWith("Answer:")` changed to `x.includes("Answer:")` stays green
- experiment: none

#### C4: AC41 "other `##` sections in file order" has no two-section case
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:78
- evidence: reversing the non-round sections stays green
- experiment: none

#### C5: AC43 *Full record* reading time has no pinned value
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:269
- evidence: `/230` changed to `/200` stays green
- experiment: none

#### C6: AC45 `withdrawn` ruling has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:138
- evidence: removing `|withdrawn` from `RULING` stays green
- experiment: none

#### C7: AC50 `[after apply]` check tag has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/pack.mjs:43
- evidence: `after apply` changed to `apply` in `TAGS` stays green
- experiment: none
