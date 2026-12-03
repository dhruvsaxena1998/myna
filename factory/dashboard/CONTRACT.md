# Pack view contract

The one place that states what `pack.mjs` (the renderer) gives the Svelte side (`src/lib/JobSheet.svelte`, `src/lib/Overview.svelte`, the types in `src/lib/api.ts`, the `.md` styles in `src/app.css`). Change both sides together, and this file with them.

## `GET /api/jobs/<id>/view`

`packView(pack, state)` in `pack.mjs`, from the pack folder and the job's `state.md` (only `verify` is read).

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
| `events` | `{ time, actor, what }[]`, optional | Timeline only; text |
| `images` | text[], optional | Exhibits only: paths under the pack, fetched from `/api/jobs/<id>/file?name=` |

Tabs come in display order; `overview` is always first.

### `TrialCard`

`n` (number), `tier` (text or null), `blocking` (number, or null while the trial has no verdict yet), `verdict` (text or null), `latest` (boolean), `charges` (`{ id, title, ruling }[]`, text, filled on the latest card only), `summary` (text or null, later cards only), `html` (**HTML**: the folded *Full record*).

### `Overview`

| Field | Kind | Meaning |
|---|---|---|
| `empty` | boolean | The pack has no file with content |
| `issue` | text or null | `spec.md` frontmatter `issue` when it is an `http(s)` URL |
| `problem` | **HTML** or null | The first two paragraphs of `## Problem` |
| `changes` | `{ text, id }[]` | *What changes*: `id` is the Spec tab element to reveal, or null (no link) |
| `latest` | `{ when, actor, what }[]` | The last five events, newest first; text |
| `open` | text[] | The headings under `questions.md` `## Open` |
| `stands` | `{ key, label, value, tone, line }[]` | *Where it stands*: Evidence, Latest trial, Questions. `key` is the tab it opens; `tone` (`red`, `green`, `amber`) means `value` is a chip; all text |
| `more` | `{ key, label, text }[]` | *Read more* cards; text |

## Markup inside `html`

- **Ids.** Every fold, section and table-of-contents target has an `id` of the form `pv-<tab key slug>-<heading slug>`, made unique within the tab with `-2`, `-3`…; a trial's ids start `pv-trials-trial-<n>`. An id is stable while the heading text and its place are, which is what keeps the owner's folds across live updates.
- **Folds.** A fold is `<details id="…" class="…" data-fold[ open]>`; `open` is how it starts. The Svelte side records the owner's toggles by `id` and reapplies them after every render.
  - `class="s"`: a `##` section. `<summary><h2>…</h2><span class="hint">…</span></summary>`; the hint is `<n> items` or a `<span class="pv-s">` preview shown only while folded.
  - `class="i"`: a `###` entry, except on Questions. `<summary><div class="item"><h3>…</h3>[preview]</div></summary><div class="in">…</div>`. The preview is `<span class="pv only-closed">` (first paragraph), shown only while folded.
  - `class="ctx"`: a question's *Context*, id `<question id>-context`: everything the entry says besides its answer. Starts folded.
  - `class="record"`: a trial's *Full record*.
- **Not folds.** `<div id="…" class="q"><h3>…[chips]</h3>…</div>` (a Questions `###` entry: an answered one holds `<p class="answer"><b>Answer:</b> …</p>` in full, then its `ctx` fold if it says more; an open one holds its whole body); `<div class="empty-sec" id="…"><h2>…</h2><span>None</span></div>` (a `##` with no content); `<section id="…"><h2 class="file">…</h2>…</section>` (one Research file); `<p class="label">` (a `#` heading that isn't the file's title).
- **Chips.** `<span class="chip">…</span>` (check tags, who answered); `<span class="chip chip-green|chip-red|chip-amber">…</span>` (verdict words on Evidence and Trials, `superseded · Q<n>`). A question's chips sit in its `<h3>`.
- **Scope.** A tab's content is wrapped by the Svelte side in an element with `data-tab="<key>"`; *Open all* and *Fold all* act on `details[data-fold]` inside it.
