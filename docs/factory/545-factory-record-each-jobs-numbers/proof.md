Run 2: 4 probes and 7 items carried. All 11 hold, and none is wrong or unproven, so nothing needs the owner. Run 1 had 13 probes, and 3 were wrong (A4, A12, A13). Q43, Q44 and Q45 changed the spec for those 3, and the spec now marks them settled.

## Run 2

This run reprobed A18, which is new. It also reprobed A2, A3 and A16, because Q44, Q45 and Q47 changed the criteria they back (AC9, AC10 and AC11) and design step 4. Every other `probe needed` item kept its text and criteria, so it is carried. A4, A12 and A13 are now `settled`. Their citations (proof.md:37, :96, :98 and :110), and proof.md:35 in A18, still say what the items say. They pointed at Run 1, which now starts lower in this file because Run 2 sits above it. Run 1's text is unchanged.

The live probes ran in two throwaway Claude Code sessions (v2.1.346, Haiku 5.5) in a private tmux server (`tmux -L probe545`) in the worktree. The receiving session was `claude --settings .scratch/probes/live/probe-settings.json --model haiku --name probe-recv-545`. The sending session, used for the message from another session, was `claude --model haiku --name probe-send-545`. Only the receiving session had the test hook, `hook.mjs`. It ran on `SessionStart`, `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop` and wrote one JSON line per event to `.scratch/probes/live/events.jsonl`. Each line held the event name, the time and the 8-character hashes of `session_id` and `agent_id`. It also held `agent_type` when that was a name, and the input's key names.

- For a prompt, the line held the leading tag as in Run 1 (`other` when the prompt doesn't start with `<`) and the 16-character hash of `prompt_id`. It also held the number of transcript lines whose `promptId` equals the `prompt_id` (`lineAtHook`).
- For a `Stop`, the line counted the transcript lines that carry a `promptId`. It grouped them by the hash of that id, the line `type`, `turnOrigin` and `promptSource` (when each is a name), whether the content holds a `tool_result` (read by its `type` field only), and whether `timestamp` parses.
- For a `SubagentStop`, the line held the number of `<project>/*/subagents/agent-<agent_id>.jsonl` files, with the hash of each one's session folder. It also held whether `agent_transcript_path` is one of those files, whether its file name is `agent-<agent_id>.jsonl`, and how many distinct assistant `message.id`s the files hold.

The only typed messages were the probe's own fixed prompts:

1. a Bash hash of `CLAUDE_CODE_SESSION_ID`;
2. a background agent that runs `sleep 20`;
3. `sleep 10` with `run_in_background` true;
4. a one-shot `CronCreate` task;
5. from the sending session, a `SendMessage` to `probe-recv-545`;
6. a background agent that runs `ping -c 20 127.0.0.1` twice, with `/clear` typed 14 s after it started, then the Bash hash again.

Both sessions were stopped with `tmux -L probe545 kill-server`, and `pgrep` found none left. Claude Code made a transcript folder for the worktree under `~/.claude/projects/`. Its three session files hashed to `30672a14` and `bb794b71`, the receiving session before and after `/clear`, and to `9f1cecad`, the sending session. The folder was then deleted.

### A2: `SubagentStart` and `SubagentStop` carry the parent session's `session_id`, the one the foreman's claim used

**Result:** holds

- Probe: prompt 1 wrote the hash of `CLAUDE_CODE_SESSION_ID` to `bashhash1.txt`, and prompt 2 started a background agent. After `/clear`, prompt 6 wrote `bashhash2.txt`.
- Command: `cat .scratch/probes/live/bashhash1.txt; grep -E '"a":"eca8e8b7"' .scratch/probes/live/events.jsonl`
- Output: `30672a14`, then `{"ev":"SubagentStart","s":"30672a14","a":"eca8e8b7","at":"general-purpose",…}` and `{"ev":"SubagentStop","s":"30672a14","a":"eca8e8b7","at":"general-purpose",…}`. After `/clear`, `bashhash2.txt` was `bb794b71`, the session id of the next `SessionStart` (`"src":"clear"`) and of the later prompts and stops.

### A3: `SubagentStop` fires for a background agent that finishes after the parent's turn has ended

**Result:** holds

- Probe: prompt 2's agent, started with `run_in_background` true, with the parent told to end its turn at once.
- Command: `grep -E '"a":"eca8e8b7"|"t":1797153527334' .scratch/probes/live/events.jsonl`
- Output: `{"t":1797153526669,"ev":"SubagentStart",…,"a":"eca8e8b7"}`, `{"t":1797153527334,"ev":"Stop","s":"30672a14",…}`, `{"t":1797153549022,"ev":"SubagentStop","s":"30672a14","a":"eca8e8b7",…,"files":[{"folder":"30672a14","isAtr":true}],"ids":2}`. The agent's stop came 21.7 s after the parent's `Stop`.

### A5: The transcript may lag at `Stop`, and a call missing at one `Stop` is in the file at the next one with the same `message.id`

**Result:** holds (carried from Run 1, unchanged)

### A6: Concurrent appends of single lines under 1 KB to one file from separate processes don't interleave on macOS APFS

**Result:** holds (carried from Run 1, unchanged)

### A7: `node` is on the path of the processes Claude Code starts for hooks in this repo

**Result:** holds (carried from Run 1, unchanged)

### A10: An assistant line in a transcript has a `timestamp` that the hook can compare with the claim time

**Result:** holds (carried from Run 1, unchanged)

### A11: The exact shape of a models.dev `tiers` entry (its threshold field and its cost fields)

**Result:** holds (carried from Run 1, unchanged)

### A14: Every transcript line of one `message.id` carries the call's final `usage`, so counting any one line of a call is right

**Result:** holds (carried from Run 1, unchanged)

### A16: `SubagentStart` and `SubagentStop` carry the same `agent_id` for one agent, also when a `/clear` comes between them

**Result:** holds

- Probe: prompt 6's background agent, with `/clear` typed while it ran. The hook also tried the design's lookup of the agent's files, `<project>/*/subagents/agent-<agent_id>.jsonl`, where `<project>` is the folder of `transcript_path` (design step 6, `SubagentStop`).
- Command: `grep '"a":"76c63db7"' .scratch/probes/live/events.jsonl`
- Output: `{"t":1797153785993,"ev":"SubagentStart","s":"30672a14","a":"76c63db7","at":"general-purpose",…}`, then `{"t":1797153799730,"ev":"SessionStart","s":"bb794b71","src":"clear"}`, then `{"t":1797153828488,"ev":"SubagentStop","s":"bb794b71","a":"76c63db7","at":"general-purpose","atrExists":true,"atrNameMatches":true,"files":[{"folder":"bb794b71","isAtr":true},{"folder":"30672a14","isAtr":false}],"ids":2}`.
- The agent hash is the same at start and stop, and the stop carries the new session id. The lookup found the agent's file in both session folders, and `agent_transcript_path` named only the new one, as A12 says. All 13 `SubagentStop` inputs of the run had an `agent_transcript_path` whose file name is `agent-<agent_id>.jsonl` (`"atrNameMatches":true`).
- Also seen, as in Run 1: after each of the 11 `Stop`s, a `SubagentStop` fired whose `agent_type` was not a name and whose `agent_transcript_path` didn't exist (`"atrExists":false`, no files found). The `SubagentStop` input also has a `prompt_id` key.

### A17: The `message.model` of a call in a transcript is the key models.dev uses for that model under `anthropic.models`

**Result:** holds (carried from Run 1, unchanged)

### A18: After a turn, the main transcript holds a user line for its prompt whose `promptId` is the hook input's `prompt_id`, with a `turnOrigin` and a `timestamp`; the line is not there yet when `UserPromptSubmit` runs

**Result:** holds

- Probe: the test hook recorded each prompt's hashed `prompt_id` and `lineAtHook`, and each `Stop`'s grouped `promptId` lines. After the sessions ended, `a18.mjs` matched each `UserPromptSubmit` with the first later `Stop` of the same session id that held a line with that `promptId` and a `turnOrigin`. It also matched each prompt with the final transcripts, and printed only hashes, fixed values and counts.
- Command: `node .scratch/probes/live/a18.mjs <project transcripts folder> .scratch/probes/live/events.jsonl`
- Output, one line per prompt (11 prompts, 2 session ids):
  - typed, 6 prompts: `"tag":"other","lineAtHook":0,"seenAtStop":"next","finalOrigin":"human","linesWithOrigin":1,"tsParses":true,"sameSession":true`. The session's first prompt had `"lineAtHook":"unreadable"`, because the transcript file didn't exist yet.
  - background agent reporting back, twice (before and after `/clear`): `"tag":"<agent-message",…,"finalOrigin":"peer",…`
  - background command finished: `"tag":"<task-notification>",…,"finalOrigin":"task_notification",…`
  - message from another session: `"tag":"<cross-session-message",…,"finalOrigin":"peer",…`
  - scheduled task: `"tag":"other","lineAtHook":0,"seenAtStop":"next","finalOrigin":"scheduled","linesWithOrigin":1,"tsParses":true,"sameSession":true`
- For every prompt, the line was not there at `UserPromptSubmit`. It was there at the next `Stop` of the same session, it was the only line of that `promptId` with a `turnOrigin`, and its `timestamp` parsed. In this run no prompt's user line lagged to a later `Stop`. AC8 still covers that case.
- Also seen:
  - The tool-result user lines of a turn carry the same `promptId` with no `turnOrigin` (`…|user|absent|absent|tr|ts`), and design step 6 skips those.
  - A `promptId` with no `UserPromptSubmit` (`a5f6a330…`) appeared with two user lines that have no `turnOrigin`. One has `promptSource` `system`.
  - In the sending session, which had no hook, the typed prompt's line had `turnOrigin` `human`.
- This run's tags match A4 as settled: the three prefixes for agent reports, notices and messages from other sessions, and no tag for a scheduled task.

## Run 1

The probes that need a live session ran in two throwaway Claude Code sessions (v2.1.346, Haiku 5.5), opened in a private tmux server in the worktree for the probe. The receiving session was `claude --settings .scratch/probes/live/probe-settings.json --model haiku --name probe-recv-545`, and the sending session, for the message from another session, was `claude --model haiku --name probe-send-545`. Only the receiving session had the test hook. It ran on `SessionStart`, `UserPromptSubmit`, `Stop`, `SubagentStart` and `SubagentStop` and wrote one JSON line per event to `.scratch/probes/live/events.jsonl`. Each line held the event name, the time, the 8-character hash of `session_id` and `agent_id`, `agent_type` when it is a name, and the input's key names. For a prompt, it also held the text up to the first `>` (at most 40 characters) when the prompt starts with `<`, and `other` otherwise. For `Stop` and `SubagentStop`, it held the count of lines per 16-character hash of each `message.id` in the transcript. The only typed messages were the probe's own fixed prompts. Both sessions were stopped with `tmux -L probe545 kill-server`.

### A2: `SubagentStart` and `SubagentStop` carry the parent session's `session_id`, the one the foreman's claim used

**Result:** holds

- Probe: in the session, a Bash command `printf %s "$CLAUDE_CODE_SESSION_ID" | shasum -a 256 | cut -c1-8 > .scratch/probes/live/bashhash1.txt`, then a background `general-purpose` agent. The same check ran again after each `/clear` (`bashhash2.txt`, `bashhash3.txt`).
- Command: `cat .scratch/probes/live/bashhash1.txt; grep Subagent .scratch/probes/live/events.jsonl`
- Output: `7b773596`, then `{"ev":"SubagentStart","s":"7b773596","a":"5442c3d1","at":"general-purpose"}` and `{"ev":"SubagentStop","s":"7b773596","a":"5442c3d1","at":"general-purpose",…}`. After the first `/clear`, `bashhash2.txt` was `863affdf`, and the next agent's start was `{"ev":"SubagentStart","s":"863affdf","a":"226768ff",…}`.

### A3: `SubagentStop` fires for a background agent that finishes after the parent's turn has ended

**Result:** holds

- Probe: the background agent of A2, started with `run_in_background` true, with the parent told to end its turn at once.
- Command: `grep -E 'Stop|SubagentStart' .scratch/probes/live/events.jsonl`
- Output: `{"t":1797150290352,"ev":"SubagentStart",…,"a":"5442c3d1"}`, `{"t":1797150291920,"ev":"Stop","s":"7b773596",…,"bg":1}`, `{"t":1797150302647,"ev":"SubagentStop","s":"7b773596","a":"5442c3d1",…}`. The agent's stop came 10.7 s after the parent's `Stop`.

### A4: A background agent's report, a scheduled task, a message from another session, and the notice of a background command or a Monitor, each either don't reach `UserPromptSubmit` or reach it with a fixed tag that a typed message never has

**Result:** wrong

- Probe: the test hook on `UserPromptSubmit`, in the receiving session only. The five cases were each made by a fixed prompt: a background agent (A2), `sleep 15` with `run_in_background` true, the Monitor tool watching for a file that the probe then created, three one-shot `CronCreate` tasks 2 minutes ahead, and `SendMessage` from the sending session to `probe-recv-545`.
- Command: `grep UserPromptSubmit .scratch/probes/live/events.jsonl`
- Output, the tag per case:
  - background agent reporting back: `"tag":"<agent-message from=\"a0ab56f95e6dd3ac1\">"`, then `"tag":"<task-notification>"` when it finished. The `from` value is the agent's id, so it changes per agent.
  - background command finished: `"tag":"<task-notification>"`.
  - Monitor fired: `"tag":"<task-notification>"`.
  - message from another session: `"tag":"<cross-session-message from=\"uds:/tmp/cc"` (cut at 40 characters; `from` is the sender's socket).
  - scheduled task, all three fires (at 14:01:00, 14:03:01 and 14:06:00): `"tag":"other"`, with the keys `cwd,hook_event_name,permission_mode,prompt,prompt_id,session_id,session_title,transcript_path`, the same as for each typed prompt.
- Also checked: whether the transcript already holds the prompt's user line when `UserPromptSubmit` runs, by matching the line's `promptId` to the input's `prompt_id`. For all 10 prompts after the check was added, typed or not, the hook found no such line (`"lineAtHook":null`). Afterwards, the transcript's user lines had `promptSource` and `turnOrigin` fields: `typed`/`human` for a typed prompt, `system`/`peer` for an agent message or a message from another session, `system`/`task_notification` for a notice, and `system`/`scheduled` for a scheduled task. A key-names-only scan printed these.

What is true instead: a scheduled task (and so a `/loop` iteration, which the docs put on the same path) reaches `UserPromptSubmit` as its prompt text with no tag. Its input has the same keys as a typed prompt, so at the time of the hook it can't be told apart from the owner typing. The other three cases have tags, and two of them carry an attribute, so the list must match prefixes: `<agent-message `, `<task-notification>` and `<cross-session-message `. The difference does show later in the transcript (`promptSource`, `turnOrigin`), but it is not there yet when the hook runs. A pasted typed message starts with a `<pasted_content id="…">` line (hooks docs, *UserPromptSubmit input*), so "starts with `<`" alone would mark the owner's paste as not typed.

This touches AC8 (its scheduled-task case can't be met with a tag) and the owner wait that slice 2 reads from `owner` (Q4, Q7): a scheduled task's prompt would be logged as `owner: true`. A Must-never item is touched only in that the A4 probe kept to its limits: it recorded only leading tags of its own sessions.

### A5: The transcript may lag at `Stop`, and a call missing at one `Stop` is in the file at the next one with the same `message.id`

**Result:** holds

- Probe: the test hook recorded, at each `Stop`, the hashed `message.id`s and their line counts in `transcript_path`. That gave 24 stops across the three session ids of the receiving session (before and after each `/clear`). Afterwards, a script compared each `Stop` with the final transcript, using each call's first `timestamp`.
- Command: `node .scratch/probes/live/a5.mjs <project transcripts folder> .scratch/probes/live/events.jsonl`
- Output: `{"session":"7b773596","stops":20,"callsInFile":34,"callsDatedBeforeAStopButMissingAtIt":19,…,"idsSeenWithFewerLinesAtStop":0,"idsAtStopNotInFileNow":0}` and `"laggedThenSeenAt":{"next":18}`. The other two sessions had `"laggedThenSeenAt":{"next":1}` each. Every call missing at a `Stop` while dated before it was in the transcript at the next `Stop` of the same session id. No id seen at a `Stop` was later missing or had more lines than at the `Stop`.
- Note: the lag is the usual case. The turn's last call was missing at 18 of the 19 stops that had a later stop. The last turn before a `/clear` keeps its lagging call in the old transcript, which no `Stop` reads again, because after `/clear` the hook gets a new `session_id` and `transcript_path` (`"neverInAnyStopDatedBeforeLastStop":1` for `7b773596` and `863affdf`). That call is lost, not counted twice.

### A6: Concurrent appends of single lines under 1 KB to one file from separate processes don't interleave on macOS APFS

**Result:** holds

- Probe: 100 Node processes, started at once, each appending 100 lines of 900 bytes (newline included) to one file with one `fs.appendFileSync` call per line, then a parse of every line.
- Command: `node .scratch/probes/A6/run.mjs` (three runs)
- Output, each run: `lines=10000 unique=10000 bad=0 trailing="" bytesPerLine=900`

### A7: `node` is on the path of the processes Claude Code starts for hooks in this repo

**Result:** holds

- Probe: a second `UserPromptSubmit` hook, `a7.sh`, that appends the result of `command -v node` to `.scratch/probes/live/a7.txt`.
- Command: `cat .scratch/probes/live/a7.txt`
- Output: `status=0 node=/Users/…/.local/share/mise/installs/node/lts/bin/node`
- Note: the hook inherits the `PATH` of the shell that started Claude Code, here one with mise active. A session started without mise on its path would not find `node`, which the wrapper's `command -v node` covers (AC17).

### A10: An assistant line in a transcript has a `timestamp` that the hook can compare with the claim time

**Result:** holds

- Probe: a script over every `.jsonl` under this repo's transcripts folder (main and agent files) that prints only counts.
- Command: `node .scratch/probes/A10/scan.mjs ~/.claude/projects/-Users-dhruv-shurutech-com-Dev-dhruvsaxena1998-myna`
- Output: `"files":874,"assistantUsageLines":37180,"timestampParses":37180,"timestampMissingOrBad":0`

### A11: The exact shape of a models.dev `tiers` entry (its threshold field and its cost fields)

**Result:** holds

- Probe: `curl` of `https://models.dev/api.json` into `.scratch/probes/A11/dl/`, then a script that prints the key names and types of `anthropic.models.claude-haiku-5-5.cost.tiers`.
- Command: `node .scratch/probes/A11/shape.mjs .scratch/probes/A11/dl/api.json`
- Output: `haiku tiers: [{"input":"number","output":"number","cache_read":"number","cache_write":"number","tier":{"type":"string","size":"number"}}]`, with the values `{"input":0.5,"output":2.5,"cache_read":0.05,"cache_write":0.625,"tier":{"type":"context","size":100000}}`. `models with tiers: 1 ["claude-haiku-5-5"]`, and there is one tier shape across all Anthropic models.
- The threshold is `tier.size`, with `tier.type` `"context"`, and the cost fields are the same four as the base `cost`. The builder reads the threshold from `tier.size`.

### A12: An agent's transcript holds every API call of the agent when its `SubagentStop` fires, so reading it once counts the agent whole

**Result:** wrong

- Probe: the test hook recorded, at each `SubagentStop`, the hashed `message.id`s in `agent_transcript_path`. After the sessions ended, a script compared each record with every `subagents/agent-<id>.jsonl` of the project folder, matched by the hash of the id in the file name.
- Command: `node .scratch/probes/live/agents.mjs <project transcripts folder> .scratch/probes/live/events.jsonl`
- Output:
  - `{"session":"7b773596","agent":"5442c3d1","idsNow":7,"stops":[{"idsAtStop":4,"missingAtStop":3},{"idsAtStop":5,"missingAtStop":2},{"idsAtStop":6,"missingAtStop":1},{"idsAtStop":7,"missingAtStop":0}]}`
  - `{"session":"863affdf","agent":"226768ff","idsNow":1,"stops":[{"session":"ab764c28","idsAtStop":1,"missingAtStop":1,…}]}` and `{"session":"ab764c28","agent":"226768ff","idsNow":1,…}`

What is true instead:

- One agent can fire `SubagentStop` several times, and its transcript gains calls after the first one. Agent `5442c3d1` stopped four times with 4, 5, 6 and then 7 calls. Its first stop missed 3 of its calls (see A13 for why it ran again).
- Two of those stops came 2.4 s apart in one wake (`t` 1797150975489 and 1797150977887), with a call added between them.
- An agent that runs across a `/clear` writes its transcript in two files: one under the old session's folder, holding the calls before the `/clear`, and one under the new session's folder. The `SubagentStop` after the `/clear` names only the new file. Agent `226768ff` had 1 call in each, and its stop saw only the new one.

This touches AC9 (a single read at `SubagentStop`), AC10 (a second `SubagentStop` writes nothing, so its calls are lost), AC11 (the `/clear` case counts only the calls after the `/clear`), AC14 (the `.done` marker as the record of what was counted), and the Must-never item "An API call is counted twice", failure state "a second `SubagentStop` for one agent". A per-agent record of counted `message.id`s, like `main.json`, would count each stop's new calls once. Reading every `agent-<id>.jsonl` of the agent, in both session folders, would cover the `/clear` split.

### A13: A second `SubagentStop` for one agent id is only a repeat, never a resumed agent with new calls

**Result:** wrong

- Probe: the test hook of A2. The background agent `5442c3d1` was told to run `sleep 45` (Claude Code ran it in the background), and later the parent was told to `SendMessage` the finished agent.
- Command: `grep '"a":"5442c3d1"' .scratch/probes/live/events.jsonl`
- Output (times, then events): `290352 SubagentStart`, `302647 SubagentStop` (4 ids), `341672 SubagentStart`, `344208 SubagentStop` (5 ids), then after the `SendMessage`: `974086 SubagentStart`, `975489 SubagentStop` (6 ids), `977887 SubagentStop` (7 ids).

What is true instead: an agent is resumed with new calls, firing `SubagentStart` and `SubagentStop` again with the same `agent_id`. This happens when its own background command finishes, which nobody asked for, and when the parent sends it a message. A repeat `SubagentStop` can also come with no `SubagentStart` between it and the last one, and still have new calls. It touches the same criteria as A12: AC9, AC10, AC11, AC14 and the failure state "a second `SubagentStop` for one agent". `agent-start` and `agent-stop` lines can repeat for one agent, which slice 2's owner wait (Q4) reads as the agent running.

Also seen: after almost every `Stop`, a `SubagentStop` fired with an `agent_id` that had no `SubagentStart`, no `agent_type`, and an `agent_transcript_path` that couldn't be read (`"atr":null`), 24 times in the run. AC10's "no agent record, writes nothing" covers these.

### A14: Every transcript line of one `message.id` carries the call's final `usage`, so counting any one line of a call is right

**Result:** holds

- Probe: the A10 script. For each `message.id` with more than one line, it compared the six numeric usage fields (`input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`, `ephemeral_5m_input_tokens`, `ephemeral_1h_input_tokens`) across the lines.
- Command: `node .scratch/probes/A10/scan.mjs ~/.claude/projects/-Users-dhruv-shurutech-com-Dev-dhruvsaxena1998-myna`
- Output: `"idsWithManyLines":13636,"allLinesEqualUsage":13636,"usageDiffers":0`

### A16: `SubagentStart` and `SubagentStop` carry the same `agent_id` for one agent, also when a `/clear` comes between them

**Result:** holds

- Probe: the test hook. A background agent ran `ping -c 20 127.0.0.1` twice in the foreground, with `/clear` typed 12 s after its start.
- Command: `grep -E '226768ff|SessionStart' .scratch/probes/live/events.jsonl`
- Output: `{"t":1797151122014,"ev":"SubagentStart","s":"863affdf","a":"226768ff",…}`, `{"t":1797151133706,"ev":"SessionStart","s":"ab764c28","src":"clear"}`, `{"t":1797151164961,"ev":"SubagentStop","s":"ab764c28","a":"226768ff",…}`. The agent hash is the same, and the stop carries the new session id, as AC11 expects.
- Note: this agent's transcript is split across the two session folders (A12).

### A17: The `message.model` of a call in a transcript is the key models.dev uses for that model under `anthropic.models`

**Result:** holds

- Probe: the A10 script listed the distinct `message.model` values of this repo's transcripts (a value that is not a name was printed only as `unsafe`). The A11 script checked each against `anthropic.models` in the `api.json` of A11.
- Command: `node .scratch/probes/A10/scan.mjs …; node .scratch/probes/A11/shape.mjs .scratch/probes/A11/dl/api.json`
- Output: `"models":{"claude-opus-5-5":31802,"claude-fable-5-2":1659,"claude-haiku-5-5":857,"claude-sonnet-5-5":2858,"unsafe":4}` and `claude-opus-5-5 isKey= true`, `claude-sonnet-5-5 isKey= true`, `claude-haiku-5-5 isKey= true`, `claude-fable-5-2 isKey= true`.
- Note: the 4 `unsafe` lines have the model `<synthetic>` (`type=string isSynthetic=true len=11`), with all four token fields 0 and a string `message.id`. These are lines Claude Code writes itself, not API calls, and `<synthetic>` is not a models.dev key. Under the design they become an `unknown` model with zero tokens and `"calls":1`. The builder can skip `<synthetic>` so they don't count as calls.
