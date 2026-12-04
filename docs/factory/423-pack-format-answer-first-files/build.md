## Round 2

Fixes trial 1's C4 and C50 (guilty, quality), and C51 and C52 as the user asked, after Q12 changed AC3, AC8 and AC9.

### What changed

- `factory/dashboard/pack.mjs`: C4: one predicate, `isVerdict` (`title === "Verdict"`), for the trial fold rule and `trialStatus`. C51: Evidence shows `Count not recorded` when `verify.md` has content but no count. A trial with `## Verdict` first but no `blocking` keeps its verdict line, and *Latest trial* shows `—` and `Verdict not recorded`. C52: new `olderEvents` counts the stage-less `<time> <actor>: <text>` lines. The Timeline tab and the Overview get a `note` with that count.
- `factory/dashboard/src/lib/list.ts`: C50: new `packLink(href, tabKeys)`. It maps `<file>.md#frag` to the tab that shows the file and the fold id of the anchor, else returns null.
- `factory/dashboard/src/lib/JobSheet.svelte`: C50: a click handler on the sheet's scroll area. A pack link opens its tab and scrolls to the anchor. Any other link opens in a new tab (`noopener`). Links with their own `target` and `#` links behave as before. C51: the card shows a neutral `not recorded` chip and the verdict line. C52: the Timeline shows the note above its list.
- `factory/dashboard/src/lib/Overview.svelte`: *Latest* shows the note, and shows even with no events when there is one.
- `factory/dashboard/src/lib/api.ts`, `CONTRACT.md`: the `note` fields and the new empty states.
- `.claude/skills/factory/format.md`: the trial fold row names `## Verdict` exactly (C4); `blocking` and event-line rules mention `not recorded` and the count (C51, C52).
- Tests: `pack.test.mjs` (C4 case in AC7; AC3 (d)/(e), AC8, AC10, AC12 updated), `list.test.mjs` (C50 `packLink`), `server.test.mjs` (AC9 count). The fixture pack is unchanged.

### Oath

1. **Architecture:** `GET /api/jobs/<id>/view` → `packView` in `pack.mjs` builds the Timeline tab's `note` (from `olderEvents`) and `overview.note`, the Evidence `line` and the *Latest trial* stand. `trialStatus` now returns `verdict` whatever `blocking` is. On the client, `JobSheet.svelte`'s `follow` takes clicks on the scroll area (Overview and every tab), and calls `packLink` (`list.ts`) with the view's tab keys, then `show(tab)` and `go(id)`. No state is stored.
2. **Why this approach:** For C50, a pure helper in `list.ts` so Node can test it, the same as the other list logic. I didn't rewrite hrefs in `pack.mjs`: the ruling asked for the fix in JobSheet. For C4, the exact title, as the ruling said, rather than widening `trialStatus` to `/verdict/i`.
3. **Assumptions:** (a) A link's fragment equals the heading slug `pack.mjs` makes (GitHub-style lowercase-dashed anchors). If it doesn't, for example with punctuation that GitHub keeps or a duplicate heading's `-2`, the tab opens but doesn't scroll. (b) `packLink` repeats `pack.mjs`'s id scheme (`pv-<tab key slug>[-<file>]-<frag>`). If that scheme changes, the scroll target is missed. (c) An unknown `.md` link, or a path with `/` outside `research/`, opens in a new tab on the dashboard's server, which likely shows nothing.
4. **Races & failure:** `follow` runs after a view is loaded. A live update between the click and `tick()` only re-renders; `go` finds nothing and does nothing. The server side is read-only per request. No Myna data is touched.
5. **Proof:** `pnpm --dir factory/dashboard test`: 80 pass, 0 fail. Before the code, the new tests were red: 2 failing for C4/C50, then 5 for C51/C52. `pnpm --dir factory/dashboard check`: 0 errors, 0 warnings. `pnpm --dir factory/dashboard build`: `✓ built`. Browser: this worktree's server on a spare port, headless Chromium with Playwright. In job 423's Overview, a click on `context.md#glossary` leaves the URL at `/`, makes Context the active tab, shows `#pv-context-glossary` in view, and the sheet stays open.
6. **Blast radius:** every job sheet. Old packs now show `Count not recorded`, `Verdict not recorded` or the older-lines note where they showed `No matrix yet`, `in progress` or nothing. Every link in the sheet's content area now either switches tab or opens a new tab; none navigates the page.
7. **Not tested:** the Spec-tab click and the new-tab path in a browser (unit-tested through `packLink` only); the look of the `not recorded` chip and the two notes (no screenshot). `svelte-ignore` silences two a11y lints on the delegated click: Enter on a link fires click, which I didn't check with a keyboard.

### Gate

The gate is the dashboard's three commands, as in round 1. There is no `config.local.md`.

- dashboard test: pass, 1 s
- dashboard check: pass, 1 s
- dashboard build: pass, 2 s
- tests: 79 before, 80 after, 0 failing.

<details><summary>dashboard test (last lines)</summary>

```
✔ AC7: start reads the local config from root and config.md from its own checkout
ℹ tests 80
ℹ suites 0
ℹ pass 80
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
```

</details>

<details><summary>dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
COMPLETED 657 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>dashboard build (last lines)</summary>

```
dist/assets/index-_Y4p6NeU.css   76.77 kB │ gzip: 13.06 kB
dist/assets/index-DFJxQjJT.js   243.24 kB │ gzip: 80.18 kB
✓ built in 768ms
```

</details>

### Left running

None. The browser check's server was stopped.

## Round 1

### What changed

- `factory/dashboard/pack.mjs`: reads only the new format. `parseEvents` takes `<time> [<stage>] <actor>: <text>` and adds `stage`. The Overview gets `summary` and `changes` as the HTML of `## Summary` and `## What changes`. Evidence comes from `verify.md` frontmatter `proved` and `failing`. `trialStatus` reads `tier`, `blocking`, `charges` and the first paragraph of a leading `## Verdict`; charge titles keep today's heading lookup. The answer is a paragraph that opens with a bold `**Answer:**`, and the superseded chip comes from the end of the heading. Pack frontmatter goes through a helper that gives `{}` on bad YAML and drops a field of the wrong type. `packView` no longer takes `state`. Removed: the prose and ruling-heading trial rules, `failingRows`, the `## Problem` and `## Behaviour` Overview blocks, the plain `Answer:` and the `Superseded by` paragraph rules.
- `factory/dashboard/pack.test.mjs`: rewritten on the committed fixture pack. There are tests for #423 AC1 to AC8 and AC10 to AC14. The tests of the removed rules are gone, and the AC54 test is replaced by AC13's.
- `factory/dashboard/fixtures/pack/`: a new fixture pack, written wholly in the new format (AC11).
- `factory/dashboard/server.mjs`, `server.test.mjs`: `packView(job.pack)`. The AC9 `parseEvents` test, staged event fixtures, and `/view` reading `verify.md`, not `state.md`.
- `factory/dashboard/CONTRACT.md`, `src/lib/api.ts`, `src/lib/Overview.svelte`, `src/lib/JobSheet.svelte`, `src/app.css`: `summary` and `changes` as HTML fields (Overview shows them under *Summary* and *What changes*), `stage` on events, how trial and Evidence values are read. The unused `onjump`/`jump` and the `.changes` list styles are removed.
- `.claude/skills/factory/format.md`: the pack format (AC19 to AC30).
- `.claude/agents/factory-spec.md`, `factory-enrich.md`, `factory-builder.md`, `factory-router.md`, `.claude/skills/factory/SKILL.md`, `.claude/skills/trial/SKILL.md`, `.claude/skills/trial/prosecutors/evidence.md`: the writers follow `format.md` (AC31 to AC36). `judge.md` is unchanged, since it already uses the four ruling words.
- This pack on the board: I rendered it with `packView` in node, not in a browser with `pnpm factory:dash`. Tabs: Overview, Spec, Questions, Context, Design, Timeline. *Summary* and *What changes* show the spec's sections. 11 answers show, each with its `user` or `enrich` chip. Evidence is `—`, *No matrix yet*. The Timeline has stages spec, enrich and build.

### Oath

1. **Architecture:** `server.mjs` calls `parseEvents` on each job's `events.md` for the row (`lastEvent`), and `packView(pack)` for `GET /api/jobs/<id>/view`. In `pack.mjs`, `packFront` reads pack frontmatter safely. `proved`, `ids` and the `charges` check type the fields. `sectionHtml` renders a spec section. `trialStatus` builds the trial cards and *Latest trial*. `renderFile`'s `question()` builds the Questions tab. The Svelte side shows `overview.summary` and `overview.changes` with `{@html}`. No state is stored. Every value is read from the pack on each request.
2. **Why this approach:** Q3 drops the old-pack fallbacks, so each rule was replaced, not extended. `sectionHtml` re-parses the spec, so a section's `###` entries stay in its HTML ("as written"). I didn't rebuild it from `renderFile`'s split parts. The safe frontmatter helper is separate, so `state.md` and `main.md` still use the throwing `frontmatter` (design.md trap).
3. **Assumptions:** (a) markdown-it opens an inline with an empty text token before `**Answer:**`. I checked this, and the code skips empty text tokens. If a version changes that, answers stop being found. (b) YAML keeps the insertion order of `charges` keys. That holds for ids like `C1`, but an all-digit id (`1:`) would sort first. (c) A stage tag never holds spaces. A tag with a space is skipped as junk.
4. **Races & failure:** `packView` and `parseEvents` are read-only and per request. A file read mid-write gives a partial parse, the same as before. Bad YAML or a wrong type gives that field's empty state (AC12 test). Older packs render with less on the board (AC13 test). The change stores no Myna data.
5. **Proof:** `pnpm --dir factory/dashboard test` gives 79 pass and 0 fail. `pnpm --dir factory/dashboard check` gives 0 errors and 0 warnings. `pnpm --dir factory/dashboard build` ends with `✓ built`. Before the code change, the new tests failed: 19 failing on the old `pack.mjs`.
6. **Blast radius:** every job sheet and job row on the dashboard. Earlier packs lose their events, trial results, Evidence count and Overview blocks on the board. This is intended (Q3). The agent and skill files change what new jobs write. Job #384, still in spec, switches format when this merges.
7. **Not tested:** no browser or screenshot check of the Overview's new HTML blocks. The `.lead md` styling of a list inside *What changes* is unchecked. The `[reading]` criteria (AC15 to AC17, AC19 to AC36) are checked only by my own reading.

### Gate

The gate is the dashboard's three commands (spec AC18, design.md *Gate*). The app checks of `config.md` (app build, Rust tests, clippy, `pnpm check`, unit, extension and UI tests) are skipped, because the diff holds no app code (#421 `questions.md` Q9). There is no `config.local.md`.

- dashboard test: pass, 1 s
- dashboard check: pass, 2 s
- dashboard build: pass, 2 s
- tests: 80 before, 79 after. Old-rule tests were removed and new tests added; this run has 0 failing.

<details><summary>dashboard test (last lines)</summary>

```
✔ AC7: start reads the local config from root and config.md from its own checkout
ℹ tests 79
ℹ suites 0
ℹ pass 79
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
```

</details>

<details><summary>dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
COMPLETED 657 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>dashboard build (last lines)</summary>

```
$ vite build
✓ 735 modules transformed.
dist/index.html                    0.59 kB │ gzip:  0.37 kB
dist/assets/index-_Y4p6NeU.css    76.77 kB │ gzip: 13.06 kB
dist/assets/index-DGT8NOvh.js    242.05 kB │ gzip: 79.77 kB
✓ built in 825ms
```

</details>

### Left running

None.
