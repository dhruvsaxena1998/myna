## Open

## Answered

### Q19: What happens at the cap when no part of the job can be cut?

**Answer:** (a) The stop offers only "answer them", and says why no scope cut is proposed. AC53. (user)

Enrich named this case as not covered in cycle 1.

- (a) Only "answer them", with the reason.
- (b) Offer "drop the job" (abandon) as the second way instead.

### Q18: What happens when the owner answers only some of the blocking questions at the cap?

**Answer:** (a) Enrich runs again with a fresh set of cycles. A blocking question left unanswered stays open, and the job stops again only if it is still open at the next cap. AC52. (user)

Enrich named this case as not covered in cycle 1.

- (a) Fresh cycles; the unanswered ones stay open.
- (b) Keep waiting until every blocking question is answered.

### Q19: How does enrich tell an approved `Cut scope` entry from a declined one, and how are the two new lines laid out?

**Answer:** The foreman starts the answer of a `Cut scope: …?` entry with `Approved` or `Declined`. The `**Blocking:**` line and the `**Taken for the build:**` line are each a paragraph of their own, with an empty line after them. Both rules are in `design.md` (steps 1, 3 and 5). (enrich)

AC27, AC28 and AC30 gave no fixed word for the two outcomes, and enrich reads the entry literally. Two lines with no empty line between them render as one line on GitHub and in the dashboard, which AC47 would not catch.

### Q18: Which values does AC48 check?

**Answer:** The tab's count is `1`, and the Overview's *Questions* cell is `1 open` with the line `4 asked`. (enrich)

AC48 said "the values they had before this job". The values come from the fixture pack and from the tests that `factory/dashboard/pack.test.mjs` already has for them.

### Q17: ADR 0004 and the `approve` command say that a low-risk PR merges itself. Do they change?

**Answer:** Yes. ADR 0004 gains one consequence that names #455 (AC51), and the *Commands* row of `/factory approve <id>` names a job with defaults taken (AC40). (enrich)

The owner's answer to Q9 makes a low-tier job with defaults taken wait. ADR 0004 says a PR "merges itself at low risk", and the pack said that the ADR does not change. Earlier jobs (#405, #443) added their consequence to this ADR in the same way. The ADR's other sentences stay.

### Q16: Does a job at `waiting: approve` merge when the owner confirms the last default?

**Answer:** No. `stage` and `waiting` stay as they are, so the job still waits for `/factory approve <id>` (AC44). (enrich)

AC44 said only that no build round starts. Q9 makes such a job wait for the owner's approval, and a confirmed default is not an approval of the PR.

### Q15: What happens when the owner answers a non-blocking question after enrich passed and before the first build round?

**Answer:** The foreman records the answer under `## Answered` with `(user)`, updates `spec.md` when the answer changes a criterion, and starts the build from the updated pack. It files no charge and starts no enrich cycle (AC50). (enrich)

AC42 and AC44 start "after the build has started". The time before that had no rule, and it can be long while the job is at `waiting: high-risk-start`. The answer follows AC42: there, too, the foreman updates the spec itself. No charge is needed, because no build has taken the default yet.

### Q14: May the foreman read `questions.md` when a receipt says `needs: none`?

**Answer:** Yes. *Receipts* in `SKILL.md` says so (AC49). (enrich)

*Receipts* lets the foreman open a file only when `needs` is not `none`. AC14 makes it count the entries under `## Open` after each change, and AC20 makes it list the non-blocking questions on `pass`, when `needs` is `none`.

### Q13: Does the spec agent's receipt name the non-blocking questions?

**Answer:** No. `needs` names only the blocking ones, and is `none` when the spec agent wrote no blocking question (AC3). (enrich)

`design.md` had this rule and no criterion held it. It is the rule AC11 gives enrich's receipt.

### Q12: Does an open question with no label get the `blocking` chip?

**Answer:** No. The chip shows the label that the file holds: `**Blocking:** yes` on an open entry. *What changes* and *Out of scope* in `spec.md` now say so. (enrich)

AC46 and AC48 already said this. *What changes* said "each open blocking question", and the Glossary counts an entry with no label as blocking, so the two disagreed. The foreman still counts such an entry as blocking (AC14). The open questions of packs from before #455 have no label and would all turn red otherwise.

### Q11: Which text went stale when the owner answered Q9 and Q10?

**Answer:** The *Summary* line that called Q9 and Q10 open, the words "the recommended option of" in AC20, AC40 and AC41, the builder's rule in `design.md` to read `questions.md` for another answer, and the line in `context.md`. They now name the owner's answers. (enrich)

The owner answered both with option (a), the option the rows were written with, after the spec agent had written the pack.

### Q10: Does the foreman list the non-blocking questions when enrich passes with no blocking question?

**Answer:** (a) Yes: the foreman's message on `pass` lists the non-blocking questions with their recommended options, and the job goes on without a wait. (user)

**Blocking:** no — it is one chat message with no wait, and a later change is one sentence in the skill.

Q3 says the foreman lists the non-blocking questions when it asks the blocking ones. When there is no blocking question, the foreman asks nothing, so nothing says whether the owner sees the list before the build.

- (a) Yes. The foreman's message on `pass` lists them with their recommended options, and the job goes on without a wait.
- (b) No. The owner sees them first in the PR body.

Recommendation: (a). The spec is written with (a): AC20. With (b), AC20 says the foreman goes on and lists nothing.

### Q9: Does a low-tier job with defaults taken still merge itself?

**Answer:** (a) It waits: a job whose PR body has a `Defaults taken` list waits for `/factory approve <id>`, whatever its tier. (user)

**Blocking:** yes — the answer changes when a PR merges without the owner's review.

The issue says the PR body lists the defaults "so the owner can override any in review", and Q7 makes an override a charge before the merge. A low-tier PR merges itself (`auto_merge: [low]`), so the owner gets no review. With no blocking question in the job, the owner may also never have been asked anything before the merge.

- (a) It waits. A job whose PR body has a `Defaults taken` list waits for `/factory approve <id>`, whatever its tier.
- (b) It merges itself. The PR body and the foreman's report list the defaults, and an override after the merge is a new issue.

Recommendation: (a). The build is never held up, and the owner gets the review that Q7 relies on. The spec is written with (a): AC40 and AC41. With (b), AC40 says the tier rule stays as it is, and AC41 is removed.

### Q8: What form does "cut the scope" take at the cap?

**Answer:** (a) Enrich writes it as one more open question, `Cut scope: …?`, naming the acceptance criteria and the parts it would drop, like the existing `Split into: …?`. If the owner approves, the spec is cut, the dropped part becomes a new `needs-triage` issue so nothing is lost, and enrich gets a fresh set of cycles. (user)

- (a) A `Cut scope: …?` question, like a split.
- (b) The foreman proposes the cut in chat only.

### Q7: What happens when the owner overrides a default in PR review?

**Answer:** (a) It is a blocking charge with `spec-change: yes`: the job goes back to build like any other charge, with the owner's answer recorded as `(user)`. (user)

- (a) A spec-change charge, back to build.
- (b) The owner fixes it after the merge.

### Q6: Who labels a question blocking or non-blocking, and where does the dashboard show it?

**Answer:** Both the spec agent and enrich label the open questions they write, with the same rule; enrich re-checks every label. The dashboard's questions section shows a chip or label on blocking questions only; non-blocking questions get none. (user)

The foreman recommended that only enrich label. The owner chose that the spec agent labels too, and asked for the chip on blocking questions only.

### Q5: What happens to a non-blocking question still open when the build starts?

**Answer:** It stays under `## Open` and never moves to `## Answered`, because nobody answered it. The entry says that the recommended option was taken and used as the choice for the build. `build.md` and the PR body list these questions too. (user)

The foreman recommended moving it to `## Answered` with a `(default)` marker. The owner chose to keep it open: an answer the owner never gave is not an answer.

### Q4: Where does the blocking label go in `questions.md`?

**Answer:** (a) A line under each open question's heading: `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>`. `state.md` gets a `blocking_questions` count next to `open_questions`, and the `questions` notification names both counts. (user)

- (a) A `**Blocking:**` line under the heading.
- (b) A `[blocking]` tag at the end of the heading, which mixes with `[superseded by Q<n>]`.

### Q3: Who decides that a question is non-blocking?

**Answer:** (a) The label is set by the agent, not confirmed by the owner one by one. When the foreman asks the blocking questions, it also lists the non-blocking ones with their recommended answers, and the owner can move any of them to blocking. (user)

- (a) The agent decides; the owner sees every label and can move one to blocking.
- (b) The owner confirms every label before the build.

### Q2: What happens at the enrich cap?

**Answer:** The cap (`max_rounds`) stays, so enrich can't loop forever. At the cap with blocking questions still open, the job stops and offers two ways on: answer them (enrich runs again with a fresh set of cycles), or cut the scope (Q8). With only non-blocking questions open, enrich passes. The factory never builds because the cap was reached. (user)

Today the factory already stops at the cap with `waiting: questions`; what changes is the two ways on and that non-blocking questions no longer count.

### Q1: Which questions block the build?

**Answer:** Only blocking ones. A question is blocking when its answer changes scope, behaviour, stored data or risk, so building without it could build the wrong thing. It is non-blocking when it is about wording, defaults or small UI details: the builder can take the recommended option and changing it later is cheap. Enrich passes when no blocking question is open. (user)

Today enrich passes only with zero open questions (`.claude/agents/factory-enrich.md`, *Return*), so a question about a label's wording stops the build like a scope question.
