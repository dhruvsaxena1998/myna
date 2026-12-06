# Design

One pure function, `timeline()`, turns a job's events and its analytics into everything the Timeline tab shows. One Svelte component draws it. The pack view gains one field. `server.mjs` and the analytics endpoint do not change, and no dependency is added.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `factory/dashboard/src/lib/timeline.ts` (new) | `timeline()` and its formats. Plain TypeScript that Node runs by stripping the types, as `list.ts` is: no enums, no imports other than `import type`. | AC4 to AC15, AC19 to AC21, AC24, AC25, AC28, AC29, AC31 to AC35, AC37 to AC39 |
| `factory/dashboard/timeline.test.mjs` (new) | The tests of `timeline()`, each named with its criterion as `list.test.mjs` does (`test("AC10: …")`). | the same |
| `factory/dashboard/package.json` | `test` runs `timeline.test.mjs` too. Nothing else changes. | AC18, AC45 |
| `factory/dashboard/src/lib/Timeline.svelte` (new) | The tab: headline numbers, the SVG chart with its hover panel, the per-step table, the day tables. It requests the analytics. | AC2, AC3, AC16, AC18, AC22, AC23, AC26, AC27, AC30, AC36, AC41, AC42 |
| `factory/dashboard/src/lib/JobSheet.svelte` | The last `{:else}` branch (the `<ol>` of events) becomes `<Timeline {job} tab={t} {version} />`. | AC2 |
| `factory/dashboard/src/lib/api.ts` | The `Analytics` types, `api.analytics(id)`, and `older` on `PackTab`. | AC40, AC42 |
| `factory/dashboard/pack.mjs` | The `timeline` tab's `older` field. | AC1, AC40 |
| `factory/dashboard/pack.test.mjs` | Tests for AC1 and AC40. | AC1, AC40 |
| `factory/dashboard/src/app.css` | The seven lane colours, light and dark. | AC17 |
| `factory/dashboard/CONTRACT.md` | The `older` row of `Tab`, and a new section `## The Timeline tab`. | AC43 |
| `.claude/skills/factory/format.md` | One sentence in *`events.md`*. | AC44 |
| `docs/wiki/factory/dashboard.md`, `docs/wiki/factory/usage.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | the trial's wiki check |

Not changed: `factory/dashboard/server.mjs`, `server.test.mjs`, `Overview.svelte`, the `events` and `note` fields of the pack view, `README.md`, `GLOSSARY.md`, all app code.

## Rules for the builder

- Read [`questions.md`](questions.md) first. Q12, Q13 and Q14 are open and non-blocking. Unless the owner has answered one, take its recommended option, add `**Taken for the build:**` under its label, and list it under `### Defaults taken` in `build.md`. The spec's criteria are written with those options.
- The prototype is a reference for the look and for `segments`, `PHASE`, `isFail` and `timelineA`. Read it with `git show origin/prototype/396-pack-view:factory/dashboard/proto-396/index.html | awk 'length($0)<600'`. Port the ideas, not the code: the prototype builds HTML strings, and this job must not ([Rules for text](#rules-for-text)).
- Where this file and the prototype differ, this file wins. The differences: no Foreman lane, a PR/Merge lane, stage bars from steps, three kinds of stop marker, and usage on the bars.
- All logic goes in `timeline.ts`. `Timeline.svelte` only places what `timeline()` returns. A test never needs a browser.
- `timeline()` reads no clock. The caller passes `now`.
- A time with no offset is local time, as `server.mjs` reads `steps`. Parse an event's `YYYY-MM-DD HH:MM` as `Date.parse(time.replace(" ", "T"))`. Tests build their times the same way, so they pass in any time zone.
- Write `format.md`, `CONTRACT.md` and the wiki pages with [`writing-for-humans`](../../../.claude/skills/writing-for-humans/SKILL.md). The code follows `CODE_STANDARDS.md`.
- The repo's gate does not run the dashboard's tests. Run `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` yourself and record both under `### Gate` in `build.md`, beside the gate's own checks. The job changes code, so the gate runs.

## The model

```ts
timeline(input: {
  events: Ev[];            // the tab's `events`: stage-tagged lines, in file order
  older: Ev[];             // the tab's `older` (lines with no stage), or []
  analytics: Analytics | null;   // null: not loaded, or the request failed
  active: boolean;         // the job's stage is neither done nor abandoned
  now: number;             // ms
}): {
  headline: { label: string; value: string }[];   // wall time, cost, total tokens, subagents, foreman cost
  chart: null | { from: number; to: number; ticks: { t: number; label: string }[]; lanes: Lane[]; bars: Bar[]; markers: Marker[] };
  rows: Row[];             // the per-step table, the foreman's row last
  days: { date: string; rows: { time: string; since: string; long: boolean; actor: string; what: string }[] }[];
}
```

- `Lane`: `{ key, name }`. Keys and names, in order: `spec` Spec, `enrich` Enrich, `build` Build, `trial` Trial, `pr` PR/Merge, `waiting` Waiting on owner, `apply` Apply.
- `Bar`: `{ lane, start, end, running, label, span, duration, events, more, agents, foreman }`. `label` is the text of AC9. `events` holds at most six. `more` is the count beyond six. `agents` are the lines of AC34. `foreman` is the line of AC25, or `null`.
- `Marker`: `{ kind: "stopped" | "gate" | "rounds", t, time, what }`.
- `Row`: `{ step, lane, run, agents, tokens, share, cost, lines }`. Every cell is a string ready to show. `share` is a number from 0 to 1, or `null`. `lines` are the agent lines.

Name the fields as above. The tests and the component both read them.

### Stretches from events

`stretches(lines)` is the prototype's `segments`. For each pair of consecutive lines A then B, the time from A to B is one stretch. Its lane is the first of these that applies:

1. `waiting`, when B's actor is `user`, or B's text matches `/approved by (the )?owner/i`, or A's actor is `foreman` and A's text matches `/waiting (on|for)\b/i`.
2. The lane of B's stage tag: `spec`, `enrich`, `build`, `trial` or `review` (both Trial), `pr`, `apply`.
3. The lane of B's actor: `router`, `spec`, `research` to `spec`; `enrich` to `enrich`; `builder`, `gate` to `build`; `trial` to `trial`.
4. The lane of the stretch before it, or `spec` when there is none (Q13, option a).

Then, in this order:

1. Drop a stretch of zero length. Its events go to the stretch before it.
2. Join consecutive stretches of one lane.
3. Fold: a `waiting` stretch shorter than 120000 ms joins the stretch before it, with its events. A first stretch has none before it and stays.
4. Join consecutive stretches of one lane again.

When the job is active and the last line is a `foreman` line that matches `/waiting (on|for)\b/i`, add a `waiting` stretch from that line to `now`. It is exempt from the fold.

### With steps

The job has steps when `analytics` is not null and `analytics.steps` has an entry.

- **Stage bars.** One per entry of `analytics.steps`: lane from `stage` (`review` to `trial`), `start` as given, `end` as `start + run_ms`. A step whose `stage` has no lane (a stage word added after this job) gets no bar and no row. When the job is active, the last stage bar ends at `now` and has `running: true`, and its run time, in its label and its row, is `now - start`.
- **Other bars.** Run `stretches(events)` and keep the `waiting` and `apply` stretches only. Clip each to the chart's span and drop what falls outside.
- **Span.** `from` is the first step's start. `to` is the last stage bar's end.
- **Events of a bar.** A stage bar holds the events whose time is at or after the bar's start, cut down to the minute, and before the next stage bar's start, cut down to the minute. Events before the first bar go to the first bar. A `waiting` or `apply` bar holds the events of its stretch.
- **Usage.** A stage bar's label, agents and row come from its step. The last `pr` bar carries `analytics.foreman`.
- **The foreman's row.** `step` is `Foreman`, `run` and `agents` are `""` (they do not apply, which is not the same as not measured), and `share` is counted against the same largest `tokens.total` as the stage rows, the foreman's own included.

### The fallback

The job has no steps, or `analytics` is null.

- Merge `events` and `older` into one list ordered by time. Keep file order between lines of the same minute (a stable sort).
- Run `stretches` on the list. Every stretch is a bar. The stretches that are not `waiting` or `apply` are the stage bars, and each has a row with `not measured` for agents, tokens and cost.
- When the job is active, the last stage bar ends at `now` and has `running: true`.
- `from` is the first line's time. `to` is the last bar's end.
- With fewer than two lines and no bar, `chart` is `null`.
- Headline wall time: the last line's time minus the first line's time.

### Ticks, markers, days

- **Ticks.** The step is 1 hour when `to - from` is 12 hours or less. Else it is the smallest of 2, 3, 6, 12 and 24 hours that gives at most 12 ticks (Q14, option a). Ticks sit on whole local hours inside the span. A label is `HH:MM`, and a tick at `00:00` is `MM-DD 00:00`.
- **Markers.** From `events` with steps, from the merged list in the fallback, inside the span. `stopped`: actor `foreman` and text matches `/stopped\b.*\btimeout/i`. `gate`: text matches `/\bgate fail/i`. `rounds`: text matches `/rounds[ -]exhausted/i`. A line that matches two kinds gives one marker of the first kind in this order.
- **Days.** From `events` only (Q12, option a). `date` is `YYYY-MM-DD`. `since` is the time since the line before it in the file, across days. `long` is true at 1800000 ms or more.

## Formats

| Value | Rule | Examples |
|---|---|---|
| Duration | Under 60000 ms: `<1 min`. Under 60 minutes: minutes, rounded. Else hours and minutes; the minutes are left out when they are 0. | `<1 min`, `36 min`, `2 h 30 min`, `3 h` |
| Time since | `+` and the duration. | `+12 min`, `+1 h 5 min` |
| Cost | `$` and two decimals. | `$10.19`, `$0.81` |
| Tokens | Under 1000: the number. Under 1000000: thousands, rounded, with `k`. Else millions with two decimals and `M`. | `840`, `212k`, `1.23M` |
| Agents | The count and `agent` or `agents`. | `1 agent`, `2 agents` |
| Not measured | Any `null` usage value. A measured 0 keeps its number. | `not measured` |
| Span | `HH:MM to HH:MM`. A bar that ends on another day adds the date to its end. | `10:00 to 12:00` |

One function per format, exported from `timeline.ts`, used for every cell.

## The component

`Timeline.svelte` takes `job`, `tab` and `version`.

- **Loading.** An effect requests `api.analytics(job.id)` when the job changes, when `version` changes, and every 30 seconds while the job is active. The effect's cleanup clears the interval. Use only the newest answer, as `JobSheet.svelte` does with its `request` counter. Set `now = Date.now()` with each answer and each tick of the timer.
- **A failed request.** Keep the last analytics. Show `Couldn't load usage (<error>).` above the headline numbers, in the style of the sheet's own error line, with `role="status"`.
- **Headline.** A row of five values, each with its label under it. A `not measured` value is in the muted colour.
- **Chart.** One `<svg>` with a `viewBox` 1000 wide, the lane names in the left 130, 26 per lane and 34 for the axis, as the prototype has. Wrap it in a block with `overflow-x: auto` and give the SVG `min-width: 720px`, so it stays readable in a sheet 520 wide.
  - A bar is a `<rect>` at least 3 wide, filled with its lane's colour, with `tabindex="0"`, `role="img"` and an `aria-label` of its lane, span and label.
  - A bar's label goes inside the bar when it fits, at an estimate of 6.2 per character. Else it goes after the bar's end when the room up to the next bar of the lane, or the chart's edge, fits it. Else it is not drawn. The hover panel and the table carry it in every case. Text inside a bar takes its lane's ink colour ([Colours](#colours)); text after a bar is the foreground colour.
  - A running bar has the word `running` after its end, or inside its right end when no room is left.
  - A marker is a `<g>` with `tabindex="0"`: a vertical line over all lanes in `--destructive`, and above it a glyph and a word. `stopped`: `⚠ stop`. `gate`: `✕ gate`. `rounds`: `■ rounds`.
  - Grid lines at the ticks use `--border`. Axis and lane text use `--muted-foreground` and `--foreground`.
- **Hover panel.** One absolutely placed `<div>` in the chart's wrapper, shown from a `hover` state that `pointerenter`, `pointermove` and `focus` set and `pointerleave`, `blur` and Escape clear. It follows the pointer and stays inside the wrapper. On focus it sits under the bar. On a bar it lists the lane name, the span and duration, the events, `+<n> more`, the agents and, on the last PR/Merge bar, the foreman. On a stop marker it shows the marker's word (`stop`, `gate`, `rounds`), its time and the event's text. The house `Tooltip` component wraps an HTML trigger and does not fit SVG children, so the panel is its own element.
- **Per-step table.** A grid of rows as the prototype's `analyticsA`. Each row with agent lines is a `<details>`, and its `<summary>` is the row, so the keyboard opens it. The inline bar is a `<span>` with `width: {share * 100}%` and the lane's colour. The foreman's row uses `--muted-foreground` for its bar.
- **Day tables.** Each day is a `<table>` with a caption of its date and the columns Time, Since, Actor and Event. A long gap's *Since* cell is bold, amber (`chip-amber`) and starts with `▲`. The `note` of the tab stays above the first table, as today.
- **Empty states.** `chart: null` shows `Not enough events to draw a chart.` While the first analytics request is out, draw from the fallback. Don't show a spinner.

### Rules for text

Every string from the pack or the endpoint goes through Svelte's text interpolation (`{value}`), in the SVG as well. The component has no `{@html}` and builds no markup from strings. `title` and `aria-label` attributes take the values through attribute binding.

## Colours

Slots 1 to 7 of the dataviz skill's reference palette (`references/palette.md`, *Categorical palette*), in lane order. The palette's order is what makes neighbours distinct for colour-blind readers, and it is validated for adjacent series in light and dark. Do not reorder or adjust the values.

| Lane | Variable | Light | Dark | Ink light | Ink dark |
|---|---|---|---|---|---|
| Spec | `--lane-spec` | `#257de0` | `#338ced` | `#111111` | `#111111` |
| Enrich | `--lane-enrich` | `#f47230` | `#e76624` | `#111111` | `#111111` |
| Build | `--lane-build` | `#00b894` | `#00a888` | `#111111` | `#111111` |
| Trial | `--lane-trial` | `#f2a600` | `#d28e05` | `#111111` | `#111111` |
| PR/Merge | `--lane-pr` | `#ee7fac` | `#e24d8b` | `#111111` | `#111111` |
| Waiting on owner | `--lane-waiting` | `#008a17` | `#0aac23` | `#ffffff` | `#111111` |
| Apply | `--lane-apply` | `#6a4ce2` | `#9887ef` | `#ffffff` | `#111111` |

Declare the light values in `:root` and the dark values in `.dark`, beside the other variables of `app.css`. The ink is the colour of a label inside a bar, as `--lane-<key>-ink`: it gives 4.5:1 or more on every fill, where white text would fall to 2:1 on the yellow. Four light values (orange, aqua, yellow, magenta) have less than 3:1 contrast on white. The palette then requires visible labels, which the lane names and the per-step table give.

## The pack view

In `pack.mjs`, beside `parseEvents`, add a parser for the older form `YYYY-MM-DD HH:MM <actor>: <text>`, with the same test as `olderEvents` uses. In the `timeline` branch of `packView`, set `t.older` to its result when it has entries. `events`, `note`, the Overview's `latest` and `olderEvents` stay as they are.

`CONTRACT.md`: add the row `older` to `Tab` (`{ time, actor, what }[]`, optional, Timeline only, text). Add `## The Timeline tab`: the tab reads `events`, `older` and `note` from `/view` and the whole answer of `GET /api/jobs/<id>/analytics`; `timeline()` in `src/lib/timeline.ts` computes what shows; every value is text.

`format.md`, *`events.md`*, after the last list item: "From #406 on, the Timeline chart of a job without `steps` places the lines without a stage by their actor. The raw event tables and *Latest* still skip them."

## Order of steps

1. `timeline.test.mjs` first, one test per `[test]` criterion of the spec that names `timeline()`. Then `timeline.ts` until they pass.
2. `pack.mjs`, `pack.test.mjs`, `api.ts`.
3. `app.css`, `Timeline.svelte`, `JobSheet.svelte`.
4. `CONTRACT.md`, `format.md`, the two wiki pages.
5. `pnpm --dir factory/dashboard test`, `pnpm --dir factory/dashboard check`, then the gate.

## Screenshots

For Evidence, and for the builder's own look at the result. Build a throwaway root as `server.test.mjs` does: a folder with `factory/state/<id>/state.md` and a pack under `docs/factory/<id>-<slug>/`. Start the server on it with `start({ root, port: 0, otlpPort: 0 })` after `pnpm --dir factory/dashboard build`. Three jobs cover the screenshot rows:

- **Measured, done.** `sessions` and `steps` with two build rounds, usage records under `factory/state/otel/` (`fixtures/otel/` has a recorded session to copy and re-time), and events on two days with one gap over 30 minutes and one line of each stop kind. Rows AC2, AC16, AC26, AC30, AC36, AC41.
- **No usage data.** A `state.md` with neither `sessions` nor `steps`. Row AC3.
- **Active.** `stage: build`, steps with no `done` entry. Row AC23.

Take each in light and in dark. The page turns dark with the class `dark` on `<html>`, or `localStorage.theme = "dark"` before load. Delete the throwaway root afterwards.

## The PR

The PR body has `Closes #406` and `Closes #411` on their own lines (Q11, AC46). The comment on #411 that points to this job is already posted.
