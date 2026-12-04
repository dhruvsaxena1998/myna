## Open

## Answered

### Q1: What is the wiki for?

**Answer:** The wiki is the knowledge base of the whole app: features, requirements, how each one works today, and the dev tooling (the factory). A page links to the factory packs, ADRs, `GLOSSARY.md` and PRs. It does not repeat or rephrase what they say, so an agent that reads a page follows the links for the details. (user)

Asked in chat before the job started. The story pages in `docs/wiki/product/stories/` show the plan from the start of the project, and no job has changed them since.

### Q2: Do jobs that change dev tooling update the wiki too?

**Answer:** Yes. A job that changes the factory or other dev tooling updates the pages in `docs/wiki/factory/`, the same way that an app job updates its feature page. (user)

Most factory jobs so far changed the factory itself, not the app.

### Q3: Fill the pages from what is already shipped?

**Answer:** Yes, one pass now over the packs in `docs/factory/`, the git history and the merged PRs, so that the pages are useful from the first day. (user)

The other option was to let the pages grow only as new jobs touch each feature. The owner chose the backfill, and accepted its token cost.

### Q4: What does `/factory ask <query>` do?

**Answer:** It answers "what", "why" and "why not" questions. It reads the wiki first, follows the links into packs, ADRs and the glossary, and gives its sources. (user)

### Q5: When does a job update the wiki, and who checks it?

**Answer:** Every job updates the wiki in the same commit as its code, as the README rule (`AGENTS.md`, *Shipping*) does now. `/trial` checks that it did. (user)

### Q6: Build this change through the factory?

**Answer:** Yes, as factory job #443. (user)

### Q7: How do the 18 story pages become the knowledge base?

**Answer:** Convert them in place. Each page keeps its path and links. A "How it works today" section goes at the top: requirements, decisions with why and why not, and links to packs, PRs and ADRs. The original plan moves under a "Plan (history)" heading at the bottom. (user)

The other option was a new `docs/wiki/features/` folder next to frozen story pages. The owner chose one page per feature, with no duplicate.

### Q8: How does a job know which wiki pages to update?

**Answer:** The spec names them. factory-spec lists the pages in `context.md`, from the issue's milestone, or from the area for a tooling job, or as "new page: <path>" when no page fits. The builder updates those pages, and the trial checks them. (user)

The other option was to let the builder pick the pages from the diff. Then the trial has no fixed list to check against.

### Q9: How serious is a missing wiki update in `/trial`?

**Answer:** Blocking. A missing or wrong wiki update is a blocking charge, as a missing README update is. (user)

Job #442 changes `/trial` at the same time, so this job rebases on it.

### Q10: Backfill in this job, or in its own job?

**Answer:** In its own job, after this one. This job ships the page format, the rules, the trial check, `/factory ask` and the factory pages. A second job, docs only, then fills the 18 feature pages in that format. (user)

Two smaller PRs are easier to review than one large PR.

### Q11: Does `/factory ask` change files?

**Answer:** No, it only reads. When it finds a gap (the wiki is missing something, or says something different from a pack), it tells the user to run `/factory status <id>` with the id of that pack, which fixes the gap. (user)

The other option was to let `ask` edit the wiki and commit to `main`. Those changes would get no review.

### Q12: Does the wiki rule cover work outside the factory?

**Answer:** Yes. The rule goes into `AGENTS.md`, *Shipping*, next to the README rule, so every change, from the factory or not, updates its wiki page in the same commit. (user)

### Q13: How are the factory's own wiki pages laid out?

**Answer:** One page per area of the factory, for example `overview.md`, `stages.md`, `trial.md`, `dashboard.md` and `usage.md`. Each page says how that part works today, and links to the packs and ADR 0004 for the reasons. `design.md` stays as history. This job writes these pages from the factory packs already shipped. (user)

The other option was one long page for the whole factory.

### Q14: Which command fixes a wiki gap that `/factory ask` finds?

**Answer:** `/factory status <id>`. It also checks that job's wiki pages against its pack and fixes them. For a done job it commits to `main`, as it does for the pack today. (user)

The other options were a sweep of all jobs in plain `/factory status` (slow, many tokens) or both. Plain `/factory status` stays a quick list.

### Q15: Does a missing README update block too?

**Answer:** No. A wiki gap is a blocking Evidence charge. The README check stays as it is (a non-blocking `quality` charge from architecture), and this job does not change it. (user)

The spec asked this because Q9 said "as a missing README update is", but today a missing README update does not block.

### Q16: Which commits does the `AGENTS.md` wiki rule cover?

**Answer:** A commit that changes what a feature or the dev tooling does, or changes a decision that a page records. A refactor, a commit with only tests, and a typo fix do not need a wiki update. (user)

### Q17: At which stages does `/factory status <id>` check the wiki?

**Answer:** Only at `pr` (it fixes the pages on the job branch) and `done` (it fixes them on `main`). At earlier stages nothing is built yet, so it skips the check. (user)
