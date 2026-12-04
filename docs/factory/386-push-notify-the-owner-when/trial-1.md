---
tier: low
blocking: []
charges: {}
---

## Verdict

Low tier. No blocking charges. No prosecutor filed a charge, so no judge was needed.

## Tier

Low. The diff is `.claude/skills/factory/SKILL.md` (skill text) and the job's pack. No row of `.claude/skills/trial/risk.md`'s High or Medium tables matches: no code, stored data, IPC, extension or frontend state. Low row: docs.

Panel: architecture, security, evidence. Neither *Agent sandbox* nor *Permissions & signing* matched, so security hunts only the general list. Precedent P4 (`paths: **`) applies.

## Testimony

### Author witness

The oath in `build.md`, *Round 1*, *Oath*.

### Fresh witness

1. Architecture: Only `.claude/skills/factory/SKILL.md` changed (+5 lines under *Every step*, a new **Notify** bullet with 4 sub-bullets); the rest is the pack. No code. Entry point: the foreman session. State lives in `factory/state/<id>/state.md`. Before: write `waiting`, tell the user in chat. After: write `state.md`, call `PushNotification` once, then the chat message. "Differs from before" is judged by the model reading `state.md` before and after the write.
2. Why this approach: alternatives were a dashboard-server watcher (Q1 b), a per-job off switch, a retry or second channel, notifying on clear or stage change; all out of scope. A skill-text rule is the smallest change, and only the foreman writes `waiting`.
3. Assumptions: (a) the foreman has `PushNotification` and follows the rule; if not, the notification or the "no notification was sent" note is silently missed. (b) A skip returns "not sent", distinguishable from an error; if confused, chat says the wrong thing. (c) The ten places that set `waiting` (other sections) don't point back to **Notify**; the rule depends on the model remembering *Every step*. (d) The 200-character cut of a long title is done by eye. (e) Subagents never write `waiting`; if one did, nothing fires.
4. Races & failure: a session dying between the write and the call never sends it (accepted in the spec). Two foreman sessions on one job could both send; unlikely. Re-setting the same value doesn't notify. No stored format changed.
5. Proof: reading. `git diff bee41963..HEAD -- .claude/skills/factory/SKILL.md` shows one added bullet with the template, 8 need lines, the skip rule and the no-tool/error rule. `git diff --stat` shows `SKILL.md` plus the pack only. The 8 values match `format.md`. The example is about 90 characters.
6. Blast radius: every stop that sets `waiting`. A push now sends the job id, title and a count or phrase off the machine to the phone. `format.md`, the dashboard, config and agent definitions untouched.
7. Not tested: nothing run. Not verified: that the tool exists in the foreman's session, its skip and error results, delivery to the phone, that the model applies "differs from before" at every place, message length with long titles.

## Leads

| Q | Result |
|---|---|
| 1 | agree |
| 2 | agree |
| 3 | L1: the places that set `waiting` don't point to **Notify** (fresh 3c; author chose one rule in *Every step* on purpose, design.md). L2: a skip vs an error result (both witnesses: author says a confused skip is harmless). |
| 4 | agree. L3 (minor): two foreman sessions on one job could double-send. |
| 5 | agree |
| 6 | L4: the push sends the job id and title off the machine (fresh only). |
| 7 | L5: no real `PushNotification` call made (both). Fact from the coordinator: this foreman session has the `PushNotification` tool loaded, with parameters `message` (required) and `status: "proactive"`. |

## Charges

### Evidence (phase zero)

Verify: 10/10 proved by reading `.claude/skills/factory/SKILL.md` lines 46-50 (`verify.md`, *Round 1*). The author's question-5 proofs reproduce: `SKILL.md` is the only file outside the pack, with 5 insertions; the example message is 89 characters (`wc -m`). No charges.

### Architecture

No charges.

- L1: no charge. `design.md` puts the rule once in *Every step*, beside **State**, keyed to the `state.md` write, so it covers every place that sets `waiting`, today's and future ones. P4.
- L2: no charge. `SKILL.md` lines 49-50 separate a skip from an error, as AC10 and Q4, Q5, Q7 pin. A confusion costs one chat line. P4.
- L3: no charge. `state.md` has one writer by design; a double push costs one extra notification.
- L5: no charge. Skill text, no code to run; the coordinator confirmed the tool is loaded in the foreman's session.

Observation, not a charge: `SKILL.md` line 149 sets `waiting: questions` after `max_rounds` failed enrich cycles; the need line reads `open_questions` there, which the foreman must keep current. Not filed.

### Security

No charges.

- L4: no charge. The message holds the id, the owner's own issue title, the `waiting` value, a need line from a closed list of eight and the resume command; nothing from the webview, extension or a model reaches a command, path or HTML, and no secret, path or log text is sent. It goes through Claude Code's own tool to the owner's own devices. P4.

## Rebuttal

None needed: no charges.

## Ruling

None needed: no charges. No architecture debt filed. No precedent proposed; P4 was applied without a guilty charge, so its hit count stays.
