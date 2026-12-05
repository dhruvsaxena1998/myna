## Open

## Answered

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
