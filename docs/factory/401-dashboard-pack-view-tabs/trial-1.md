# Trial 1: job 401, pack view

Target: `62e9769..HEAD` (branch `factory/401-dashboard-pack-view-tabs`, round 1). Spec: `spec.md` (AC1-AC24).

## 1. Tier: low

No row above Low matches. The changed lines stay in `factory/dashboard/` (`server.mjs`, `server.test.mjs`, `src/lib/JobSheet.svelte`, `src/lib/api.ts`, `src/app.css`) and the pack docs: no stored data, no Tauri command or event, nothing in `extension/`, and *Shared frontend state* names the app's `src/lib/`, not the dashboard's.

Panel: architecture, security, evidence, plus **ui** and **ux** (the diff touches a `.svelte` file). Security's brief: neither *Agent sandbox* nor *Permissions & signing* matched, so it hunts the general list only. Precedents: none whose `paths` match.

## 2. Testimony

### Author witness

The builder's oath, `build.md` → `## Round 1` → *Oath* (factory mode: not copied here).

### Fresh witness

Read from `spec.md`, `questions.md` and the code diff only; `build.md` not read. `pnpm test` in `factory/dashboard` passes 17/17 (run by me).

1. **Architecture.** Before: `/api/jobs/:id/files` listed files plus events, and the client fetched `/file?name=` once per `.md` and grouped them into fixed tabs (old `JobSheet.svelte` TABS). After: one endpoint `/api/jobs/:id/view` (`server.mjs:~270`) calls the exported `packView(pack)` (`server.mjs:155-200`). It returns `{tabs}`; each tab is `{key,label,html,nav}`, `{events}` or `{images}`. `renderFile` (`server.mjs:110-153`) parses with markdown-it tokens, splits at top-level `##`/`###`, and emits `<section>`/`<details data-fold>` with ids. `chips()` (`server.mjs:103`) post-processes the html. `/file` now serves only `.png` (`server.mjs:~278`). State lives in `JobSheet.svelte`: `tabs`, `current`, and a non-reactive `opened` Map keyed by fold id (kept across live updates, cleared when the job changes). The `folds` action re-applies it after each `{@html}` re-render. The refetch is driven by the existing `version` prop.
2. **Why this approach.** Alternatives: render and fold on the client (needs a markdown parser in the bundle and loses the server tests), or one request per file as before (N requests, no shared tab logic). Server-side shaping keeps `html:false` in one place and makes `packView` testable on #258's real pack. Weakness: ids come from heading text, so fold state is lost if a heading is renamed (acceptable under AC22 "new part gets default").
3. **Assumptions.**
   - Pack files are small and read synchronously on every refetch. If a pack grows large, the request blocks the server loop.
   - `fs.statSync` (`server.mjs:159`) on a broken symlink or a vanishing file mid-edit throws, which gives a 500 and the sheet shows the error (AC8). It is not caught inside `packView`, so one racing delete blanks the whole view until the next update.
   - Markdown files are followed through symlinks (`read`, `statSync`); only the PNG route uses `safeJoin`. Pack contents are repo-controlled, so low impact.
   - `<code>[\s\S]*?</code>` split in `chips` assumes markdown-it emits attribute-less `<code>` for inline code (true for this version; `<pre><code class="language-x">` is caught by the `<pre>` branch).
   - The question count (`server.mjs:~191`) counts lines starting `### ` in the Open section by regex, not tokens, so a `### ` line inside a fenced block under `## Open` would over-count; the `###` item parser (tokens) would not agree with it.
   - Answered-by chip regex requires the `Answer:` paragraph to end `(user)` or `(enrich)` right before `</p>`; an answer ending in a link or bold text still matches, one with a trailing note in a separate paragraph does not (AC17 says "paragraph ends", so correct).
   - `Round (\d+)` must start the `##` title (`server.mjs:~126`); `## Round 2` with inline bold would fall to the text-children join and still work.
4. **Races & failure.**
   - Late response: `JobSheet.svelte` guards both the success and error paths with `shownJob !== j.id`. Two overlapping fetches for the same job can land out of order (no sequence guard), so a stale view may overwrite a newer one until the next version bump. Low impact.
   - On error the sheet sets `tabs = null` and shows the error, discarding the current view; the next successful refetch restores it, and `current` is kept.
   - `folds` `update` runs `tick().then(apply)`. A user toggle between html replacement and `apply` is overwritten by the older recorded state; the window is tiny.
   - A toggle fired by `apply()` itself (setting `d.open`) is recorded by the capture listener, which is harmless because it records the same value. "Expand all/Collapse all" sets `d.open` directly, which fires `toggle` and so is remembered across updates (good for AC22).
   - Older Myna: no stored data, no schema or Tauri change, so n/a. An old dashboard client against the new server breaks, since `/files` is removed. Both ship together, so fine.
5. **Proof.**
   - `pnpm --dir factory/dashboard test` shows 17 pass, 0 fail (confirmed). It covers AC1-5, 9-13, 15-20, 23 on `docs/factory/258-move-scratch-tracker-to-github` and a fixture.
   - `pnpm --dir factory/dashboard check` should report 0 errors (not run by me).
   - By hand: `pnpm factory:dash`, open #258: tabs Spec, Questions (0), Context, Evidence, Trials, Build, Timeline, migration (Exhibits only if PNGs exist). Trials sidebar lists trial-1..4 with `##` headings indented; trial-4 starts open. Click a heading inside a folded round: it opens and scrolls. Touch `events.md` while the sheet is open: the sheet refreshes and keeps tab and folds. Add `<script>` to a pack file: it shows as text.
6. **Blast radius.** Callers of the removed `api.files`/`api.file`: grep of `src/` shows no remaining uses. `/file` is still used by `api.image` and now rejects non-png (intended). `packFiles` is gone. The new CSS in `app.css:145-149` applies to every `.md` in the dashboard (`details > summary ~ *` gets `pl-4`), so any other `.md` consumer gets the same rules. The sheet width is raised to `max-w-5xl` (side effect, intended for the sidebar). Intended side effect: empty files no longer give tabs.
7. **Not tested.**
   - The client behaviour has no automated test (`JobSheet.svelte`): fold restore after live update, Expand/Collapse scoping, sidebar click opening ancestor details, loading/error/empty states (AC6-9, 14, 21, 22). I did not run the app or `pnpm check`.
   - AC20 `<img onerror>` is tested only at the html-string level, not in a browser.
   - Large-pack and symlink/broken-file behaviour, and the out-of-order fetch case above, are untested.

## 3. Leads

| Q | Result |
|---|---|
| 1. Architecture | agree |
| 2. Why | agree |
| 3. Assumptions | agree on round headings, `Answer:` form, the regex question count and heading-text fold ids. Leads L1-L4 from the fresh witness only. |
| 4. Races & failure | agree on the unguarded out-of-order refetch (L5). Leads L6, L7 from the fresh witness only. |
| 5. Proof | agree (17/17 tests; the fresh witness ran them independently) |
| 6. Blast radius | agree on `/files` removal and width. Lead L8 from the fresh witness only. |
| 7. Not tested | both: L9, L10, L11 |

- **L1:** pack files are read synchronously on every view request; a large pack blocks the server loop.
- **L2:** `fs.statSync` in `packView` (`server.mjs:~159`) is not caught: a file deleted mid-read or a broken symlink gives a 500 and blanks the whole view until the next update.
- **L3:** markdown files are read through symlinks; only the PNG route goes through `safeJoin`.
- **L4:** `chips()` splits on `<code>…</code>` assuming markdown-it emits attribute-less inline `<code>`.
- **L5:** two overlapping refetches for the same job can resolve out of order; a stale view overwrites a newer one until the next change (author: known, unguarded; fresh: low impact).
- **L6:** on a failed refetch the sheet drops the current view and shows only the error.
- **L7:** a user toggle between the html swap and `folds`' `tick().then(apply)` is overwritten by the recorded state.
- **L8:** new `.md` rules in `app.css` (`details > summary ~ *`) apply to every `.md` block in the dashboard.
- **L9:** no automated client tests: AC6-AC9, AC14, AC21, AC22 checked by hand in WebKit only.
- **L10:** AC20 (raw HTML escaped) tested only at the html-string level, not in a browser.
- **L11:** the loading line and the error state were never seen in a browser.

## 4. Charges

Phase zero (Evidence, from `verify.md`):


### V1: A frontmatter-only file with an empty frontmatter block (`---` then `---`) gets a tab
- prosecutor: evidence
- class: correctness
- where: factory/dashboard/server.mjs:98
- evidence: `stripFront` uses `/^---\n[\s\S]*?\n---(\n|$)/`, which needs a newline before the closing `---`, so `"---\n---\n"` isn't stripped and `has()` counts it as content. Fixture `blank.md` containing exactly `---\n---\n` produced a tab `blank` (curl `/api/jobs/900/view`: `... Timeline | alpha | blank | zeta | Exhibits (1)`; also seen in the browser). `---\n\n---\n` and `---\nx: 1\n---\n` work. AC3 says a frontmatter-only file gives no tab.
- experiment: none (reproduced)
- spec-change: no

### From architecture

#### A1: Timeline tab re-reads and re-parses `events.md` that `loadJobs` already parsed, so two code paths own "the job's events"
- prosecutor: architecture
- class: quality
- where: factory/dashboard/server.mjs:171 (vs server.mjs:78 and the `/api/jobs/:id/view` handler, which already has `job.events`)
- evidence: `loadJobs` returns `events: parseEvents(read(path.join(pack, "events.md")), s.id)`; the old `/files` route returned `job.events`. `packView(job.pack)` now reads `events.md` itself (`parseEvents(text[files[0]], null)`), so the actor/job argument differs (`null` vs `s.id`) and a future change to event sourcing (e.g. the stage tags in #408) has to be made in two places.
- experiment: none
- precedent: none
- spec-change: no

#### A2: `packView` stats every `.md` entry with an unguarded `fs.statSync`, while the file's own `read` helper guards with `existsSync`
- prosecutor: architecture
- class: quality
- where: factory/dashboard/server.mjs:~159 (`mdFiles` filter)
- evidence: lead L2. A file removed between `readdirSync` and `statSync` (the pack is written live by agents, and this view is refetched on every file change) or a broken symlink throws, `json(...)` path gives a 500, and the sheet shows the AC8 error instead of tabs until the next change. Cheap fix in the same line: `readdirSync(..., { withFileTypes: true })` and `isFile()`, or wrap the stat in the same tolerant style as `read`.
- experiment: create a dangling symlink `x.md` in a fixture pack and call `packView`; expect no throw.
- precedent: none
- spec-change: no

#### A3: Out-of-order `api.view` responses for the same job are unguarded; the `shownJob` check only protects against a different job
- prosecutor: architecture
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:~30-45
- evidence: lead L5, author admits it ("I don't guard that"). The guard exists for the job-switch case, so the same effect already has the pattern; a per-effect `let stale = false` with the effect's cleanup (or a request counter) closes the same-job case in two lines. Impact is low (self-heals on the next change).
- experiment: none
- precedent: none
- spec-change: no

#### A4: Pack view is a ~110-line renderer inside `server.mjs`, and the server/client contract is implicit HTML conventions
- prosecutor: architecture
- class: architecture-debt
- where: factory/dashboard/server.mjs:84-199, factory/dashboard/src/lib/JobSheet.svelte (`folds`, `setAll`, `go`), src/app.css (`.chip`, `details[data-fold]`)
- evidence: `renderFile`/`packView` emit strings whose meaning the client depends on without a type: `details[data-fold]`, the `id` scheme used as the fold key, the `chip` class, and `data-tab`. `PackTab.html` is typed only as `string`. `setAll` and `go` use `document.querySelectorAll`/`getElementById` instead of scoping to the sheet. `/file?name=` is now PNG-only but keeps its generic name, so its `.png` check is the only thing that says so. Not a defect today and the tests pin the server side.
- deeper fix: move the pack view into its own module (e.g. `packview.mjs`, still tested with `node --test`) and document the html contract (data-fold, id scheme) in one place there; rename `/file` to `/exhibit` when next touched.
- experiment: none
- precedent: none
- spec-change: no


### From security

#### S1: research file names reach `{@html}` unescaped

- **Claim:** `packView` puts `base(f)` into the tab html with no escaping: `<section id="${id}"><h2>${base(f)}</h2>` (server.mjs, the `g.key === "research"` branch, and the same in the `trials` branch). `base` strips only the directory and `.md`. The research matcher is `/^research\/[^/]+\.md$/`, so any file name except `/` is accepted, including `<` `>` `"`. The html then goes to `{@html t.html}` in JobSheet.svelte:108. The file's body is safe (markdown-it `html: false`, headings go through `renderInline`), so this is the only pack text that bypasses it. This contradicts the comment on `chips` ("markdown-it has already escaped any raw HTML") and AC20.
- **Boundary crossed:** pack folder contents (written by a spec/research agent or arriving in a checked-out branch) into script running in the dashboard origin (localhost:4317).
- **Resource and outcome:** the dashboard origin can call `POST /api/start` with the `x-factory: 1` header (same origin, so no preflight) and read `/api/jobs` and the pack views. A file named like `research/<img src=x onerror=fetch('/api/start?issue=1',{method:'POST',headers:{'x-factory':'1'}})>.md` starts a factory job as soon as the job sheet opens.
- **Severity:** low. It needs write access to the pack folder, and the dashboard is bound to 127.0.0.1. The fix is one line: escape with `md.utils.escapeHtml(base(f))` (the trials name is already limited to `trial-\d+` by the matcher).
- **experiment:** in a scratch pack, create `research/<img src=x onerror=alert(1)>.md` with some body text. Call `packView(pack)` and check that `tabs[research].html` contains a literal `<img`. In the dashboard, open the job sheet's Research tab and look for the alert.


### From ui

#### U1: Exhibits show the highlighted tab and the shown content disagreeing, so either the tab bar lags the content or the exhibits are mislabeled
- prosecutor: ui
- class: quality
- where: exhibits/job-sheet-258-questions-light.png (Trials trigger highlighted, Questions content shown); exhibits/job-sheet-258-trials-dark.png (Spec trigger highlighted, trial-1..4 content shown); JobSheet.svelte:84 (`Tabs.Root bind:value={current}`)
- evidence: in both screenshots the active-looking trigger is not the tab whose panel is on screen. Either the screenshot was taken mid-switch (then the exhibits prove nothing about those states), or `bind:value` and the trigger state can desync after a live refetch (`current` reset by `!r.tabs.some(...)`).
- experiment: open #258 in the real sheet (light and dark), click Questions, then Trials, wait 2s, screenshot; then touch a pack file to trigger a refetch and screenshot again. Report which trigger has the active style versus which panel shows.
- spec-change: omit

#### U2: Expand all / Collapse all show on tabs that have nothing to fold
- prosecutor: ui
- class: quality
- where: JobSheet.svelte:103-106; exhibits/job-sheet-spec-filled-light.png (Spec tab: buttons present, no `<details>` on the page)
- evidence: the Spec tab of the fixture and Questions (0) of #258 have no foldable part, yet both buttons render and do nothing on click. Dead controls read as broken.
- experiment: none
- spec-change: yes (Behaviour 7 says each tab has the buttons; AC14 only says what they do)

#### U3: Sidebar entries are about 20px tall, under the 24px hit-target floor
- prosecutor: ui
- class: quality
- where: JobSheet.svelte:92 (`py-0.5` on a `text-xs` button, line-height 16px)
- evidence: exhibits/job-sheet-258-trials-dark.png shows the entries at a 20px pitch; the nested ones are the same height. The Expand/Collapse buttons beside it use `size="xs"` (h-6, 24px), so the two controls are inconsistent.
- experiment: none
- spec-change: omit

#### U4: Sticky sidebar has no max height, so a long list is cut off with no way to scroll it
- prosecutor: ui
- class: quality
- where: JobSheet.svelte:88 (`sticky top-0 self-start`, no `max-h` or `overflow-y-auto`)
- evidence: the Trials sidebar for #258 already runs 17 entries (exhibits/job-sheet-258-trials-dark.png, about 400px). A pack with more trials or research files, or a short window, makes the nav taller than the viewport. It sticks, so its tail is unreachable until the whole sheet scrolls to the end.
- experiment: render a fixture pack with about 40 sidebar entries in a window 600px high, scroll the Trials tab to mid-page, screenshot. Check whether the last entries are reachable.
- spec-change: omit


### From ux

#### X1: Expand all / Collapse all show on every markdown tab, including tabs with nothing foldable, where they do nothing
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:96-99 (buttons rendered for every `t.html` tab); fold set built in server.mjs renderFile (only `###` and `## Round` fold)
- evidence: Flow: owner opens a job, lands on Spec (AC6), clicks "Collapse all" to tidy. A Spec/Context/Design/migration tab whose file has only `##` sections (AC10: always shown, no fold) has zero `details[data-fold]`, so both buttons are inert. Exhibit job-sheet-258-spec-*.png shows the buttons on the first tab with no folds visible. Owner gets no feedback and cannot tell whether the click failed.
- experiment: screenshot Spec tab of a fixture whose spec.md has only `##` headings; click Collapse all and confirm nothing changes; count `details[data-fold]` in that tab.
- spec-change: yes (AC14 says each tab has the buttons; hiding them where nothing folds changes what the user sees)

#### X2: A failed live refetch replaces the open sheet with only the error, losing the owner's tab and scroll position
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:34 (`(tabs = null)` in the rejection handler); render branch at :80
- evidence: `events.md` changes on every milestone, so the view refetches while the owner is reading. If one refetch fails (server 500, e.g. a file deleted mid-read, trial-1 L2), `tabs` becomes null, the Tabs tree unmounts, scroll is lost, and the sheet shows "Couldn't load the pack: <message>" with no next step. The next successful update brings the tabs back but at the top (scroll reset); the owner's fold state survives only in the Map. Exhibit job-sheet-error-dark.png shows the bare error (the first-open case, which is fine). Q8/AC22 promise the sheet keeps the owner's place across updates; a transient failure breaks that promise. Lead L6.
- experiment: open a job on a long tab, scrolled down, then make /api/jobs/<id>/view return 500 once (rename a pack file during the request or stub) and touch a pack file; observe whether the sheet keeps the content, and where scroll lands after the next good refetch.
- spec-change: yes (AC8 says a failed request shows the error instead of tabs; fix is to keep the old view with a notice on refetch only)


### Phase two (Evidence: experiment results)

# Evidence, phase two (401-r1)

Worktree myna.trial-401-pack-view @ 36ab403, fixture /tmp/fx401 on port 4399 (4317 untouched). Scripts: /tmp/pw/e.mjs, e2.mjs, e3.mjs, /tmp/xp.mjs. Exhibits in docs/factory/401-dashboard-pack-view-tabs/exhibits/ of the job worktree.

#### A1: not an experiment request. Not run.

#### A2: proved
Dangling symlink `x.md` in a scratch pack, `packView("/tmp/xp")`:
`A2 THROW ENOENT ENOENT: no such file or directory, stat '/tmp/xp/x.md'`. After removing the link: no throw, tabs [spec, research]. So a broken symlink (or a file deleted between readdir and stat) makes packView throw, which the route turns into a 500 and the AC8 error.

#### S1: proved
`research/<img src=x onerror=alert(1)>.md` in the pack: `packView` html = `<section id="pv-research-img-src-x-onerror-alert-1"><h2><img src=x onerror=alert(1)></h2>...` (raw `<img`: true). In the real sheet (webkit, dark and light): Research tab holds 1 `<img>` inside the `h2`, and a JS dialog fired: `DIALOG 1`. Script ran in the dashboard origin.

#### U1: disproved
#258, click Questions, wait 2s: active trigger "Questions (0)", visible panel `questions`. Click Trials, wait 2s: active "Trials", panel `trials`. Same in dark and light. The earlier mismatch was screenshots taken mid-switch. Retaken: exhibits/job-sheet-u1-questions-{dark,light}.png, job-sheet-u1-trials-{dark,light}.png. (The refetch-after-touch variant was covered by the X2 run: after a good refetch active "Build" and panel `build` agree.)

#### U4: disproved as stated (reachable), friction confirmed
40 extra research files, 46 nav entries, window 1200x600, Research tab. Nav is 920px tall, `overflow-y: visible`, not scrollable itself. Mid-page the tail (below 600px) is off screen. After scrolling the sheet to its end the last entry `z-bulk-40` sits at bottom 576 < 600, so it is reachable. The nav is only cut off mid-scroll, not lost. Exhibits: job-sheet-u4-longnav-{dark,light}.png, job-sheet-u4-scrolled-end-{dark,light}.png.

#### X1: proved
#258 Context tab: 0 `details[data-fold]`, both Expand all / Collapse all buttons rendered, clicking Collapse all leaves the panel html unchanged (`html changed false`). Dark and light. (#258's Spec has 9 folds, Questions(0) has 28, so those are not examples.) Exhibits: job-sheet-x1-context-nofold-{dark,light}.png. The fixture's Spec, Context, Research, Prototype tabs are also fold-free.

#### X2: proved
Open sheet on Build; stub `/api/jobs/900/view` to 500 once; touch `ws.md`. After the failed refetch: no tabs, no panel, error text shown (`errorShown 1`, active tabs `[]`). After the next good refetch: Build is active again, scrollY 0 (the Tabs tree was remounted; the scroll position was set to 300 before, the page was not proven to scroll, so the scroll-loss part is only suggested). Exhibits: job-sheet-x2-failed-refetch-{dark,light}.png.

## New charges
None.

## Cleanup
Temporary files in /tmp/fx401 (40 bulk research files, the `<img>` file) removed. `ws.md` got two blank lines appended (fixture only). Servers stopped (4399 closed).

### Lead coverage

**architecture:**
- L1: no charge: sync reads of a pack folder on a local single-user dev tool; the old code also read synchronously (`read`), and packs are small.
- L2: charged (A2)
- L3: no charge: markdown is read from the owner's own repo or worktree folders; the dashboard is local and a symlinked pack file is the owner's choice. `safeJoin` still guards the one route that takes a client-supplied name.
- L4: no charge: `<pre>` and attribute-less inline `<code>` are what markdown-it emits for the default config used here; the chips test covers inline code and fenced code, so a renderer change would fail it.
- L5: charged (A3)
- L6: no charge: showing the error on a failed refetch is what AC8 asks for, and `opened` survives so folds return on the next good response.
- L7: no charge: window is one microtask (`tick`) against a human click; the effect is a cosmetic fold flicker.
- L8: no charge: `.md details` rules only match generated markup (`html: false`, so no raw `<details>` can enter), so nothing else in the dashboard is affected.
- L9: no charge: the dashboard has no UI test harness and adding one is out of scope in the spec; server side is covered by `packView` tests and the client logic was checked by hand (see A4 for the implicit contract it relies on).
- L10: no charge: escaping comes from markdown-it `html: false` on the server and the test asserts the escaped string; the browser adds no step that could unescape it (`{@html}` of already escaped text).
- L11: no charge: the loading and error branches are three one-line `{#if}` arms with plain text; low risk for a local tool.

**security:**

- L1: not security (blocking the loop is a performance matter). No charge: the dashboard is local and the pack folder is small.
- L2: no charge: availability only, and a 500 on a local dashboard crosses no boundary.
- L3: no charge: `.md` files in a pack are read through symlinks (`statSync` and `readFileSync` follow them), but showing a local file's text needs write access to the repo and is shown only to the local user on 127.0.0.1. The PNG route's `safeJoin` is lexical and was already like this before the diff.
- L4: no charge: `chips()` only inserts a fixed `<span>`. A mis-split gives a wrong chip, not a script.
- L5-L8, L11: no charge: not security (UX and races).
- L9: no charge: not security.
- L10: charged as S1. The html-string test misses file names and heading text, because file names bypass the escaping in `renderFile`. Body and heading text are escaped by markdown-it `html: false` plus `renderInline`. `linkify` only makes http/https/mailto links and `validateLink` blocks `javascript:`.

**ui:**
- L8 (new `.md` rules in app.css apply to every `.md` block): no charge. The only `.md` consumer is JobSheet.svelte:108 (grep of `factory/dashboard/src`), and plain markdown without `details` is untouched by the new rules.
- L11 (loading and error states never seen in a browser): no charge. job-sheet-loading-light/dark and job-sheet-error-dark exhibits show both, with readable text (muted-foreground and destructive) in both themes. The error-light exhibit was not checked, but it uses the same token.
- L6 (failed refetch drops the view and shows only the error): ux concern, not covered here. The error state itself looks fine.

**ux:**
- L5 (out-of-order refetch): no charge from ux; stale view heals on the next change, low user impact.
- L6: covered by X2.
- L7 (toggle between html swap and tick): no charge; window is one microtask, not reachable by a person.
- L11 (loading/error never seen): exhibits job-sheet-loading-*.png, job-sheet-error-*.png and job-sheet-empty-*.png now exist and read fine ("Loading the pack…", "Couldn't load the pack: boom", "Nothing in this pack yet."). No charge. Error text is the server's message verbatim, acceptable for a local dev tool.
- Exhibit note: in job-sheet-258-trials-*, -questions-*, and job-sheet-timeline-dark.png the highlighted tab trigger does not match the content shown (screenshots taken mid-switch, not a product bug per the code); no charge, but Evidence should retake if the judge wants it proven.
- `## Open` empty in Questions (0): heading renders with nothing under it (exhibit job-sheet-258-questions-*). Spec Behaviour 3 says nothing is rewritten, so no charge.


## 5. Rebuttal (author witness: the builder, evidence only)

# Rebuttals, trial 1 of #401 (author witness: the builder, evidence only)

Experiments were run at `36ab403` from the job worktree with `node -e` on `packView`, against a mktemp pack holding `spec.md`, `blank.md` (`---\n---\n`), `research/<img src=x onerror=1>.md` and a dangling symlink `x.md`. Output:

```
A2 with dangling x.md: ENOENT
V1 tabs: Spec | Research | blank
S1 raw <img in research html: true
A4 ids across all 258 tabs: 140 unique: 140
```

#### V1
No rebuttal. Reproduced: `blank.md` = `---\n---\n` gets a `blank` tab (output above). `stripFront` at server.mjs:98 needs a `\n` before the closing `---`.

#### A1
No rebuttal on the duplication: server.mjs:78 (`loadJobs`) and server.mjs:171 (`packView`) each parse `events.md`. One point of evidence on impact only: the client reads just `e.time`, `e.actor` and `e.what` (JobSheet.svelte:123), never `e.job`, so the `null` vs `s.id` difference shows nowhere today.

#### A2
No rebuttal. Reproduced: a dangling `x.md` makes `packView` throw `ENOENT` (output above), from the unguarded `fs.statSync` at server.mjs:159.

#### A3
No rebuttal. The `shownJob` guard (JobSheet.svelte:24-36) only covers a job switch; build.md's oath, answer 4, already says the same-job case is unguarded.

#### A4
Partly contested, with evidence on one sub-claim. The charge says `setAll` and `go` aren't scoped to the sheet:
- `setAll` is scoped to the current tab by `[data-tab="${key}"] details[data-fold]` (JobSheet.svelte:58).
- `go` uses `getElementById` (JobSheet.svelte:62) on ids that are unique across all tabs: 140 ids across #258's tabs, 140 unique (output above).

No rebuttal on the main point, which is a design-debt judgment: the renderer lives in `server.mjs` and the html contract (`data-fold`, the id scheme, `.chip`) is implicit.

#### S1
No rebuttal. Reproduced: `research/<img src=x onerror=1>.md` puts a raw `<h2><img src=x onerror=1></h2>` into the html that reaches `{@html}` (output above). Where else a file name reaches the page:
- Trial names are limited to `trial-\d+` by the matcher.
- Tab labels and sidebar titles are Svelte text interpolations, which Svelte escapes (JobSheet.svelte:85, :96-97).

So the research `<h2>` is the only unescaped path.

#### U1
Contested. Evidence's phase two disproved it: after clicking Questions and then Trials and waiting 2 s, the active trigger and the visible panel agree in both themes, and also after a good refetch (trial-1.md, *Phase two*, U1; exhibits `job-sheet-u1-*`). The original exhibits were taken mid-switch.

#### U2
Contested as a defect, with a spec reference. spec.md:20, Behaviour 7: "Each tab has Expand all and Collapse all buttons". The build follows it (JobSheet.svelte:104). Hiding the buttons where nothing folds changes the spec; the charge itself marks it `spec-change: yes`.

#### U3
No rebuttal. `py-0.5` on a `text-xs` button (JobSheet.svelte:95) gives about 20 px, against `size="xs"` (24 px) for the buttons next to it.

#### U4
Contested as stated ("tail is unreachable"). Evidence's phase two: with 46 nav entries in a 1200x600 window, the last entry is reachable at the end of the sheet's scroll (bottom 576 < 600) (trial-1.md, *Phase two*, U4). No rebuttal on the friction that was confirmed: mid-scroll, the nav's tail is off screen, because the nav at JobSheet.svelte:92 has no `max-h`/`overflow-y-auto`.

#### X1
Contested as a defect, with the same spec reference as U2: spec.md:20 (Behaviour 7) requires the buttons on each tab, and AC14 (spec.md:46) only says what they do. The charge marks it `spec-change: yes`. No rebuttal on the observation: the buttons are inert on #258's Context tab.

#### X2
Contested as a defect, with a spec reference. spec.md:37 (AC8): "if the request fails (job gone, server error), it shows the error text instead of tabs". JobSheet.svelte:36 does exactly that. The owner's folds survive the failure, because `opened` is only cleared on a job change (JobSheet.svelte:24). Keeping the old view on a failed refetch means changing AC8; the charge marks it `spec-change: yes`. Evidence did not prove the scroll-loss part ("only suggested", *Phase two*, X2).

## 6. Ruling (judge agent, opus; verbatim)

V1: guilty (correctness) -- BLOCKS
- why: server.mjs:98 `stripFront` regex `/^---\n[\s\S]*?\n---(\n|$)/` needs a `\n` before the closing `---`, so `---\n---\n` survives `has()` (server.mjs:158); reproduced by Evidence and the author (`blank` tab). Violates AC3 (spec.md:32).
- next: make the body optional, e.g. `/^---\n(?:[\s\S]*?\n)?---(\n|$)/`, and add `---\n---\n` to the frontmatter-only fixture in server.test.mjs.

A1: guilty (quality) -- does not block
- why: server.mjs:78 and server.mjs:171 both parse `events.md` (admitted); the author shows the `null` vs `s.id` difference is invisible today (client reads only time/actor/what).
- next: optional; pass `job.events` into the view or share one loader.

A2: guilty (quality, as filed) -- does not block
- why: Evidence reproduced `ENOENT` from the unguarded `fs.statSync` at server.mjs:159 with a dangling `x.md`; the route turns it into a 500 and the AC8 error until the next change.
- next: `readdirSync(..., { withFileTypes: true })` + `isFile()`, or a try/catch around the stat. Cheap; recommended in the same fix round.

A3: guilty (quality) -- does not block
- why: author admits it; the `shownJob` guard (JobSheet.svelte:24-36) only covers a job switch. Self-heals on the next change.
- next: optional; per-effect stale flag or request counter.

A4: guilty in part (architecture-debt) -- does not block
- why: renderer and implicit html contract in server.mjs:84-199 are as described; the sub-claim that `setAll`/`go` are unscoped is disproved (JobSheet.svelte:58 scopes by `data-tab`; 140/140 ids unique).
- next: none now; file as debt (own module, documented contract).

S1: guilty (security) -- BLOCKS
- why: server.mjs:186 (and :185) interpolate `base(f)` raw into html rendered by `{@html t.html}` (JobSheet.svelte:108); Evidence fired a JS dialog in the real sheet from `research/<img src=x onerror=alert(1)>.md`. Contradicts AC20.
- next: escape with `md.utils.escapeHtml(base(f))` at both sites (and the nav title if it ever goes through html); add a test with a `<`-bearing research file name.

U1: acquitted
- why: Evidence phase two disproved it: active trigger and visible panel agree after clicks and after a refetch, both themes (exhibits job-sheet-u1-*). Original shots were mid-switch.
- next: replace the misleading exhibits with the u1 ones.

U2: escalated (duplicate of X1)
- why: same finding as X1; the build follows Behaviour 7 (spec.md:20). Hiding the buttons changes what the user sees.
- next: user decides with X1.
- spec-change: yes

U3: guilty (quality) -- does not block
- why: `py-0.5` on `text-xs` (JobSheet.svelte:95) gives ~20px vs the 24px `size="xs"` buttons beside it; not contested.
- next: optional; `py-1` or `min-h-6`.

U4: acquitted (as stated)
- why: Evidence showed the last of 46 entries is reachable at the sheet's end (bottom 576 < 600); the "unreachable" claim fails. Mid-scroll friction is confirmed but was not the charge.
- next: none (optional: `max-h-[calc(100vh-…)] overflow-y-auto` on the nav).

X1: escalated (guilty as observed, quality)
- why: Evidence proved inert Expand/Collapse buttons on #258's Context tab (0 `details[data-fold]`); the build matches Behaviour 7 (spec.md:20), so the fix changes the spec.
- next: user chooses: keep buttons everywhere (as spec), or hide/disable them when a tab has no folds.
- spec-change: yes

X2: escalated (guilty as observed, quality)
- why: Evidence proved a single failed refetch unmounts the tabs and shows only the error (JobSheet.svelte:36); this is exactly AC8 (spec.md:37). Scroll loss is only suggested, not proven.
- next: user chooses whether AC8 should apply to first load only, keeping the old view with a notice on a failed refetch.
- spec-change: yes

Remarks:
- A2 is a real crash path filed as quality; it does not block at this tier, but fixing it alongside V1 is one line.

## 7. Verdict

Blocking: V1, S1.
Escalated to the user (spec-change): X1 (with U2), X2.
Non-blocking guilty: A1, A2, A3, A4 (part), U3. Acquitted: U1, U4.

Architecture debt filed: #414 (A4).
Precedents: none proposed (no recurring pattern yet).
