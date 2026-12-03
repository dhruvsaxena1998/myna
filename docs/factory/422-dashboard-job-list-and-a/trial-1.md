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

### Phase one: charges (prosecutor ids renumbered: architecture A1–A3 → C8–C10, ui U1–U7 → C11–C17, ux X1–X4 → C18–C21)

#### Architecture prosecutor

P3 checked: no charge. server.mjs has a Host allow-list for both listeners and the 500 path returns a fixed "internal error"; the OTLP-failure `e.message` goes to console.log only.

##### C8: `packView` parses `spec.md` YAML with no guard, so one bad frontmatter blanks the whole job sheet
- prosecutor: architecture
- class: quality
- where: factory/dashboard/pack.mjs:327 (calls `frontmatter` at :14-16, which calls `YAML.parse` unguarded)
- evidence: before this change `/view` never parsed `spec.md` frontmatter. It now needs only the `issue` link, but invalid YAML makes `/view` return 500 and the sheet shows no tabs. The author's oath says it "throws as today", which holds for `state.md` and not for this path. No test.
- experiment: write a `spec.md` with `---\nissue: [\n---` in a temp pack and call `packView`. Expect it to throw.
- precedent: none

##### C9: Stage list and waiting-reason knowledge is duplicated across the server and the Svelte side
- prosecutor: architecture
- class: architecture-debt
- where: factory/dashboard/server.mjs:11 (`ACTIVE`), factory/dashboard/src/lib/list.ts:5 (`STAGES`), list.ts:8-17 (`ASK`)
- evidence: `column()` and `stageBar()` each hold the same five-stage list, and `format.md` holds the waiting vocabulary a third time. A new stage or `waiting` value must be added in three places; an unknown `waiting` falls back to the raw string. Deeper fix: the server sends `stages` (or a precomputed bar and phrase) in `/api/jobs`.
- experiment: none

##### C10: Trial verdict counts are parsed from free prose
- prosecutor: architecture
- class: architecture-debt
- where: factory/dashboard/pack.mjs:176 (`/Blocking:([^.;]*)/i`)
- evidence: a period inside the list ends the match early (L1); the author says it already misreads #402's `trial-1.md`. Deeper fix: `format.md` requires a machine-readable `blocking: <n>` line in `trial-<n>.md`.
- experiment: feed `Blocking: A1 (see src/x.rs), A2` to the verdict parser. Expect 1 where 2 is meant.

Leads: L1 see C10. L2 no charge (events.md append-only by contract). L3 see C8. L4 no charge (read-only tool, caught 500). L5 no charge (grepped: no remaining importers of COLUMNS/JobCard). L6 no charge (Evidence's lane). L7 no charge (no component harness in repo). L8 no charge (unchanged code re-pointed). L9 no charge (follows spec, App.svelte:50). L10–L12 no charge (presentation; ui/ux lane). L13 no charge (read path caught; write failure cosmetic).

#### Security prosecutor

No charges. No new way for untrusted text to reach HTML, a path, a command or a log.
- P3 does not apply: `hostOk` checked first on both listeners; `/view` errors return a generic `{error:"internal error"}`; `e.message` in `src/` is client error state only.
- markdown-it `html:false`; a one-off render confirmed `javascript:`/`data:` links stay literal text and `<img onerror>` is escaped. Ids and file names slugged or escaped before attributes. `outsideCode` rewrites only text outside tags with fixed regexes. The three `{@html}` sites (JobSheet.svelte:193, :216, Overview.svelte:38) take only `pack.mjs` output; events, state fields, labels are text. Issue and PR links need `^https?://`. `main.issue` href in App.svelte is unvalidated but unchanged from base.
- Outside the trust boundary (not charged): `state.md` `slug`/`worktree` feed `packDir`; symlinked `.md`/`.png` in a pack are read/served; a remote `![](http://…)` image renders as `<img>` (tracking pixel only for hostile pack text).
Leads: L1 no charge (numbers/text only). L2 no charge (text only). L3 no charge for security (generic 500; `yaml` caps alias bombs). L4 no charge (no privilege gain). L5 not security. L6–L7, L9–L13 no trust boundary. L8 no charge (`/api/start` unchanged: Host check, `x-factory` header, `ISSUE_ID` regex, `execFile`).

#### UI prosecutor

(From the diff and exhibits only; contrast figures are token estimates.)

##### C11: Row focus is nearly invisible, and a row cannot be activated with Space
- prosecutor: ui
- class: correctness
- where: factory/dashboard/src/lib/JobRow.svelte:21-28
- evidence: row is `role="button" tabindex=0` with `focus-visible:bg-muted/50 focus-visible:outline-none`: the focus cue is the same faint tint as hover on a `bg-card` row. `onkeydown` handles only `Enter`; a `role="button"` should also respond to Space. Section toggles and density buttons rely on the global `outline-ring/50` (app.css:121). The row is the only way to open a job (AC6).
- experiment: Tab through the list in light and dark and screenshot the focused row, a section heading and a density button; press Space on a focused row and report whether the sheet opens.

##### C12: Quiet text at `muted-foreground/70` and `/60` misses WCAG AA in light
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte:67 (age); Overview.svelte:51 `.evs` time; app.css `.md .hint`, `.md .empty-sec span`
- evidence: light `--muted-foreground` ≈ #737373 (~4.7:1); at 70% alpha ≈ 3:1 for 12–13px text. Dark passes.
- experiment: measure computed contrast of the age cell, the `.evs` time and `.hint` in light and dark.

##### C13: `chip-red` text (`red-600` on a 12% red tint) is below 4.5:1 at 11.5px in light
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/app.css (`.chip-red`)
- evidence: #dc2626 on a red tint ≈ 4.2:1; the other chips use the 700 shade.
- experiment: measure `.chip-red` in light and `.chip-amber` in dark.

##### C14: Truncated row title and second line have no tooltip; the row grid has no narrow-window behaviour (L11)
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte:22,34,38
- evidence: fixed columns `62px 1fr 190px 72px 64px 44px` + gaps + padding ≈ 534px; at 600px the title column is ≈ 65px. `truncate` with no `title=`.
- experiment: capture the list at 600px and 800px, comfortable and compact, long-titled job, light.

##### C15: The stalled marker is a 6px amber dot, colour-only, with the tooltip on the dot itself
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte:30
- evidence: 6px target; amber-500 on white ≈ 2.1:1; meaning by colour only (sr-only text for screen readers).
- experiment: none

##### C16: Stage-bar "off" segments use `bg-border`, which almost vanishes in dark
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/StageBar.svelte:12
- evidence: `border` is 10% white in dark; the stage name beside the bar still carries the information.
- experiment: none

##### C17: The `!important` override and the `role="separator"` inside a tablist
- prosecutor: ui
- class: architecture-debt
- where: factory/dashboard/src/app.css (`@container … .ov .status, .ov .more { … !important }`); JobSheet.svelte tab divider
- evidence: `!important` only beats same-file Tailwind utilities; a `role="separator"` among `role="tab"` children is not a valid tablist child.
- experiment: none

Leads: L1–L5, L7, L9, L13 not UI leads. L6 no charge (built matches prototype; differences are those the spec lists). L8 no charge (no visual state). L10 no charge. L11 see C14. L12 see C11 (Enter works; Space and focus cue are the gaps). AC51 values and the 881px container query checked and fine.

#### UX prosecutor

##### C18: One malformed `spec.md` blanks the whole job sheet, and the message gives no next step
- prosecutor: ux
- class: correctness
- where: factory/dashboard/pack.mjs:327 (`frontmatter(text["spec.md"]).issue`; `YAML.parse` at :16 has no try/catch); factory/dashboard/src/lib/JobSheet.svelte:106 and :115-117
- evidence: `/view` never parsed `spec.md` frontmatter before this diff, so bad YAML there is a new failure. `packView` throws, `/view` answers 500; with no earlier view the sheet shows only "Couldn't load the pack: <yaml error>", no tabs, so Build, Trials, Timeline and Questions are unreachable though they parse fine. No file named, no retry; nothing changes until a pack file changes. A bad `issue:` field should cost only the issue link.
- experiment: write `---\nissue: [unclosed\n---` as the top of a pack's `spec.md`, with `build.md` and `events.md` present. Open the job: is any tab or the timeline reachable, what does the message say? Then fix `spec.md`: does the sheet recover without closing and reopening?

##### C19: Switching tabs keeps the previous tab's scroll position
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:141 (one `scroller` div wraps every `Tabs.Content`); :103 (`ontab` only sets `current`)
- evidence: all tabs share one scroll container; nothing resets `scrollTop` when `current` changes. Scroll far down Spec, then click Trials, "Full timeline →" or a "Where it stands" card: the new tab opens at the old offset.
- experiment: open a job with a long Spec tab, scroll to the bottom, click Trials, record `scroller.scrollTop`. Repeat from an Overview card that jumps to a tab.

##### C20: The Copy button fails silently, and the Backlog drop target may be covered by the modal
- prosecutor: ux
- class: correctness
- where: factory/dashboard/src/lib/Overview.svelte:14-17 (`copy`); factory/dashboard/src/App.svelte:154-157 (drop handler) with src/lib/Backlog.svelte:33 (`Dialog.Root` is modal)
- evidence: Copy: `await navigator.clipboard.writeText` has no catch; on refusal the button stays "Copy" with no message (`start()` already has a fallback toast pattern). Drag: AC16 says drag from the Backlog onto *In progress*; the Backlog is a modal `Dialog` with an overlay over the list and nothing closes it on `dragstart`, so `dragover`/`drop` may hit the overlay and `start()` never run. The Backlog description was changed to promise this drop.
- experiment: in a real browser, open Backlog and drag an issue row over the In progress heading with `/api/start` stubbed: does the section receive `drop` and `start()` run? Separately, stub `navigator.clipboard.writeText` to reject, click Copy on a *Needs you* job, observe the button and any message.
- spec-change: yes, if the fix closes the Backlog on drag start, or adds a failure message to Copy

##### C21: Keyboard flow around the job sheet and rows is incomplete
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte:23-26 (`onkeydown` Enter only; `role="button"`); factory/dashboard/src/App.svelte:178 (`openId` set with no trigger element)
- evidence: a `role="button"` row responds to Enter but not Space (the spec asks only for Enter, AC8). The sheet opens from state, not a `Sheet.Trigger`, so on close focus likely falls to `<body>`. Focus shown only as `bg-muted/50`, same as hover.
- experiment: Tab to a row, press Enter, press Escape, read `document.activeElement`. Also press Space on a focused row.

Leads: L3 see C18. L7 no charge (folds re-applied by id, scrollTop restored after `tick()`; tab-switch scroll is X2). L8 see C20. L9 no charge (AC7; `seenWaiting` started empty before too). L10 no charge (filtered Done total, hidden while filtering and at ≤10). L12 see C21. Not looked at: L1, L2, L4–L6, L11, L13. Not charged: before the first `/api/jobs` response or with the server down, both sections show "Nothing here" under the error banner (same as before).

### Phase two: Evidence (experiments and own checks)

Courtroom `myna.trial-422-dashboard-job-list-and-a`, built dashboard on :4411 (OTLP :4412) against a throwaway `/tmp` root (five crafted jobs, a bad-spec pack, copies of the real 422 pack), WebKit. Contrast from computed colours, alpha and ancestor backgrounds composited. Done-checks in the courtroom: test 58/58, check 0/0, build ok.

**Experiment results**

- **C8 / C18:** `packView` on a pack whose `spec.md` starts `---\nissue: [unclosed\n---` → throws `YAMLParseError Flow sequence in block collection must be sufficiently indented and end with a ] at line 1, column 17`. `/view` → 500 `{"error":"internal error"}`. Browser: sheet shows `Couldn't load the pack: internal error`, 0 tabs, no tablist. Correction to C18's evidence: the message is "internal error", not the YAML error, and doesn't name `spec.md`. Fixing `spec.md` with the sheet open → recovered within 3 s via SSE (tabs `Overview, Spec, Build r1, Timeline`, issue link shown). On base `b7f06b7` the same pack → `packView` succeeded (tabs `spec, build, timeline`): **the failure is new**; the author's "throws as today" does not hold for this path. Exhibit `built-sheet-bad-spec-light.png`.
- **C10:** `trialStatus`, C1 and C2 guilty, C3 acquitted: `Blocking: C1 (see src/x.rs), C2.` → 1; `Blocking: C1 (src/x.rs, line 4), C2.` → 1; `Blocking: C1 (the value is 1.5 ms), C2.` → 1; control `Blocking: C1, C2.` → 2. **Confirmed.**
- **C11 / C21:** focused row `:focus-visible=true outline=none bg=oklab(0.97 0 0 / 0.5)` (light), `oklab(0.269 0 0 / 0.5)` (dark): a faint tint, no ring. **C11 confirmed.** Section heading and density button get native `outline: auto` (visible ring). Space on a focused row → sheet does not open (light and dark). Tab to row, Enter, Escape → `document.activeElement` is the same row: **focus return works, contradicting C21's guess**. (WebKit's Tab skips `<button>` by default; headings/density reached with `.focus()`.) Exhibits `built-focus-{row,heading,density}-{light,dark}.png`.
- **C12:** target 4.5:1. **Fails in light and in dark** (the ui prosecutor's "dark passes" is wrong):

  | Element | Light | Dark |
  |---|---|---|
  | Row age cell (12px) | 2.64 (#9b9b9b on #f9f9f9) | 3.83 |
  | Overview `.evs` time (12px) | 2.72 | 4.01 |
  | `.md .hint` (12.5px) | 2.72 | 4.01 |

  `.empty-sec span` not present in any tab of the packs used; not measured.
- **C13:** `.chip-red` light 3.99 (#e7000b on #fee5e7, 11.5px): fails. `.chip-amber` dark 7.30: passes. Also measured: `.chip-amber` light 4.28 (fails), `.chip-red` dark 5.62.
- **C14:** 600px: title column 8px (comfortable) / 0px (compact); page scrolls sideways and the Backlog button is clipped. 800px: 208px / 67px. No `title` attribute at any width. Exhibits `built-list-{600,800}px-{comfortable,compact}-light.png`.
- **C19:** Spec scrolled to 1464/1961, click Build → `scrollTop` 668 (Build `scrollHeight` 1165): old offset carried. (Trials → 0 only because it's shorter than the viewport.) Overview Evidence card from `scrollTop` 300 → 300 after; Questions card → 192 (clamped). "What changes" jump scrolls to its anchor (345). **Confirmed.**
- **C20(a):** Backlog open, `/api/backlog` and `/api/start` stubbed, real mouse drag onto *In progress*: events `dragstart`, `dragenter@dialog-overlay`, `dragover@dialog-overlay`; no `drop`, no `/api/start` request; `elementFromPoint` at the section is `data-slot=dialog-overlay`. **The AC16 drag-from-Backlog path is broken.** Control: a synthetic `drop` on the section with no dialog fires `POST /api/start?issue=777`.
- **C20(b):** `navigator.clipboard.writeText` rejecting, Copy clicked on #902: label stays "Copy", `role=status` empty, unhandled `pageerror: Error: NotAllowedError: denied`. **Confirmed.**

**Own checks:** 1. both witnesses' proofs reproduce. 2. 21 one-line mutations over `column()`, `loadJobs`, `list.ts`, the `/view` wiring: caught (red) for `column()` waiting+done, waiting+abandoned, `pr` not active, Done cut threshold and slice, sort order, approve command, `stageBar` on/label, `secondLine` separator, `readStored` catch, `need` passthrough, `ASK` phrases (approve, rounds-exhausted, apply), `stalled` threshold; one equivalent mutant (`!state.waiting &&` in `column()`); uncaught → C22–C24. 3. as above. 4. N/A (no Tauri). 5. covered by the experiments. 6. no manual checklist (WebKit only; Chromium and real Safari not tried).

Left running: none of Evidence's. Seen and not Evidence's: the owner's dashboard (PID 2943), job 424's Playwright run.

##### C22: `loadJobs` dropping jobs with no section (unknown stage, abandoned) has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs:66-76 (`.filter((j) => j.column)`)
- evidence: replacing the filter with `.filter((j) => j.stage !== "abandoned")` leaves 58/58 green; an unknown-stage job would show with `column: null`.
- experiment: none

##### C23: `lastEvent` being the latest event has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs (`lastEvent: events.at(-1) ?? null`)
- evidence: `events[0]` instead of `events.at(-1)` leaves 58/58 green; the row's second line would show the oldest event.
- experiment: none

##### C24: `/api/jobs/<id>/view` passing the job's state to `packView` has no test
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs (the `/view` handler, `packView(job.pack, job)`)
- evidence: `packView(job.pack)` leaves 58/58 green; the Overview's Evidence line reads `state.verify` (pack.mjs:239) and would silently show "—". `pack.test.mjs` only calls `packView` directly.
- experiment: none

##### C25: at 600px the list overflows sideways and clips the header controls
- prosecutor: evidence
- class: quality
- where: factory/dashboard/src/App.svelte (header and main) with src/lib/JobRow.svelte:22 (fixed-width row grid)
- evidence: at 600px `documentElement.scrollWidth > innerWidth`; the Backlog button is clipped and the theme toggle pushed off-screen. `exhibits/built-list-600px-comfortable-light.png`.
- experiment: none

### Lead coverage

L1 → C10. L2 no charge (events append-only by contract). L3 → C8, C18. L4 no charge (read-only tool, caught 500). L5 no charge (grepped: no importers left). L6 → C11–C14 and phase-zero notes. L7 → C19 (tab switch); live-update state kept (verified). L8 → C20(a). L9 no charge (AC7). L10 no charge (logic tested in `list.test.mjs`). L11 → C14, C25. L12 → C11, C21. L13 no charge (read path caught; write failure cosmetic).

## 5. Rebuttal

No live author (factory mode); the fresh witness rebuts, with evidence only.

- C1: no rebuttal; no test for the `slice(0, 3)` cap, `n === m` or the `verify` regex shape (nearest, `pack.test.mjs:116`, only tries `verify: "lots"`).
- C2: partial; `pack.test.mjs:136` exercises `## Behavior` for AC30 (What changes), but no test that a `## Behavior` section starts open; otherwise no rebuttal.
- C3: no rebuttal; `pack.test.mjs:31-33` only has `Answer:` at the start of a paragraph.
- C4: no rebuttal; no test with two non-round `##` sections in the Build tab.
- C5: no rebuttal; no test pinning the Full record minutes.
- C6: no rebuttal; no `withdrawn` ruling test in `pack.test.mjs`.
- C7: no rebuttal; no `[after apply]` check in `pack.test.mjs`.
- C8: no rebuttal; the experiment confirms `packView` throws on bad `spec.md` YAML where `b7f06b7` did not; `pack.mjs:327` has no guard.
- C9: partly excused; the waiting phrases and commands are spec-mandated (spec.md "What a job needs from the owner", AC1, AC27), pinned by `list.test.mjs` "AC27, AC9"; no evidence against the duplication itself, so no rebuttal.
- C10: no rebuttal; the experiment confirms the misparse; `build.md` oath 3 and `context.md` list it as an accepted limit on #402's `trial-1.md`.
- C11: partial; AC8 requires only Enter (`JobRow.svelte:26`), so Space is outside the spec; no rebuttal on the tint-only focus cue.
- C12: no rebuttal; measured.
- C13: no rebuttal; measured (`chip-red` light 3.99).
- C14: no rebuttal; measured (8px / 0px at 600px, no `title`).
- C15: partial; AC14 asks only for "the text or tooltip `stalled`", which `JobRow.svelte:30` provides (tooltip and sr-only text); the 6px colour-only dot is unrebutted.
- C16: partial; AC10 puts the stage name beside the bar, so the information is not colour-only; no contrast evidence on the segments themselves.
- C17: no rebuttal.
- C18: no rebuttal; same defect as C8 (message is "internal error"; the sheet recovers on the next SSE update).
- C19: no rebuttal; `scrollTop` 668 carried from Spec to Build.
- C20: no rebuttal; no `drop` with the modal overlay under the pointer; unhandled rejection in `Overview.svelte:14`, `copy()` has no catch.
- C21: partial; the experiment shows focus returns to the row after Escape, refuting the focus-return claim; AC8 specifies only Enter; the focus cue and Space (C11) are unrebutted.
- C22: no rebuttal; no test of `loadJobs` dropping sectionless jobs.
- C23: no rebuttal; no test on `lastEvent`.
- C24: no rebuttal; `pack.test.mjs` calls `packView` directly; no HTTP test passing `verify` state.
- C25: no rebuttal; measured overflow at 600px. The spec's only width rule (AC18) is for the sheet; no list-width AC, so real but not a spec breach.

## 6. Ruling

Judge agent (opus), on the charge blocks, attached evidence and rebuttals only. Verbatim:

C1: guilty
- why: pack.mjs:338 (`fails.slice(0, 3)`, `n === m`) and :239 (`/^(\d+)\/(\d+)$/`) are as cited. The `slice(0, 4)`, `n >= m` and dropped-`$` mutations all pass, and the rebuttal confirms no test covers them (nearest is pack.test.mjs:116, `verify: "lots"`). AC31 is a `[test]` criterion.
- next: add pack.test.mjs cases: four failing rows show three; `verify: "3/5"` gives `2 waiting` and `5/5` gives `Every criterion proved`; `verify: "3/5x"` gives `—` / `No matrix yet`.

C2: guilty
- why: pack.mjs:84 `/^(Problem|Behaviou?r)$/`. The `Behaviour`-only mutation passes. pack.test.mjs:136 uses `## Behavior` only for AC30, not for AC38's start-open rule.
- next: add a test that a spec with `## Behavior` renders that section open.

C3: guilty
- why: pack.mjs:107 `paras.find((x) => x.startsWith("Answer:"))`. The `includes` mutation passes, and pack.test.mjs:31-33 only has `Answer:` at the start of a paragraph.
- next: add a question where an earlier paragraph contains `Answer:` mid-text, and assert the later `Answer:` paragraph is the one taken.

C4: guilty
- why: pack.mjs:78 `roundsFirst` keeps the other sections in file order. Reversing them passes, and no test has two non-round `##` sections.
- next: add a build.md test with two non-round `##` sections after the rounds and assert they stay in file order.

C5: guilty
- why: pack.mjs:269 `Math.round(words(text[f]) / 230)`. The `/200` mutation passes, and no test pins the Full record minutes (AC43, `[test]`).
- next: add a trial file of known length (e.g. 690 words) and assert `3 min` in the Full record hint.

C6: guilty
- why: pack.mjs:138 `RULING` includes `withdrawn`. Removing it passes, and pack.test.mjs has no `withdrawn` test (AC45, `[test]`).
- next: add a `### C1: withdrawn` heading test: the charge is parsed with ruling `withdrawn` and gets the green chip.

C7: guilty
- why: pack.mjs:43 `TAGS` includes `after apply`. The mutation passes, and no test has an `[after apply]` tag (AC50, `[test]`).
- next: add a test that `[after apply]` outside code becomes a chip.

C8: guilty
- why: the experiment shows `packView` throws YAMLParseError on `issue: [unclosed`, `/view` answers 500 and the sheet has 0 tabs. On base b7f06b7 the same pack rendered. The cause is pack.mjs:327 calling an unguarded `YAML.parse` (:16).
- next: same fix as C18.

C9: guilty
- why: server.mjs:13 `ACTIVE` and list.ts:5 `STAGES` hold the same five stages. list.ts:8-17 `ASK` repeats the waiting vocabulary, which the spec requires. The duplication is a fact; it causes no failure today.
- next: optional. The server could send `stages` (or the precomputed bar and phrase) in `/api/jobs`.

C10: guilty
- why: the experiment confirms `Blocking: C1 (see src/x.rs), C2.` gives 1 (pack.mjs:176). That is the literal rule of AC45 ("up to the next `.` or `;`").
- next: a machine-readable `blocking:` field in trial records, which #423 already owns (trial frontmatter `blocking`).
- spec-change: yes

C11: guilty
- why: JobRow.svelte:21 sets `focus-visible:outline-none` and only `bg-muted/50`, the same as hover. The measured focused row shows `outline=none` and a 0.5-alpha tint, no ring, in both themes. Space does not open the sheet (:26 handles Enter only).
- next: drop `focus-visible:outline-none` (or add a `focus-visible:ring`) so the row gets the house focus cue like the headings and density buttons. Optionally handle `" "` with `preventDefault` too.

C12: guilty
- why: measured contrast is below 4.5:1 in light (2.64 / 2.72 / 2.72) and in dark (3.83 / 4.01 / 4.01).
- next: use full `text-muted-foreground` (no /70 or /60) for the age cell, the `.evs` time and `.hint`, then re-measure.

C13: guilty
- why: `.chip-red` measures 3.99 in light (#e7000b on #fee5e7, 11.5px).
- next: use the 700 shade for `.chip-red` text in light. Also check `.chip-amber` light, which measured 4.28.

C14: guilty
- why: at 600px the title column measures 8px (comfortable) and 0px (compact). No `title` attribute at any width. JobRow.svelte:22 uses a fixed-column grid.
- next: add `title=` to the truncated title and second line; narrow-window layout is covered by C25.

C15: guilty
- why: JobRow.svelte:30 is a `size-1.5 bg-amber-500` dot with `title="stalled"` on the 6px span, so the meaning is carried by colour alone. AC14 is met, so this is quality only.
- next: optional. Show a `stalled` text chip or put the tooltip on a larger target.

C16: unproven
- why: StageBar.svelte:12 uses `bg-border` for off segments, but nothing measured them in dark mode. The charge has no evidence and no experiment.
- next: measure the contrast of an off segment against the row background in dark mode.

C17: guilty
- why: app.css:185 has the `!important` override, and JobSheet.svelte:150 puts a `role="separator"` span among the tabs. Both are as described.
- next: make the tab divider `aria-hidden` instead of `role="separator"`, and raise the container rule's specificity so it doesn't need `!important`.

C18: guilty
- why: the experiment shows that a bad `spec.md` frontmatter now gives a 500, and the sheet shows "Couldn't load the pack: internal error" with no tabs. On base the same pack rendered. The cause is the unguarded `frontmatter(text["spec.md"]).issue` at pack.mjs:327, a new regression that blocks every tab for the cost of one optional link. The sheet does recover on the next SSE update.
- next: wrap the `issue` read at pack.mjs:327 in try/catch, falling back to no issue link, and add a pack.test.mjs case with `issue: [unclosed` asserting that the view renders without the link.

C19: guilty
- why: measured. Spec scrolled to 1464, then clicking Build gives `scrollTop` 668. JobSheet.svelte:103 `ontab` sets only `current`.
- next: reset `scroller.scrollTop = 0` on a user tab change (not on a live update, AC26), unless the change targets an anchor.

C20: guilty
- why: (a) during a real drag the pointer is over `dialog-overlay`, no `drop` fires and no `/api/start` is sent, which breaks AC16 (Backlog.svelte:33 is a modal `Dialog.Root`). (b) When `writeText` rejects, Copy stays "Copy" and the page logs an unhandled `NotAllowedError` (Overview.svelte:14-17 has no catch).
- next: close the Backlog dialog on `dragstart` (or make it non-modal) so the drop reaches *In progress*. Catch the `copy()` rejection and show the failure, as `start()`'s toast does.
- spec-change: yes

C21: acquitted
- why: the evidence refutes the charge's distinctive claim. After Tab, Enter and Escape, `document.activeElement` is the same row, so focus does return. The remaining Space and focus-cue points are C11's, and AC8 asks only for Enter.
- next: none (covered by C11)

C22: guilty
- why: server.mjs:76 `.filter((j) => j.column)`. The `stage !== "abandoned"` mutation passes 58/58, so AC1's "unknown stage, null waiting: no section" (`[test]`) is not tested through `loadJobs`.
- next: add a server test where a pack with an unknown stage and null `waiting` is absent from `loadJobs`.

C23: guilty
- why: server.mjs:307 `events.at(-1)`. The `events[0]` mutation passes 58/58, and AC9's second line depends on it.
- next: add a test that `/api/jobs` (or the mapping) gives `lastEvent` as the newest of several events.

C24: guilty
- why: server.mjs:312 `packView(job.pack, job)`. Dropping `job` passes 58/58, and the AC31 Evidence value would silently show `—`.
- next: add an HTTP-level (or handler) test where `/view` for a job with `verify: "3/5"` returns Evidence `3/5`.

C25: guilty
- why: measured. At 600px `scrollWidth > innerWidth`, the Backlog button is clipped and the theme toggle is off-screen (exhibit built-list-600px-comfortable-light.png). No list-width AC exists, so this is quality.
- next: let the header wrap and drop the verify/age columns of the row grid below a container width, then re-capture at 600px.

Remarks
- Blocking at low tier (guilty correctness): C1-C7, C11, C18, C20, C22, C23, C24. C20 also goes to the user (spec-change). C10 is non-blocking but routed to #423 (spec-change).
- The C1-C7 and C22-C24 test gaps cover correct code; each needs only a test, with no code change.
- C8 and C18 are one defect filed twice; one fix closes both.
- C11 and C21 overlap; only C11 stands.
- Not checked: I ran no tests or servers and relied on the attached measurements and mutation results as given.

### Follow-ups

- C10: #423 already owns the machine-readable `blocking` field (this spec, *Out of scope*: "`trial-<n>.md` frontmatter `tier`, `blocking`, `charges`"). No new issue.
- C9 (architecture debt): filed as https://github.com/dhruvsaxena1998/myna/issues/425 (`needs-triage`, *Factory improvements*).
- C17 (architecture debt in this change's own new code): left to the builder as a cheap non-blocking fix.
- Precedents: none proposed (the guilty patterns are this change's own test gaps and one modal overlay; none recurs from earlier trials). P3 checked by architecture and security, no hit.

## 7. Verdict

Tier **low**. **Blocking (13):** C1, C2, C3, C4, C5, C6, C7, C11, C18 (with C8), C20, C22, C23, C24. **To the user (spec-change):** C20, C10. **Non-blocking, guilty:** C8 (with C18), C9, C10, C12, C13, C14, C15, C17, C19, C25. **Unproven:** C16. **Acquitted:** C21. Manual checks: none.
