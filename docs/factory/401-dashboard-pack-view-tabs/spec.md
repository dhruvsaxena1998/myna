---
id: 401
title: "Dashboard: pack view with tabs built from the pack's files"
issue: https://github.com/dhruvsaxena1998/myna/issues/401
created: 2026-12-03
---

## Problem

The dashboard's job sheet shows a fixed set of tabs (Spec, Research, Build, Trials, Exhibits, Timeline) that lump several pack files together, show empty tabs, and hide files they don't know, such as #258's `migration.md`. Long files like #258's 28 questions, four build rounds and four trials can't be folded, so the owner scrolls through everything to find one item.

## Behaviour

1. The owner opens a job on the board. The job sheet shows one tab per kind of pack file the job actually has, in a fixed order, then a tab for each other markdown file at the pack's top level, then Exhibits.
2. A file with nothing in it (or only frontmatter) gives no tab. The sheet opens on its first tab; while it loads it says so, and if loading fails it shows the error.
3. Each tab shows its file as written, rendered from markdown with raw HTML escaped. Nothing is summarised or rewritten.
4. A sidebar lists the current tab's `##` headings. In the Trials and Research tabs it lists each file, with that file's `##` headings indented under it. Clicking an entry scrolls to it.
5. `##` sections are always shown. Each `###` item folds and starts folded; under `## Open` in the Questions tab they start open.
6. Each `## Round <n>` section folds, and so does each trial file in the Trials tab. The latest round, and the latest trial, start open; the rest start folded.
7. Each tab with at least one foldable part has Expand all and Collapse all buttons that open or fold every foldable part of that tab. A tab with nothing to fold shows neither (Q14).
8. The check tags `[test]`, `[reading]`, `[screenshot]` and `[after apply]` show as chips. An answered question shows a chip with who answered (user or enrich). The Questions tab's label shows how many questions are open.
9. The Research tab holds every `research/*.md` file, each as its own `##`-level block named after the file, each listed in the sidebar with its `##` headings under it.
10. The Timeline tab shows today's newest-first event list. Exhibits stays the last tab with today's screenshot grid.
11. When a pack file changes, the open sheet updates, as it does today, keeping the owner's tab and folds.

## Acceptance criteria

Tabs and order

- **AC1** Given a pack with `spec.md`, `design.md`, `questions.md`, `context.md`, `research/*.md`, `prototype.md`, `verify.md`, `trial-<n>.md`, `build.md` and `events.md`, all with content, the tabs are, in order: Spec, Design, Questions, Context, Research, Prototype, Evidence, Trials, Build, Timeline.
- **AC2** A top-level markdown file the dashboard doesn't know (e.g. #258's `migration.md`) gets its own tab, labelled with the file name without `.md` (`migration`), after Timeline and before Exhibits. Several unknown files are ordered by file name.
- **AC3** A known or unknown file that is empty, whitespace only, or frontmatter only gives no tab. A Research tab appears only when at least one `research/*.md` has content; a Trials tab only when at least one `trial-<n>.md` does.
- **AC4** Files in other subfolders (#258's `gen/`, `migration/`) and non-markdown files (`apply.sh`, `.tsv`) give no tab.
- **AC5** An Exhibits tab appears as the last tab only when the pack has PNGs under `exhibits/`, and shows them in today's grid. No PNGs, no Exhibits tab.
- **AC6** Opening a job shows its first tab.
- **AC7** A job whose pack has no file with content, or whose pack folder doesn't exist yet, shows a short empty message instead of tabs.
- **AC8** While the pack view loads, the sheet shows a loading line; if the first request fails (job gone, server error), it shows the error text instead of tabs, not a blank sheet. If a live refresh fails while a view is shown, the view stays as it was and the error shows as a line above it until the next successful refresh (Q15).

Structure

- **AC9** The sidebar lists the current tab's `##` headings in file order; clicking one scrolls that section into view, first opening any folded part it sits in. In the Trials and Research tabs the sidebar lists one entry per file, in the tab's order and titled as in AC13 and AC15, with that file's `##` headings indented under it in file order; clicking a file entry scrolls its block into view (Q12). Switching tab switches the list. A tab with no `##` heading (Timeline, Exhibits) shows no sidebar.
- **AC10** Every `##` section's heading and body are shown with no fold, except `## Round <n>` sections (AC12). A `#` heading and any text before the first `##` (#258's `# Build: #258`, `migration.md`'s `Built:` line) show as written, unfolded, and are not listed in the sidebar.
- **AC11** Every `###` item, with everything under it down to the next `###` or `##`, is foldable and starts folded, except the items under `## Open` in the Questions tab, which start open.
- **AC12** Every `##` heading that starts with `Round <n>`, including ones with a suffix such as #258's `## Round 2 (retrial of …)`, folds; only the one with the highest `n` in that file starts open. Content before the first `## Round` heading (#258's `verify.md` round 1) shows as ordinary sections.
- **AC13** In the Trials tab each `trial-<n>.md` is one foldable part titled with the file name without `.md` (`trial-3`), ordered by `n` as a number (`trial-10` after `trial-9`); only the highest `n` starts open.
- **AC14** Expand all opens, and Collapse all folds, every foldable part of the current tab and no other tab. The buttons appear only on tabs with at least one foldable part (Q14).
- **AC15** The Research tab shows each `research/*.md` with content as one `##`-level block titled with the file name without `.md`, each listed in the sidebar, ordered by file name.

Chips and badge

- **AC16** `[test]`, `[reading]`, `[screenshot]` and `[after apply]` in a pack file, including inside a table cell, render as chips; other bracketed text, and these tags inside inline code or a code block (as this spec writes them), do not.
- **AC17** An answered question whose `Answer:` paragraph ends `(user)` or `(enrich)` shows that word as a chip on its folded heading.
- **AC18** The Questions tab label shows the number of `###` items under `## Open`, also when it is 0 (#258's pack: `Questions (0)`; a fixture with two open questions: `Questions (2)`).

Timeline and rendering

- **AC19** The Timeline tab appears only when `events.md` has content, and shows the parsed events newest first with time, actor and text, as today.
- **AC20** Raw HTML in a pack file (e.g. `<script>alert(1)</script>` or `<img onerror=…>`) shows as escaped text; markdown keeps `html: false`. Frontmatter is not shown, as today.
- **AC21** Editing a pack file while its job sheet is open updates the sheet without reopening it.
- **AC22** That update keeps the current tab and the open or folded state of every part still there; a new part gets its default state. If the current tab no longer exists, the sheet shows the first tab.

Tests and gate

- **AC23** `server.test.mjs` tests the server's exported pack-view function on #258's pack as committed in this checkout (from `main`) and on a fixture pack, covering: tab list, order and labels, empty and frontmatter-only files, unknown files, subfolders ignored, `#` headings kept out of the sidebar, the Trials and Research sidebar as one entry per file with its `##` headings nested under it, `###` items foldable with `## Open` open, rounds with the latest open (including suffixed headings and verify.md's unheaded round 1), trial order, chips (and none inside code), answered-by, and the open-question badge.
- **AC24** `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` pass. `build.md` states the app gate (Tauri build, cargo test, clippy, app UI tests) was skipped because the job touches only `factory/dashboard` (Q1).

## Out of scope

- ⌘K search and the search index (#407).
- Timeline tables per day and the Gantt chart (#406). Timeline keeps today's list (Q4).
- The Analytics tab and OTel (#411).
- Trial round folders `trial-<n>/` (#409). Only `trial-<n>.md` files are shown.
- The new pack format: spec sections, AC tables, `design.md` writing rules, stage-tagged events (#408). `design.md` only gets its tab position here.
- Rewriting old packs. They render as they are.
- Remembering which parts the owner opened across reloads or jobs.
- Changes to the Myna app, the board columns, cards or backlog.

## Expected risk

No row of `.claude/skills/trial/risk.md` above Low matches: the diff stays in `factory/dashboard/` (a local dev tool), with no stored data, Tauri IPC, app stores or `extension/`. The *Shared frontend state* row names the app's `src/lib/`, not the dashboard's.

Tier: **low**. The diff touches `.svelte` files, so the panel adds **ui** and **ux**. Security hunts the general list only, chiefly pack text reaching `{@html}` (AC20) and pack paths read by the server.
