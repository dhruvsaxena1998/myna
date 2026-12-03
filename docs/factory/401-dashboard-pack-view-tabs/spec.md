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
2. A file with nothing in it (or only frontmatter) gives no tab. The sheet opens on its first tab.
3. Each tab shows its file as written, rendered from markdown with raw HTML escaped. Nothing is summarised or rewritten.
4. A sidebar lists the current tab's `##` headings. Clicking one scrolls to it.
5. `##` sections are always shown. Each `###` item folds and starts folded; under `## Open` in the Questions tab they start open.
6. Each `## Round <n>` section folds, and so does each trial file in the Trials tab. The latest round, and the latest trial, start open; the rest start folded.
7. Each tab has Expand all and Collapse all buttons that open or fold every foldable part of that tab.
8. The check tags `[test]`, `[reading]`, `[screenshot]` and `[after apply]` show as chips. An answered question shows a chip with who answered (user or enrich). The Questions tab's label shows how many questions are open.
9. The Research tab holds every `research/*.md` file, each as its own `##`-level block named after the file, each listed in the sidebar.
10. The Timeline tab shows today's newest-first event list. Exhibits stays the last tab with today's screenshot grid.
11. When a pack file changes, the open sheet updates, as it does today.

## Acceptance criteria

Tabs and order

- **AC1** Given a pack with `spec.md`, `design.md`, `questions.md`, `context.md`, `research/*.md`, `prototype.md`, `verify.md`, `trial-<n>.md`, `build.md` and `events.md`, all with content, the tabs are, in order: Spec, Design, Questions, Context, Research, Prototype, Evidence, Trials, Build, Timeline.
- **AC2** A top-level markdown file the dashboard doesn't know (e.g. #258's `migration.md`) gets its own tab named after the file, after Timeline and before Exhibits.
- **AC3** A known or unknown file that is empty, whitespace only, or frontmatter only gives no tab. A Research tab appears only when at least one `research/*.md` has content; a Trials tab only when at least one `trial-<n>.md` does.
- **AC4** Files in other subfolders (#258's `gen/`, `migration/`) and non-markdown files (`apply.sh`, `.tsv`) give no tab.
- **AC5** An Exhibits tab appears as the last tab only when the pack has PNGs under `exhibits/`, and shows them in today's grid. No PNGs, no Exhibits tab.
- **AC6** Opening a job shows its first tab. A job whose pack has no file with content shows a short empty message instead of tabs.

Structure

- **AC7** The sidebar lists the current tab's `##` headings in file order; clicking one scrolls that section into view. Switching tab switches the list.
- **AC8** Every `##` section's heading and body are shown with no fold, except `## Round <n>` sections (AC10).
- **AC9** Every `###` item is foldable and starts folded, except the items under `## Open` in the Questions tab, which start open.
- **AC10** Every `##` heading that starts with `Round <n>`, including ones with a suffix such as #258's `## Round 2 (retrial of …)`, folds; only the one with the highest `n` in that file starts open. Content before the first `## Round` heading (#258's `verify.md` round 1) shows as ordinary sections.
- **AC11** In the Trials tab each `trial-<n>.md` is one foldable part, ordered by `n` as a number (`trial-10` after `trial-9`); only the highest `n` starts open.
- **AC12** Expand all opens, and Collapse all folds, every foldable part of the current tab and no other tab.
- **AC13** The Research tab shows each `research/*.md` with content as one `##`-level block titled with the file's name, each listed in the sidebar.

Chips and badge

- **AC14** `[test]`, `[reading]`, `[screenshot]` and `[after apply]` in a pack file, including inside a table cell, render as chips; other bracketed text does not.
- **AC15** An answered question whose answer ends `(user)` or `(enrich)` shows that word as a chip on its folded heading.
- **AC16** The Questions tab label shows the number of `###` items under `## Open` (#258's pack: 0; a fixture with two open questions: 2).

Timeline and rendering

- **AC17** The Timeline tab appears only when `events.md` has content, and shows the parsed events newest first with time, actor and text, as today.
- **AC18** Raw HTML in a pack file (e.g. `<script>alert(1)</script>` or `<img onerror=…>`) shows as escaped text; markdown keeps `html: false`.
- **AC19** Editing a pack file while its job sheet is open updates the sheet without reopening it.

Tests and gate

- **AC20** `server.test.mjs` tests the server's exported pack-view function on #258's pack from `main` and on a fixture pack, covering: tab list and order, empty files, unknown files, subfolders ignored, `###` items foldable with `## Open` open, rounds with the latest open (including suffixed headings and verify.md's unheaded round 1), trial order, chips, answered-by, and the open-question badge.
- **AC21** `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check` pass. `build.md` states the app gate (Tauri build, cargo test, clippy, app UI tests) was skipped because the job touches only `factory/dashboard` (Q1).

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

Tier: **low**. The diff touches `.svelte` files, so the panel adds **ui** and **ux**. Security hunts the general list only, chiefly pack text reaching `{@html}` (AC18) and pack paths read by the server.
