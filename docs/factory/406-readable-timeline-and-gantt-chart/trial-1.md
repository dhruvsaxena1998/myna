---
tier: low
blocking: []
charges:
  C1: guilty
  C2: acquitted
  C3: guilty
  C4: guilty
  C5: acquitted
  C6: acquitted
---

## Verdict

Tier low. No blocking charges. C1, C3 and C4 are guilty, all of class quality, so none blocks; each is cheap to fix. 45/46 criteria proved; AC46 waits for the merge.

## Tier

**Low.** The diff touches only the factory dashboard (`factory/dashboard/**`), its docs, the wiki and the job's pack. No High or Medium row of `risk.md` matches: no stored app data, no IPC, no `src/lib/*.svelte.ts` store (the dashboard's `src/lib` is its own app, not Myna's frontend), no extension.

Panel: architecture, security, evidence, plus ui and ux (the diff adds `factory/dashboard/src/lib/Timeline.svelte` and changes `JobSheet.svelte`). Security hunts only the general list: neither *Agent sandbox* nor *Permissions & signing* matched.

Standards: no rule of `CODE_STANDARDS.md` has `paths` that match a changed file (the rules' globs are `src/**`, `src-tauri/**` from the repo root; the changed Svelte files are under `factory/dashboard/src/`). No charges.

Precedents in scope: P3 (`factory/dashboard/**`), P4 (`**`).

## Testimony

### Author witness

The oath answers in `build.md` Round 1, `### Oath`.

### Fresh witness

1. **Architecture.** Everything is in `factory/dashboard/`. Before: `JobSheet.svelte` drew the timeline tab as a reversed `<ol>` of `t.events` plus `t.note`; `pack.mjs` built it with `parseEvents` and counted older lines with `olderEvents`. After: `pack.mjs` adds `parseOlder` and an `OLDER` regex shared with `olderEvents`, and sets `t.older`. `JobSheet.svelte` renders `<Timeline {job} tab={t} {version}/>`. `Timeline.svelte` loads `api.analytics(id)` (the #405 endpoint, unchanged) on each `version` bump and every 30 s while the job is active; a `$derived` calls the pure `timeline()` in `src/lib/timeline.ts`. `analytics`, `error`, `now` are `$state`; a `request` counter drops stale answers. With `analytics.steps`, stage bars come from steps and Waiting/Apply from `stretches()`; without, `stretches()` drives everything and untagged lines go by the `ACTOR` map. Also `--lane-*` in `app.css`, `CONTRACT.md`, `format.md`, two wiki pages, and the `test` script.
2. **Why.** One tab because #411 was folded in (Q4). Pure `timeline()` with `now` passed in, testable without a DOM. Hand SVG, no dependency (AC18). Reuses the #405 endpoint. `older` goes through `/view`; why not a new endpoint or client parsing: don't know. No Foreman lane (Q2).
3. **Assumptions.** Step `start` is local time with no offset; UTC values would shift bars against events. Unknown stage words are dropped silently. Only the last known step can be running. Free-text patterns (`waiting (on|for)`, `approved by (the )?owner`, `stopped…timeout`, `gate fail`, `rounds[ -]exhausted`) can miss or false-match. Label fit uses 6.2 px per character. Out-of-order `events.md` could give negative gaps; how they are shown: not checked.
4. **Races and failure.** The `request` counter keeps the newest answer. On error the previous analytics stay and `Couldn't load usage (…)` shows. `now` advances only when a load finishes, so a running bar can be up to 30 s stale. Read-only: nothing half-written. Nothing persisted, so no compatibility issue. Same-minute stretches merge into the previous one.
5. **Proof.** Ran `pnpm test` in `factory/dashboard`: 114/114 pass. `pnpm check`: 0 errors, 0 warnings. Did not run the gate or the app.
6. **Blast radius.** `olderEvents` regex change should match the same lines. `older` on the tab is ignored by other consumers. Extra analytics fetch per open tab, every 30 s when active. Global `--lane-*` variables. The test script now includes `timeline.test.mjs`.
7. **Not tested.** The screenshot criteria (AC2, 3, 16, 23, 26, 30, 36, 41), the 30 s timer and its cleanup, palette values against the dataviz reference, DST in `ticks()`, real live-job data, AC46 after merge.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree (the fresh witness doesn't know why `older` rides on `/view`; the design chose it, no lead) |
| 3 Assumptions | **L1:** an out-of-order `events.md` line gives a negative "since"; the author says it shows `<1 min`, the fresh witness didn't check. Is a negative gap shown as a real gap, hidden, or wrong? |
| 4 Races | **L2:** the author says `now` ticks on a 30 s interval; the fresh witness says `now` advances only when a load finishes. If analytics never loads (fallback, or a failing endpoint), does the running bar still grow? |
| 5 Proof | agree (both ran the dashboard tests: 114 pass) |
| 6 Blast radius | agree |
| 7 Not tested | **L3:** the component has no automated test: refresh timer and its cleanup, hover panel placement and Escape, keyboard focus, label fit. **L4:** DST handling of `ticks()` and of local-time parsing. **L5:** no screen-reader check of bars and markers. **L6:** palette values against the dataviz reference unverified. |

## Charges

Phase zero (Evidence, Verify and Exhibits): 45/46 proved, AC46 waiting for the merge (`verify.md`). Phase one: architecture and security filed no charges. Standards had no matching rule.

### C1: a marker's invisible hit line sits over the bars it crosses and blocks their hover
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte:182
- evidence: Evidence could not hover the middle of a Build bar in Playwright: the transparent 8px marker line, drawn after the bars, intercepted the pointer. The panel still opens at the bar's left edge and on keyboard focus.
- experiment: none

### C2: the load-error line shows the raw error and doesn't say the figures may be stale or that it retries
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte:107
- evidence: none yet
- experiment: open the Timeline tab with `/analytics` failing, light and dark (with C4's request)

### C3: expandable step rows show no sign that they open
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte:224-225
- evidence: `<summary>` with `display: grid` drops the disclosure triangle; the house chevron (app.css:184-187) is scoped to `.md`. In exhibits/timeline-table-light.png, rows with agent lines look the same as rows without.
- experiment: none

### C4: a focused marker shows only `opacity-70`
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte:163
- evidence: `outline-none focus-visible:opacity-70` on a dashed 1.5px line and a 10px word; bars get a foreground stroke on focus (line 118). No exhibit shows a focused marker.
- experiment: screenshot with a marker focused by Tab, light and dark

### C5: marker lines are drawn over bar labels
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte (markers `<g>` after the bars)
- evidence: exhibits/timeline-chart-light.png: the dashed stop line strikes through "30 min · 1 agent · $0.70" on Enrich; readable.
- experiment: none

### C6: an empty 30-unit marker strip shows above the lanes when the job has no markers
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/Timeline.svelte (`const TOP = 30`)
- evidence: exhibits/timeline-active-light.png shows a blank band above the first lane.
- experiment: none

### Leads

- L1: no charge. A negative gap shows `+<1 min`; cosmetic and only on a malformed file (architecture).
- L2: no charge. `load()` sets `now` on success and on error, and the 30 s interval calls `load()`, so the running bar grows when the endpoint fails (architecture).
- L3: covered by C1 and C4. Escape and label fit: no charge at low tier; geometry sits in the tested `timeline.ts`.
- L4: no charge. Ticks step with `setHours`; tests pass in three time zones.
- L5: no charge. Bars and markers have `role="img"` and an `aria-label`, and carry a word or glyph as well as colour (ui).
- L6: no charge. The ink values match design.md *Colours*; low-contrast light fills are named there with the lane names and the table as the answer (ui).

### Phase two: Evidence

- **C1 confirmed, narrow.** `elementFromPoint` at the middle of every bar returns the bar. At a marker's x on a bar's centre line it returns the marker's `line` (`stop at 20:10`, x=663; `gate at 20:40`, x=740, inside the Build bar x 559-791), light and dark. The transparent line blocks the bar's hover for about ±4 px around each marker, where the marker's panel opens instead. Exhibit: `exhibits/timeline-c1-hover-<theme>.png`.
- **C2 confirmed.** With `/analytics` returning 500, the tab shows `Couldn't load usage (Internal Server Error).` and renders the rest with "not measured". It doesn't say it retries. Exhibit: `exhibits/timeline-loaderror-<theme>.png`.
- **C4 confirmed.** Tab focus on a marker changes only its opacity to 70%; no ring or stroke. The hover panel opens on focus. Exhibit: `exhibits/timeline-marker-focus-<theme>.png`.
- **C5** also visible in the new screenshots.
- Single-event job: "Not enough events to draw a chart." shows with the headline, the Foreman row and the one event. Exhibit: `exhibits/timeline-single-<theme>.png`.
- Wiki: `docs/wiki/factory/dashboard.md` and `usage.md` match the code, follow the page format and their links resolve. No wiki charge.
- New charges: none.

## Rebuttal

By the fresh witness (no author session in factory mode).

- **C1:** Partial rebuttal. Phase two shows the middle of every bar hovers the bar; only about ±4 px around a marker's x is taken by the marker. design.md:130 makes the marker a vertical line over all lanes, and AC27/AC28 require each marker to take hover and focus (Timeline.svelte:182). The bar's panel also opens on keyboard focus (Timeline.svelte:154).
- **C2:** AC42 pins the exact line `Couldn't load usage (<error>).` above the headline and keeping the last analytics; design.md:124 asks for the sheet's error-line style with `role=status`; Timeline.svelte:107 does that. The 30 s interval calls `load()`, so it does retry. No criterion asks the line to say so.
- **C3:** Partial rebuttal. design.md:133 makes the `<summary>` the row so the keyboard opens it; Timeline.svelte:225 sets `cursor-pointer`. No AC requires a disclosure marker. No evidence against the observation that closed rows show no sign of opening beyond the cursor.
- **C4:** no rebuttal.
- **C5:** design.md:130 and AC30 specify a line over all lanes (Timeline.svelte:181). Phase two calls the crossed label readable; bar labels have `pointer-events="none"` (Timeline.svelte:159). No AC forbids a line crossing a label.
- **C6:** Partial rebuttal. The band holds the stacked marker words (Timeline.svelte:181, 183); the fixed offset keeps the layout still when markers come and go. No AC asks for a collapsed strip. No evidence against the band being blank on a job with no markers.

## Rulings

By the judge agent (opus), verbatim.

- **C1: guilty:** Phase two's elementFromPoint results show the 8px transparent hit line (Timeline.svelte:182), drawn after the bars, takes the pointer within about ±4 px of each marker's x on a bar, for example `gate at 20:40` inside the Build bar. AC27/AC28 say a marker must take hover, but no criterion says its hit area must cover the bars. Narrow and minor.
  - next: limit the marker's hit area to the marker-word strip above the lanes (y from 0 to TOP), or to a thin strip, so bars keep their hover across their full width. The dashed visible line stays.
- **C2: acquitted:** AC42 pins the wording `Couldn't load usage (<error>).`, and Timeline.svelte:107 shows exactly that line. Asking it to also say "stale" or "retrying" would change wording a criterion pins (P4). The charge shows no case the user didn't foresee, and the rebuttal shows the 30 s interval does retry.
- **C3: guilty:** Timeline.svelte:225 puts `display: grid` on the `<summary>`, which drops the disclosure triangle. The house chevron only applies under `.md` (app.css:184-187). In exhibits/timeline-table-light.png, rows that expand look the same as rows that don't. No AC pins this, so P4 doesn't apply.
  - next: add a chevron or other visible open/closed mark to expandable summary rows, reusing the house chevron style.
- **C4: guilty:** Timeline.svelte:163 gives a focused marker only `outline-none focus-visible:opacity-70`. Phase two confirms that Tab focus changes nothing but opacity (exhibits/timeline-marker-focus-*). Bars get a foreground stroke on focus. There is no rebuttal.
  - next: give a focused marker a visible indicator to match the bars, such as a foreground stroke on the line or a ring on the word, and check it in light and dark.
- **C5: acquitted:** AC30 and design.md:130 define the marker as a vertical line over the lanes, so crossing a label follows from the spec (P4). The evidence itself calls the crossed label readable, so no harm is shown.
- **C6: acquitted:** The 30-unit strip is deliberate (Timeline.svelte:57, "two rows of marker words above the lanes"), and a fixed offset keeps the layout still when markers appear. The exhibit shows a blank band, but no criterion or wrong output makes that a defect. It is a design preference.

Architecture debt: none. Precedents: P4 applied to acquit C2 and C5 (no guilty charge applied a precedent, so no hit count changes). No precedent proposals.

## Retro

None. C1, C3 and C4 are UI defects in one component, not patterns of how code is written here, so none becomes a rule proposal.
