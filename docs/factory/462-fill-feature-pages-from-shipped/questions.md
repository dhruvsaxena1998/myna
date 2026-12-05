## Open

### Q8: What does a page do with a decision whose reason no source records?

**Blocking:** no — it decides where one line sits on a page, and moving it later is a small docs edit.

**Taken for the build:** (a) Leave it out of `### Decisions`, and state the behaviour it led to as a "works today" line.

The page format asks each decision for a `Why:` sentence, and Q4 limits where it may come from. Some app decisions shipped as plain commits with no reason written anywhere.

- (a) Leave it out of `### Decisions`, and state the behaviour it led to as a "works today" line.
- (b) List it under `### Decisions` with `Why: not recorded.`

Recommendation: (a). It keeps every `Why:` backed by a source, and the behaviour still shows on the page.

### Q9: What does the tracking line say when a feature has no milestone at all?

**Blocking:** no — wording of one line in a lead, and a later change is one line.

**Taken for the build:** (a) Keep the line as it is: "no milestone yet; see the milestones".

Q5 replaces "no milestone yet" with the feature's milestone and its related ones. Some features (for example 02, 08, 15) may have neither.

- (a) Keep the line as it is: "no milestone yet; see the milestones".
- (b) Link the feature's issue in its place, when it has one.

Recommendation: (a). The line stays true, and Q3 already has a not-shipped page link its issue under `## How it works today`.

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

### Q10: Is the not-shipped line a list item?

**Answer:** No. It is one plain line, as `None yet.` is, so it may link a milestone, and AC13 does not apply to it. (enrich)

The page format's source rule (AC7) accepts a pack file, a PR, an ADR, an issue or a commit at the end of each list item, and a milestone is none of those. Q3 has a not-shipped page link its milestone, and features such as 06, 13 and 15 may have no issue at all. As a list item, that line would break AC7 and the trial's wiki check; as a plain line, like `None yet.` and the not-filled marker before it, it does not. AC14 and `design.md`, *Not shipped*, now say so.

### Q11: What is the text of a milestone link?

**Answer:** `milestone “<title>”`, the form the pages already use (for example `[milestone “01 · App shell”](…/milestone/1)`). (enrich)

AC21 asked for link text equal to the milestone's title, but the design keeps the links already on pages 01, 03, 04, 05, 07, 10, 14, 16 and 18, whose text is `milestone “<title>”`. AC21 and `design.md`, *The tracking line*, now ask for that one form on every page.
