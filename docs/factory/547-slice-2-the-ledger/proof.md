Run 3: 0 probes and 5 items carried from run 1. 5 hold, 0 are wrong, 0 are unproven. Nothing needs the owner. Since run 2, the spec settled A13 on run 2's probe and changed only wording in AC7 and *Risk* and citations in A4 and A21. The items still marked `probe needed` (A1, A2, A7, A8, A12) didn't change, and no criterion or design step they rest on changed. The `file:line` of the settled A4, A13 and A21 say what the items say. Those citations point at this file as run 2 left it: run 3 adds 24 lines above, so `proof.md:35` is now line 59, `proof.md:64` is line 88 and `proof.md:99` is line 123. Each earlier run's lead follows its heading.

## Run 3

### A1: `git rebase origin/main` keeps each step commit's author date and its `Factory-Stage` trailer

**Result:** holds (carried from Run 1, unchanged)

### A2: the log's order by `time` is the real order of `stop`, the next `prompt` and `claim`

**Result:** holds (carried from Run 1, unchanged)

### A7: in a job that changes code, only the foreman's step commits change nothing but pack files

**Result:** holds (carried from Run 1, unchanged)

### A8: each tier price in a pinned table is at least the base price of the same field

**Result:** holds (carried from Run 1, unchanged)

### A12: a hook's one-line append can be read half written only as the file's last line

**Result:** holds (carried from Run 1, unchanged)

## Run 2

Run 2: 1 probe and 5 items carried from run 1. 5 hold, 1 is wrong, 0 are unproven. The owner decides A13: a message sent while a turn runs reaches `UserPromptSubmit` inside that turn, before its one `Stop`, not after it. *Risk* already names that case, but it happens each time, not rarely. The other parts of A13 hold: a normal turn ends with `Stop`, and an interrupt or an API error fires none. A4 and A21 are now settled; their `file:line` and `gh pr merge --help` say what the items say.

### A1: `git rebase origin/main` keeps each step commit's author date and its `Factory-Stage` trailer

**Result:** holds (carried from Run 1, unchanged)

### A2: the log's order by `time` is the real order of `stop`, the next `prompt` and `claim`

**Result:** holds (carried from Run 1, unchanged)

### A7: in a job that changes code, only the foreman's step commits change nothing but pack files

**Result:** holds (carried from Run 1, unchanged)

### A8: each tier price in a pinned table is at least the base price of the same field

**Result:** holds (carried from Run 1, unchanged)

### A12: a hook's one-line append can be read half written only as the file's last line

**Result:** holds (carried from Run 1, unchanged)

### A13: `Stop` fires at the end of every turn that ends normally and not on Esc or an API error, and a message typed during a turn reaches `UserPromptSubmit` only after the turn ends

**Result:** wrong

- Probe: Claude Code 2.1.346 in headless mode (`claude -p`, which shows no folder trust prompt), in a separate git repository in `.scratch/probes/A13/repo`. It ran with `--settings` set to a file that sends `Stop`, `StopFailure` and `UserPromptSubmit` to a script that logs only the event name, its time and the first 40 characters of the probe's own prompt. `--setting-sources ""` kept the factory hooks out, so no job log was touched. The probe changed no Claude Code configuration.
- Commands and outputs:
  - A normal turn: `claude -p "Reply with the word ok." --model haiku --settings <file> --setting-sources ""`. Output: `UserPromptSubmit` at 04:52:38.600, `Stop` at 04:52:40.406.
  - An API error: the same with `ANTHROPIC_BASE_URL=http://127.0.0.1:9`. Output: `API Error: Connection refused`, then `UserPromptSubmit` at 04:52:46.825 and `StopFailure` at 04:52:47.661, with no `Stop`. Run with a model id that doesn't exist (`--model claude-no-such-model-1`), it printed "There's an issue with the selected model" and logged `UserPromptSubmit` and nothing else. `.claude/settings.json` registers no `StopFailure` hook (only `UserPromptSubmit` at line 39 and `Stop` at line 50), so the job log gets no line for either error.
  - An interrupt: `node .scratch/probes/A13/drive.mjs interrupt <settings> <log>`, which runs `claude -p --input-format stream-json --output-format stream-json` and asks for `sleep 12` through the Bash tool. 2 s after the tool call starts it sends the `interrupt` control request, which is what the Agent SDK sends for Esc. Output, run twice: `UserPromptSubmit`, `sent interrupt`, `result error_during_execution`, exit 1, with no `Stop`.
  - A message during a turn: `node .scratch/probes/A13/drive.mjs midturn <settings> <log>`. 2 s after the `sleep 12` tool call starts, it sends a second user message, "Also reply with the word two." Output, run twice: first run `UserPromptSubmit` (first message) 04:53:06.099, `sent second while sleeping` 04:53:09.215, `UserPromptSubmit` ("Also reply with the word two.") 04:53:20.768, `Stop` 04:53:21.865, one `result success` with the text `one\n\ntwo`. Second run: 04:54:51.529, 04:54:54.594, 04:55:04.912, `Stop` 04:55:05.988, the same single result.
- What is true instead: a message sent while a turn runs is taken into that turn when the running tool call ends. Its `UserPromptSubmit` fires then, before the turn ends, and the turn ends with one `Stop` that covers both messages. The log shows a `prompt` after a `prompt` with no `stop` between. That is the same sign as a lost `Stop` or an Esc in Q19's rule. So AC7 counts the time from the turn's start to the second `prompt` as `unknown` and marks owner wait and machine time partial, even though no line was lost. The `Stop` parts hold: a normal turn ends with `Stop`, an interrupt fires none, and an API error fires `StopFailure`, which the factory doesn't log, and no `Stop`.
- What it touches: AC7 (the clause on a later `prompt` with no `stop` between) and the *Must never happen* failure state "a `prompt` after a `prompt` … with no `stop` between". The case comes from normal use, not only from a lost line or an Esc, so `unknown` and partial show up in each job where the owner types while the foreman works. Owner wait still never covers a running turn (AC9), so it stays a lower bound. *Risk* (Q55) names this case already: "A message typed during a turn that reaches `UserPromptSubmit` before the turn's `Stop` reads as `unknown` and partial." The probe shows it is what always happens, not a rare risk. The owner decides whether that is still accepted.
- Not decided: the probe used headless mode and the SDK's interrupt, not the interactive app and its Esc key, because the interactive app in an untrusted folder stops at the trust prompt (run 1). The interactive queue of typed messages may behave differently. Running the three turns in an already trusted folder with the same logging hooks would decide it.

## Run 1

7 probes: 5 hold, 0 wrong, 2 unproven. The owner decides A4 and A13.

### A1: `git rebase origin/main` keeps each step commit's author date and its `Factory-Stage` trailer

**Result:** holds

- Probe: a temporary bare `origin` and a clone in `.scratch/probes/A1/`. Three commits on `job`, each with `GIT_AUTHOR_DATE` and `--trailer "Factory-Stage: s<i>"`. `main` moved two commits and was pushed and fetched. Then `git rebase origin/main`.
- Command: `bash .scratch/probes/A1/run.sh .scratch/probes/A1`, which compares `git log --date=iso-strict --format='%h %ad %(trailers:key=Factory-Stage,valueonly,separator=%x2C)' origin/main..job` before and after.
- Output: before `5130cff 2026-12-03T13:00:00Z s3`, `28a7a22 2026-12-02T12:00:00Z s2`, `7f9a96d 2026-12-01T11:00:00Z s1`. After `793987b 2026-12-03T13:00:00Z s3`, `1beec27 2026-12-02T12:00:00Z s2`, `8a072ac 2026-12-01T11:00:00Z s1`. The hashes changed, so the commits were rewritten. The dates and trailers match: `SAME`.

### A2: the log's order by `time` is the real order of `stop`, the next `prompt` and `claim`

**Result:** holds

- Probe: a script that reads each `factory/state/*/log.jsonl` in the main checkout, read only. It counts the lines whose `time` is lower than the line before, and the `prompt` lines whose `time` is lower than the last `stop` of the same session before them in the file.
- Command: `node .scratch/probes/A2/a2.mjs <main checkout>/factory/state`
- Output: `{ files: 1, lines: 107, backwards: 0, claimBack: 0, nonClaimBack: 0, promptBeforeStop: 0 }`. Only #547's log exists today: 1 `claim`, 33 `stop`, 30 `prompt`, 22 `agent-start` and 21 `agent-stop`. The claim's window before its append is real (scripts/factory-claim.mjs:24 and :71), but no hook line fell inside it in this log.

### A4: a commit pushed right before `gh pr merge --squash` is part of the merge, and no required check holds the merge

**Result:** unproven

- Probe, the protection part: `gh api repos/<owner>/<repo>/branches/main/protection`, `gh api repos/<owner>/<repo>/rulesets` and `gh api repos/<owner>/<repo>/branches/main --jq .protected`.
- Output: `Branch not protected (HTTP 404)`, `[]` and `false`. No required check or ruleset holds a merge to `main`. This part holds.
- Probe, the merge part: not run. It needs a throwaway PR on the GitHub repo: a branch other than this job's, a push and a merge. The proof works only on the job's branch. The PRs merged so far don't settle it either: the last commits of #551, #549 and #540 were pushed 9 to 66 minutes before their merges (`gh pr view <n> --json mergedAt,commits`), never right before.
- Why it matters: GitHub updates a PR's head after a push asynchronously. A merge called at once might squash the head from before the push and leave `ledger.md` out without any error. AC numbers that rely on the ledger reaching `main` with the merge rest on this.
- What would decide it: the owner allows one throwaway PR, with its base and head both throwaway branches (not `main`): push a commit to the head, run `gh pr merge --squash` at once, and check that the squashed commit's tree holds the pushed file. Repeat it a few times, since the result depends on timing. Separately, gh 2.106.0 has `gh pr merge --match-head-commit <sha>`, which refuses the merge when the PR's head is not the pushed commit, so a stale head would fail with an error instead of merging without the ledger. That is a design choice for the spec review, not a probe result.

### A7: in a job that changes code, only the foreman's step commits change nothing but pack files

**Result:** holds

- Probe: for `origin/factory/518-transcribe-while-you-talk-cut` and `origin/factory/545-factory-record-each-jobs-numbers`, list each commit from the merge base with `origin/main` (no merges) as `pack` (every path under `docs/factory/`), `code` (any path outside it) or `empty`, with its subject.
- Command: `bash .scratch/probes/A7/a7.sh <worktree>`
- Output: 518 has 43 commits, 32 `pack` and 11 `code`. 545 has 41 commits, 36 `pack` and 5 `code`. Each `pack` commit has a step commit's subject (`Factory 518: …` or `factory 545: …`, for example `68a056a8 pack factory 545: build round 1, gate passed`). Each test-writer and builder commit is `code`: `1ee8f791 code Tests first for #518: 53 red`, `c817e5c5 code Tests first for #545: 19 red`, `4abaa4a0 code Factory job log: the claim, the hooks and the day's prices (#545)`. No commit is `empty`. One `code` commit has a step-like subject, `9d29b35a code Factory 518: Transcribe while you talk moves to Understand's Speech-to-text (Q45)`. It changes code, so it is never taken for a step commit that lacks its trailer.

### A8: each tier price in a pinned table is at least the base price of the same field

**Result:** holds

- Probe: a script that reads each `prices:` line of `factory/state/*/state.md` and the table in `factory/state/prices.md` (rows with `Above` above 0 against the same model's `Above` 0 row). It compares each of the five fields of each tier with the base price.
- Command: `node .scratch/probes/A8/a8.mjs <main checkout>/factory/state`
- Output: `{ tables: 2, tierFields: 10, bad: 0 }`. Only one model has a tier today, `claude-haiku-5-5` above 100000, both in #547's `state.md` and in `prices.md`: `{"input":0.5,"cache_write_5m":0.625,"cache_write_1h":1,"cache_read":0.05,"output":2.5}` against a base of 0.1, 0.125, 0.2, 0.01 and 0.5.

### A12: a hook's one-line append can be read half written only as the file's last line

**Result:** holds

- Probe: two writer processes, each appending 5,000 lines with the real `appendLine` of `scripts/factory-state.mjs` (one `appendFileSync` per line), with a padding of random length up to a maximum. A third process reads the whole file in a loop until both writers end. It counts the reads where any line other than the last fails to parse, and the reads whose last line has no newline.
- Command: `bash .scratch/probes/A12/run.sh .scratch/probes/A12 <max>`, run 3 times with 300 bytes, 3 with 2,000, 2 with 8,000, once with 20,000 and once with 64,000.
- Output: each run printed `badReads: 0`, `finalLines: 10000`, `finalBad: 0`. The 300-byte runs printed `reads` of 429, 330 and 398. Across about 2,060 reads, none showed a torn line at all, not even as the last line (`partialLast: 0`). A run with lines up to 200,000 bytes ended with Node's `ERR_STRING_TOO_LONG` on the 1 GB file. That is the probe's own reader limit, not a torn line.

### A13: `Stop` fires at the end of every turn that ends normally and not on Esc or an API error, and a message typed during a turn reaches `UserPromptSubmit` only after the turn ends

**Result:** unproven

- Probe tried: an interactive `claude --model haiku` (Claude Code 2.1.346) under `tmux`. It ran in a separate git repository in `.scratch/probes/A13/repo`, whose `.claude/settings.json` sent `Stop` and `UserPromptSubmit` to a script that logs only the event name and time. The factory hooks find no `factory/state` there, so no job log or claim in the main checkout would be touched. The plan was to send one prompt and let it end, send one and press Escape, then send one and type a second message while it ran.
- Output: Claude Code stopped at its folder trust prompt: "This folder configures hooks that can run commands without asking … Trusting this folder loads .claude/settings.json". Accepting it changes the user's Claude Code configuration, and only the owner can do that. The prompt was cancelled and the session killed (`pgrep` shows no process left). An API error can't be forced from a script at all.
- Seen in #547's real log, which bears on the rule but doesn't decide A13: twice a `stop` follows a `stop` with no `prompt` between (log lines 30 and 31, 15:04:09 and 15:04:50; lines 49 and 50, 15:18:54 and 15:21:13). The session's transcript, read for entry types only, shows that each of these turns began with an owner `!` shell command (`<bash-input>` then `<bash-stdout>`, `turnOrigin` human) typed after the earlier `stop`, not during a turn. The command fired no `UserPromptSubmit`, and the model's reply to it ended in a `Stop`. So an owner action can start a turn with no `prompt` line. The design treats a `stop` that ends a gap as `unknown` and marks owner wait partial (design.md, *The log*, the `stop` case), so the owner's wait before such a command counts as `unknown`, not owner wait. No line in this log is a `prompt` that arrives while a turn runs (`promptWhileRunning: 0`).
- What would decide it: the owner trusts the probe folder, or runs the three turns in an already trusted folder with the same two logging hooks: end one turn normally, press Esc during a second, type a message during a third, then read the order of the logged events. Forcing an API error needs a broken network or an invalid key during a turn.
