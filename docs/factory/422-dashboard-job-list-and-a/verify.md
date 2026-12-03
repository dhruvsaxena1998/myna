# Verify: #422 acceptance matrix (trial phase zero)

Courtroom: `myna.trial-422-dashboard-job-list-and-a`. Baseline: `pnpm --dir factory/dashboard test` 58/58 pass, `check` 0 errors 0 warnings, `build` ok.

Bite = ran ~120 one-line mutations of `src/lib/list.ts`, `pack.mjs` and `server.mjs` in the courtroom, each against `list.test.mjs`, `pack.test.mjs`, `server.test.mjs`; each restored (`git status` clean). Mutations that stayed green are named in the Result column as gaps.

Exhibits: built dashboard (WebKit; Chromium is not installed) served on :4391 from a throwaway root of real #258 to #405 and #422 packs plus a few synthetic jobs; `exhibits/built-<screen>-<state>-<theme>.png`, dark and light. Throwaway server, scripts and root removed.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `list.test.mjs` "AC1: section per job" | mutated `column` (done for abandoned; dropped the abandoned guard) → red; restored → green | pass |
| AC2 | `built-list-firstvisit-comfortable-*.png`, DOM dump | order Needs you, In progress, Done, counts 5/2/14, done rows ordered newest `stage_since` first, no columns or footer | pass |
| AC3 | `built-list-firstvisit-*`, `built-list-filtered-*` | Needs you heading red; hidden when empty; filter `zzzz` gives `Nothing here` in the other two | pass |
| AC4 | exhibit run | first visit `aria-expanded` true,true,false; click folds; after reload sections as left | pass |
| AC5 | `list.test.mjs` AC5, AC6; `built-list-done-open-*` | 14 done: 10 rows plus `Show all 14`, then 14; cut `>10` to `>11`, `>9`, slice 10 to 11 → red | pass |
| AC6 | `list.test.mjs` AC5, AC6; exhibit | dropped case-fold, dropped `!query` → red; filter `old` shows 11 Done, no Show all, fold unchanged | pass |
| AC7 | `built-list-*`; notification run | header order Factory, counts, filter, density, Backlog, bell, theme; with stubbed `Notification` granted: 5 fired, none for done #601 (leftover `waiting`); bell shown only when not granted. Real permission prompt: manual 1 | pass |
| AC8 | `built-list-firstvisit-*` | `#id`, title, second line, stage bar and label, risk chip, verify, age; Enter and click open the sheet | pass |
| AC9 | `list.test.mjs` AC9, AC27 | mutated separator, actor prefix, phrase table → red | pass |
| AC10 | `list.test.mjs` AC10 | `k<=i`, label `build r`, `done` for `merged` → red | pass |
| AC11 | `built-list-compact-*` | one line, phrase beside title in red, no event, no chips | pass |
| AC12 | `built-list-relaxed-*` | wrapped event; chips in order PR #, round, open questions, spec, builder | pass |
| AC13 | exhibit run | three buttons, Comfortable pressed by default; Relaxed kept after reload | pass |
| AC14 | exhibit run | `title="stalled"` on #403 in every density; none on done rows | pass |
| AC15 | `built-list-relaxed-*` | 7 chips in Comfortable and Relaxed on the review row, 0 in Compact, tooltips `<prosecutor>: <state>` | pass |
| AC16 | exhibit run (`/api/start` and `/api/backlog` stubbed) | drop on Done: 0 starts; drop on In progress heading: one `POST /api/start?issue=99`; Backlog text names In progress. Dropping on a row not tried (same handler on the section) | pass |
| AC17 | exhibit run | 0 buttons inside rows | pass |
| AC18 | exhibit run | 1380px in a 1500px window (92%); 520px in a 540px window | pass |
| AC19 | exhibit run | drag to 700px, stored 700, same after reload and reopen; double-click gives 920px and clears the key; separator `Resize` | pass |
| AC20 | exhibit run, `built-sheet-overview-*` | `#id`, stage bar, `medium risk`, `PR #420`, `issue`, title, close; Escape closes | pass |
| AC21 | `pack.test.mjs` AC21, AC21/AC25 | Exhibits moved first, a label changed, tab filter loosened → red | pass |
| AC22 | `pack.test.mjs` AC22 | max to min, wrong count, wrong tone, extra trial → red | pass |
| AC23 | exhibit run | one divider in the tab strip, before Context | pass |
| AC24 | exhibit run | #405 reopened on Overview after Build | pass |
| AC25 | `built-sheet-overview-empty-needs-you-*` | banner plus the empty text on a needs-you job; no banner on a done job. Loading and error lines: not exercised, text read in `JobSheet.svelte` | pass |
| AC26 | exhibit run | after a pack file append: tab, the two fold states and scroll offset (86) unchanged. The refresh itself was not separately observed | pass |
| AC27 | `list.test.mjs`; `built-sheet-overview-questions-needs-you-*` | `Q3: Empty search · Q4: Slow search`; `/factory approve 402`; Copy reads `Copied`; phrase table mutated → red | pass |
| AC28 | `built-sheet-overview-405-*`, `-narrow-*` | two columns (774px and 484px) at content 1259px; one column at content 827px | pass |
| AC29 | `pack.test.mjs` AC29 | `<3` paragraphs → red | pass |
| AC30 | `pack.test.mjs` AC30 | 7 items, 121 chars, `Behavior` only → red | pass |
| AC31 | `pack.test.mjs` AC31 | last-table, rows regex, `m - n`, `No matrix yet` mutated → red. Green: first three (`slice(0,4)`), `n === m` as `n >= m`, unanchored `<n>/<m>` | partial: C1 |
| AC32 | `pack.test.mjs` AC32 | 181, tone, `No verdict yet` → red | pass |
| AC33 | `pack.test.mjs` AC33, AC27 | `/^Q/`, `all answered` → red | pass |
| AC34 | exhibit run | three cells enabled, open their tabs | pass |
| AC35 | `pack.test.mjs` AC35 | `slice(-4)`, date format → red | pass |
| AC36 | `pack.test.mjs` AC36 | min 0, description text → red | pass |
| AC37 | `pack.test.mjs` AC37, AC38 | 71, 161, singular, `None` → red | pass |
| AC38 | `pack.test.mjs` AC37, AC38 | `h3` false → red. Green: dropping `Behavior` spelling | partial: C2 |
| AC39 | `pack.test.mjs` AC39, AC40 | 221, Open rule, `enrich` chip → red. Green: `startsWith("Answer:")` as `includes` | partial: C3 |
| AC40 | `pack.test.mjs` AC39, AC40 | unanchored match, fixed `Q1` → red | pass |
| AC41 | `pack.test.mjs` AC41 | open index, round order, `What changed` rule → red. Green: reversing the non-round sections | partial: C4 |
| AC42 | `pack.test.mjs` AC42 | `h3` open, no ordering → red | pass |
| AC43 | `pack.test.mjs` AC43 | no reverse, `latest`, summary text, trial rules, no verdict-first → red. Green: reading time `/230` as `/200` | partial: C5 |
| AC45 | `pack.test.mjs` AC45, AC32, AC54 | tier regex, case, `no blocking`, `findLast`, `Blocking:` span, last-wins, charge-id filter → red. Green: dropping `withdrawn` from the ruling words | partial: C6 |
| AC46 | `pack.test.mjs` AC46 | title kept, ruling skip, first-seen → red | pass |
| AC47 | `pack.test.mjs` AC47 | default open rules → red; `built-sheet-research-dark.png` | pass |
| AC48 | `pack.test.mjs` AC48; exhibit run | nav reversed or depth changed → red; Open all / Fold all work; no toc under 3 entries; Research toc nests | pass |
| AC49 | `pack.test.mjs` AC49 | splice and label markup → red | pass |
| AC50 | `pack.test.mjs` AC50 | verdict words limited to Evidence and Trials, tones → red; synthetic Spec table cell `the three commands pass` holds no chip. Green: dropping `[after apply]` from the tag list, adding a word | partial: C7 |
| AC51 | exhibit run, `built-*` | body 15px/25.8px, `##` 17px; first-visit list and Overview compared by eye with the committed exhibits; other tabs not compared one by one | pass |
| AC54 | `pack.test.mjs` AC54 | the six packs, pins; mutating ruling, blocking, superseded, round order → red | pass |
| AC55 | reading | `git diff --name-only $(git merge-base main HEAD)..HEAD -- docs/factory` lists only `docs/factory/422-…/` paths | pass |
| AC58 | `pack.test.mjs` AC58 | `html: true` → red | pass |
| AC59 | `pack.test.mjs` AC59 | `import MarkdownIt` added to `server.mjs` → red | pass |
| AC60 | reading | `factory/dashboard/CONTRACT.md` states markup and shape; `pack.mjs`, `server.mjs`, `JobSheet.svelte`, `Overview.svelte`, `api.ts`, `app.css` point to it; `{@html}` only on the three HTML fields | pass |
| AC61 | `pnpm --dir factory/dashboard test` / `check` / `build` | 58 pass; 0 errors 0 warnings; built | pass |
| AC72 | reading | `format.md` adds a fold table (spec, questions, build, verify, trial, other) and the Columns sentence with AC1's rule; no other change | pass |

## Gaps (sub-claims of a passing row that no test catches)

- C1 (AC31): the "first three" cap, the `n` equals `m` test and the two-number shape of `verify` have no case.
- C2 (AC38): `Behavior` (US spelling) starting open has no case.
- C3 (AC39): the answer is the first paragraph that *starts with* `Answer:`; no case has `Answer:` mid-paragraph.
- C4 (AC41): "other `##` sections in file order" has no case with two non-round sections.
- C5 (AC43): the *Full record* reading time has no pinned number.
- C6 (AC45): `withdrawn` as a ruling has no case.
- C7 (AC50): the `[after apply]` tag has no case.

## Manual checklist (needs a person)

1. Real notification permission: open `localhost:4317` in a browser that has not granted it, click the bell, allow. Move a job to a waiting state; confirm one notification, and none for a done job that still has `waiting` set. (Run here only with a stubbed `Notification`.)
2. Real Backlog drag: with the GitHub backlog loaded, drag an issue onto *In progress* and confirm Terminal opens `claude "/factory <id>"`. (Run here with `/api/start` stubbed, as AC16 states.)
