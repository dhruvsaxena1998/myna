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

## Round 2

Fixes the blocking charges from trial 1 (V1, S1), the spec changes Q14 and Q15, and the cheap non-blocking guilty charges A2, A3 and U3. A1 is left as is: the client reads only `time`, `actor` and `what`. A4 is #414.

### What changed

- `factory/dashboard/server.mjs`:
  - V1: `stripFront` now also strips an empty frontmatter block (`---\n---`).
  - S1: research and trial file names go through `md.utils.escapeHtml` before reaching the html.
  - A2: `fs.statSync(..., { throwIfNoEntry: false })?.isFile()`, so a dangling symlink or a file that has vanished is skipped instead of failing the view.
- `factory/dashboard/server.test.mjs`: 3 new tests: empty frontmatter block (V1), `research/<img src=x onerror=alert(1)>.md` escaped (S1), dangling symlink skipped (A2).
- `factory/dashboard/src/lib/JobSheet.svelte`:
  - Q14: Expand all / Collapse all render only when the tab's html has a `data-fold` part.
  - Q15: a failed request sets `error` without dropping `tabs`. The error line shows above the view and a good refresh clears it. With no view yet, the error shows alone.
  - A3: a request counter, so only the newest answer is used. It replaces the `shownJob` check in the callbacks.
  - U3: sidebar entries use `py-1`, which makes them 24 px tall.

### Oath (author witness: the builder)

1. **Architecture:** The data flow is unchanged from round 1. `packView` filters files with a stat that tolerates a missing file, strips frontmatter with the widened regex, and escapes file names in the trials and research wrappers. On the client, the view effect numbers each `api.view` call (`request`) and ignores any answer that isn't the newest. A rejection now sets only `error`. The template shows the error line whenever `error` is set, and shows tabs whenever `tabs` is non-null, so on a failed refresh both show (Q15).
2. **Why this approach:** For escaping, I used markdown-it's own `escapeHtml`, already loaded, rather than a hand-written escape. For the stat, `throwIfNoEntry: false` is a one-argument change, where switching to `withFileTypes` would have meant reworking the listing. I chose a request counter over an effect-cleanup flag because it also covers the job switch, so the `shownJob` test in the callbacks went away. For Q14, a `data-fold` check on the html string beats a new server field, since the client already depends on that attribute (the contract #414 will write down).
3. **Assumptions:** (a) Files named in the html are only the `trial-\d+` and `research/*.md` names. Tab labels and sidebar titles are Svelte text, which Svelte escapes. If a future tab type puts a file name into the html, it must escape it too. (b) Q14's check relies on `data-fold` appearing only on fold elements. That holds because markdown-it runs with `html: false`, so pack text can't add the attribute; escaped text renders as `data-fold` without a preceding `<details` tag, and the substring check would still match. So a pack whose prose literally contains the text `data-fold` would show the buttons on a tab with nothing to fold. That's harmless: the buttons would simply do nothing.
4. **Races & failure:** A file deleted between `readdirSync` and `statSync` is now skipped. If it's deleted between `statSync` and `read`, `read`'s `existsSync` makes it empty, so it gets no tab. A failed refresh keeps the view (Q15). Out-of-order answers are ignored (A3). No stored data changes.
5. **Proof:** `pnpm --dir factory/dashboard test`: 20 pass, 0 fail. `pnpm --dir factory/dashboard check`: 0 errors, 0 warnings. WebKit against a throwaway root (`/tmp/pv401`, port 4399, #258, since removed): Context tab Expand-all buttons `0`, Build `1` (Q14). Sidebar entry heights `[24]` (U3). With `/view` stubbed to 500 and `events.md` touched: `Couldn't load the pack: boom` shows, all 8 tabs stay, Build stays active. With the stub removed and the file touched again, the error is gone and Build is still active (Q15).
6. **Blast radius:** Only `factory/dashboard`. `stripFront` is used only in `packView`, both for the content check and for rendering. `frontmatter()` (state files) is untouched.
7. **Not tested:** There are no automated client tests, so A3's ordering was not exercised. Out-of-order answers are hard to force by hand. I didn't recheck the first-load error state (no view yet) in the browser this round. Its branch is the same `{#if error}` line with no tabs under it.

### Gate

The app gate in `.claude/factory/config.md` (Tauri build, cargo test, clippy, `pnpm check`, unit, extension and UI tests) was **skipped by the user's decision Q1**: this job touches only `factory/dashboard`. The gate run was:

- `pnpm --dir factory/dashboard test`: **pass**, under 1 s (deadline 5 min)
- `pnpm --dir factory/dashboard check`: **pass**, 2 s (deadline 5 min)

Tests: 17 before, 20 after (20 pass, 0 fail).

<details><summary>pnpm --dir factory/dashboard test (last lines)</summary>

```
✔ packView: sidebar lists ## only; # heading and preamble shown unfolded (16.805167ms)
✔ packView: Trials and Research sidebar nest each file's ## headings (19.229292ms)
✔ packView: trials fold, ordered numerically, highest open (20.3995ms)
✔ packView: rounds fold with the latest open, verify.md's unheaded round 1 stays sections (14.467791ms)
✔ packView: ### items fold, open only under ## Open in Questions (22.31925ms)
✔ packView: answered-by chip from the Answer: paragraph (21.730666ms)
✔ packView: chips outside code only, raw HTML escaped, frontmatter hidden (5.805333ms)
✔ packView: Timeline carries the parsed events (4.876375ms)
✔ packView: an empty frontmatter block gives no tab (5.010625ms)
✔ packView: research file names are escaped (5.39425ms)
✔ packView: a dangling symlink is skipped (4.917333ms)
ℹ tests 20
ℹ suites 0
ℹ pass 20
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 273.560708
```

</details>

<details><summary>pnpm --dir factory/dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796286510131 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-401-dashboard-pack-view-tabs/factory/dashboard"
1796286510134 COMPLETED 654 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

## Round 3

Fixes trial 2's blocking charge X3 the way A5 suggests. Also fixes the non-blocking U5 and X4.

### What changed

- `factory/dashboard/server.mjs`: each markdown tab now carries `foldable`, which is true when `packView` emitted at least one `<details>`. markdown-it runs with `html: false` and escapes every `<` from pack text, so only `packView` can write a raw `<details `.
- `factory/dashboard/server.test.mjs`: new test "foldable flag per tab". A tab with no folds whose prose and inline code mention `data-fold` gives `false`, as does Spec. Build and Trials give `true`.
- `factory/dashboard/src/lib/api.ts`: adds `foldable?: boolean` to `PackTab`.
- `factory/dashboard/src/lib/JobSheet.svelte`:
  - X3: Expand all / Collapse all now depend on `t.foldable`.
  - U5: the error line is always rendered as `role="status" aria-live="polite"`, so a screen reader announces it when it appears.
  - X4: a failed refresh reads "Couldn't refresh the pack (…). Showing the last copy; it retries on the next file change." The first-load error keeps "Couldn't load the pack: …".

### Oath (author witness: the builder)

1. **Architecture:** Only `packView` decides which parts fold, and now it also reports `foldable` per tab. The client reads the field and no longer parses the html. The error line is a persistent live region whose text depends on whether a view is already shown (`tabs` non-null).
2. **Why this approach:** A server field, as the judge ruled (A5), makes Q14 testable in `server.test.mjs` and removes the second copy of fold knowledge from the client. I considered counting folds inside `renderFile`, but that would have threaded a counter through the trials and research wrappers. `html.includes("<details ")` on the server's own output is correct by construction (see 3), and it's one line.
3. **Assumptions:** markdown-it stays `html: false` (AC20 requires it). If someone turned raw HTML on, pack text could inject `<details ` and the flag would be wrong. AC20's test (`<script>`/`<img>` escaped) would fail first. A live region inserted together with its text isn't reliably announced, so the `<p>` is always rendered and only its text changes.
4. **Races & failure:** No change since round 2. The request counter still drops stale answers. A failed refresh keeps the view and shows the new wording until a good refresh clears it.
5. **Proof:**
   - `pnpm --dir factory/dashboard test`: 21 pass, 0 fail.
   - `pnpm --dir factory/dashboard check`: 0 errors, 0 warnings.
   - WebKit against a throwaway root (`/tmp/pv401`, port 4399, #258 plus an `x3.md` that mentions `data-fold` in prose and code, since removed): Expand-all buttons x3 `0`, Context `0`, Build `1`. The status line is empty before; with `/view` stubbed to 500 and `events.md` touched it reads "Couldn't refresh the pack (boom). Showing the last copy; it retries on the next file change." and all 9 tabs stay. After a good refresh it is empty again.
6. **Blast radius:** Only `factory/dashboard`. The new field is additive; Timeline and Exhibits tabs don't have it, and they render no buttons.
7. **Not tested:** I did not test with a real screen reader. The live region was checked only as markup (`role="status"`, `aria-live="polite"`) in WebKit. The first-load error wording was not seen in the browser this round; its branch is the ternary's `tabs`-null arm.

### Gate

The app gate in `.claude/factory/config.md` (Tauri build, cargo test, clippy, `pnpm check`, unit, extension and UI tests) was **skipped by the user's decision Q1**: this job touches only `factory/dashboard`. The gate run was:

- `pnpm --dir factory/dashboard test`: **pass**, under 1 s (deadline 5 min)
- `pnpm --dir factory/dashboard check`: **pass**, 2 s (deadline 5 min)

Tests: 20 before, 21 after (21 pass, 0 fail).

<details><summary>pnpm --dir factory/dashboard test (last lines)</summary>

```
✔ packView: Trials and Research sidebar nest each file's ## headings (23.863917ms)
✔ packView: trials fold, ordered numerically, highest open (35.322917ms)
✔ packView: rounds fold with the latest open, verify.md's unheaded round 1 stays sections (14.829833ms)
✔ packView: ### items fold, open only under ## Open in Questions (19.711083ms)
✔ packView: answered-by chip from the Answer: paragraph (18.761584ms)
✔ packView: chips outside code only, raw HTML escaped, frontmatter hidden (5.045709ms)
✔ packView: Timeline carries the parsed events (4.899542ms)
✔ packView: an empty frontmatter block gives no tab (6.153625ms)
✔ packView: research file names are escaped (6.479834ms)
✔ packView: a dangling symlink is skipped (4.404ms)
✔ packView: foldable flag per tab (3.799583ms)
ℹ tests 21
ℹ suites 0
ℹ pass 21
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 298.131917
```

</details>

<details><summary>pnpm --dir factory/dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
1796286868380 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-401-dashboard-pack-view-tabs/factory/dashboard"
1796286868382 COMPLETED 654 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>
