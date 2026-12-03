# Build: #401

## Round 1

### What changed

- `factory/dashboard/server.mjs`: new exported `packView(pack)` builds the job sheet's tabs (fixed order, unknown top-level `.md` files after Timeline sorted by name, Exhibits last; empty, whitespace-only and frontmatter-only files skipped). It splits markdown-it's tokens at top-level `##`/`###` headings: `##` becomes a `<section>`, `## Round <n>` and each trial file become `<details>` with the highest one open, `###` becomes `<details>` (open under `## Open` in Questions). Check tags turn into chips outside code, answered-by shows as a chip, and the label reads `Questions (n)`. `GET /api/jobs/:id/view` replaces `/files`. `/file` now serves only PNGs (the markdown branch had no callers left). `packFiles` removed.
- `factory/dashboard/server.test.mjs`: 12 new `packView` tests on #258's committed pack and a temp fixture pack (AC1-AC5, AC7, AC9-AC13, AC15-AC20, AC23).
- `factory/dashboard/src/lib/api.ts`: `PackTab` type; `api.view` replaces `api.files`/`api.file`.
- `factory/dashboard/src/lib/JobSheet.svelte`: tabs come from the view. Adds the sidebar (with file entries and nested headings in Trials and Research), Expand all / Collapse all per tab, and loading, error and empty states. A `folds` action records each `toggle` and reapplies the owner's folds after every live update. A tab that disappears falls back to the first tab, and closing the sheet or opening another job starts fresh. The sheet's width now uses the `data-[side=right]:` variant: the primitive's `data-[side=right]:sm:max-w-sm` had been overriding the old `sm:max-w-2xl`.
- `factory/dashboard/src/app.css`: styles for summary, fold and chip.
- No README change: README covers the Myna app, not the factory dashboard. No new glossary terms (format.md's words) and no new decision, so no ADR.

### Oath (author witness: the builder)

1. **Architecture:** Before, `JobSheet.svelte` called `/api/jobs/:id/files` for a file list and the events, then `/file?name=` once per `.md` to get its html, and grouped files into fixed tabs on the client. After, a single call to `/api/jobs/:id/view` runs `packView(job.pack)` in `server.mjs`, which reads the pack folder (top level plus `research/` and `exhibits/`) and returns `{ tabs: [{ key, label, html?, nav?, events?, images? }] }`. The client renders `html` with `{@html}` and `nav` as the sidebar. Fold state lives in the client's `opened` Map (fold id to open), keyed by stable slug ids (`pv-<tab>-<heading path>`). The entry point for live updates is unchanged: the server's `fs.watch` sends an SSE `change`, `App.svelte` bumps `version`, and JobSheet's effect calls the view again.
2. **Why this approach:** Building the structure on the server makes it testable with `node --test` at the agreed seam (AC23, #400 Testing Decisions), and markdown-it already runs there. Splitting markdown-it's token stream at top-level headings, rather than regex-splitting html or source lines, keeps fenced code, nested lists and reference links intact. I rejected rendering the tree as Svelte components: it means more client code and a JSON tree contract, whereas native `<details>` gives folding, Expand all and keyboard access for free. I took ideas from the prototype `proto-396/build.mjs` (KNOWN list, chips), but none of its search index, AC tables or timeline tables.
3. **Assumptions:** (a) Round headings read `Round <n>` at the start of the `##` text. A `## round 2` in lowercase would not fold. (b) `Answer:` starts a line or paragraph and ends with `(user)`/`(enrich)` right before `</p>`. Another form shows no chip. (c) The open-question count comes from a source regex (`### ` lines between `## Open` and the next `##`). A `### ` line inside a code fence under `## Open` would be miscounted. (d) Fold ids come from heading text. Renaming a heading counts as a new part (default state), which AC22 allows. (e) WebKit fires `toggle` both for programmatic `open` changes and on insertion. If a browser didn't, folds made by Expand all might not survive a live update.
4. **Races & failure:** A view response for a job the owner has since left is dropped (`shownJob` check). Two live updates in a row can resolve out of order, and an older response could briefly overwrite a newer one until the next change event. I don't guard that: the server debounces at 250 ms. A failed request shows `Couldn't load the pack: <error>` (AC8). A missing pack folder gives `{ tabs: [] }`, which shows "Nothing in this pack yet." (AC7). The change writes no stored data, so older builds are unaffected. Found during the browser check, outside this diff: the foreman's `.scratch/factory/401/state.md` in the main checkout has a `models:` flow map with a `#` inside it (`reason: default; prototype and #258 pack …`), which YAML reads as a comment. `loadJobs` throws on it, so `node server.mjs` crashes at startup today. That's the foreman's file, so I left it alone.
5. **Proof:** `pnpm --dir factory/dashboard test`: 17 pass, 0 fail. `pnpm --dir factory/dashboard check`: 0 errors, 0 warnings. For the browser check I copied `server.mjs` and `dist/` into a throwaway git root (`/tmp/pv401/repo`, port 4399, fixture jobs 258 and 9) and drove it in Playwright WebKit. #258 tabs: `Spec* | Questions (0) | Context | Evidence | Trials | Build | Timeline | migration` (first tab selected). Build folds `00000000000001000` (Round 4 open). Expand all gives all 1s and Collapse all all 0s. Trials: only trial-4 open. Clicking trial-1's "7. Verdict" in the sidebar opened trial-1 and scrolled to it (screenshot checked). On job 9 I folded Q1 (default open), then added `zz-probe.md`: the tab appeared live and the folds stayed `00` (KEPT). I switched to zz-probe and deleted the file: the sheet fell back to `Questions (1)`.
6. **Blast radius:** Only `factory/dashboard`. `/api/jobs/:id/files` is gone, and the only caller was `JobSheet.svelte` (grep). `/file` still serves exhibit PNGs to `api.image`. `parseEvents`, `loadJobs` and `/api/jobs` are unchanged. The sheet is wider now (up to `max-w-5xl`).
7. **Not tested:** There are no automated client tests (the dashboard has no UI test harness, and adding one was out of scope). I checked AC6, AC8's error text, AC9's scroll, AC14, AC21 and AC22 by hand in WebKit only, not Chrome or Firefox. I didn't see the loading line or the error state in the browser: the requests resolved too fast, and I didn't force a 404. The out-of-order response race in 4 is untested.

### Gate

The app gate in `.claude/factory/config.md` (Tauri build, cargo test, clippy, `pnpm check`, unit, extension and UI tests) was **skipped by the user's decision Q1**: this job touches only `factory/dashboard`. The gate run was:

- `pnpm --dir factory/dashboard test`: **pass**, 1 s (deadline 5 min)
- `pnpm --dir factory/dashboard check`: **pass**, 1 s (deadline 5 min)

Tests: 5 before, 17 after (17 pass, 0 fail).

<details><summary>pnpm --dir factory/dashboard test (last lines)</summary>

```
✔ packView: empty files give no tab, a pack with nothing gives no tabs (4.295125ms)
✔ packView: no exhibits, no Exhibits tab (5.402125ms)
✔ packView on #258: tabs, unknown migration.md, subfolders and scripts ignored, Questions (0) (34.328333ms)
✔ packView: sidebar lists ## only; # heading and preamble shown unfolded (14.946084ms)
✔ packView: Trials and Research sidebar nest each file's ## headings (19.938416ms)
✔ packView: trials fold, ordered numerically, highest open (20.138417ms)
✔ packView: rounds fold with the latest open, verify.md's unheaded round 1 stays sections (13.522209ms)
✔ packView: ### items fold, open only under ## Open in Questions (17.88ms)
✔ packView: answered-by chip from the Answer: paragraph (17.739333ms)
✔ packView: chips outside code only, raw HTML escaped, frontmatter hidden (6.338583ms)
✔ packView: Timeline carries the parsed events (5.667292ms)
ℹ tests 17
ℹ suites 0
ℹ pass 17
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 267.580375
```

</details>

<details><summary>pnpm --dir factory/dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796285420487 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-401-dashboard-pack-view-tabs/factory/dashboard"
1796285420489 COMPLETED 654 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>
