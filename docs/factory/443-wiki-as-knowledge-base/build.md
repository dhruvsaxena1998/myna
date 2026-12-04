## Round 1

### What changed

- `docs/wiki/product/stories/01-*.md` to `18-*.md`: converted in structure. Each keeps its lines before the first `##`, gains `## How it works today` with the not-filled marker, and keeps its old plan under `## Plan (history)` with one `#` added to each heading. *Check the conversion* prints `ok` for all 18.
- `docs/wiki/product/stories/README.md`: new opening line on feature pages and their builder, and the row for 18.
- `docs/wiki/README.md`: new opening, `## Page format`, the *Product* line on feature pages, and one *Factory* line per area page. `design.md` is named as history, and the `393-factory-analytics-tooling.md` line stays.
- `docs/wiki/factory/overview.md`, `stages.md`, `trial.md`, `dashboard.md`, `usage.md`, `pack.md`: the six new area pages, written from the skills at the head, the 14 packs and ADR 0004.
- `.claude/skills/factory/format.md`: lines added under *`context.md`* for `## Wiki pages` (numstat `11 0`).
- `.claude/agents/factory-spec.md`, `factory-enrich.md`, `factory-builder.md`: write, check and carry out the `## Wiki pages` list.
- `.claude/skills/trial/prosecutors/evidence.md`: own check 7, *Wiki*, and its line in *Report*. `architecture.md`: one clause that leaves the wiki rule to Evidence.
- `AGENTS.md`: the wiki rule in *Shipping*, the reworded `docs/wiki/` line in *Domain docs*, and a `/factory ask` line in *Factory*.
- `.claude/skills/factory/SKILL.md`: `argument-hint`, two *Commands* rows and the `ask` line under the table, the new *Ask* section after *Changing a `verify.md` row*, the *Dashboard* exception, the wiki item 3 above *Record*, and the extended *Record* and *Done when*.
- `docs/adr/0004-software-factory.md`: one *Consequences* bullet. `README.md`: the `docs/wiki/` line of the folder list.

### Oath

1. **Architecture:** only markdown changed. Agents read it: the foreman reads `.claude/skills/factory/SKILL.md` and `format.md`; `factory-spec`, `factory-enrich` and `factory-builder` read their agent files; Evidence and architecture read their prosecutor files in `/trial`. Before, no file named a job's wiki pages. After, `factory-spec` writes `## Wiki pages` in `context.md`, `factory-enrich` checks the paths (check 8), `factory-builder` updates the pages, Evidence check 7 charges a missing or wrong page as `correctness`, and `/factory status <id>` item 3 checks the pages of a `pr` or `done` job against its pack. `/factory ask <query>` is a new entry point that reads `docs/wiki/README.md`, the pages and their links, and writes nothing. No state moves: the wiki lives in `docs/wiki/`, and the local `factory/state/` files are unchanged.
2. **Why this approach:** the spec and design fixed it (Q7 to Q14). I picked only the form of a few edits. I wrote the 18 conversions with one `awk` run and did not commit it (design, *The 18 feature pages*). I put *Ask* after *Changing a `verify.md` row*, as the design says "after *Status of one job* and its sub-sections". I listed Evidence's six charge cases as sub-bullets, not one long sentence, so an agent can tick them off.
3. **Assumptions:** that #442 is not on `main` yet: `git rebase origin/main` was a no-op, so `trial.md` leaves out the standards prosecutor, and the wiki item is numbered 3 here. If #442 merges first, the PR step's rebase must keep both items in *Status of one job* in the design's order. That a heading's anchor comes from its text: true for GitHub, and no link in the repo points at an anchor in the stories folder (the `grep` of *Check the conversion* found none). That the area pages match the skills at the head (AC15): I wrote them from the skill text, but a fresh reader may find a line I read wrongly.
4. **Races & failure:** none at run time: no code, no stored data, no script. An older Myna build reads none of these files. The one shared region is *Status of one job*, which #442 also edits. A rebase conflict there is a text merge (design, *Job #442 changes the same files*).
5. **Proof:** all readings. *Check the conversion* in `design.md` prints `ok` for each of the 18 files. `git diff --numstat $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md` prints `11 0 .claude/skills/factory/format.md`. The `NOT LINKED` loop in `design.md` prints nothing. Each of the six area pages has `## How it works today`, `### Requirements` and `### Decisions` and no `## Plan (history)`; every list item there ends in `)`; every relative link resolves (a loop over `]\(` targets printed no `BROKEN`). `git diff --name-only $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/trial` prints only `prosecutors/architecture.md` and `prosecutors/evidence.md`. The same diff of `src src-tauri extension factory/dashboard scripts tests docs/wiki/factory/design.md docs/wiki/factory/393-factory-analytics-tooling.md` is empty.
6. **Blast radius:** every later factory job: its `context.md` gets a `## Wiki pages` list, enrich fails a pack without it, and every trial can now block on a wiki page. Every change by hand falls under the new `AGENTS.md` rule. `/factory status <id>` can now commit wiki pages to `main` for a `done` job. The dashboard shows `## Wiki pages` as one more `##` of `context.md`, with no code change.
7. **Not tested:** no agent has run the new text yet. `/factory ask` and the wiki item of `/factory status <id>` have their first real run after merge. Evidence check 7 runs first in this job's own trial. AC15 (no contradiction with the skills) is my own reading only.

### Gate

gate skipped: no code changed. The diff is markdown in `docs/`, `.claude/skills/`, `.claude/agents/`, `AGENTS.md` and `README.md`.

Tests before and after: not run (no code changed).

### Left running

None.
