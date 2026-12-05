## Open

## Answered

### Q1: What does a statement link when the work shipped only as a commit?

**Answer:** The GitHub commit URL. This job also adds "a commit" to the list of sources in `docs/wiki/README.md`, *Page format*. (user)

Only 27 of the 433 commits on `main` name a PR: most app work was pushed straight to `main`. The page format allowed a pack, PR, ADR or issue as a source, not a commit. The other options were to link only the issue or milestone and drop statements with neither, or to link commits without changing the format, which would leave the pages breaking their own format.

### Q2: Does the builder check each statement against the code on `main`?

**Answer:** Yes. Each "works today" line is confirmed in the current code on `main`, and still links the commit, PR or pack that shipped it. (user)

A later commit may have changed or removed what an earlier one shipped. Writing from the sources alone would be cheaper, but could state things that no longer hold.

### Q3: What does a page say when its feature has not shipped, or only partly?

**Answer:** The marker is replaced on every page. A page with nothing shipped says so in one line linking its milestone or issue, and its `### Requirements` and `### Decisions` hold `None yet.` A plan item that never shipped stays only in *Plan (history)*. (user)

The other option was to keep the not-filled marker on pages with nothing shipped. That would leave the marker saying that a job will fill the page, after the job has run.

### Q4: Where may a decision's why and why not come from?

**Answer:** Besides packs, PRs, ADRs and issues: the wiki notes (`docs/wiki/local-ai/`, `docs/wiki/research/`), commit messages, and the page's own *Plan (history)*. (user)

The answered questions behind several app decisions live in `docs/wiki/local-ai/issues/` and the research notes. Commit messages often state the reason for an ad-hoc change. A decision that shipped as planned has its reason in the plan.

### Q5: Update the tracking line in each page's lead?

**Answer:** Yes. Replace "no milestone yet" with a link to the feature's milestone, and to its related milestones where they exist (for example, 05 also links *Meeting playback* and *Save meetings as Markdown*). (user)

Most features now have a milestone on GitHub. The other option was to change only *How it works today*.

### Q6: One PR, or several batches?

**Answer:** One job, one PR. (user)

The change is docs only and low risk, so one trial reviews all 18 pages. Splitting into child jobs of about six pages each would give smaller reviews at the cost of three trials and three PRs.

### Q7: How deep does a page go?

**Answer:** User-visible behaviour: one line per thing a user can see or do, with the requirements and decisions behind them. Code internals only when a decision is about them. (user)

The details stay behind the links. The other option was every fix and change, internals included, which reads like a changelog.
