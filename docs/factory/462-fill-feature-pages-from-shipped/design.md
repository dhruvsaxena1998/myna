# Design

Docs only. The builder writes `## How it works today` on each of the 18 feature pages, changes one rule in `docs/wiki/README.md`, and records in `build.md` what it confirmed. The gate is skipped: no file outside `docs/` changes.

## Outputs

| File | Change | Criteria |
|---|---|---|
| `docs/wiki/README.md` | *Page format*: the source rule names a commit | AC1, AC2 |
| `docs/wiki/product/stories/01-app-shell.md` … `18-settings-v2.md` | `## How it works today` filled; the `Tracked in GitHub:` line updated | AC3 to AC22 |
| `docs/factory/462-…/build.md` | Per page: the code areas read, the milestones linked, and whether the feature shipped | AC11, AC12, AC14, AC22 |

## Rules for the builder

- Follow `docs/wiki/README.md`, *Page format*, as this job leaves it. Write the prose with `.claude/skills/writing-for-humans/SKILL.md`.
- On each page, change only two places: the `Tracked in GitHub:` line, and the text between `## How it works today` and `## Plan (history)`. Every other byte stays.
- Delete the not-filled marker line and the empty line after it. Put the new content in its place.
- **Depth (Q7).** A "works today" line is one thing a user can see or do. Group small fixes into the line they belong to; don't list them. Name code only in a decision about that code.
- **Confirm on `main` (Q2).** Write a "works today" line only when you found the behaviour in the code on `origin/main`. A behaviour that a later commit removed or changed is written as it is now, or not at all. Note in `build.md` the code areas you read for each page.
- **Sources (Q1, Q4).** Each list item ends with at least one link to a pack file, a PR, an ADR, an issue or a commit. A "works today" line links what shipped it: a commit, a PR or a pack. A decision's why and why not come from a linked source: one of those, a commit message, a note in `docs/wiki/local-ai/` or `docs/wiki/research/`, or the page's own *Plan (history)* (link it as `[plan](#plan-history)`). A note or the plan is an extra link; the item still has a link of the first kinds. Restate in your own words; never copy a sentence.
- **Links.** A commit is `https://github.com/dhruvsaxena1998/myna/commit/<sha>`, with the full sha of a commit on `origin/main`. A PR is `https://github.com/dhruvsaxena1998/myna/pull/<n>`, an issue `…/issues/<n>`, a milestone `…/milestone/<n>`. Pack files, ADRs and wiki notes are relative links from the page.
- **Not shipped (Q3, Q10).** When nothing of the feature is on `main`, the section is one plain line, not a list item, saying nothing has shipped yet, linking the feature's milestone (or its issue when it has none), then `### Requirements` with `None yet.` and `### Decisions` with `None yet.` A plan item that never shipped is not written anywhere above *Plan (history)*.
- **Decisions.** Write the decision that holds on `main` today. When a later change replaced an earlier decision, the earlier one can be the `Why not` of the later one, if a source records it. For a decision no source gives a reason for, see Q8 in `questions.md`.
- **Requirements.** A must or a must-never that a linked source states and that holds on `main`: a limit, a guarantee, a privacy rule. Not a restatement of a "works today" line.
- **Glossary.** Use the words of `GLOSSARY.md` and link each one there (`../../../../GLOSSARY.md#<anchor>`) at its first use on the page. Don't define it on the page.

## The tracking line (Q5)

Each page's lead has one `Tracked in GitHub:` line. Rewrite only that line:

- A page that says "no milestone yet": link the feature's milestone, and the related ones, in place of that text.
- A page that already links its milestone: keep that link and its issue link, and add the related milestones after them.
- A page with no milestone and no related milestone: see Q9 in `questions.md`.
- Each milestone link reads `[milestone “<title>”](https://github.com/dhruvsaxena1998/myna/milestone/<n>)`, the form the pages already use (Q11).

A milestone is related when its issues change what a user sees or does in this feature. A refactor milestone changes nothing a user sees, so it is not linked. A milestone may be related to more than one page. Read each milestone's issues to decide (`gh issue list --milestone "<title>" --state all`), and list the milestones of each page in `build.md`.

The milestones on 2026-12-05, with the pages they may relate to. They are a starting point to check, not a decision:

| Milestone | Page |
|---|---|
| 1 · 01 · App shell | 01 |
| 2 · 03 · Models; 30 · Speech-to-text catalog | 03 |
| 3 · 04 · Dictation; 21 · Learn from bad dictations; 26 · Paste last dictation; 28 · Rules cleanup; 6 · Stats for nerds | 04 |
| 9 · 05 · Meetings; 23 · Meeting playback; 22 · Save meetings as Markdown; 20 · Echo bleed; 24 · Meeting notes settings overview | 05 (Q5 names the first three) |
| 10 · 07 · Browser extension | 07, maybe 06 |
| 29 · Speaker editing | 09 |
| 7 · 10 · AI providers and models; 17 · Agents as an AI provider; 25 · Meetings for your agents (MCP) | 10 |
| 5 · 14 · Release and auto-update | 14 |
| 16 · 16 · Summary | 16 |
| 19 · Ask this meeting | 17 |
| 15 · 18 · Settings v2; 8 · UI polish (unslop) | 18 |

`4`, `11`, `12`, `13`, `14` (refactors), `18` (Architecture follow-ups), `27` (Quality of life), `31` to `33` (factory and tests) are probably not feature milestones; check *Quality of life* issue by issue.

## Sources

Read from `origin/main`. The page's *Plan (history)* says what was planned; these say what shipped:

- Commits: `git log origin/main --format='%H %ad %s' --date=short -- <paths>`, and `git log origin/main --grep '<word>'`. Read the full message (`git show -s <sha>`) for the why.
- Merged PRs: `gh pr list -R dhruvsaxena1998/myna --state merged --limit 200 --json number,title,mergedAt,body`.
- Issues and milestones: `gh issue list -R dhruvsaxena1998/myna --state all --limit 500 --json number,title,state,milestone`, and `gh api "repos/dhruvsaxena1998/myna/milestones?state=all&per_page=100"`.
- Packs in `docs/factory/`: mostly dev-tooling jobs, so few app pages draw on them.
- ADRs in `docs/adr/`, and the notes in `docs/wiki/local-ai/` (map and issues) and `docs/wiki/research/`.

Code areas to start from when confirming a page. They are not complete; grep for the rest:

| Page | Start from |
|---|---|
| 01 | `src-tauri/src/lib.rs`, `src/routes/main/`, `src/routes/settings/` |
| 02 | `src/routes/onboarding/`, `src-tauri/src/permissions.rs`, `src/lib/Permissions.svelte` |
| 03 | `src-tauri/src/models.rs`, `download.rs`, `stt.rs`, `src/lib/ModelList.svelte`, `MeetingStt.svelte` |
| 04 | `dictation.rs`, `session.rs`, `shortcuts.rs`, `fnkey.rs`, `rules.rs`, `cleanup.rs`, `pill.rs`, `src/lib/Words.svelte`, `CleanupStyles.svelte`, `History.svelte` |
| 05 | `meeting.rs`, `meeting_session.rs`, `calls.rs`, `echo.rs`, `transcript.rs`, `markdown.rs`, `src/lib/Meetings.svelte`, `Meeting.svelte` |
| 06 | `addon.rs`, `meeting.rs`, `transcript.rs` |
| 07 | `extension/`, `addon.rs`, `src/lib/BrowserAddon.svelte` |
| 08 | `look.rs`, `src/lib/look.ts`, `Thumbs.svelte` |
| 09 | `speakers.rs`, `who.rs`, `transcript.rs` |
| 10 | `ai.rs`, `agent.rs`, `agent_read.rs`, `mcp.rs`, `src/lib/AiProviders.svelte`, `AgentsRead.svelte` |
| 11 | `folders.rs`, `folder.rs`, `src/lib/FolderSuggest.svelte` |
| 12 | `src/lib/Experimental.svelte`, `ai_log.rs`, `AiLog.svelte` |
| 13 | `storage.rs`, `markdown.rs`, `src/lib/ClearAll.svelte`, `MarkdownFolder.svelte` |
| 14 | `update.rs`, `src/routes/update/`, `src/lib/updates.svelte.ts`, `scripts/release.sh` |
| 15 | `src-tauri/icons/` (`icon.svg`, `tray.svg`, `tray-rec/`) |
| 16 | `summary.rs`, `title.rs`, `cleanup.rs`, `follow_up.rs`, `src/lib/SummarySettings.svelte`, `TranscriptCleanup.svelte` |
| 17 | `chat.rs`, `src/lib/MeetingChat.svelte`, `AskPanel.svelte` |
| 18 | `src/routes/settings/`, `src/lib/StagePath.svelte`, `Overview.svelte` |

## Checks

Run from the worktree root with `base=$(git merge-base origin/main HEAD)`. Each prints nothing, or `ok` lines only, when the pages are right.

*Plan (history)* unchanged (AC4):

```sh
for f in docs/wiki/product/stories/[0-9][0-9]-*.md; do
  cmp -s <(git show "$base:$f" | sed -n '/^## Plan (history)$/,$p') <(sed -n '/^## Plan (history)$/,$p' "$f") && echo "ok $f" || echo "DIFF $f"
done
```

Lead unchanged except the tracking line (AC5): prints only `Tracked in GitHub:` lines.

```sh
for f in docs/wiki/product/stories/[0-9][0-9]-*.md; do
  diff <(git show "$base:$f" | sed '/^## How it works today$/,$d') <(sed '/^## How it works today$/,$d' "$f") | grep '^[<>]' | grep -v 'Tracked in GitHub:' | sed "s|^|$f: |"
done
```

Every item ends with a link (AC7): prints the items that don't.

```sh
for f in docs/wiki/product/stories/[0-9][0-9]-*.md; do
  sed -n '/^## How it works today$/,/^## Plan (history)$/p' "$f" | grep '^- ' | grep -vE '\]\([^)]+\)\)\.?$' | sed "s|^|$f: |"
done
```

Commits are on `main`, PRs, issues and milestones exist (AC8, AC21):

```sh
grep -ohE 'myna/commit/[0-9a-f]+' docs/wiki/product/stories/*.md | sort -u | cut -d/ -f3 |
  while read s; do git merge-base --is-ancestor "$s" origin/main || echo "not on main: $s"; done
grep -ohE 'myna/(pull|issues)/[0-9]+' docs/wiki/product/stories/*.md | sort -u | cut -d/ -f3 |
  while read n; do gh api "repos/dhruvsaxena1998/myna/issues/$n" --jq .number >/dev/null 2>&1 || echo "missing: #$n"; done
grep -ohE 'myna/milestone/[0-9]+' docs/wiki/product/stories/*.md | sort -u | cut -d/ -f3 |
  while read n; do gh api "repos/dhruvsaxena1998/myna/milestones/$n" --jq .title >/dev/null 2>&1 || echo "missing milestone: $n"; done
```

Relative links resolve (AC23): prints the broken targets. Check anchors by reading.

```sh
for f in docs/wiki/product/stories/[0-9][0-9]-*.md; do
  grep -oE '\]\([^)#:]+(#[^)]*)?\)' "$f" | sed -E 's/^\]\(([^)#]+).*/\1/' |
    while read p; do [ -e "$(dirname "$f")/$p" ] || echo "$f: $p"; done
done
```

No marker left (AC3): `grep -l 'Not filled yet' docs/wiki/product/stories/[0-9][0-9]-*.md` prints nothing.

## Order of steps

1. `git fetch origin && git rebase origin/main`. Read `questions.md`, `docs/wiki/README.md`, `GLOSSARY.md` and `docs/wiki/product/stories/README.md`.
2. `docs/wiki/README.md`: add a commit to the source rule (AC1, AC2).
3. Pull the source lists once (*Sources*) into `.scratch/462/`: the commit log, merged PRs, issues and milestones. `.scratch/` is tmp and not committed.
4. Fill the pages, 01 to 18. For each page: read its *Plan (history)*; find what shipped in the sources; confirm each line in the code; write the section; rewrite the tracking line. Subagents may fill pages in parallel, each given this design, `questions.md` and its pages; the builder reads every page they return.
5. Run every check in *Checks*. Fix and run again until they are clean.
6. Write `build.md`: under *What changed*, one line per page with the code areas read, the milestones linked, and `not shipped` for the pages of AC14. *Gate*: `skipped: docs only`.
