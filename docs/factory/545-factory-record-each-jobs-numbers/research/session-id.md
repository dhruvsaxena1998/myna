# Session ids: hooks, shell commands, /clear and /compact

Checked on 2026-12-13 by the foreman and the owner, in sessions of this repo.

## Answer

A shell command sees the session id in `CLAUDE_CODE_SESSION_ID`, and it is the id hooks get as `session_id`. `/clear` gives a new id, and a shell command sees the new id at once. `/compact` keeps the id. So a `claim` command run by the foreman and a hook see the same session in every case.

## Evidence

- In the foreman's session, `CLAUDE_CODE_SESSION_ID` was the name of the session's transcript file, and every record in that file carried it as `sessionId`. Hooks name that file in their `transcript_path` input.
- The owner ran `echo $CLAUDE_CODE_SESSION_ID` in a throwaway session, then `/clear`, then the same command. The id changed, and the new id was the name of the newest transcript file.
- The owner ran the same check around `/compact`. The id stayed the same. That session's transcript file held 104 records, all with that one id, and one compaction marker.
- The newest transcript file in the project folder can belong to another session when jobs run in parallel: in the `/compact` check it was another job's file. A session is never found by recency, only by its own id.

## Models.dev prices

Checked on 2026-12-13: `https://models.dev/api.json` (about 7 MB) lists each Anthropic model under `anthropic.models.<id>.cost` with `input`, `output`, `cache_read` and `cache_write` in dollars per million tokens, and a `tiers` list for a higher price above a context size (`claude-haiku-5-5`, above 100,000 tokens). There is one `cache_write` price, the 5-minute one. For `claude-opus-5-5` it is 5 for an input price of 4.
