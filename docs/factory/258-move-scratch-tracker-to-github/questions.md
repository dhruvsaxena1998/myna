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
