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
