# Acceptance matrix: #258 (trial round 1, Evidence phase zero)

Checked against the pack at the branch head, the main checkout's `.scratch/` (read-only), `origin/main` and read-only `gh` calls. No exhibits (no screen changed). Leaks are named by row id and class only.

Result: 34 pass, 1 fail (AC19), 2 waiting (after apply). Weak points (leads, not failures) are listed after the matrix.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | 235 rows vs 1293 scratch files | script walked `.scratch/` (minus factory/, trials/, node_modules, .DS_Store); every file has its own row or a folder row above it; 0 uncovered, 0 rows naming a missing path, 0 duplicate paths | pass |
| AC2 | Files table | script: all actions are one of the six; create-* have title, milestone, text link; merge has `#N` and a text link or `nothing newer`; wiki has a `docs/wiki/` target (all 34 file targets exist); drop and keep have a reason | pass |
| AC3 | Files table | script: every folder row is `wiki` (`local-ai/`, `myna/`) or `keep`; the 57 markdown files covered by a folder row are all under the two wiki folders | pass |
| AC4 | exact-title compare + twin folders | 146 GitHub issues (`--state all --limit 500`) vs 121 create-* titles, case-insensitive: 0 equal, 0 duplicates inside the new set. All 14 twin folders have only `merge` rows for twinned files (the rest are create-* for files with no twin, or keep/wiki). Fuzzy compare: one near-match, R084 vs #251 (see leads) | pass |
| AC5 | `migration/R130.md` is the only merge text | diffed against scratch: comment holds only the post-spec change ("Changed while building"), marker present; the other 47 merge rows say `nothing newer`. Dry run: 1 `gh issue comment 250`, no edit/title/body call anywhere | pass |
| AC6 | create-* milestones | every milestone named is one of the 16 existing GitHub milestones or in *To create* (none of the 14 to-create already exists); each folder uses one milestone | pass |
| AC7 | `migration/R*.md` first lines | each created milestone with spec or map has a parent row and its tickets start `Part of {{parent}}`; folders with neither (Architecture, Meeting playback, QOL, Speaker editing) have no parent and no `Part of`. Where the spec has a twin (ask-meeting, markdown-to-folder, meetings-mcp) the parent is the existing issue (`Part of #252`, `#251`, `#250`), recorded in Calls for the owner; echo-bleed has two parent-shaped rows (R040 parent, R038 map as an issue), also recorded | pass (see leads 3) |
| AC8 | labels column vs `gh label list` | all labels exist or are `needs-triage` (in *To create*); 0 create-closed rows with a triage label | pass |
| AC9 | script | all 12 `walk*`/`outline*` files and the 4 handoffs are `drop`; every research note is `wiki`; other markdown in Calls for the owner | pass |
| AC10 | script | no row path under factory/, trials/, node_modules/ or a .DS_Store | pass |
| AC11 | 69 create-closed + close rows | 17 distinct PRs plus #213, #227: all `MERGED` (`gh pr view`); every commit hash (R010, R020, R083, R128, R145-R163, R156, R160, R163, C240) is an ancestor of `origin/main`; every `path::name` exists on `origin/main` with the name in the file; `answer in body` rows (R022, R023, R025, R047, R144, R173-R183, R217) have the answer in the text. 0 unresolved | pass |
| AC12 | `gh issue list --state open --limit 500` | 32 open now; minus #258 = 31 = the 31 rows of *GitHub closes*, same set; built time recorded on line 1 | pass |
| AC13 | notes column | every create-open note has `left:`; verdict-differs-from-Status notes present (R037, R038, R138 and all Status:done/resolved rows carry "verdict"). Four create-closed map rows have no Status line to differ from | pass |
| AC14 | evidence column | script: no evidence cell is a Status line or "resolved" alone | pass |
| AC15 | diff of all 122 texts vs scratch (34 folders) + 34 wiki files | every difference is a `Part of` line, the marker, or a rewritten reference/removal that the row's notes record (R066 wiki: class 2 x1, confirmed one line changed); R130 is a comment, not a body | pass |
| AC16 | `leak-check.sh` | ran: `leak-check: clean (257 files)`; output recorded in `build.md` (255 files at build time) | pass |
| AC17 | `leak-check.sh --self-test` | seeded text reports classes 1 to 5, clean file 0 hits, 0 matched values printed: PASS | pass |
| AC18 | *Names* table | 172 rows, 0 marked `removed`, so the removed-name check is vacuous; class-5 is exercised by the self-test. Rows marked `kept` are listed in Calls for the owner | pass (see leads 4) |
| AC19 | grep of `migration/` and `docs/wiki/` | every `.scratch/` path in a text resolves to a `keep` row or factory/trials, except R113 (see lead 1); all 81 `{{R..}}` placeholders name a create-* row earlier in `order.txt` than the row holding them; 0 other unresolved references | fail |
| AC20 | script | 122 texts, none over 65,536 chars, each ends with its own marker, 0 shared markers | pass |
| AC21 | `gh pr list --head factory/258-... --state all` = `[]`; exact-body scan of 146 issues and all issue comments for `scratch-migration` = 0; `events.md` has no approval line | read-only gh calls | pass |
| AC22 | `leak-check.sh` over the whole pack incl. `trial-1.md` and this file's predecessor state | clean (257 files). Re-run needed after the last trial record and before apply and merge | pass (re-run later) |
| AC23 | `git ls-files .scratch` = 0 lines; `.gitignore` line 1 is `.scratch/`, no `!` lines | ran both | pass |
| AC24 | `git diff -M` vs merge-base | 88 files were tracked under `.scratch/`: 83 renamed into `docs/wiki/` (66 at 100%), 5 deleted (4 handoff `drop` rows, 1 .DS_Store); `git log --follow` on two samples lists older commits | pass |
| AC25 | link walk over 98 changed docs | 226 relative links, 0 broken; `docs/wiki/README.md` mentions `local-ai/`, `product/`, `research/` and says status lives in GitHub milestones and issues | pass |
| AC26 | `docs/agents/issue-tracker.md` | names GitHub Issues; `gh` forms for publish, fetch, map, child ticket, blocking, frontier, claim, resolve; 0 `.scratch` | pass |
| AC27 | `git grep '\.scratch'` outside `docs/factory/` | remaining hits: factory/trials/scratch-tracker setting, worktree copy lines (AGENTS.md *Worktrees*), `trackers/github.md` privacy rule, `.gitignore`, `echo.rs` fixture commands and a wiki line naming `rules-cleanup/fixtures/` (keep rows). Nothing else | pass |
| AC28 | `git diff <merge-base>..HEAD -- src-tauri` | every changed line is a comment line (0 non-comment lines) | pass |
| AC29 | README.md | no `.scratch/` link; Planned line and folder list point at `docs/wiki/` | pass |
| AC30 | `./apply.sh` (dry run, real pack) + self-test AC30 lines | exit 0, `dry run done: 0 write call(s)`, 902 lines: 121 `would: gh issue create`, 69 `would: gh issue close`, 1 merge comment + 69 closing comments, per-file `would delete` lines; nothing changed (`git status` and `.scratch` hashes unchanged) | pass |
| AC31 | `./apply.sh --self-test` | 25/25 PASS; creates = 121, one comment per merge text, one close per create-closed/close row, second run 0 writes. Mutation: removing the already-applied marker skip made the self-test go red (AC31 second run, AC34 and AC32 close lines) | pass |
| AC32 | self-test fail at create:3, comment:1, close:1 | each: non-zero exit, every scratch file kept, re-run completes with no duplicate | pass |
| AC33 | self-test AC33 lines | no `{{R..}}` left, every create row numbered, no placeholder in any sent text | pass |
| AC34 | self-test AC34 lines | untracked deleting files gone in main and worktree copy, tracked kept, edited file left/named/non-zero, keep/factory/trials unchanged, no empty folders. Real `.scratch/` verified untouched (304/304 hashes in `sources.sha256` still match) | pass |
| AC35 | self-test AC35 lines | only label/milestone create, issue create/comment/close and reads; first write after repo check and `before.json` | pass |
| AC36 | after apply | issue state, milestone, labels, marker and `before.json` equality can only be checked once apply has run | waiting (after apply) |
| AC37 | after apply | `.scratch/` contents, rsync dry run and `.impeccable/` repoint can only be checked once apply has run | waiting (after apply) |

## Mapping samples (the thing that can be wrong)

- create-closed and close rows: all 69 evidence cells checked (more than the 15 + 2 asked). PR states, commit ancestry and `path::name` all resolve. Semantic spot checks: #232/#241/#230/#229/#233/#244/#253-#255 titles match the rows; C240 commit `3adb191` is "fix(settings): coming back to a page keeps its scroll (#240)"; C189 closes the pass-2 parent whose own comment says "Close this when #192, #194, #196, #197 are done", and all four are closed.
- create-open rows: checked R012, R013 (code on `origin/main` still has the unfixed defects), R099, R150, R152, R158 (no overview, no unsaved-edit guard, no pill dismiss), R131, R142, R143, R203, R208, R220 (no mic level, pause-media, pre-roll, smart spacing, spoken formatting or SRT/VTT code), R138, R139 (menu "Copy last" built in 27ebb4f, row says verdict open pending real-app check). Search of merged PRs for the same topics found nothing contradicting.
- Duplicate titles: none.

## Leads (weak points, not blocking by themselves)

1. AC19 fail, R113 (class: dangling scratch reference): the text says "Tickets: issues/ (`.scratch/meeting-settings-ux/issues`, local only)". That folder holds ten tickets that become issues and are deleted by apply, so the published pointer is stale the moment apply finishes. R013 also says "Map D in `.scratch/meeting-settings-ux/`" (that folder is a keep row, so it does resolve). Fix: reword R113's line to name the milestone's issues.
2. C189: its evidence cites #213 and #227, which are only loosely about the pass-2 findings (#213 is "Who, unslop leftovers and the four refactors", #227 a release). The close is right (all four named children are closed) but the evidence would be stronger as #192, #194, #196, #197.
3. AC7 literal reading: three milestones (Ask this meeting, Save meetings as Markdown, Meetings for your agents) get a created milestone whose parent is an existing issue outside it (#252, #251, #250 do not join the milestone since apply never edits). Recorded under Calls for the owner; spec Q6 and the "never edits" rule force it.
4. R084 (map "Save each meeting as Markdown in a folder"), R129 and R038 are maps created as separate issues beside the twin spec issue (#251, #250, R040): near-duplicate titles, recorded as owner calls. The owner may prefer `merge` or `drop`.
5. Names table has 172 rows and none `removed`; many are marked `kept: first named in the repo by this job`, including GitHub user handles (e.g. 0kzh, addyo07) that no tracked file names yet. Listed for the owner under Calls; worth a decision before publishing.
6. R235 says "nothing built", but an idle-unload setting (`stt_unload_secs`, default 300 s) already exists; the map's own "unload default" item is what is left. Wording only.
7. `sh apply.sh --self-test` crashes (`r.out.match is not a function`: the stub spawn gets a relative `$0`); `./apply.sh --self-test` works. Harmless if the owner runs it as `./apply.sh`, but `--apply` from a different directory is worth a test.
8. A second mutation (disabling the edited-file hash guard) hung the self-test and was killed; inconclusive, not counted as proof. The apply dry run lists deletions in the unrelated worktree `myna.trial-beta-26` (187 files), as the spec requires, but the owner should know it reaches other worktrees.

## Manual checklist (after apply)

- [ ] AC36: for each row, `gh issue view` shows the row's state, milestone, labels and marker; issues created = 121; each merge twin's title and body equal `.scratch/factory/258/before.json`.
- [ ] AC37: main checkout's `.scratch/` holds only `factory/`, `trials/`, keep rows and tracked files; `rsync -a --update --dry-run --itemize-changes --exclude node_modules <worktree>/.scratch/ <main>/.scratch/` lists no deleting-action path; `.impeccable/config.json` and `.impeccable/surfaces/*.md` no longer name `.scratch/myna/`.
- [ ] Re-run `leak-check.sh` after the last trial record, before apply, and before merge (AC22).
