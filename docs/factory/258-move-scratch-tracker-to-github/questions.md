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

### Q11: What "publish nothing until approval" covers
Answer: no GitHub issue writes (create, close, comment, edit, milestones) before the migration table is approved. The job branch is committed and pushed after every step as usual; that includes migration.md and docs/wiki/. (user)

### Q12: Handoffs inside `.scratch/myna/`
Q6 drops handoffs; Q8 moves all of `.scratch/myna/` to the wiki. Which holds for `.scratch/myna/handoffs/`?
Answer: drop. Q6 names handoffs, and these four files are the only handoff notes in `.scratch/`, so Q6 can mean nothing else; Q8's reason is product docs and decisions, which they are not. They are tracked, so git history keeps them, and the rows are under *Calls for the owner*. (enrich)

### Q13: Folders with tickets but no spec or map
`architecture`, `meeting-playback`, `qol` and `speaker-editing` have tickets and neither file. What is the milestone's parent issue?
Answer: none. The milestone is created (Q5) with no parent issue and no `Part of` line; no parent text is invented. A folder that is a single `spec.md` is treated like a single `map.md`. (enrich)

### Q14: `Status:` values that are not triage roles
Answer: `open`, `claimed`, `draft` and `resolved` give no triage label, as on the existing wayfinder issues (#108, #109); the value goes in the row's notes. `needs-triage`, `ready-for-agent` and `ready-for-human` map to their labels. (enrich)

### Q15: Twin whose work is done
The spec had both a `close` action for *Files* rows and "a `merge` row also gets a row in *GitHub closes*".
Answer: a scratch file with a twin is always `merge`; `close` exists only in *GitHub closes*, with row ids `C<issue number>`. (enrich)

### Q16: References to issues that don't exist yet
Answer: a `{{R…}}` placeholder may only name a row created earlier in apply's order; a forward or circular reference is written as the target's title. Apply never edits an issue, its own included (AC35). (enrich)

### Q17: Files git tracks, and files edited after the table was built
Answer: apply deletes only files git doesn't track in a checkout; the PR moves or removes the tracked ones. It skips and reports a file whose hash differs from `migration/sources.sha256`. An un-rebased older worktree copies its tracked `.scratch/myna/` and `.scratch/local-ai/` back when removed (worktrunk reads the hook from that worktree, so changing the hook doesn't reach it); re-running apply clears them. (enrich)

### Q18: Other gaps closed from the code and GitHub
Answer: `gh issue list` needs `--limit` (default 30; 32 issues are open); `.DS_Store` files are outside the job; AC12, AC19, AC22, AC24, AC27, AC36 and AC37 reworded so each is checkable from an artefact or a command; apply checks the repo and snapshots issues to `.scratch/factory/258/before.json` first. (enrich)

### Q19: Leaks on a pushed branch
Q11 lets the branch push before approval, and the repo is public.
Answer: the builder runs `leak-check.sh` before each commit that adds public text and commits only on exit 0, so Q2's "leak-checked" holds for what is pushed too. It can't catch people's names or text copied from real meetings; those rows are flagged for the owner. (enrich)

### Q20: Status in the wiki (trial 1, C-arch-1)
The wiki keeps old `Status:` lines that contradict GitHub and each other.
Answer: replace each `Status:` line in `docs/wiki/` with a link to its GitHub milestone or issue, and drop the stories index's "All stories are draft" and frozen "Next up" lines. GitHub is the one source of status. This narrows the out-of-scope rule on rewriting moved pages. (user)

### Q21: Twin parents outside their milestones (trial 1, C-arch-3)
Answer: apply may set the milestone on the twin parents #250, #251 and #252 (one milestone edit each, recorded in `before.json` first). It is the only edit to an existing issue it makes. A folder's map that sits beside a parent spec (R038 Echo bleed, R084 Markdown, R129 MCP) becomes a closed child issue in the milestone, `Part of` its parent, not a second parent. (user)

### Q22: Worktrees cut before the migration (trial 1, C-compat-1 remark; confirms Q17)
Answer: accepted. Removing or pruning a worktree cut before the merge copies its `.scratch/` back; re-running `apply.sh --apply` clears it with no GitHub write. AGENTS.md's worktree section says so in one line. (user)

### Q23: Precedents from trial 1
Answer: add P1 (one-shot scripts writing to an external system lock and re-check live state before writing or deleting) and P2 (no bare `#NNN` meaning another repo's issue in text published to GitHub) to `.claude/skills/trial/precedents.md`. (user)

### Q24: Stale lock after a crash (trial 3, C-r3-1)
Answer: no automatic takeover. When the lock's pid is dead, apply exits 2 with "delete <lock> and re-run"; after a crash the owner deletes the lock folder by hand. (user)

### Q25: Twin check after a crashed first run (trial 3, C-r3-2)
Answer: take the fix: skip the `nothing newer` twin check only after a complete apply (`creates.every(r => num[r.Row])`). (user)

### Q26: Rounds exhausted
Answer: the two one-line fixes land as an owner-approved fourth build round, followed by a short check: Evidence re-runs the two experiments and the self-test; then the job moves to the owner's approval of the migration table. (user)

### Q27: Approve the migration table
Answer: approved as is (built 2026-12-02; trial 4 clean). Apply runs now. (user)

### Q28: Keep rows
Answer: after apply succeeds, delete the prototype and screenshot folders: dictation-sounds/, learn-from-dictations/prototype/, settings-prototype/, shots/, story-18/, unslop-ui/shots/, unslop-ui/story/ (rows R033, R057, R196, R202, R215, R232, R234), in the main checkout and every worktree. Every fixture and probe (R034, R039, R172), meeting-settings-ux/ (R094) and unslop-ui/settings-v2/ (R222) stay. (user)
