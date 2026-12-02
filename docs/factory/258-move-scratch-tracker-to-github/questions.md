# Questions: #258

## Open

## Answered

### Q1: The job's own issue
Create the job's GitHub issue before the migration table is approved? Its body only restates the request.
Answer: yes, create it now. (user)

### Q2: How much text goes public
The repo is public and most of `.scratch/` was never pushed. How much of each file goes into its issue body?
Answer: the full text, leak-checked: local paths, keys and anything the trial flags are removed. Every body is shown in the migration table for approval. (user)

### Q3: What "close the ones already done" means
Answer: open GitHub issues whose work is already done get closed. Scratch items that are done and have no GitHub issue get created, then closed. Done-ness must be researched (code, merged PRs, git history), not taken from a file's `Status:` line: don't close what isn't done, and don't leave open what is. (user)

### Q4: What happens locally afterwards
Answer: a docs change makes GitHub the tracker in the docs. No "moved to" pointers in the scratch files: they are removed once the migration is done. (user)

### Q5: Milestones
Answer: a folder with tickets gets its own milestone, or joins its GitHub twin's milestone. A folder that is a single `map.md` idea becomes one issue in the story milestone it belongs to, or in `Ideas` when none fits. (user)

### Q6: What happens to specs, maps, research and working notes
Answer: a spec or map becomes the milestone's parent issue body. Research notes move into the repo (see Q9, Q10). Walks, outlines and handoffs are dropped as finished working notes, each listed in the migration table. (user)

### Q7: Duplicates
When a scratch file has a GitHub twin and the texts differ, which wins?
Answer: GitHub keeps its body. Anything newer in the scratch file (status, comments, decisions) goes in as one comment on the issue. (user)

### Q8: `.scratch/myna/` and `.scratch/local-ai/` (already committed)
Answer: move them into a wiki so the product docs and decisions aren't lost. The ADRs already live in `docs/adr/` and stay there. (user)

### Q9: Research notes
Answer: into the same wiki as the product docs, so everything that leaves `.scratch/` lands in one place. (user)

### Q10: What "wiki" means
Answer: a committed wiki **directory** in the repo, not the GitHub wiki, so any agent can read the product, its decisions and its status. Location: `docs/wiki/` (foreman's pick next to `docs/adr/`; the user can rename it at approval). (user)
