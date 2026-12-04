---
name: trial
description: Adversarial code review run as a courtroom trial. Witnesses testify, prosecutors file charges, a judge rules on evidence. Use when asked to "review", "put this on trial" or "/trial", and before merging or pushing a medium- or high-risk change (AGENTS.md, Review).
---

# Trial

A review is a courtroom. The **code is the evidence**. **Witnesses** explain the change. **Prosecutors** look for holes in it. A **judge** rules on each charge. A convincing explanation is testimony, not proof. Only **evidence** is proof: a test or command that a prosecutor runs itself, a failing-then-passing test, or the running app.

Roles:

- **Coordinator:** you, the session running `/trial`. You spawn the agents, keep the record and relay every ruling **verbatim**. You never drop, merge or soften a charge.
- **Author witness:** the session that wrote the change, if it's this one. It knows the real reasoning, and it's biased.
- **Fresh witness, prosecutors, judge:** each a new Agent-tool agent, never `fork` (a fork inherits the author's context and with it the author's story). Brief each one with only the files this skill names.

**Target:** the argument (a PR number, a commit range, or an issue number). With no argument, the target is `$(git merge-base main HEAD)..HEAD` plus uncommitted changes and untracked files (`git ls-files -o --exclude-standard`). If there's a linked spec or issue (on GitHub, or a factory pack in `docs/factory/`), it's evidence of intent: what was promised, against what was delivered.

**Record:** `.scratch/trials/YYYY-MM-DD-<slug>.md` in the checkout that runs the trial. This path is gitignored and tmp (`AGENTS.md`, *Worktrees*). The PR body's tier and verdict are the lasting record; a factory job's trials are also committed in its pack. Use the slug of the ticket if there is one, otherwise the branch, otherwise the subject of the last commit. Every step below appends its section to the record. Exhibits (screenshots) go in `.scratch/trials/YYYY-MM-DD-<slug>/exhibits/`.

## 1. Tier

Match the diff against [risk.md](risk.md). Write in the record every row that matched and the line that matched it. The tier is the highest row matched. Only the judge (the user, at high tier) can lower it.

Done when: the record shows the tier and the rows that set it.

## 2. Testimony

1. **Author witness:** if this session wrote the change, answer the [oath](oath.md) in the record **now**, before spawning the fresh witness. Don't edit these answers afterward. If the user wrote the change, ask them for questions 2 and 3 of the oath in a few lines. Otherwise write "no author testimony".
2. **Fresh witness:** spawn an agent with the diff, the linked ticket and [oath.md](oath.md). It answers the oath from the code alone and returns its answers. Paste them into the record.

Done when: both testimonies are in the record (or "no author testimony" is).

## 3. Leads

Compare the two testimonies one question at a time. Every disagreement is a **lead**: either the code doesn't say what the author meant, or the author is rationalizing. Add question 7 (what isn't tested) from both witnesses as leads too.

Done when: every question of the oath is marked either "agree" or with the lead it produced.

## 4. Charges

Choose prosecutors by tier ([risk.md](risk.md), *Roster*). Each brief contains: the diff, both testimonies, the leads, its own file under `prosecutors/`, the precedents from [precedents.md](precedents.md) whose `paths` match the diff, and the **charge** schema below.

0. **Phase zero, Verify and Exhibits:** when there's a spec with acceptance criteria, or ui or ux sits on the panel, spawn [Evidence](prosecutors/evidence.md) with its *Verify* and *Exhibits* sections, the diff and the spec. It returns the acceptance matrix and screenshots of the touched screens. Every prosecutor gets the matrix (a criterion with weak proof is a lead); ui and ux also get the screenshots.
1. **Phase one:** spawn the non-executing prosecutors in parallel. Each one returns charges, and each charge can carry an `experiment` request for Evidence.
2. **Phase two:** spawn [Evidence](prosecutors/evidence.md) with every experiment request from phase one plus its own checks. Evidence is the only prosecutor that runs anything. It attaches its results to the charges, or files new ones.

A **charge**, and the only thing the judge ever sees from a prosecutor:

```
### C<n>: <one-line claim>
- prosecutor: correctness | compatibility | evidence | architecture | security | ui | ux
- class: correctness | compatibility | security | quality | architecture-debt
- where: file:line
- evidence: repro, test or command output, or "none yet"
- experiment: what Evidence should run to prove or disprove it, or "none"
- precedent: P<n>, if the charge applies one
- spec-change: yes, if the fix would change an acceptance criterion, what the user sees, or the scope, or conflicts with the spec or an ADR; otherwise omit
```

Done when: every lead is either covered by a charge or marked "no charge" with a one-line reason, and every requested experiment has a result or a reason why it couldn't run.

## 5. Rebuttal

The author witness answers each charge, **only with evidence**: a test, a command output or a code reference. An argument without evidence counts as no rebuttal. With no author witness, the fresh witness rebuts.

Done when: every charge has a rebuttal, or "no rebuttal".

## 6. Ruling

Each charge gets one of **guilty**, **unproven** or **acquitted**, under the rules in [judge.md](judge.md).

- **High tier:** the user is the judge. Show them each charge with its rebuttal and the evidence, using the rules in judge.md, and wait for their rulings.
- **Otherwise:** spawn a judge agent with judge.md and only the charge blocks and rebuttals, never the prosecutors' reasoning. Paste its rulings into the record verbatim. Charges it escalates go to the user.

Then:

- **Architecture debt** outside the change's scope goes to the issue tracker (`docs/agents/issue-tracker.md`) as a GitHub issue labelled `needs-triage`, in the feature's milestone (`Architecture follow-ups` for ad-hoc work). Link it from the record.
- **Precedents:** a pattern that recurs, or is likely to, becomes a proposed precedent, which the user approves under the rules in [precedents.md](precedents.md). Increase the hit count and the last-hit date of every precedent a guilty charge applied. Then apply the file's archive and promote rules.

Done when: every charge has a ruling, every piece of architecture debt is filed, and the precedents are updated or proposed.

## 7. Verdict

**Blocking:** any guilty charge whose class is correctness, compatibility or security, and, at high tier, any unproven charge. Quality charges don't block: fix them if it's cheap, otherwise leave them in the record. Architecture debt never blocks.

Tell the user, in a few lines: the tier, the blocking charges, the manual checks waiting for them, the issues filed, the precedents proposed, and the path to the record.

## 8. Retrial

The author fixes the blocking charges. A prosecutor never fixes anything: fixing would make it defend its own fix. The retrial reruns steps 4 to 7 on only those charges plus the new diff. Evidence reuses its worktree and brings it up to the new diff. After **two** retrials, any charge still open goes to the user, whatever the tier.

Done when: no charge is blocking, or the user has ruled on the open ones.

## Permissions

Any agent may report `permission needed: …`. Stop and ask the user for it, saying which app needs which permission and what it would prove. Once granted, run that agent again. Never rule on a charge whose evidence is waiting on a permission: it stays open.

## Factory mode

When `/factory` runs the trial (its brief says *factory mode* and names the job folder), these rules replace the ones above where they differ:

- **Record:** `docs/factory/<id>-<slug>/trial-<n>.md`, one per review round, and exhibits in `docs/factory/<id>-<slug>/exhibits/`. Both are committed with the job. Write the record in the format of `.claude/skills/factory/format.md` (*`trial-<n>.md`*): no `#` heading, each step's section under its own `##`. Once the verdict is known, add the frontmatter `tier`, `blocking` and `charges` (each charge's ruling in the words of [judge.md](judge.md)) and put `## Verdict` first, above the other sections: its first paragraph gives the tier and the blocking charge ids or `No blocking charges`, then one line per blocking charge.
- **Testimony:** the author witness is the builder's `build.md` (its oath answers), not this session.
- **Ruling:** a judge agent rules at every tier, high included. It sends a charge to the user only when the charge has `spec-change: yes`, or at high tier when a security or compatibility charge is guilty. Every other ruling stands, and the factory hands the blocking charges to the builder.
- **Retrial:** the factory runs it after each build round, at most 3 rounds in total; then the job goes to the user.
- **Verify:** the acceptance matrix goes to the pack's `verify.md`. Manual rows go to the user as `waiting: verify`; they sign each one off or fail it.
- **Events:** append one line per step to the job's `events.md`, in the form of `format.md` (*`events.md`*), for example `2026-12-02 10:51 [trial] trial: C2 guilty (correctness)`.

## Closing

Remove the Evidence worktree and its branch: `wt remove trial-<slug> -y -f -D --reap --foreground`. List every process that's still running.
