---
tier: low
blocking: []
charges:
  C1: acquitted
  C2: acquitted
  C3: acquitted
---

## Verdict

Tier low. No blocking charges.

C1, C2 and C3 (all `quality`, from architecture) were acquitted. Security and Evidence filed no charges. verify.md: 47/47 proved.

## Tier

Low. No row of `risk.md` matched: the diff changes only markdown (wiki pages, `AGENTS.md`, `README.md`, ADR 0004, the factory skill and format, three factory agent files, two trial prosecutor files, the pack). Low is "everything else: docs". Panel: architecture, security, evidence. No ui or ux: no `src/routes/`, `.svelte` or `extension/` change. Precedent in scope: P4 (paths `**`).

## Testimony

### Author witness (build.md Round 1)


1. **Architecture:** only markdown changed. Agents read it: the foreman reads `.claude/skills/factory/SKILL.md` and `format.md`; `factory-spec`, `factory-enrich` and `factory-builder` read their agent files; Evidence and architecture read their prosecutor files in `/trial`. Before, no file named a job's wiki pages. After, `factory-spec` writes `## Wiki pages` in `context.md`, `factory-enrich` checks the paths (check 8), `factory-builder` updates the pages, Evidence check 7 charges a missing or wrong page as `correctness`, and `/factory status <id>` item 3 checks the pages of a `pr` or `done` job against its pack. `/factory ask <query>` is a new entry point that reads `docs/wiki/README.md`, the pages and their links, and writes nothing. No state moves: the wiki lives in `docs/wiki/`, and the local `factory/state/` files are unchanged.
2. **Why this approach:** the spec and design fixed it (Q7 to Q14). I picked only the form of a few edits. I wrote the 18 conversions with one `awk` run and did not commit it (design, *The 18 feature pages*). I put *Ask* after *Changing a `verify.md` row*, as the design says "after *Status of one job* and its sub-sections". I listed Evidence's six charge cases as sub-bullets, not one long sentence, so an agent can tick them off.
3. **Assumptions:** that #442 is not on `main` yet: `git rebase origin/main` was a no-op, so `trial.md` leaves out the standards prosecutor, and the wiki item is numbered 3 here. If #442 merges first, the PR step's rebase must keep both items in *Status of one job* in the design's order. That a heading's anchor comes from its text: true for GitHub, and no link in the repo points at an anchor in the stories folder (the `grep` of *Check the conversion* found none). That the area pages match the skills at the head (AC15): I wrote them from the skill text, but a fresh reader may find a line I read wrongly.
4. **Races & failure:** none at run time: no code, no stored data, no script. An older Myna build reads none of these files. The one shared region is *Status of one job*, which #442 also edits. A rebase conflict there is a text merge (design, *Job #442 changes the same files*).
5. **Proof:** all readings. *Check the conversion* in `design.md` prints `ok` for each of the 18 files. `git diff --numstat $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/factory/format.md` prints `11 0 .claude/skills/factory/format.md`. The `NOT LINKED` loop in `design.md` prints nothing. Each of the six area pages has `## How it works today`, `### Requirements` and `### Decisions` and no `## Plan (history)`; every list item there ends in `)`; every relative link resolves (a loop over `]\(` targets printed no `BROKEN`). `git diff --name-only $(git merge-base origin/main HEAD)..HEAD -- .claude/skills/trial` prints only `prosecutors/architecture.md` and `prosecutors/evidence.md`. The same diff of `src src-tauri extension factory/dashboard scripts tests docs/wiki/factory/design.md docs/wiki/factory/393-factory-analytics-tooling.md` is empty.
6. **Blast radius:** every later factory job: its `context.md` gets a `## Wiki pages` list, enrich fails a pack without it, and every trial can now block on a wiki page. Every change by hand falls under the new `AGENTS.md` rule. `/factory status <id>` can now commit wiki pages to `main` for a `done` job. The dashboard shows `## Wiki pages` as one more `##` of `context.md`, with no code change.
7. **Not tested:** no agent has run the new text yet. `/factory ask` and the wiki item of `/factory status <id>` have their first real run after merge. Evidence check 7 runs first in this job's own trial. AC15 (no contradiction with the skills) is my own reading only.


### Fresh witness

1. **Architecture.** Markdown only; no code, IPC or stored data. `docs/wiki/README.md` gains `## Page format` (feature and area pages share `## How it works today` with `### Requirements` and `### Decisions`; feature pages end with `## Plan (history)`). The 18 story pages hold a not-filled marker with the old body under `## Plan (history)`. Six area pages in `docs/wiki/factory/`. Rule in `AGENTS.md` *Shipping*; `format.md` defines `context.md` `## Wiki pages`; factory-spec writes it, factory-enrich check 8 validates it, factory-builder updates the pages, `evidence.md` check 7 files `class: correctness` charges (blocking under unchanged step 7), `architecture.md` told not to charge the wiki rule. New `/factory ask` (read only, `Sources:` list) and status item 3 (stage `done` or `pr`; `done` commits to `main`).
2. **Why.** A new prosecutor or class was rejected because #442 edits the roster (AC26). README blocking out of scope. Backfill deferred; its issue not created (publishing needs an apply step). Story paths kept. No all-jobs sweep. `ask` doesn't write.
3. **Assumptions.** (a) The `## Wiki pages` list is right; a drifted page outside it passes. (b) Check 7's "no list" path is a judgement; a false `correctness` charge blocks, even auto-merged low. (d) `git log -1 --format=%cs` dates in `ask` change on squash or rebase; worded as report-only. (e) `status <id>` leaves a later job's statements alone if their pack merged later; the foreman must get the order right. (f) The marker names a backfill job with no issue; if it never ships, pages stay marker-only.
4. **Races and failure.** `/factory status <id>` on a `done` job pushes to `main`; nothing says what to do on a rejected push or a partial run. #442 overlap in trial and SKILL.md files; AC44 pins the item order. `ask` writes nothing. No app data change; `format.md` numstat `11 0`; pre-#443 packs have fallbacks; dashboard rendering of the new section not verified.
5. **Proof.** format.md numstat `11 0` (ran). Conversion loop `ok` x18 (ran). Trial diff only `evidence.md`, `architecture.md` (ran). No change under src, src-tauri, extension, factory/dashboard, scripts, tests. Link check: no broken links apart from template placeholders (ran). Behaviour (`/factory ask`, a trial on a diff missing its page) not run.
6. **Blast radius.** Every reader of `AGENTS.md`, the factory skill, the three agents, `evidence.md`; every future trial and job. Inbound story links still resolve; anchors into moved sections gained a `#` level (anchor check not run). The foreman can commit wiki files to `main` for a `done` job. README line for `docs/wiki/` changed.
7. **Not tested.** Check 7, `ask`, status item 3 never run on a real job. Area pages' accuracy sampled only (`trial.md` read, the other five not in full; AC15). Anchors, dashboard rendering, the #442 rebase, strict parsing of `context.md` by dashboard scripts: don't know. Decisions' reasons not checked against each `questions.md`.

## Leads

- Q1 Architecture: agree.
- Q2 Why: agree.
- Q3 Assumptions: **L1** the fresh witness names risks the author doesn't: a false `correctness` charge from check 7's judgement blocks an auto-merged job (b); the marker names a backfill job with no issue (f). **L2** (e) status item 3 depends on the foreman ordering packs correctly.
- Q4 Races: **L3** `/factory status <id>` on a `done` job pushes to `main` with no rule for a rejected push or a partial run; the author says "none at run time".
- Q5 Proof: agree.
- Q6 Blast radius: **L4** anchors into moved story sections may break; the author says no link points at an anchor in the stories folder.
- Q7 Not tested: **L5** area pages' accuracy (AC15) is read by neither witness in full. **L6** `/factory ask` and status item 3 have had no real run. **L7** dashboard rendering and parsing of the new `context.md` section not checked.

## Charges

### Security

No charges.

- Untrusted input reaching commands, paths or HTML: `/factory ask` (SKILL.md:51-63) is read only, follows links only into `docs/factory/`, `docs/adr/` and `GLOSSARY.md`, runs only `git log -1 --format=%cs -- <file>`, fetches no URL. Status item 3 (SKILL.md:38-42) writes only wiki pages in the repo, steered by the job's own pack. The push of wiki fixes to `main` for a `done` job reuses the existing pack-push path.
- Prompt injection: scope bounded to repo wiki pages and packs; nothing tells an agent to run text it reads or follow external links.
- Secrets or private data: added lines grepped for `/Users/`, emails, `ghp_`, `sk-`, `password`, `secret`, `api key`; `token` hits are usage and cost prose only.

### Architecture

### C1: format.md's pack file table still describes `context.md` without `## Wiki pages`
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/format.md:28 (the new section is at :86-95)
- evidence: line 28 says `context.md` holds "ADRs, GLOSSARY.md terms and code areas ... then `## Glossary`". The change added `## Wiki pages` above `## Glossary` and updated the factory-spec agent file and the `### context.md` section, but missed this row. The dashboard folding table (about line 250) has no `context.md` row either, so L7 stays unproven.
- experiment: none (`grep -n "Wiki pages" .claude/skills/factory/format.md` shows only the :90 section)

### C2: status item 3 judges a page more strictly than Evidence check 7, and has no way to tell which job merged later
- prosecutor: architecture
- class: quality
- where: .claude/skills/factory/SKILL.md:38-42 against .claude/skills/trial/prosecutors/evidence.md, check 7
- evidence: Check 7 charges a page only when it is not changed, makes a wrong claim, has a broken link, has the wrong format, or doesn't say what its entry says. Status item 3 also requires that the page "states each thing the job shipped and each decision of the job that belongs to the page's subject" and links the pack, with no bound on "belongs to the page's subject". A page can pass the trial and then be rewritten by `/factory status <id>`; at stage `pr` that rewrite lands on the job branch after the trial, unreviewed. Item 3's "leave a statement alone when it links the pack of a job that merged after this one" gives no way to find merge order. Check 7's "a statement the spec or the code in the diff contradicts" is a judgement with no threshold, and the correctness class makes it blocking (L1, L2).
- experiment: none

### C3: the trial area page cites the wrong step for "a prosecutor never fixes a charge"
- prosecutor: architecture
- class: quality
- where: docs/wiki/factory/trial.md:23
- evidence: the link says "trial skill, step 8"; step 8 of `.claude/skills/trial/SKILL.md` is *Retrial*, to be confirmed as the section that says this (L5).
- experiment: read `.claude/skills/trial/SKILL.md` step 8 and check that it says the author fixes charges and a prosecutor does not.

Leads covered: L1 and L2 by C2; L5 by C3 (stages, trial, usage and part of dashboard read; overview and pack not read in full); L7 touched by C1. L3, L4, L6 not covered by architecture.

### Evidence, phase two

Read-only commands only; nothing left running.

- **C3 experiment:** `.claude/skills/trial/SKILL.md:88-90` (`## 8. Retrial`): "The author fixes the blocking charges. A prosecutor never fixes anything: fixing would make it defend its own fix." `docs/wiki/factory/trial.md:23`: "A prosecutor never fixes a charge. The builder does. ([trial skill, step 8](…))". The link resolves and step 8 backs the claim; in factory mode the author is the builder.
- **C1:** `grep -n "Wiki pages" format.md` hits lines 90 and 99 only; line 28 still reads "…then `## Glossary`". `git diff --numstat` prints `11 0`. Editing line 28 is one deleted and one added line (`12 1`), which breaks AC18 (deleted = 0) and format.md's add-only rule. Lines 90-99 carry the addition ("From #443 on, … above `## Glossary`"). A fix would need `spec-change: yes`.
- **L7:** `factory/dashboard/pack.mjs:219` matches `context.md` by file name only; no hit in `pack.mjs`, `server.mjs` or `src/` parses its section names or order. `src/lib/list.ts:74` and `list.test.mjs:107` use `context.md#glossary`, resolved from heading text, so a section above `## Glossary` doesn't change it. format.md's folding table renders `## Wiki pages` as one more open section. Tab blurb (`pack.mjs:232`) doesn't mention wiki pages: cosmetic. Dashboard not rendered; fixture `fixtures/pack/context.md` has no `## Wiki pages`.
- **L3:** new item 4 *Record* says "Commit and push the pack, and the wiki fixes in the same commit … straight to `main` once the job is `done`". The text at the merge-base said the same for the pack, with no rejected-push rule either. Pre-existing gap, widened only by the wiki edits riding in that commit. No charge filed.
- **L5:** `overview.md` and `pack.md` read in full against the skill, `config.md` and `format.md`; links in `overview.md`, `pack.md`, `trial.md` all resolve; no contradiction found. #423 Q3's note that old packs "may render badly on the board" is left out: incomplete, not wrong. Entries citing #383 and #404 not opened.
- **New charges:** none.

Leads: L1, L2 → C2. L3 → no charge, pre-existing (above). L4 → no charge: phase zero checked anchors into the stories folder (verify.md AC9), none missing. L5 → C3; rest read, no contradiction. L6 → no charge: `/factory ask` and status item 3 can first run after merge; the builder and both witnesses say so. L7 → no charge: no dashboard code parses `context.md` sections.

## Rebuttal

By the fresh witness (factory mode: build.md holds no rebuttals).

**C1:** Partial. Fixing line 28 would delete a line: `git diff --numstat` would be `12 1`, against spec AC18 ("its second number, the count of deleted lines, is `0`") and *Must never happen* ("A field, section or line format of `format.md` is renamed, removed or given a new meaning. Criterion: AC18"). `format.md:90-99` already says "`context.md` has a `## Wiki pages` section above `## Glossary`" (AC17 met). No evidence that line 28 is not stale; a fix needs `spec-change: yes`.

**C2:** Partial. The strictness is AC39 ("states each thing the job shipped and each decision of the job that belongs to the page's subject; and each of those statements links the pack… the foreman fixes a page that lacks one of these or says something different") and Q14. The bound on "belongs to the page's subject" was added in Q20; `SKILL.md:41`: "Add no statement, decision or pack link to an index (a `README.md`), or to a page whose entry says the job changed only its structure." Item 3 runs only at `done` or `pr` (`SKILL.md:38`); AC41 puts a `pr` fix on the job branch. No evidence that a `pr`-stage fix is reviewed again. On merge order, `SKILL.md:42` says "merged after this one" and names no method: no rebuttal.

**C3:** `.claude/skills/trial/SKILL.md:88-90` ("The author fixes the blocking charges. A prosecutor never fixes anything") backs `docs/wiki/factory/trial.md:23`; the link resolves (link check, no broken target).

## Ruling

By the judge agent (opus), verbatim.

C1: acquitted
- why: P4 applies. The fix would rewrite `format.md:28`, which makes `git diff --numstat` show `12 1` and breaks AC18 ("count of deleted lines is `0`", spec.md:83) and the spec's *Must never happen* rule (spec.md:41). `format.md:90-99` already adds `## Wiki pages` above `## Glossary` (AC17). Line 28 stays true as written: it lists the older content and then `## Glossary`. The charge shows no case the user didn't foresee.
- next: none

C2: acquitted
- why: P4 applies. Each part of the charge is something an acceptance criterion pins word for word. The strictness check is AC39 (spec.md:124, copied into SKILL.md:40). The limit on what belongs to the page's subject is SKILL.md:41 (Q20, AC39). The rule to leave alone a statement that links a later-merged job is AC40 (spec.md:125, SKILL.md:42). A fix at stage `pr` going on the job branch is AC41 (spec.md:126). The charge's evidence is a reading of these lines with no concrete input → wrong output. The claim that the foreman has "no way to tell" merge order is an argument, not a shown failure.
- next: none

C3: acquitted
- why: `.claude/skills/trial/SKILL.md:88-90` (`## 8. Retrial`) says "The author fixes the blocking charges. A prosecutor never fixes anything", which backs `docs/wiki/factory/trial.md:23`. The link is correct.
- next: none

Remarks:
- C2 is acquitted, but SKILL.md:42 (AC40) doesn't say how the foreman finds which job merged later, for example the `done` line in `events.md` or `gh pr view --json mergedAt`. Naming the method is an addition that changes no acceptance criterion. Worth a follow-up issue, not a block.
- C1: `format.md:28` and line 90 could drift further apart. This could be fixed when a later spec allows a deleted line in `format.md`.

No architecture debt filed (no charge of that class). No precedent hit updated (P4 was applied only in acquittals); none proposed.
