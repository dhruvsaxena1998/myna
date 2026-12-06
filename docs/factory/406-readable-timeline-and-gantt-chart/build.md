## Round 2

This round fixes the three guilty quality charges of trial 1 (C1, C3 and C4) that the owner chose to fix (Q19). A marker no longer takes the pointer over the bars. A focused marker turns to the foreground colour, as a focused bar does. Step rows that expand show the house chevron. All checks of the gate pass except three UI tests, which fail before 06:00 (#453), not because of this change.

### What changed

- `factory/dashboard/src/lib/Timeline.svelte`, C1: a marker's 8 px hit line now spans only the stub above the lanes (from `TOP - 4` to `TOP`), and the dashed line has `pointer-events="none"`. A marker takes hover on its word and stub, and a bar keeps hover across its full width. A hit strip from 0 to `TOP` was tried first, but it covered the word of the marker next to it.
- `factory/dashboard/src/lib/Timeline.svelte`, C4: the marker group is a Tailwind `group`. On keyboard focus, the dashed line's stroke and the word's fill turn to `--foreground`, and the word turns semibold. This replaces `focus-visible:opacity-70`.
- `factory/dashboard/src/lib/Timeline.svelte`, C3: a row with lines shows the house chevron of `app.css` (`.md details > summary::before`) as Tailwind classes on a span. The span sits to the left of the step name, so the names stay aligned with rows that don't expand. It turns 90 degrees when the row is open (`group-open:rotate-45`).
- `exhibits/build-2-*.png`: the focused gate marker and the table with Enrich open, light and dark.
- `events.md`: the round's milestones.

### Defaults taken

- Q12: Do event lines in the older form show in the raw event table?: (a) No. The table lists the stage-tagged lines and keeps the note.
- Q13: In the fallback, where does a line go whose actor has no lane?: (a) The line joins the stretch before it. The first lines of a job go to Spec.
- Q14: Which ticks does the time axis have on a job longer than 12 hours?: (a) Hourly ticks up to 12 hours. Above that, the smallest step of 2, 3, 6, 12 or 24 hours that gives at most 12 ticks. A tick at midnight shows the date.

### Oath

1. **Architecture.** Only the markup of `Timeline.svelte` changed. In the chart's marker `<g>`, the two `<line>` elements and the `<text>` changed. In the per-step table, the `cells` snippet now takes `open: boolean` and draws the chevron when it is true, and the `<details>` gained `group`. Data flow, state, `timeline()` and the server are unchanged.
2. **Why this approach.** C1: a hit strip from 0 to `TOP`, as the judge suggested first, put each marker's 8 px line over the neighbouring marker's word, and Playwright's hover on a `gate` word hit the `stop` marker's line. So the strip is the 4 px stub plus the word itself, which is how the word already took hover. C3: the house chevron is a `::before` on `.md details > summary`. Here the summary is a 6-column grid, so a `::before` would become a seventh grid item and shift every column. I copied the same classes onto a span placed absolutely in the first cell instead. C4: I gave the marker a foreground stroke on the line, to match the bars' `focus-visible:stroke-foreground`. I chose that over a ring on the word because the line is what the bars' indicator matches.
3. **Assumptions.** Tailwind v4's `group-focus-visible:` and `group-open:` variants apply to SVG and `<details>` here. The browser check confirms both by computed style in Chromium. The Tauri webview is WebKit, but the dashboard runs in the user's browser, so Chromium was the check. In a browser without `:focus-visible` on SVG `<g>`, the focus mark would not show and focus itself would still work. The 4 px stub is small, but the word stays the main target, as it was before.
4. **Races and failure.** None new. This is CSS and pointer hit areas only, with no state, no requests and no stored data, so an older Myna build has nothing to read.
5. **Proof.** `.scratch/shots/check.mjs` (throwaway, built from round 1's `shoot.mjs`) serves a throwaway root and checks each theme in Chromium. C1: at a marker's x, ±3 px inside each bar, `elementFromPoint` returns the bar (9/9), and hovering a `gate` word opens the marker panel. C4: after Tab, the focused marker's line stroke equals `--foreground` (light `oklch(0.145 0 0)`, dark `oklch(0.985 0 0)`), where it was `--destructive` before. C3: an expandable summary has a visible `[data-chevron]`, and its rotation goes from -45deg to 45deg when opened. Before the fix it reported 6 failing. After the fix, all passed. `pnpm --dir factory/dashboard test`: 114 pass. `pnpm --dir factory/dashboard check`: 0 errors and 0 warnings. I also looked at the exhibits: the dark focused gate marker shows a white line and word, and the light table shows `>` on the six expandable rows, `v` on the open Enrich row and none on PR/Merge.
6. **Blast radius.** Only the Timeline tab. The bars' handlers are unchanged. A marker can no longer be hovered over the lanes, only on its word and stub, so a bar that sits under a marker shows its own panel there. Keyboard focus order is unchanged.
7. **Not tested.** No automated component test was added. The dashboard has no component test harness (round 1, item 7), so the browser check stays a throwaway in `.scratch/`. I did not try Safari or WebKit, nor a screen reader.

### Gate

- app builds: pass (30 s)
- Rust tests: pass (33 s)
- clippy: pass (14 s), no new warnings (10 lib and 13 lib-test warnings, all on `main` already)
- frontend types: pass (5 s)
- unit tests: pass (30 s)
- extension tests: pass (1 s)
- UI tests: fail (86 s). Only `tests/history.spec.ts:34`, `tests/traces.spec.ts:76` and `tests/traces.spec.ts:98` fail. They fail before 06:00 (#453), not this change: the gate ran at 00:08 and their fixtures are relative to now. The other 410 passed.
- dashboard tests (`pnpm --dir factory/dashboard test`, outside the gate): pass (1 s)
- dashboard check (`pnpm --dir factory/dashboard check`, outside the gate): pass (4 s)

Test counts, before and after: dashboard 114 → 114 (the round's checks are a throwaway browser script, see the Oath). Rust 506 passed with 11 ignored, unit 66, extension 30 and UI 413 (410 pass and 3 fail before 06:00) are unchanged.

<details><summary>app builds</summary>

```
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.43s
       Built application at: src-tauri/target/debug/myna
app builds: pass (30s)
```
</details>

<details><summary>Rust tests</summary>

```
test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.06s
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (33s)
```
</details>

<details><summary>clippy</summary>

```
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.85s
clippy: pass (14s)
```
</details>

<details><summary>frontend types</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```
</details>

<details><summary>unit tests</summary>

```
ℹ tests 66
ℹ fail 0
ℹ duration_ms 30139.314875
unit tests: pass (30s)
```
</details>

<details><summary>extension tests</summary>

```
ℹ tests 30
ℹ fail 0
ℹ duration_ms 200.694
extension tests: pass (1s)
```
</details>

<details><summary>UI tests</summary>

```
  2) tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome
    Error: expect(locator).toContainText(expected) failed
    Locator: getByRole('list', { name: 'Dictations' }).getByRole('button').first()
    Expected substring: "Slack · Today"
    Received string:    "Um, so I I think we…Slack · Yesterday 23:09 · Hold 388 ms · 8 edits Pasted"
  ...
  3 failed
    tests/history.spec.ts:34:1 › lists what was said, newest first; dictations that left no text aren't there
    tests/traces.spec.ts:76:1 › lists traces newest first with title, app, time and outcome
    tests/traces.spec.ts:98:1 › a trace with many edits: nested ones show the outermost, chips switch rules off, words are marked
  410 passed (1.4m)
gate failed: UI tests
```
</details>

### Left running

None.

## Round 1

The Timeline tab now shows the headline numbers, a Gantt chart, the per-step table and the raw events, one table per day. One pure function, `timeline()`, computes all of it, and 28 tests cover the function. The gate passed. `pnpm --dir factory/dashboard test` passed with 114 tests, up from 84, and `pnpm --dir factory/dashboard check` passed. The three open questions were answered with their recommended options.

### What changed

- `factory/dashboard/src/lib/timeline.ts` (new): `timeline()` and one function per format. It builds stretches from events with the 2-minute fold, stage bars from `steps` or from the fallback, ticks, stop markers, table rows and day tables. It reads no clock.
- `factory/dashboard/timeline.test.mjs` (new): one test per `[test]` criterion of `timeline()` (AC4 to AC15, AC19 to AC21, AC24, AC25, AC28, AC29, AC31 to AC35, AC37 to AC39), plus one test of the formats.
- `factory/dashboard/src/lib/Timeline.svelte` (new): the tab. It holds the analytics request (on job change, on each `version`, every 30 s while active), the SVG chart with the hover panel for bars and markers, the per-step table with `<details>` rows, and the day tables.
- `factory/dashboard/src/lib/JobSheet.svelte`: the flat event list is replaced by `<Timeline {job} tab={t} {version} />`.
- `factory/dashboard/src/lib/api.ts`: the `Analytics`, `Step`, `AgentRow` and `Tokens` types, `api.analytics(id)`, and `older` on `PackTab`.
- `factory/dashboard/pack.mjs`, `pack.test.mjs`: the `timeline` tab gains `older`, the lines without a stage (AC1, AC40). `events` and `note` are unchanged.
- `factory/dashboard/package.json`: `test` also runs `timeline.test.mjs`. The dependencies are unchanged.
- `factory/dashboard/src/app.css`: `--lane-<key>` and `--lane-<key>-ink` for the seven lanes, light in `:root` and dark in `.dark`, with the values of `design.md`, *Colours*.
- `factory/dashboard/CONTRACT.md`: an `older` row in `Tab`, and a new `## The Timeline tab` section.
- `.claude/skills/factory/format.md`: one added sentence in *`events.md`*.
- `docs/wiki/factory/dashboard.md`, `docs/wiki/factory/usage.md`: what the Timeline tab shows, the `not measured` requirement, and the decisions of Q1, Q2, Q4 and Q6.
- `questions.md`: `**Taken for the build:**` added under Q12, Q13 and Q14.

### Defaults taken

- Q12: Do event lines in the older form show in the raw event table?: (a) No. The table lists the stage-tagged lines and keeps the note.
- Q13: In the fallback, where does a line go whose actor has no lane?: (a) The line joins the stretch before it. The first lines of a job go to Spec.
- Q14: Which ticks does the time axis have on a job longer than 12 hours?: (a) Hourly ticks up to 12 hours. Above that, the smallest step of 2, 3, 6, 12 or 24 hours that gives at most 12 ticks. A tick at midnight shows the date.

### Oath

1. **Architecture.** Before this change, `JobSheet.svelte` drew the `timeline` tab of `/api/jobs/<id>/view` as a reversed `<ol>`. Now `Timeline.svelte` reads three things: the tab's `events`, `older` and `note` from `/view` (built by `packView` in `pack.mjs`), and `GET /api/jobs/<id>/analytics`, which is `analytics()` in `server.mjs` and is unchanged. Its state is `analytics`, `error` and `now`. A `request` counter keeps only the newest answer. An `$effect` loads the analytics on a job change and on each `version`, the server's file-change signal that `App.svelte` passes down. A second `$effect` runs a 30 s `setInterval` while `job.stage` is neither done nor abandoned. A `$derived` calls `timeline({ events, older, analytics, active, now })`, and the markup only places what it returns. With steps, the stage bars come from `analytics.steps`, and the waiting and apply bars come from `stretches(events)`, clipped to the span. Without steps, the tagged and older lines are merged and sorted, and every stretch becomes a bar.
2. **Why this approach.** The design fixed most of it: one pure function, hand-written SVG and no dependency (Q6). Inside it I made three choices. First, I kept the bar geometry in the component and every value in `timeline()`, so the tests never need a browser. Second, I gave the foreman's model a place as the foreman row's single expandable line, rather than adding a model column to the table, so AC35's model shows without a column Q9 doesn't list. Third, I added a `name` field to `Bar`, beside the fields the design names, so the hover panel and AC24's test read the lane name directly. I did not reuse the house `Tooltip` component, because it wraps an HTML trigger and SVG children don't fit it (design.md).
3. **Assumptions.** A time with no offset is local time, as `server.mjs` reads it. The tests pass in Asia/Kolkata, America/Los_Angeles and UTC, but a job that runs across a DST change in a zone with DST could show one hour of ticks off. Ticks step through hours with `setHours`, which handles DST in the browser. `events.md` is appended in time order, so file order is time order for the day tables. A line written out of order would show a negative "since" with the `<1 min` format, because the duration is negative. The marker and wait patterns match the wording in use today (enrich Q15). A reworded foreman line would drop a marker or a wait bar, and nothing else breaks. The label width estimate is 6.2 units per character. A wider font would let a label overflow its bar a little.
4. **Races and failure.** Two analytics requests can be in flight at once (a file change during the 30 s tick). The `request` counter drops the older answer. A failed request keeps the last analytics and shows `Couldn't load usage (<error>).`. With no analytics, the chart is drawn from the fallback (AC42). The tab only reads, so a crash or a quit loses nothing. The interval stops in the effect's cleanup: on unmount (the sheet closes), on another job, and once `active` turns false. Myna's stored data is not touched, so an older Myna build has nothing new to read.
5. **Proof.** `pnpm --dir factory/dashboard test` reports 114 pass, 0 fail. `node --test timeline.test.mjs` reports 28 pass, also with `TZ=America/Los_Angeles` and `TZ=UTC`. `pnpm --dir factory/dashboard check` reports 0 errors and 0 warnings. `pnpm --dir factory/dashboard build` builds. I also looked at the page myself: a throwaway root with three jobs (measured with two rounds over two days and one stop of each kind, no usage data, and active), served by `start({ root, port: 0, otlpPort: 0 })`. Playwright took screenshots in light and dark, plus the hover panel on a Build bar and keyboard focus on a gate marker. They showed the four parts in order, `not measured` muted, `running` at the right end, the date at the midnight tick, the amber `▲` gap and `<b>` in event text shown as literal text. The screenshots stayed in `.scratch/`, so they are not Evidence. `pnpm gate` passed and recorded tree a0a538a.
6. **Blast radius.** `JobSheet.svelte` changes only in its last `{:else}` branch. `api.ts` gains types and one call. The new `older` field is optional, and the Overview and `server.mjs` do not read it. `olderEvents` now shares its regex with the new parser and matches the same lines, which the existing `#423 AC10` test confirms. The `--lane-*` variables are new names, used only by `Timeline.svelte`. The Timeline tab now sends one request to `/analytics` when it opens, and one every 30 s for an active job.
7. **Not tested.** The component's behaviour has no automated test: the refresh timer, the hover panel's placement and Escape, and the label placement. I checked them by eye in the screenshots only. A screen reader on the bars and markers was not tried. The 30 s refresh of a running job was not watched over time. The Evidence screenshots (AC2, AC3, AC16, AC23, AC26, AC30, AC36, AC41) are left to the trial. AC46 (#406 and #411 closed) can only be checked after the merge.

### Gate

- app builds: pass (33 s)
- Rust tests: pass (35 s)
- clippy: pass (16 s), no new warnings (10 lib and 13 lib-test warnings, all on `main` already)
- frontend types: pass (5 s)
- unit tests: pass (30 s)
- extension tests: pass (1 s)
- UI tests: pass (83 s)
- dashboard tests (`pnpm --dir factory/dashboard test`, outside the gate, design.md): pass (1 s)
- dashboard check (`pnpm --dir factory/dashboard check`, outside the gate): pass (4 s)

Test counts, before and after: dashboard 84 → 114. The rest are unchanged: Rust 506 passed with 11 ignored, unit 66, extension 30, UI 413.

<details><summary>app builds</summary>

```
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 28.28s
       Built application at: src-tauri/target/debug/myna
app builds: pass (33s)
```
</details>

<details><summary>Rust tests</summary>

```
test result: ok. 506 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 4.42s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (35s)
```
</details>

<details><summary>clippy</summary>

```
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.21s
clippy: pass (16s)
```
</details>

<details><summary>frontend types</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```
</details>

<details><summary>unit tests</summary>

```
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
unit tests: pass (30s)
```
</details>

<details><summary>extension tests</summary>

```
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
extension tests: pass (1s)
```
</details>

<details><summary>UI tests</summary>

```
  ✓  412 tests/pill.spec.ts:226:1 › a new dictation clears the question (267ms)
  ✓  413 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (462ms)

  413 passed (1.4m)
UI tests: pass (83s)
gate passed
the pass is recorded for tree a0a538a
```
</details>

<details><summary>dashboard tests and check</summary>

```
ℹ tests 114
ℹ pass 114
ℹ fail 0
COMPLETED 659 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```
</details>

### Left running

None.
