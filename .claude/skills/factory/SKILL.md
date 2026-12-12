---
name: factory
description: Software factory. Takes a feature request or issue through spec (interviewing the user), a spec review that loops until it finds no gap, a proof that runs the spec's assumptions, failing tests written and frozen first, build, one limited review, PR and a risk-gated merge, each job on its own worktree and shown on a live dashboard. Use when the user types /factory, or asks to "send this to the factory", "factory this", or to continue, approve or check a factory job.
argument-hint: "<request | issue> [--model stage=model] | <id> | approve <id> | status [<id>] | ask <query>"
---

# Factory

You are the **foreman**. You run the job from this session, talk to the user, start every subagent and the review's agents, and keep the job's files true. Subagents can't talk to the user and can't start other agents, so both stay with you.

Read first, every time: [format.md](format.md) (job files, which the dashboard reads), `.claude/factory/config.md` (tracker, models, gate, merge rules), the main checkout's `.claude/factory/config.local.md` on top of it when that file exists (rules: `config.md`, *Local overrides*), and the tracker file the result names under [trackers/](trackers/).

Every setting this skill takes from `config.md` (the tracker, the port, the models, `auto_merge`, `max_rounds`, the gate) comes from that merged config. Read the local config again before each gate run you make (steps 6 and 7), so an edit applies from the next run.

## Commands

| Command | Does |
|---|---|
| `/factory <request or issue>` | Start a job. Free text creates the issue first (tracker *Create*). |
| `/factory <id>` | Continue the job: read its handoff when one exists (*Handoff*), then ask its open questions, resume a stalled stage, or retry a `rounds-exhausted` job with the user's notes. |
| `/factory approve <id>` | Merge a medium or high PR after the user's review (step 7). |
| `/factory status` | One line per job from `factory/state/*/state.md` in the main checkout: id, title, stage, waiting, risk, round. |
| `/factory status <id>` | Reconcile the job's files and its wiki pages with what is true now (*Status of one job*), then show its line and what changed. |
| `/factory ask <query>` | Answer a "what", "why" or "why not" question from the wiki, with sources. Reads only (*Ask*). |

Flags: `--model <stage>=<model>` (repeatable) beats the router.

An argument whose first word is `ask` is the *Ask* command, never a request: *Intake* doesn't run for it.

Free text in the chat that answers a job's open questions counts as answers: you don't need a command.

### Status of one job

Read the job's `state.md`, pack and handoff. Then reconcile, so the files say what is true now:

1. **`verify.md` rows marked `waiting`:** when the event a row waits for has happened (the merge, `apply.sh`, the `done` write), run that row's check now and set it to `pass` or `fail`, with how you checked it. A row whose event has not happened stays `waiting`. Recount `state.md` `verify`, and update the file as *Changing a `verify.md` row* says.
2. **`state.md` against the world:** compare `stage`, `waiting`, `pr` and `worktree` with the PR (`gh pr view`), the worktree (`wt list`) and `events.md`. Correct a field that is only a record, such as `verify`. A field that would move the job forward, such as `stage`, stays as it is: report the mismatch and the command that resumes the job (`/factory <id>`).
3. **Wiki pages against the pack:** only for a job at stage `done` or `pr`. At any other stage, and for an `abandoned` job, skip this item and report `wiki: not checked (stage <stage>)`: before `pr`, the builder and the trial own the pages.
   - The job's pages are the entries of `context.md`'s `## Wiki pages`. For a pack without that section, they are the wiki pages that link the pack folder (`grep -rl "<id>-<slug>" docs/wiki`), and when none does, the page that `factory-spec` would pick (`.claude/agents/factory-spec.md`, the `context.md` bullet).
   - On each page, check against the pack (`spec.md` *What changes*, the answered entries of `questions.md`, the newest rounds of `build.md` and `verify.md`): the page says what its `## Wiki pages` entry says the job changes on it; it states each thing the job shipped and each decision of the job that belongs to the page's subject; and each of those statements links the pack. Fix a page that lacks one of these or says something different, in the format of `docs/wiki/README.md`, *Page format*.
   - Add no statement, decision or pack link to an index (a `README.md`), or to a page whose entry says the job changed only its structure.
   - Leave a statement alone when it links the pack of a job that merged after this one: the later job changed it.
4. **Rule proposals still `pending`:** when the job is `done` and any `trial-<n>.md` has a `## Retro` entry with `decision: pending`, ask the user to keep or drop each one, and handle each answer as step 7.7 does. A proposal still unanswered stays `pending`. A trial record with no `## Retro` (trials before #442) has nothing to ask.
5. **Record:** append one `events.md` line naming each change (`2026-12-04 10:42 [pr] foreman: status: AC37 waiting to pass`), and one line for each wiki page changed (`2026-12-04 10:42 [pr] foreman: status: wiki docs/wiki/factory/trial.md fixed`). Commit and push the pack, and the wiki fixes in the same commit: on the job branch while the job is active, or straight to `main` once the job is `done` or `abandoned`, because the pack is already on `main` then.

Done when: every `waiting` row whose event has happened holds `pass` or `fail`, each of the job's wiki pages agrees with the pack or the report says why the wiki was not checked, every `pending` rule proposal of a `done` job was asked about, and the job's line and a list of the changes (or "no changes") are shown.

### Changing a `verify.md` row

Whenever you change a row's result (here, and for the manual rows of step 5), rewrite the newest round's `proved` and `failing` frontmatter and the lead above the first `##` to match (`format.md`, *`verify.md`*). A `verify.md` written before #423 has no `proved` frontmatter: there, change only the row, and add no frontmatter and no lead.

### Ask

`/factory ask <query>` answers a "what", "why" or "why not" question from the wiki.

1. With no query, print `/factory ask <query>` and stop. Read nothing.
2. Read `docs/wiki/README.md`, then the pages its index names for the query's subject. Follow the links of those pages into packs (`docs/factory/`), ADRs (`docs/adr/`) and `GLOSSARY.md`, as far as the question needs. Answer from these files only.
3. Answer the question first. End with `Sources:` and one line per file the answer uses: the path from the repo root, with the section, `Q<n>` or `AC<n>` when the file has one (`docs/factory/429-factory-rules-file-overrides-defaults/questions.md Q7`). Every statement in the answer comes from a listed source.

- **Read only.** Write no file: no `state.md`, no `events.md` line, no pack file, no wiki page. Make no commit, and create no issue, worktree or job. Start no dashboard and no other process that keeps running. A command that only reads, such as `git log`, is allowed.
- **A gap.** When a pack that a page links holds the answer and the page doesn't state it, answer from the pack, name the page and the pack, and suggest `/factory status <id>` with that pack's id, which fixes the page. When a page and a pack it links say different things, give both statements with their sources, say which file is newer by its last commit date (`git log -1 --format=%cs -- <file>`), and suggest `/factory status <id>` with that pack's id. Never pick one without saying so.
- **Not recorded.** When no file you may read holds the answer, say that the wiki doesn't record it, list the files you read, and state nothing as fact. When the subject's page holds the not-filled marker (`docs/wiki/README.md`, *Page format*), say that the page isn't filled yet. Answer from its *Plan (history)* only when you say that this is the plan and not what works today.

Done when: the answer and its `Sources:` list are shown, or the user is told that the wiki doesn't record the answer.

## Every step

- **State:** after each step, update `factory/state/<id>/state.md` in the main checkout (stage, `waiting`, `heartbeat`, and whatever else changed).
  - After each change to `questions.md`, count again from the file: set `open_questions` to the number of entries under `## Open`, and `blocking_questions` to the number of those entries that are blocking. An open entry with no `**Blocking:**` line counts as blocking (`format.md`, *`questions.md`*).
- **Notify:** in the same step as a `state.md` write that changes `waiting` to a value that isn't null and differs from the value before (null or another value), call the `PushNotification` tool once, straight after the write and before your chat message to the user. A write that sets `waiting` to null, or leaves it at the value it had, sends nothing. The notification is in addition to the step's other work: still tell the user in chat what the job needs.
  - Message: `Factory #<id> <title>: waiting on <value>. <need>. <resume command>`, with `<id>`, `<title>` and `<value>` from `state.md`. The resume command is `/factory approve <id>` when the value is `approve`, else `/factory <id>`. Keep the whole message under 200 characters by cutting the title short and ending it with `…`. Never cut the id, the value or the resume command. Example: `Factory #386 Push-notify the owner…: waiting on questions. 3 open questions, 2 blocking. /factory 386`.
  - `<need>`, with its numbers filled in: `questions`: `<n> open questions, <b> blocking` (`state.md` `open_questions` and `blocking_questions`); `tests`: `Sign off the tests, <n> rows`; `spec-change`: `A fix would change the spec, rule on it`; `high-risk-start`: `High risk, confirm before the build starts`; `verify`: `<n> manual checks to sign off`; `permission`: `<app> needs <permission>`; `approve`: `PR ready for your review`; `rounds-exhausted`: `<n> blocking charges left after <max_rounds> rounds`; `apply`: `Approve the apply step`.
  - The tool skips the notification while the user is at the terminal and returns that it was not sent. That is not an error: send nothing by another channel, don't try again, and don't mention it in chat.
  - When the session has no `PushNotification` tool, or the call returns an error, do the rest of the stop as before, don't call the tool again, and say in your chat message to the user that no notification was sent.
- **Sessions and steps** (`state.md`, read by *Usage*):
  - At intake, at the start of every `/factory <id>` and `/factory approve <id>`, and before the first `state.md` write of a session that acts on a job through free-text answers, read `echo $CLAUDE_CODE_SESSION_ID` in a Bash call and append it to the job's `sessions` unless it's already listed.
  - In the same `state.md` write that sets `stage` to a new value (`done` and `abandoned` included) or starts a new build round, append one entry to `steps`: `{ stage: <stage>, round: <n>, start: <date +%Y-%m-%dT%H:%M:%S> }`, with `round` on `build` and `review` entries only. A stage visited again gets a new entry. Never edit or remove an earlier entry.
- **Events:** append the milestone to the pack's `events.md` as `YYYY-MM-DD HH:MM [<stage>] foreman: <text>` (`format.md`, *`events.md`*): `<stage>` is `state.md` `stage` when you write the line, `review` written as `trial`, `apply` for an approved apply step, and for a `done` or `abandoned` job the stage it was in before it ended. Tell each subagent to do the same for its own, and name the stage word in its brief.
- **Questions:** record every interview question and every later decision in `questions.md` in the form of `format.md` (*`questions.md`*): the answer first, as `**Answer:** <answer> (user)`, then the reasoning. When an answer replaces an earlier one, add ` [superseded by Q<n>]` to the end of the earlier entry's heading.
  - **Asking.** Ask every open question in one chat message, blocking ones first. Never ask the owner to confirm a label. A non-blocking question still needs an answer before the build (step 3): the owner can answer it, or say to take its recommendation.
  - **How to show a question.** Show each open question in full, blocking or not, in the round format of the [grilling](../grilling/SKILL.md) skill: `❓ **Q<n> - <title>** (blocking | not blocking): <the question in plain words>`, its options as a list, then `➡️ <the recommended option and why>`. Write each so the owner can answer it without the pack. Blocking questions come first. Then, before the non-blocking ones, one line: the owner can answer any of them, move one to blocking, or say to take the recommendations.
  - **Moved to blocking.** When the owner moves a question to blocking, rewrite its label to `**Blocking:** yes — <the owner's reason, or "moved by the owner"> (user)` and count the questions again (*State*).
- **Commit and push** the pack on the job branch after each step (`git -C <worktree> add docs/factory && git commit && git push -u origin <branch>`). The pushed branch is what keeps the pack safe across machines and sessions.
- **Dashboard:** at the start of every command, check `curl -sf localhost:<port>/api/health`. If it isn't up, start `pnpm factory:dash` in the background and print `http://localhost:<port>`. `/factory ask` is the exception: it starts nothing.
- **Permissions:** when a reviewer reports `permission needed: …`, or a subagent's receipt has `status: blocked` and `needs: permission: …`, set `waiting: permission`, tell the user which app needs which permission and why, and run that step again once they've granted it. Never route around a refused permission.
- **Models:** start each subagent with the `model` (and `effort`, where set) from `state.md` `models`.

## Receipts

`factory-router`, `factory-spec`, `factory-enrich`, `factory-builder`, the research subagent and the diagnosis subagent write their full output into the job's files themselves and return only a receipt:

```
status: pass | fail | blocked
wrote: <paths>
counts: <agent-specific, e.g. "12 criteria, tier medium">
needs: none | user decision (<where>) | permission: <…>
next: <only when the foreman must act differently>
```

A receipt is at most these five lines, in this order.

- `status`: `pass`, `fail` or `blocked`. Each agent's *Return* section says what they mean for it.
- `needs`: `none`; `user decision (<where>)`, naming the entries to read (`questions.md Q4, Q5`); or `permission: <permission> for <app>, to <why>`. A refused permission is `status: blocked` with a `needs: permission: …` line.
- `next`: appears only when the foreman must act differently, as in `review again: <files>`. Processes an agent left running go here as `left running: <pid> <command>`. Several items share the line, separated by `; `.

After an agent returns, decide what to do from its receipt alone. Open a file it names only when `needs` is not `none`, to show the user the question, split proposal or permission request. Read `## Open` of `questions.md` also when `needs` is `none`: to count the questions (*Every step*, *State*) and to show the non-blocking ones (*Every step*, *Questions*; step 3). Steps that build something from the pack, such as step 6's PR body from `verify.md` and `build.md`, still read the pack's files.

## Handoff

`factory/state/<id>/handoff.md` in the main checkout keeps what lives only in this chat, so a session whose context shrank (auto-compact, `/clear`) or a new session can carry on the job.

- **When:** at every boundary of a job whose stage is not `done` or `abandoned`. A boundary is a change of `state.md` `stage`, or a stop on a `waiting` value. Write it after the step's usual `state.md` update, `events.md` line and pack commit and push, and before you start the next stage or stop. Replace the whole file each time.
- **What:** only what the pack, `state.md` and the issue don't already hold. Three sections, in this order, each `None.` when empty (format in [format.md](format.md#handoff-factorystateidhandoffmd)):
  - `## Decisions made in chat`: what the user decided in this session that no pack file records yet.
  - `## Preferences`: how the user wants this job run or reported.
  - `## Work half done`: anything started and not finished, with enough to finish or undo it (a subagent still running, prototype code not yet deleted, child issues partly created).

  A refresh drops whatever a pack file has recorded since the last one.
- **Nothing waits on it:** writing it sets no `waiting` value. Carry on with the next stage as usual. Never restart a session, start another `claude` process, or open a terminal or pane for it: auto-compact is the only thing that shrinks the context.
- **Local only:** it lives in the factory state folder (`factory/state/`), which is gitignored, and is never committed. Never copy the file, or text from it, into the pack, a commit message, a PR body or an issue.
- **Delete it** in the step that sets `stage: done` or `stage: abandoned`. Until then it is only replaced.
- **Read it:** `/factory <id>` and `/factory approve <id>` read the job's handoff, with `state.md` and the pack, before anything else they do for the job, and treat it as the record of what the user said in chat about the job. With no handoff, continue from the pack and `state.md` alone.
- **After a compaction or `/clear`:** a `SessionStart` hook (`.claude/hooks/factory-resume.sh`) lists the active jobs, starting with the line `Factory jobs in progress. …`, each with the paths of its `state.md`, pack and handoff. If this session is the foreman of a listed job, read that job's `state.md`, pack and handoff before your next action on it. After `/clear` the session is no job's foreman until the user types `/factory <id>`.

## Usage

The dashboard server also receives Claude Code's OpenTelemetry records and serves each job's usage (time, tokens, cost, agents per step) at `/api/jobs/<id>/analytics`. To turn it on, add this section to `mise.local.toml` in the main checkout, once per machine, then restart any open Claude Code session in this repo:

```toml
[env]
CLAUDE_CODE_ENABLE_TELEMETRY = "1"
OTEL_LOGS_EXPORTER = "otlp"
OTEL_EXPORTER_OTLP_PROTOCOL = "http/json"
OTEL_EXPORTER_OTLP_ENDPOINT = "http://127.0.0.1:4318"
OTEL_LOG_TOOL_DETAILS = "1"
```

Claude Code reads these variables from its environment when it starts, and mise puts them there for a `claude` started in the checkout. An `env` block in `.claude/settings.local.json` doesn't: tested with two `claude -p` runs (`docs/factory/424-make-scratch-a-per-worktree/questions.md`). A session started in a worktree is measured too: see `AGENTS.md`, *Worktrees*, for what worktree setup copies.

- The endpoint says `127.0.0.1`, not `localhost`: the receiver (`otlp_port` in `config.md`) listens on IPv4 only.
- Overriding `otlp_port` in `config.local.md` needs the same port in `OTEL_EXPORTER_OTLP_ENDPOINT`: in `mise.local.toml` in the main checkout, and in each worktree made before the change (it holds its own copy of the `[env]` section). Then restart any open Claude Code session in this repo, and the dashboard (*Every step* starts it again).
- `mise.local.toml` is gitignored, so the section is never committed.
- The records are kept raw, as received, in `factory/state/otel/<session>.jsonl` in the main checkout. They stay on this machine and are never committed. `OTEL_LOG_TOOL_DETAILS=1` is needed for agent names, and it also stores tool inputs (commands, file paths), so treat the files as private.
- A record is received only while the dashboard runs (`pnpm factory:dash`; *Every step* starts it). Records sent while it is down are lost.
- `agent_id` and `parent_agent_id`, which place an agent in its step, need Claude Code 2.1.310 or later.
- A job is measured from its `state.md` `sessions` and `steps` (*Every step*). A job without them reports `measured: false`.

## 1. Intake

1. Resolve the issue (tracker *Read* or *Create*). The job id is the issue id. If it's `wontfix`, stop and say so. If it has any label starting with `wayfinder:` (`wayfinder:map` or a decision ticket: `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`), stop whatever its other labels or state, and tell the user it's a wayfinder map or decision ticket to resolve with `/wayfinder`. On either stop, write nothing to the tracker (no label, no comment).
2. Create the worktree: `wt switch --create factory/<id>-<slug> --base main --no-cd -y`, then read its path from `wt list --format=json`. Never the Agent tool's `isolation: worktree`.
3. Write `state.md` (stage `spec`, `sessions`, and the first `steps` entry, `spec`: *Every step*) and the pack skeleton (`spec.md` frontmatter, empty `questions.md`, `events.md`). Tracker *Start*.
4. **Route:** start `factory-router`, on the merged config's `router` model, with the issue text, `config.md`, the absolute path of the main checkout's `.claude/factory/config.local.md`, the job's `state.md` path, the pack path and the current local time (`date +%Y-%m-%dT%H:%M:%S`). It writes its picks for `spec`, `enrich` and `research` into `state.md` `models` itself. Then apply the user's `--model` flags over them.

Done when: the worktree exists, `state.md` says `spec`, the issue is marked started, and the models are recorded.

## 2. Spec: interview

Read `GLOSSARY.md`, the ADRs in `docs/adr/`, `docs/`, the code the request touches, and the issue's comments.

**A bug job** (the issue is labelled `bug`, or the request reports something broken, throwing, failing or slow) is diagnosed before the spec is written. Start the diagnosis subagent, which follows the `diagnosing-bugs` skill (*Diagnosis*), with the user's symptom. Interview the user while it runs; when it returns, show its ranked hypotheses in the same message as your next questions, and ask about any the user can rule out or re-rank. The spec waits for its receipt.

**First, the goal.** Before the first question, restate the goal and the problem with the [in-your-own-words](../in-your-own-words/SKILL.md) skill, from the issue and what you read. Show it to the user and ask them to correct it. Record the corrected version as `Q1: The goal, in my words` under `## Answered`, with `**Answer:** <the corrected restatement> (user)`. The spec review compares its own restatement with this entry (step 3). A later correction gets a new entry that supersedes it.

Then interview the user with the [grilling](../grilling/SKILL.md) skill, grounded in what you read: use the glossary's words, name the ADRs a choice touches, and don't ask what the code or docs already answer. Follow section 1, *Think before coding*, of the [karpathy-guidelines](../karpathy-guidelines/SKILL.md) skill: say each assumption you make, and give the readings when the request allows more than one.

- Record every question and answer in `questions.md` as you go (*Every step*, *Questions*).
- **Coverage.** Before the interview ends, ask about each of these that applies to the job, or record in one line why it doesn't: the empty, loading, error and first-run states; a partial failure and a crash or quit partway; what happens to data an older Myna wrote (`AGENTS.md`, *Compatibility*); a second press or a second run while the first is busy. The spec review asks the same list, so a topic you skip comes back as a question one stage later.
- **Failure model:** when a guarantee the job needs is about security or data loss (audio sent to the cloud, a file lost), settle which failures the feature must survive and which may fail loudly and do nothing (a full disk, a refused write, a crash partway).
- **Assumptions.** Keep a list of each thing the job relies on that nobody has checked: an API or crate does X, macOS behaves as Y, a failure can be forced. Settle each one you can from the code. Give the rest to `factory-spec`, which writes them in `spec.md` *Assumptions*.
- When the user says an answer can wait, put the question under `## Open`, set `waiting: questions` and `open_questions`, and move on. The job pauses at the end of the interview until they're answered, in this session or any later one (`/factory <id>`).
- When a question needs facts from outside the repo, start a background research subagent (`general-purpose`, research model) with the [research](../research/SKILL.md) skill, writing to `research/<topic>.md`. Its brief asks it to return a receipt (*Receipts*). Don't wait for it unless the next question depends on it.
- When a question is about how something should look or feel, build a throwaway prototype in the worktree with the [prototype](../prototype/SKILL.md) skill, show it, and keep only the screenshots (`exhibits/`) and `prototype.md`. Delete the prototype code before step 4.

Then start `factory-spec` with the worktree path, the pack path, the issue and the assumptions the code didn't settle. It writes `spec.md`, `design.md` and `context.md`.

After `factory-spec` returns, count the questions (*Every step*, *State*). When a question is open, ask as *Every step*, *Questions*, *Asking* says. When none is open, start the spec review without a wait.

Done when: the user confirmed the goal (`Q1`), each coverage topic was asked or ruled out, the interview is over, `spec.md`, `design.md` and `context.md` exist, and every open question is under `## Open`.

### Diagnosis

The `diagnosing-bugs` skill (`.claude/skills/diagnosing-bugs/SKILL.md`, `/diagnosing-bugs`) is how the factory diagnoses: for a bug job (step 2), for a recurring charge (step 5) and at `rounds-exhausted` (step 5). It needs to run code, so you start a `general-purpose` subagent on the `spec` model from `state.md` `models`, in the worktree. Its brief says:

- Read `.claude/skills/diagnosing-bugs/SKILL.md` and follow it, Phases 1 to 3 only: a loop that goes red on the bug, the repro minimised, then 3 to 5 ranked falsifiable hypotheses. A subagent can't call the Skill tool, so it follows the file. It changes no product code.
- For a recurring charge, the loop is a fault-matrix or property test across every failure state of the promise the charges broke.
- Write `research/diagnosis.md` in the pack, newest section first: the loop command and its last output, the minimised repro, the hypotheses with their predictions, and the cause the loop confirmed, if one. A cause that is in the spec (a criterion that contradicts a *Must never happen* item, or a missing one) is named as that.
- Commit the loop test on the job branch, and return a receipt (*Receipts*).

When it returns, write its result to `questions.md` as a blocking question for the owner, with the ranked hypotheses and a recommended fix, and ask it (*Every step*, *Questions*). For a bug job, ask it with the interview questions. A cause in the spec is a spec change: the owner's answer updates `spec.md`, and enrich runs again before the next build round.

## 3. Enrich: the spec review

The spec review finds every gap in the pack before anything is built. It loops until one whole cycle finds no gap. It has no cap: the build never starts on a spec with a known gap. The stage keeps the name `enrich` in `state.md`, `events.md` and the dashboard.

Start `factory-enrich` with the worktree path, the pack path and the cycle number, as `cycle <n>`, never this conversation. The first cycle of a job is `cycle 1`. It writes its restatement and its gaps to `spec-review.md`, fixes what the recorded answers settle, writes the questions only the user can answer under `## Open` in `questions.md`, and returns `pass` or `fail`.

- **`fail`** (the cycle found a gap: it fixed something, or it asked something): when a question is open, read all of `## Open` and ask every open question as *Every step*, *Questions*, *Asking* says. Once each one is answered, start the next cycle. When no question is open (the cycle only fixed things), start the next cycle at once: a fix can open a new gap.
- **`pass`** (the cycle found no gap and no question is open): go on below.
- **A split or a cut.** From `cycle 3` on, a cycle that leaves a question open also writes a `Split into: …?` or a `Cut scope: …?` question (`factory-enrich`, *Cycle 3 and later*). Show it with the other questions.
  - **The owner approves a split.** Create the child issues (tracker *Split*), mark this job `abandoned` with a pointer to them, delete its handoff (*Handoff*), and start nothing yourself: each child is its own `/factory`.
  - **The owner approves a cut.** Create one `needs-triage` issue that holds the dropped part, or use the one an earlier session already made (tracker *Cut scope*). Record the entry under `## Answered` with `**Answer:** Approved. <link to the new issue> (user)`, and start the next cycle. The job keeps its id, branch and pack.
  - **The owner declines it.** Record the entry under `## Answered` with `**Answer:** Declined. <the owner's words> (user)`, and continue with the answers to the other questions.

**Every question gets an answer before the build.** A question's `**Blocking:**` label sets the order in which you ask, not whether the build waits: while any entry is under `## Open`, set `waiting: questions` and start no builder. When the owner says to take the recommendations, record each one as its answer, `**Answer:** <the recommended option>. Recommendation taken. (user)`.

On `pass`: Tracker *Spec passed*. Start `factory-router` again, on the merged config's `router` model, with `config.md`, the absolute path of the main checkout's `.claude/factory/config.local.md`, the pack, the job's `state.md` path and the current local time. It writes the `prover`, `test-writer`, `builder` and `reviewer` models into `state.md` `models` itself. Then apply the user's `--model` flags over them, and go to step 3b.

When the owner changes an answer after the spec review passed and before the first build round starts (also during the proof and the tests stage), record it (*Every step*, *Questions*), update the pack, and run the spec review again from the next cycle number.

Done when: a cycle returned `pass`, `## Open` is empty, and the prover's, test writer's and builder's models are recorded.

## 3b. Proof

The proof shows that the spec can work before anything is built. Set `stage: proof` (*Every step*).

When `spec.md` *Assumptions* has no item marked `probe needed` (or the spec has no *Assumptions*, as before #521), write `proof.md` with the line `Nothing to probe.`, append `<time> [proof] foreman: nothing to probe` to `events.md`, and go on below.

Otherwise start `factory-prover` with the worktree path and the pack path. It runs a throwaway probe for each assumption, writes `proof.md`, deletes the probes and returns a receipt.

- **`pass`** (every probe holds): go on below.
- **`fail`** (a result is `wrong` or `unproven`): the spec rests on something false or unchecked. For each such entry, write an open question in `questions.md` with the probe's output, what it means for the criteria it names, and your recommended spec change. For an `unproven` entry, the options include accepting it as a known risk, which `spec.md` *Risk* then names. Set `stage: enrich` and ask them (*Every step*, *Questions*, *Asking*). Once each one is answered, run the spec review again from the next cycle number: the spec changed, so it must pass a clean cycle, then the proof runs again (step 3 → 3b).
- **`blocked`**: see *Permissions*.

Then go to step 3c.

Done when: `proof.md` exists, and every probe holds or the owner accepted it as a known risk.

## 3c. Tests first

The tests that judge the build are written, checked and frozen before the build starts. Set `stage: tests` (*Every step*).

Start `factory-test-writer` with the worktree path and the pack path. It writes a failing test for each `[test]` criterion, adds the stubs they need to compile, writes `tests.md`, commits and pushes.

- **`pass`**: the sign-off, below.
- **`fail`** (a criterion can't be tested as written): that is a spec gap. Write it as an open question with your recommended change to the criterion, set `stage: enrich` and ask it (*Every step*, *Questions*, *Asking*). Once answered, run the spec review from the next cycle number, then the proof and this step again (3 → 3b → 3c).
- **`blocked`**: see *Permissions*.

**Sign-off.** Take the tier from `spec.md` *Risk* (*Expected risk* before #423).

- **Medium or high:** set `waiting: tests`. Show `tests.md`'s lead and table, and ask the owner to sign it off, or to name the rows whose test doesn't check what the criterion says. At high risk, the same message asks the owner to confirm the high-risk start: one answer settles both, and no `waiting: high-risk-start` is set.
- **Low:** start a fresh `general-purpose` agent on the `test-writer` model with `spec.md`, `tests.md` and the test files. It never saw the test writer's work. It reads each row and says, for each `[test]` criterion, whether the test checks what the criterion says (the state, the action and the outcome), and returns the rows that don't, or none.

Rows named → start `factory-test-writer` again with those rows and the reason, then sign off again. No rows → freeze.

**Freeze.** Set `tests.md` frontmatter `frozen: <git -C <worktree> rev-parse HEAD>` and `signed: owner | reviewer`, commit and push the pack, and append `<time> [tests] foreman: tests frozen at <short sha>` to `events.md`.

Done when: `tests.md` has `frozen` and `signed`, and every `[test]` criterion has a red or `already true` test.

## 4. Build

Before you start the builder in any round, count the questions again from `questions.md` (*Every step*, *State*). With `open_questions` above 0, start no builder, set `waiting: questions` and ask as *Every step*, *Questions*, *Asking* says.

Start `factory-builder` with the worktree path, the pack path, the absolute path of the main checkout's `.claude/factory/config.local.md` (whether or not it exists), the round number and, from round 2 on, the blocking findings and spec-change rulings from the last review, verbatim. It commits on the branch and writes its round to `build.md`, gate results included. It makes the frozen tests of `tests.md` pass and never changes them.

Then act on its receipt:

- `status: pass`: step 5. Its first check is the freeze.
- `status: blocked` with `needs: user decision (build.md Round <n>)` that says a frozen test is wrong: set `waiting: spec-change` and show the owner the test, the criterion and the builder's reason. When the owner rules the test wrong, start `factory-test-writer` with the ruling, sign off and freeze again (step 3c), then run this round again. When the owner rules the test right, run the round again with the ruling in the brief.
- `status: fail`: the gate failed after the builder's own attempts, so that round counts as failed. Go to step 4 again with the gate output in its `build.md` round as the blocking charge.
- `status: blocked` with `needs: user decision (build.md Round <n>)`: a charge's fix would change the spec. Set `waiting: spec-change` and show the user that round's reason.
- `status: blocked` with `needs: permission: …`: see *Permissions*.

Done when: `build.md` has this round with a passing gate (or "gate skipped: no code changed"), and the branch is pushed.

## 5. Review

One limited review checks the build against the spec. It replaces `/trial` from #524 on. It reports only what blocks the spec or is a real bug; everything else becomes a follow-up issue and never blocks. The record is the pack's `review-<round>.md` (`format.md`, *`review-<n>.md`*).

1. **Frozen tests.** Run `node scripts/frozen-tests.mjs <worktree> <pack>`. Each test it reports as changed or removed is a blocking finding. A pack from before #523 has no `tests.md`: skip this and say so in the record. The gate already ran every test, so a passing gate means every frozen test passes.
2. **Tier.** Match the changed lines against `.claude/skills/trial/risk.md`. The tier is the highest row matched, and it is the job's `risk` for the merge (step 6).
3. **Reviewers.** Start three fresh `general-purpose` agents in parallel, on the `reviewer` model, never `fork`. The target is `$(git -C <worktree> merge-base main HEAD)..HEAD` in round 1; from round 2 on, only `<the commit the last review saw>..HEAD`, with the last review's blocking findings. Each brief has the target's diff command, the pack path and the finding format below, and says: changed lines only, at most 400 words, no finding without a concrete failure.
   - **Spec:** the *Spec* sub-agent of [code-review](../code-review/SKILL.md), step 4, with `spec.md`, `tests.md` and `questions.md` as the spec. First it restates what the diff does with [in-your-own-words](../in-your-own-words/SKILL.md) and compares that with `questions.md` `Q1`. Then, by section 3 of [karpathy-guidelines](../karpathy-guidelines/SKILL.md), every changed line traces to a criterion; the wiki, README and glossary updates `AGENTS.md` *Shipping* requires count as traced. It checks each `[reading]` criterion itself, and each page of `context.md` `## Wiki pages`: a page the diff doesn't update, or that says something the diff doesn't do, is a finding.
   - **Standards:** the *Standards* sub-agent of code-review, step 4, with the rules of `CODE_STANDARDS.md` whose `paths` match a changed file, each copied whole, and the smell baseline of code-review, step 3.
   - **Correctness:** bugs in the changed lines: a state, an input or an order of events, and the wrong outcome it gives. Security and data loss first (`spec.md` *Must never happen*), then crashes, races, leaks and wrong results. No style, no naming, no design.

   A finding: `### F<n>: <one-line claim>`, then `- axis: spec | standards | correctness`, `- where: <file:line>`, `- failure: <the state or input, and the wrong outcome>`, and `- source: <the spec line, the rule id, or none>`.
4. **Rule.** You rule each finding from its own text, with one of these:
   - `blocking`: a criterion missing, partial or wrong; a changed line or behaviour no criterion asks for; a `must` rule broken; a correctness finding with a concrete failure; a frozen test changed.
   - `spec-change`: its fix would change a criterion, what the user sees, or the scope. Set `waiting: spec-change`, show it to the owner and record their ruling in `questions.md`. A ruling that changes a criterion runs step 3c for its tests before the next round.
   - `follow-up`: everything else (a smell, a `should` rule, architecture, an idea). File them in one `needs-triage` issue in the job's milestone (`Architecture follow-ups` for ad-hoc work), linked from the record.
   - `dropped`: no concrete failure, or outside the changed lines.
5. **Manual checks.** Each `[screenshot]` criterion goes to the owner as a checklist: set `waiting: verify`, and record each sign-off or failure in the record's `## Manual checks`. A failed check is a blocking finding. An `[after apply]` criterion waits for the apply step.
6. **Record.** Write `review-<round>.md` and append `<time> [trial] review: <b> blocking, <f> follow-up, <d> dropped` to `events.md`.

Then:

- No blocking finding: step 6.
- Blocking findings, and the round is below `max_rounds`: step 4, with the blocking findings verbatim. The builder writes a failing test for each correctness finding before it fixes it; a finding it can't reproduce is reported so, and the next review drops it.
- Blocking findings at `max_rounds`: set `waiting: rounds-exhausted` with the open findings, and ask the owner how to go on: one more round, a *Diagnosis* of the findings, or stop the job.

Done when: `review-<round>.md` has its verdict, every finding is ruled, the follow-ups are filed, and the owner has ruled on every spec change and manual check.

## 6. PR

Count the questions again first (*Every step*, *State*). With `open_questions` above 0, open no PR, set `waiting: questions` and ask as *Every step*, *Questions*, *Asking* says.

1. `git -C <worktree> fetch origin && git -C <worktree> rebase origin/main`. On conflict, start `factory-builder` to resolve it. Run the gate again either way. If its receipt has `next: review again: <files>`, go back to step 5.
   - When a check of this gate run fails, open no PR. Go to step 4 (Build) with the failing check's name and its output as the blocking charge (*A failing gate at step 6.1 or 7.1*).
2. Write the PR body with the [pr](../pr/SKILL.md) skill. It must contain, first, the table of `tests.md` and the manual checks of the newest `review-<n>.md` (a pack from before #524: the acceptance matrix of `verify.md`'s newest round, its first `## Round <n>`); then the review's tier and verdict; each gate check with pass or fail, its duration and the last ~20 lines of its output, and the line `gate rows from config.local.md: <checks>` naming the checks of your own gate run in step 6.1 that came from a local *Gate* row (replaced or added), checks only, absent when none did; take it from that run, not from `build.md`, since the local config can change after the last build round; the line `config.local.md overrides: <keys>` naming each of `auto_merge`, `merge` and `max_rounds` that came from the local config, keys only, never values, absent when none did; the test counts before and after; a link to the pack; and `Closes #<id>` (GitHub tracker).
3. `gh pr create --base main --head <branch>`. Record `pr` in `state.md`. When the job reaches this step with a PR already open (it went back to build from step 6.1 or 7.1), update that PR's body with `gh pr edit <pr> --body-file <file>` and create no second PR.
4. If the tier is in `auto_merge`, go to step 7. Otherwise set `waiting: approve` and tell the user the PR is ready for their review.

Done when: the PR is open, and either merging or waiting for the user.

## 7. Merge

On `approve`, or straight from step 6 for an auto-merge tier:

1. Run the gate once more in the worktree (`main` may have moved: rebase first if it did). If the checks of this run that came from a local *Gate* row differ from those the PR body names (step 6.2), add this run's line `gate rows from config.local.md: <checks>` (or `gate rows from config.local.md: none`) to the PR as a comment (`gh pr comment <pr>`) before merging.
   - When a check of this gate run fails, do not run `gh pr merge`. Leave the PR open and go to step 4 (Build) with the failing check's name and its output as the blocking charge (*A failing gate at step 6.1 or 7.1*).
2. `gh pr merge <pr> --squash --delete-branch`. Check it merged with `gh pr view <pr> --json state`.
3. **Check `main`:** jobs merged one after another can break `main` together even when each passed alone. In the job's worktree (its build cache is warm): `git fetch origin && git checkout --detach origin/main`, then run the gate: the merged gate, as in every other gate run. If it fails, create a `needs-triage` issue (tracker *Create*) naming this PR and the PRs merged since this branch was cut, with the failing output and, when a check of that run came from a local *Gate* row (replaced or added, failing or not), the line `gate rows from config.local.md: <checks>` naming those checks only; with no such check, leave the line out. Then write `factory/state/main.md` in the main checkout with `broken: true`, the issue link and the time. If it passes and `main.md` says broken, set `broken: false`.
4. From the main checkout: `wt remove factory/<id>-<slug> -y --reap --foreground`.
5. `state.md` stage `done` with its `steps` entry (*Every step*), `waiting: null`, and delete the handoff (*Handoff*).
6. **Suggest the next job:** end your report with `/factory <next>`, where `<next>` is the lowest-numbered open issue in this job's milestone (tracker *Backlog*) labelled `ready-for-agent`, not `in-factory`, not the milestone's parent issue (its spec or map), and with every issue under its *Blocked by* closed. Pick an issue labelled `priority: low` only when no other issue qualifies. Name its title beside it. If the milestone has none, say so and suggest the oldest such issue from the whole backlog, or nothing if there is none.
7. **Rule proposals:** after the merge report, when any of the job's `trial-<n>.md` has entries in `## Retro` with `decision: pending`, ask the user to keep or drop each one. Show each draft rule and the charge it came from. Nothing here changes the merge: it has already happened.
   - Kept: in the main checkout, `git fetch origin` and bring `main` up to `origin/main` first. When `## Rules` already holds the same rule text, don't add it again: write `kept as R<m>` with that rule's id. Otherwise add the rule to `CODE_STANDARDS.md` `## Rules` with the next id never used (after the highest in `## Rules` and `## Retired`, as they are on `origin/main` now). Commit and push it straight to `main` as an ad-hoc docs commit (`AGENTS.md`, *Worktrees*: work with no ticket).
   - Write `kept`, `kept as R<m>` when the id differs from the draft's, or `dropped` in each entry's `decision` line. Append one `events.md` line per decision, stage `pr` (`2026-12-04 10:42 [pr] foreman: rule R12 kept`), and push the pack to `main` with it.
   - A proposal the user doesn't answer keeps `decision: pending`; *Status of one job* asks about it later.

**A failing gate at step 6.1 or 7.1.** Append `<time> [pr] foreman: gate fail: <check>` to `events.md`. The build round this starts counts toward `max_rounds`. When the rounds are used up, set `waiting: rounds-exhausted` with the failing check as the open charge. Otherwise the job goes through step 5 (review) and step 6 again, so a medium or high job waits for `/factory approve` again. A job that changes no code skips the gate here too, as at every gate run (*Jobs that change no code*).

**A changed answer.** From the start of the first build round until the merge, when the owner changes an answer in `questions.md`: record it (*Every step*, *Questions*), update `spec.md` when the answer changes a criterion, and append `<time> [<stage>] foreman: answer changed: Q<n>` to `events.md`. When the change touches a criterion, start `factory-test-writer` with the change first, then sign off and freeze again (step 3c). Then go to step 4 with a blocking charge that has `spec-change: yes` and names the question, the old answer and the new one. Set no `waiting: spec-change` for it: the owner has ruled. The build round this starts counts toward `max_rounds`; when the rounds are used up, set `waiting: rounds-exhausted` with the change as the open charge. Otherwise the job goes through step 5 and step 6 again.

Done when: the PR shows `MERGED`, `main` passed the gate (or the breakage is filed), the worktree is gone, the job is `done`, the next job is suggested, and the user was asked about every rule proposal, each now kept, dropped or still `pending`.

## Jobs that change no code

A job whose output is data, docs or issues (for example, a migration) still runs every stage. Its build produces a reviewable artefact instead of code (such as `migration.md`), the gate is skipped and says so (at steps 6.1 and 7.1 too), and the review looks for mistakes and leaks in the artefact. Anything that publishes or can't be undone (creating issues, posting, deleting) happens only after the user approves, as `waiting: apply`, whatever the tier.

## Abandoning

When the user drops a job: tracker *Abandoned*, `state.md` stage `abandoned` with its `steps` entry (*Every step*), delete the handoff (*Handoff*), `wt remove` the worktree. The branch and pack stay on the remote as the record. Then suggest the next job as in step 7.6.
