## Open

## Answered

Decided before this job, in #395: the handoff holds only what the pack doesn't (decisions made in chat, the owner's preferences, work half done); it lives in `.scratch/factory/<id>/handoff.md`, local and never committed; the receiving session deletes it after its first `state.md` change; the foreman asks the owner to run `/clear` then `/factory <id>` and never restarts a session itself.

### Q1: What triggers a handoff?

The foreman can't read its own token count, so "when the context is large" needs checkable signals.

Answer: At the next boundary, hand off when any of these holds: this session already ran an interview or a trial round for the job, it ran two or more stages, or its earlier context was auto-compacted (summarised). (user)

Superseded by Q7: there is no trigger. Every boundary refreshes the handoff.

### Q2: Do long waits count as a boundary?

Answer: Yes. When the job stops on any `waiting:` value and the Q1 trigger holds, the foreman writes the handoff before it stops, so a later `/factory <id>` starts from a fresh session. (user)

Stands in part (Q7): a stop on a `waiting` value is a boundary. The Q1 trigger and the fresh-session wording are superseded.

### Q3: Does the board show a pending handoff?

Answer: Yes: a new `waiting: handoff` value, so the job sits in Needs you until the fresh session picks it up. `format.md` gains the value. (user)

Superseded by Q7: withdrawn. No `waiting: handoff` value is added.

### Q4: Can the owner decline a handoff?

Answer: Yes. If the owner says to continue, the foreman deletes the handoff and carries on in the same session, and asks again at the next boundary where the trigger holds. (user)

Superseded by Q7: nothing waits on a handoff, so there is nothing to decline.

### Q5: The user answers a wait in the same session after a handoff was written

Q2 has the foreman write the handoff before it stops on a wait such as `waiting: questions`, and ask for `/clear`. The skill also says free text in the chat counts as answers. If the user answers in the same session without `/clear`, the handoff is still on disk and the session is still the large one. Options:

- (a) Treat it as declining (Q4): the foreman deletes the handoff, carries on in this session, and asks again at the next boundary where the trigger holds.
- (b) The foreman records the answer in the pack, then asks again for `/clear` and `/factory <id>` and does nothing else in this session.

Recommendation (spec): (a). It matches Q4 and never ignores an answer. The spec's Behaviour 4 and AC6 cover only the stop itself until this is answered.

Answer: Record the answer and continue in this session. `/clear` is not a dependency of a handoff: the owner may skip it, for example when the context window isn't full yet. The handoff is an offer, so the foreman never stops work only to wait for `/clear`; continuing counts as declining (Q4), and the handoff is deleted with the session's next `state.md` change. (user)

Superseded by Q7. What stands: an answer given in the same session is recorded and work continues. The delete after the next `state.md` change is superseded by Q11.

### Q6: A deleted handoff can come back from another worktree

`scripts/worktree-setup.sh` copies `.scratch/` into every new worktree, and the `pre-remove` hook in `.config/wt.toml` copies newer `.scratch/` files back to the main checkout. If another job's worktree is created while this job's handoff exists, that worktree holds a copy; removing it later puts the handoff back after the receiving session deleted it, and the next `/factory <id>` would read stale instructions. Options:

- (a) Exclude `factory/*/handoff.md` from both copies (one line each in `scripts/worktree-setup.sh` and `.config/wt.toml`). This widens the job beyond the two skill files.
- (b) Accept the risk in this job and file a follow-up issue.
- (c) Give the handoff a `written` time and have `/factory <id>` delete, unread, a handoff older than `state.md` `stage_since`.

Recommendation (spec): (a). It removes the cause and adds no new rule for the foreman to follow. The spec's AC15 (only two skill files change) would then also allow those two files.

Answer: (a). Exclude `factory/*/handoff.md` from both copies, in `scripts/worktree-setup.sh` and `.config/wt.toml`. AC15 allows those two files. (user)

### Q8: Who deletes the handoff when the user skips `/clear`?

The spec had only the receiving session delete it, and an explicit "continue" delete it at once.

Answer: One rule, from Q5: the foreman deletes the handoff right after the first write to the job's `state.md` that follows the handoff being written, whether the session is a fresh one or the one that wrote it. Continuing in the same session needs no separate decline step. Behaviour 4, 6 and 8, and AC6, AC7, AC8, AC11 and AC14 now say so. (enrich)

Superseded by Q7 and Q11: the handoff is deleted when the job ends, not after the first `state.md` write.

### Q9: How are the Q6 excludes specified and checked?

Answer: Behaviour 13 and two new criteria: AC16 (`scripts/worktree-setup.sh` copies `state.md` and not `handoff.md`) and AC17 (the `pre-remove` command in `.config/wt.toml` does the same on the way back, keeping `--update` and `--exclude node_modules`). AC15 allows those two files. (enrich)

Stands. In the rewritten spec these are Behaviour 13, AC17 and AC18, and AC19 allows the two files.

### Q10: Do the two worktree files change the expected risk?

Answer: No, still low. `.claude/skills/trial/risk.md` names `scripts/release.sh` under *Permissions & signing*, not these files, and what they copy is factory state under `.scratch/`, not user data. *Expected risk* now says so. (enrich)

Stands for the two worktree files. Q13 checks the tier again for the rewritten design.

### Q7: Does the foreman still stop at a bare stage change?

Q3 gave the job a `waiting: handoff` value "so the job sits in Needs you until the fresh session picks it up", and the spec's Behaviour 3 has the foreman stop at a stage change when the trigger holds. Q5 then said the handoff is an offer and "the foreman never stops work only to wait for `/clear`". A stop at a stage change with no other wait is exactly that. In a session that ran the interview, the trigger holds at every later stage change, so Behaviour 3 would stop the job at each one. Options:

- (a) No handoff at a bare stage change. The foreman writes and offers one only when the job stops on a real wait (`questions`, `verify`, `spec-change`, `approve`, …). `waiting: handoff` is not added, so Q3 is withdrawn. Behaviour 3 and 9, AC5, AC12 and AC13 go.
- (b) Write the handoff at a stage change, say so in one line, and keep working. `waiting` stays `null` and `waiting: handoff` is not added. The handoff is deleted by this session's next `state.md` write, a few minutes into the next stage, so the offer is short-lived.
- (c) Keep the stop as Q3 and Behaviour 3 have it: `waiting: handoff`, and the user types "continue" to skip. This is the one stop made only for the handoff, and it recurs at every stage change once the trigger holds.

Recommendation (enrich): (a). It follows Q5 to the letter, a job still gets a handoff at every point where the user is away and may come back in a new session, and it adds no `waiting` value. (b) writes a file that is gone almost at once. (c) is what Q5 reads as ruling out.

Answer: None of (a)-(c). The user's model: a handoff never makes anything wait. The foreman cannot run `/clear`, and a handoff that competes with Claude Code's auto-compact gives two ways of shrinking the context. Chosen design, "compact-safe" (user, after the foreman laid out three approaches):

- Nothing waits on a handoff: no `waiting: handoff`, no stop, no request to run `/clear`. Auto-compact stays the only way the context shrinks.
- At every stage boundary, and before stopping on any `waiting:` value, the foreman writes or refreshes `.scratch/factory/<id>/handoff.md` with only what the pack and `state.md` don't hold: decisions and preferences from chat, work half done. Local, never committed.
- A Claude Code `SessionStart` hook that fires after a compaction and after `/clear` tells the session to re-read the job's `state.md`, pack and `handoff.md` before acting. `/factory <id>` in a fresh session reads them too.
- Rejected: auto-restarting the foreman in a new Rex pane (more machinery, deferred in #400), and dropping the handoff.

This supersedes Q1 (no trigger needed: the handoff is refreshed at every boundary), Q3 (withdrawn), Q4 and Q5 (nothing to decline), and the issue's criteria about asking for `/clear` and deleting the handoff after the first `state.md` change. Q2 and Q6 stand. (user)

### Q11: When is the handoff deleted?

Q7 supersedes the delete after the first `state.md` change and names no other time.

Answer: When the job ends: in the step that sets `stage: done` or `stage: abandoned`. Until then it is only replaced at each boundary, so it is on disk whenever a compaction, a `/clear` or a new session needs it. A handoff left behind by a crash is harmless: the hook lists only active jobs. Spec Behaviour 4, AC4. (spec, asked by the foreman to decide; the user has not ruled on it)

### Q12: How does the hook find the right job when several are active?

A `SessionStart` hook is told the session id and how the session started, not which factory job the session was running.

Answer: It doesn't pick. It lists every active job (stage `spec`, `enrich`, `build`, `review` or `pr`), one line each with the paths to its `state.md`, pack and handoff, and tells the session to read the files of the job it is foreman of. After a compaction the summary says which job that is; after `/clear` the session is no job's foreman until `/factory <id>`, which reads the files itself. Recording a session id per job was rejected: it is the `sessions` field that #400 gives to another ticket. Spec Behaviour 7 and 8, AC11-AC13. (spec, asked by the foreman to decide; the user has not ruled on it)

### Q13: Do Q8-Q10 and the hook facts still hold after the rewrite?

Answer: Q8 is superseded by Q7 and Q11; Q9 and Q10 stand (notes under each, and under Q1-Q5). The hook facts in `context.md` were checked against Claude Code's hooks reference (https://code.claude.com/docs/en/hooks, 2026-12-03) and hold: `SessionStart` has the matchers `startup`, `resume`, `clear`, `compact` and `fork`; `compact|clear` is read as a list of exact strings; only `command` and `mcp_tool` hooks run on it; plain-text stdout on exit 0 is added to the session's context as a system reminder; the cap is 10,000 characters; `${CLAUDE_PROJECT_DIR}` is a placeholder and an environment variable; a non-zero exit doesn't block. The tier stays low: `.claude/settings.json` and `.claude/hooks/` are in no row of `risk.md`, and the `permissions` block doesn't change. (enrich)

### Q14: What does the script do with a `state.md` value it can't trust or parse?

The spec kept the title out of the hook's output because it is the issue's text, but printed the slug, which is made from the title, and read values without saying how comments or quotes are handled.

Answer: A value is read without a trailing ` # …` comment or surrounding quotes. A job is listed only when its `id`, `slug` and `waiting` are letters, digits, `-` and `_`, and its `worktree` starts with `/`; any other job is left out and the script still exits 0. Spec Behaviour 7, AC20, AC21. AC12 now tests for `; handoff` and not the bare word, and the AC17 check is tied to the script's copy step. (enrich)

### Q15: Tighten the hook's listing rule after trial 1 (C1, C2)?

Trial 1 found two guilty security charges: a `worktree` value that only starts with `/` (C1), and a folder name never compared to `id` (C2), each let free text from `.scratch/factory/` reach every session's context. Both fixes change Behaviour 7, which enrich set in Q14.

Answer: Apply both. List a job only when its `worktree` is a path from `git worktree list --porcelain`, and its folder is named exactly its `id`. Each fix gets a test (AC22, AC23). (user)

