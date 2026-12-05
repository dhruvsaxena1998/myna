---
proved: 24/24
failing: []
---

24/24 proved.

## Round 2

Checks run from the worktree against `git diff 55e8e98..HEAD -- docs/wiki`: four changed lines, in `04-dictation.md` and `10-ai-providers.md`. Rows for the criteria the new diff affects; every other row stands as in round 1.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC4 | design.md *Plan (history)* check on pages 04 and 10 | both `ok`, byte-equal to `f358d0c` | pass |
| AC10 | 4-word to 7-word shingle match of the three reworded lines against issue 372, commit 8107236 and ADR 0003 | no 5-word run in any; the longest shared runs are 4 words ("the first key and", "the keychain sign in"); each line still says what its source says | pass |
| AC17 | 04 line 54 read against its links | the new link `blob/e55013d…/src-tauri/src/fnkey.rs#L1-L3` shows "a listen-only tap would need Input Monitoring" at line 3; `e55013d` is an ancestor of `origin/main`; the other two reworded decisions (04 second key, 10 Seatbelt) keep their sources' meaning | pass |

### Notes

- C2: the blob link is not a `/commit/` URL, but the item keeps its commit link, and the blob is an extra link to the file as that commit added it. The format lists a commit as a source and a commit's content records the reason. Accepted.
- C1: 04:40 keeps the rule (a word that might have been meant stays) without the issue's sentence; 04:59 keeps the older-build reading (it finds the first key, ignores the second); 10:39 keeps both reasons (CLI does not run in a microVM, Keychain sign-in out of reach, so Myna installs CLIs and holds long-lived tokens). The two short-phrase lines (15:22, 10:42) stay, as the ruling called them optional.

## Round 1

Checks run from the worktree against `f358d0c` (the merge base, which is also `origin/main`). The page text is docs only, so every row is a *reading*.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `docs/wiki/README.md:33` | read: the rule ends "a PR, an ADR, an issue or a commit" | pass |
| AC2 | `git diff f358d0c..HEAD -- docs/wiki/README.md` | one `-`/`+` pair, the same line | pass |
| AC3 | `grep -l 'Not filled yet' …/[0-9][0-9]-*.md` | prints nothing | pass |
| AC4 | design.md *Plan (history)* check | 18 `ok`, 0 `DIFF` | pass |
| AC5 | design.md lead check | prints no line other than `Tracked in GitHub:` | pass |
| AC6 | heading listing per page | all 18 give `How it works today`, `Requirements`, `Decisions`, `Plan (history)` and nothing else | pass |
| AC7 | design.md item-link check | prints no item | pass |
| AC8 | design.md commit, PR, issue and milestone checks | no `not on main`, no `missing`; all 280 commit URLs hold a 40-character sha | pass |
| AC9 | read every "works today" line | one thing per line; code is named only in decisions, apart from a data-folder path (01), `scripts/release.sh` (14) and the `[hh:mm:ss]` UI text (16), which are user-facing or maintainer-facing | pass |
| AC10 | 7-word shingle match of each new line against its linked commits, PRs, issues, ADRs and notes | five near-verbatim lines: 04:40, 04:59, 10:39, 10:42, 15:22 (C1) | fail |
| AC11 | at least two lines per page read in code | see the list below | pass |
| AC12 | `build.md` code areas, plus the lines read below | no line found that a later commit changed or removed | pass |
| AC13 | awk over each page's "works today" items | every item links a `/commit/` or `/pull/` URL; none links only an issue, a note or a plan | pass |
| AC14 | page 08 only | one plain line, links the milestones list (it has no milestone or issue); `None yet.` twice; code has no screenshot or window-video capture (the only `Thumbs` is the 👍/👎 control) | pass |
| AC15 | page 08 and the pages that shipped in part | no plan item that is not in code found under the three headings | pass |
| AC16 | awk over each `### Decisions` | every item has bold, then `Why:`; every `Why not` item reads `Why: … Why not <option>: …`; the one item the pattern flagged (05 line 38) has `Why not` for two options in one sentence, as its source records both | pass |
| AC17 | each decision read against its links | see the list below; all hold except one `Why not` | fail |
| AC18 | decisions read against the code | each holds on `main` (idle unload 5 min, Keep history choices, 4 s connect timeout, 3 s and 15 s budgets, `LOOKUPS = 8`, `HISTORY = 10`) | pass |
| AC19 | each `### Requirements` item read against its link | each is a must or must-never that its link states and that code on `main` keeps | pass |
| AC20 | `grep -n 'no milestone yet'` | only 02, 08, 12 and 15 keep it, the pages with no milestone (Q9, taken as (a)) | pass |
| AC21 | every linked milestone fetched with `gh api`; link text compared to the title | 0 missing, 0 mismatched titles, all in the `milestone “<title>”` form | pass |
| AC22 | `05-meeting-capture.md:3` | links milestones 9, 23, 22, 20, 24 and 27: *05 · Meetings*, *Meeting playback*, *Save meetings as Markdown* and more; `build.md` lists the milestones per page | pass |
| AC23 | `git diff --name-only f358d0c..HEAD` and the relative-link check | only the 18 pages, `docs/wiki/README.md` and `docs/factory/462-…/` files; no broken relative target; the anchors `#plan-history` and `GLOSSARY.md#ai`, `#shortcuts`, `#stats`, `#updates` exist | pass |
| AC24 | one branch `factory/462-fill-feature-pages-from-shipped`, one diff holding all 18 pages | the PR does not exist yet; the branch is the proof | pass |

### "Works today" lines confirmed in code (AC11, AC12)

- 01: the menu is "Open Myna", "Settings…" `Cmd+,`, "Quit Myna" `Cmd+Q` (`lib.rs:1725-1727`); `ACCENTS` has 8 colours, `GLASSES` is Clear and Tinted (`General.svelte:16-17`); Dock policy switches Regular and Accessory (`lib.rs:1610-1643`).
- 02: `onboard()` and its test for the older user (`storage.rs:156-183`); `Set up Myna again` calls `onboarding_open` (`General.svelte:163`).
- 03: `models/local.json` has all 11 listed models; `min_macos` is 26 for Apple Speech and 15 for Voz and Who; `Package.swift` floor is 14.2.
- 04: `TAP_LIMIT_SECS = 300` and the 30 s countdown (`voice.rs:11`, `pill/+page.svelte:116-117`); Keep history `KEEP` choices (`trace.rs:111`); `BUDGET` 3 s and `AGENT_BUDGET` 15 s (`cleanup.rs:15-17`); unload choices (`UnloadAfter.svelte:8-10`); 7 or 30 day period (`Yours.svelte:11`); "Copy last dictation" menu item (`lib.rs:1733`).
- 05: Recent takes 3 meetings (`lib.rs:1499,1542`); default meeting key `Ctrl+Alt+KeyM` (`shortcuts.rs:344`); meeting delete clears `chat`, `segment`, `summary` and more (`meeting.rs:963`).
- 06: "Mic live · mirrored from …" and "Muted · mirrored from …" (`meeting_session.rs:356-357`); the Keep my voice when muted switches need the add-on (`MeetingNotes.svelte:89-95`).
- 07: selectors alarm every 24 h with a bundled fallback (`background.js:159`, `content.js:18`); the socket is 127.0.0.1 only and checks Origin (PR 163 body).
- 08: not shipped, confirmed by grep (no capture mode, no filmstrip).
- 09: the diarizer falls back to Sortformer (`meeting.rs:459`); rename is one `UPDATE … segment.label` (PR 230 body).
- 10: `key_usage` returns used and limit for OpenRouter (`ai.rs:134,163`); ADR 0001, 0002 and 0003 say what the decisions say.
- 11: "Suggest a folder for new meetings" is on unless turned off, and asks once (`folders.rs:10,98`, `FolderSuggest.svelte:34`).
- 12: `KEEP: usize = 500` (`ai_log.rs:14`); Errors only and a Copy button per part (`AiLog.svelte:143,179`).
- 13: Clear all and delete one by one (commits); Keep history `forever`, 1, 3, 7, 30 days.
- 14: connect timeout 4 s (`update.rs:215`); frequency "at launch and daily, daily, weekly" (`update.rs:15`).
- 15: "said mai-na, like मैना, the bird" (`General.svelte:113`); `tray-rec/` frames exist. The orange and loudness behaviour rests on PR 226 only (not read in code).
- 16: templates Recap, Action items and Decisions (`summary.rs:299-301`); the cost estimate shows only above $1 (`Meeting.svelte:281,425`).
- 17: starter questions are three (`AskPanel.svelte:29`); "Answered from N passages" and "Looked up N passages" (`AskPanel.svelte:105`); `LOOKUPS = 8`, `HISTORY = 10` (`chat.rs:17,21`).
- 18: ⌘[ and ⌘] step through history (`settings/+page.svelte:208-210`); the other lines rest on their commits (not each read in code).

### Decisions read against their links (AC17)

Held: 01 (PR 38 body, commit 91e6878 and 16daaf0 messages), 03 (plan line for 12.6 of 27 MiB, commit 4fa6715, commit d18d67e, commit b67b932, commit 3e7feec), 04 (commit 7f3d363, 70815a9, 8107236, 4ac79c0, c415652; issues 367, 368, 369, 374), 05 (PR 152, 229, 231, commit 2eed623, plan), 07 (PR 163, 165, 167 with the plan), 09 (PR 230 body, issue 377, commit 37aa5ef, plan), 10 (ADR 0001, 0002, 0003, PR 253), 12 (issue 246 stories 40, 45, 49), 13 (commit e10cee8), 14 (PR 84, 86, 115, 119, 120, commit 2d52e69, a230034), 16 (plan lines 12, 22-24), 18 (plan lines 22-23, commit d27f11d).

Not held: 04 line 54, `Why not a listen-only tap: it needs Input Monitoring`. Commit e55013d says only that the tap is not listen-only and so needs Accessibility. The Input Monitoring reason is in a code comment (`src-tauri/src/fnkey.rs:3`), which the item does not link (C2).

### P2 check

`grep` over the new sections for a bare `#NNN` outside a link: none. Every `#NNN` is a link text for an issue or PR of this repo, and all 56 resolve through `gh api` to issues or PRs of `dhruvsaxena1998/myna`.

### Manual checklist

None. Nothing needs hardware or a permission.
