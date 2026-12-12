# 2. Spec: interview

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *After a compaction* rules apply here.

Find what the repo already knows with [`factory-domain`](../../factory-domain/SKILL.md) (the glossary, the ADRs, the feature's page and its **Code:** line), then read the code the request touches and the issue's comments.

**A bug job** (the issue is labelled `bug`, or the request reports something broken, throwing, failing or slow) is diagnosed before the spec is written. Start the diagnosis subagent, which follows the `factory-prove` skill's `bug.md` (*Diagnosis*), with the user's symptom. Interview the user while it runs; when it returns, show its ranked hypotheses in the same message as your next questions, and ask about any the user can rule out or re-rank. The spec waits for its receipt.

**First, the goal.** Before the first question, restate the goal and the problem with the [factory-understand](../../factory-understand/SKILL.md) skill, from the issue and what you read. Show it to the user and ask them to correct it. Record the corrected version as `Q1: The goal, in my words` under `## Answered`, with `**Answer:** <the corrected restatement> (user)`. The spec review compares its own restatement with this entry (step 3). A later correction gets a new entry that supersedes it.

Then interview the user with the [factory-understand](../../factory-understand/SKILL.md) skill, grounded in what you read: use the glossary's words, name the ADRs a choice touches, and don't ask what the code or docs already answer. Say each assumption you make, and give the readings when the request allows more than one.

- Record every question and answer in `questions.md` as you go (*Every step*, *Questions*).
- **Coverage.** Before the interview ends, ask about each topic of factory-understand's `coverage.md` that applies to the job, or record in one line why it doesn't: the empty, loading, error and first-run states; a partial failure and a crash or quit partway; what happens to data an older Myna wrote (`AGENTS.md`, *Compatibility*); a second press or a second run while the first is busy. The spec review asks the same list, so a topic you skip comes back as a question one stage later.
- **Failure model:** when a guarantee the job needs is about security or data loss (audio sent to the cloud, a file lost), settle which failures the feature must survive and which may fail loudly and do nothing (a full disk, a refused write, a crash partway).
- **Assumptions.** Keep a list of each thing the job relies on that nobody has checked: an API or crate does X, macOS behaves as Y, a failure can be forced. Settle each one you can from the code. Give the rest to `factory-spec`, which writes them in `spec.md` *Assumptions*.
- When the user says an answer can wait, put the question under `## Open`, set `waiting: questions` and `open_questions`, and move on. The job pauses at the end of the interview until they're answered, in this session or any later one (`/factory <id>`).
- When a question needs facts from outside the repo, start a background research subagent (`general-purpose`, research model) with the [factory-prove](../../factory-prove/SKILL.md) skill and its `research.md`, writing to `research/<topic>.md`. Its brief asks it to return a receipt (*Receipts*). Don't wait for it unless the next question depends on it.
- When a question is about how something should look or feel, build a throwaway prototype in the worktree with the [factory-prove](../../factory-prove/SKILL.md) skill and its `prototype.md`, show it, and keep only the screenshots (`exhibits/`) and `prototype.md`. Delete the prototype code before step 4.

Then start `factory-spec` with the worktree path, the pack path, the issue and the assumptions the code didn't settle. It writes `spec.md`, `design.md` and `context.md`.

After `factory-spec` returns, count the questions (*Every step*, *State*). When a question is open, ask as *Every step*, *Questions*, *Asking* says. When none is open, start the spec review without a wait.

Done when: the user confirmed the goal (`Q1`), each coverage topic was asked or ruled out, the interview is over, `spec.md`, `design.md` and `context.md` exist, and every open question is under `## Open`.
