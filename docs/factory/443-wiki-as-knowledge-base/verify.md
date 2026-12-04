---
proved: 47/47
failing: []
---

47/47 proved. No failing rows. AC15 is a spot check, not a full line-by-line read, and AC41 is split over two items of the skill (see the matrix).

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `docs/wiki/README.md` *Page format* | read: two kinds, first `##`, order, Plan (history) rule, exempt list all present | pass |
| AC2 | `docs/wiki/README.md` *Page format*, decision bullet | read: bold decision, Why, Why not, links | pass |
| AC3 | `docs/wiki/README.md` *Page format* | read: link-ending rule, one line, no copying, GLOSSARY linked | pass |
| AC4 | `docs/wiki/README.md` *Page format* | read: `None yet.`, marker is the exact line, entries go below marker | pass |
| AC5 | `docs/wiki/README.md` opening, *Product*, *Factory* | read: opening, six area links with one line each, design.md as history, 393 line kept (same as on main) | pass |
| AC6 | 18 stories files | script: 18 files exist on main and head; lines before first `##` equal main; headings are exactly `## How it works today` then `## Plan (history)` | pass |
| AC7 | 18 stories files | script: section holds only the marker line in all 18 | pass |
| AC8 | `design.md` *Check the conversion* | ran the command: `ok` for 18 of 18 | pass |
| AC9 | link scan | listed every link into stories on merge-base (README, factory migration R*.md, local-ai issues, wiki README); checked all relative links and anchors in those files at head with a script: none missing | pass |
| AC10 | `stories/README.md` | read: feature-page sentence and builder sentence; old sentence gone; row 18 links `18-settings-v2.md` | pass |
| AC11 | six area pages | script: six files; one `#`, lead of one line, `##` plus two `###`, 16 to 29 list items, no Plan (history) | pass |
| AC12 | six area pages | read plus grep for each topic of the criterion; all covered | pass |
| AC13 | `docs/factory/*` | ran the design.md loop: no NOT LINKED (14 folders incl. 443); all six pages link ADR 0004; usage links 393; overview links design.md | pass |
| AC14 | six area pages | script: every list item ends in a link; link checker found no missing file or anchor | pass |
| AC15 | area pages vs skill, config.md, risk.md, trial SKILL.md, CONTRACT | reading: spot-checked model precedence, ports and 127.0.0.1, stall 30 min, rounds, roster, blocking rule, ask rules, dashboard writes; no contradiction found. Not every line was checked | pass |
| AC16 | diff name-only | no `factory/design.md` or `393-*` in the diff | pass |
| AC17 | `format.md` *`context.md`* | read: section above Glossary, both entry forms, at least one entry, pre-#443 has none | pass |
| AC18 | `git diff --numstat` on format.md | ran: `11  0  .claude/skills/factory/format.md` | pass |
| AC19 | `factory-spec.md` | read: bullet gives the Wiki pages rule and the three ways to pick | pass |
| AC20 | `factory-enrich.md` check 8 | read: all four conditions | pass |
| AC21 | `factory-builder.md` | read: update each page in Page format, create new pages and index them, update again in later rounds | pass |
| AC22 | `evidence.md` check 7 *Wiki* | read: six charge kinds, in order of the criterion | pass |
| AC23 | `evidence.md` check 7 | read: no-list path, index lookup, charge condition, `wiki: no page affected` with reason (also added to Report) | pass |
| AC24 | `evidence.md` check 7; trial SKILL.md | read: class correctness, where, evidence. `git diff` of SKILL.md is empty; step 7 blocking sentence unchanged | pass |
| AC25 | `architecture.md` | read: Evidence checks the wiki rule, don't charge it; README example kept | pass |
| AC26 | diff name-only under `.claude/skills/trial/` | only `prosecutors/evidence.md` and `prosecutors/architecture.md` | pass |
| AC27 | `AGENTS.md` *Shipping* | read: wiki rule directly after the README rule with all five parts | pass |
| AC28 | `AGENTS.md` *Domain docs*, *Factory* | read: knowledge base wording; one `/factory ask` line | pass |
| AC29 | factory `SKILL.md` | read: Commands row and `argument-hint` | pass |
| AC30 | factory `SKILL.md` *Ask* step 2 | read: README, then pages, then links into packs, ADRs, GLOSSARY; answer from these files only | pass |
| AC31 | factory `SKILL.md` *Ask* step 3 | read: Sources list format and every-statement rule | pass |
| AC32 | factory `SKILL.md` *Ask*, *Dashboard* | read: Read only bullet; Dashboard bullet has the ask exception | pass |
| AC33 | factory `SKILL.md` Commands section | read: first-word rule, Intake does not run | pass |
| AC34 | factory `SKILL.md` *Ask* gap bullet | read: first case | pass |
| AC35 | factory `SKILL.md` *Ask* gap bullet | read: second case, with `git log -1 --format=%cs` | pass |
| AC36 | factory `SKILL.md` *Ask* not-recorded bullet | read: both cases | pass |
| AC37 | factory `SKILL.md` *Ask* step 1 | read | pass |
| AC38 | factory `SKILL.md` *Status of one job* item 3 | read: three sources of the page list | pass |
| AC39 | factory `SKILL.md` item 3 | read: checks, fix in Page format, no additions to an index or to a structure-only page | pass |
| AC40 | factory `SKILL.md` item 3 | read: last bullet | pass |
| AC41 | factory `SKILL.md` items 3 and 4 | read: stage rule and `wiki: not checked (stage <stage>)` are in item 3; where the fix goes is in item 4 (job branch while active, `main` once done). Split over two items, not in the wiki item alone | pass |
| AC42 | factory `SKILL.md` item 4 and *Done when* | read: per-page event line example and Done when clause | pass |
| AC43 | `git diff` of the Commands table | the plain `/factory status` row is unchanged; no wiki text in it | pass |
| AC44 | factory `SKILL.md` | read: wiki item is 3, Record is 4, the last numbered item | pass |
| AC45 | ADR 0004 diff | one added bullet, no other line changed | pass |
| AC46 | README.md diff | one line changed, calls docs/wiki the knowledge base | pass |
| AC47 | diff name-only; `build.md` | no file under the listed folders; no `apply.sh`; `grep 'gh issue create' build.md` is empty | pass |

No manual checklist: all 47 criteria are `[reading]`.
