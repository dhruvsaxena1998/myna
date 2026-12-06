# Pack view contract

The one place that states what `pack.mjs` (the renderer) gives the Svelte side (`src/lib/JobSheet.svelte`, `src/lib/Overview.svelte`, the types in `src/lib/api.ts`, the `.md` styles in `src/app.css`). Change both sides together, and this file with them.

## `GET /api/jobs/<id>/view`

`packView(pack)` in `pack.mjs`, from the pack folder alone, written in the format of `.claude/skills/factory/format.md`. It reads only that format: a field that is missing or malformed (frontmatter that isn't YAML, a value of the wrong type) shows its empty state, and the packs of jobs before #423 are not read in their old forms.

```
{ tabs: Tab[], overview: Overview }
```

Every field is either **HTML** (safe to `{@html}`: rendered by markdown-it with raw HTML off, or escaped by the renderer) or **text** (show as text, never `{@html}`). Pack text reaches no other HTML.

### `Tab`

| Field | Kind | Meaning |
|---|---|---|
| `key` | text | `overview`, `spec`, `questions`, `verify`, `trials`, `build`, `context`, `design`, `research`, `prototype`, `<file>.md` (an unknown top-level file), `timeline`, `exhibits` |
| `label` | text | The tab's name |
| `count` | text, optional | Shown beside the label; absent when there is none |
| `countTone` | `"red"`, optional | The count is shown red |
| `more` | boolean | The tab sits after the divider (Context onward) |
| `html` | **HTML**, optional | A document tab's content (markup below) |
| `nav` | `{ id, title, depth }[]`, optional | The table of contents in displayed order: `id` of the element to reveal, `title` text, `depth` 0 or 1 (Research nests each file's `##` under it). Shown when it has more than two entries |
| `cards` | `TrialCard[]`, optional | Trials only, highest number first |
| `events` | `{ time, stage, actor, what }[]`, optional | Timeline only, from the `events.md` lines that carry a stage (`YYYY-MM-DD HH:MM [<stage>] <actor>: <text>`; a line without one is skipped); text |
| `note` | text, optional | Timeline only: `<k> event lines in an older format aren't shown`, when `events.md` has lines of the form `YYYY-MM-DD HH:MM <actor>: <text>`; shown above the raw event tables |
| `older` | `{ time, actor, what }[]`, optional | Timeline only, from the `events.md` lines of the form `YYYY-MM-DD HH:MM <actor>: <text>`, in file order; absent when there are none. Only the chart of a job without `steps` reads them (#406 Q1, Q12); text |
| `images` | text[], optional | Exhibits only: paths under the pack, fetched from `/api/jobs/<id>/file?name=` |

Tabs come in display order; `overview` is always first.

### `TrialCard`

`n` (number), `tier` (text or null), `blocking` (number, or null when frontmatter has no `blocking` list), `verdict` (text or null), `latest` (boolean), `charges` (`{ id, title, ruling }[]`, text, filled on the latest card only), `summary` (text or null, later cards only), `html` (**HTML**: the folded *Full record*).

They come from `trial-<n>.md` alone, never from its prose: `tier` is frontmatter `tier` when it is `low`, `medium` or `high`; `blocking` is the length of frontmatter `blocking` (a list), null when that is absent; `charges` are the entries of frontmatter `charges` (a map of id to ruling) in the order written, ids and rulings as strings; a charge's `title` is the text after `<id>:` in the first `###` or `####` heading for that id across the job's trial records, lowest trial first, skipping a heading that starts with a ruling word, else empty; `verdict` is the first paragraph of `## Verdict` when that is the file's first `##`. Both null: the trial has no verdict yet. `summary` is `<k> charges: <guilty ids> guilty` from `charges`.

### `Overview`

| Field | Kind | Meaning |
|---|---|---|
| `empty` | boolean | The pack has no file with content |
| `issue` | text or null | `spec.md` frontmatter `issue` when it is an `http(s)` URL |
| `summary` | **HTML** or null | `spec.md`'s `## Summary` as written; null when it is missing or has no content |
| `changes` | **HTML** or null | `spec.md`'s `## What changes` as written; null when it is missing or has no content |
| `latest` | `{ when, actor, what }[]` | The last five stage-tagged events, newest first; text |
| `note` | text or null | The Timeline tab's `note`, shown under *Latest* (which shows even with no events when there is one) |
| `open` | text[] | The headings under `questions.md` `## Open` |
| `stands` | `{ key, label, value, tone, line }[]` | *Where it stands*: Evidence, Latest trial, Questions. `key` is the tab it opens; `tone` (`red`, `green`, `amber`) means `value` is a chip; all text. Evidence's `value` (and the Evidence tab's `count`) is `verify.md` frontmatter `proved` (`<n>/<m>`, n ≤ m), else `—`; its `line` is frontmatter `failing` joined with ` · ` (then ` · <k> waiting`), else `Every criterion proved`, `<m − n> waiting`, `Count not recorded` (`verify.md` has content but no count) or `No matrix yet` (it is missing or empty). Latest trial reads the newest `TrialCard`'s values: `in progress` and `No verdict yet` when `blocking` and `verdict` are both null, `—` and `Verdict not recorded` when only `blocking` is |
| `more` | `{ key, label, text }[]` | *Read more* cards; text |

## The Timeline tab

`src/lib/Timeline.svelte` draws the `timeline` tab (#406). It reads two answers:

- From `/view`, the tab's `events`, `older` and `note`.
- From `GET /api/jobs/<id>/analytics` (`analytics()` in `server.mjs`, #405), the whole answer: the job's totals, its `foreman` and its `steps` with their `agent_rows`.

`timeline()` in `src/lib/timeline.ts` computes everything the tab shows from those two and the present time: the headline numbers, the chart's lanes, bars, ticks and stop markers, the per-step table and the raw events per day. Every value is **text**, from both answers: event text, actors, agent names and model names reach the page through Svelte's text interpolation, never `{@html}`. A usage value that is `null` in the analytics shows as `not measured`, never as 0.

## Markup inside `html`

- **Ids.** Every fold, section and table-of-contents target has an `id` of the form `pv-<tab key slug>-<heading slug>`, made unique within the tab with `-2`, `-3`…; a trial's ids start `pv-trials-trial-<n>`. An id is stable while the heading text and its place are, which is what keeps the owner's folds across live updates.
- **Folds.** A fold is `<details id="…" class="…" data-fold[ open]>`; `open` is how it starts. The Svelte side records the owner's toggles by `id` and reapplies them after every render.
  - `class="s"`: a `##` section. `<summary><h2>…</h2><span class="hint">…</span></summary>`; the hint is `<n> items` or a `<span class="pv-s">` preview shown only while folded.
  - `class="i"`: a `###` entry, except on Questions. `<summary><div class="item"><h3>…</h3>[preview]</div></summary><div class="in">…</div>`. The preview is `<span class="pv only-closed">` (first paragraph), shown only while folded.
  - `class="ctx"`: a question's *Context*, id `<question id>-context`: everything the entry says besides its answer. Starts folded.
  - `class="record"`: a trial's *Full record*.
- **Not folds.** `<div id="…" class="q"><h3>…[chips]</h3>…</div>` (a Questions `###` entry: an answered one, whose answer is its first paragraph that starts with a bold `**Answer:**`, holds `<p class="answer"><b>Answer:</b> …</p>` in full, then its `ctx` fold if it says more; an entry with no such paragraph holds its whole body; an open entry's `<h3>` also holds the `blocking` chip when its label says so); `<div class="empty-sec" id="…"><h2>…</h2><span>None</span></div>` (a `##` with no content); `<section id="…"><h2 class="file">…</h2>…</section>` (one Research file); `<p class="label">` (a `#` heading that isn't the file's title).
- **Chips.** `<span class="chip">…</span>` (check tags, who answered); `<span class="chip chip-green|chip-red|chip-amber">…</span>` (verdict words on Evidence and Trials, `superseded · Q<n>`, `blocking`). A question's chips sit in its `<h3>`: who answered, from the `(user)` or `(enrich)` that ends its answer, and `superseded · Q<n>` when the heading ends with `[superseded by Q<n>]`, which the title then drops. An entry under `## Open` whose body has a paragraph that starts with `**Blocking:** yes` also gets `<span class="chip chip-red">blocking</span>` (#455). An open entry labelled `**Blocking:** no`, an open entry with no label and an answered entry get none.
- **Scope.** A tab's content is wrapped by the Svelte side in an element with `data-tab="<key>"`; *Open all* and *Fold all* act on `details[data-fold]` inside it.
