# Build

## Round 1

### What changed

- `.claude/agents/factory-enrich.md`: a seventh check, **Network calls**. It asks the spec to give every network call in a script the job writes a timeout, bounded retries with backoff and a re-run that can't duplicate work (AC1), with the defaults and the override-with-a-reason rule (AC2), the check that a write landed before a retry (AC3), the pass for a job with no such script (AC4), and `caffeinate -i` on every run (AC7).
- `.claude/agents/factory-builder.md`: a **Network calls in a script the job writes** block before the gate. It gives the spec's numbers or the defaults (AC5), the check that a write landed (AC3's rule for the builder), the non-zero exit that names the failed call and says a re-run continues (AC5), the script starting itself under `caffeinate -i` (AC7), and the macOS timeout substitutes with the fork-and-`SIGTERM` `perl` wrapper and why the bare alarm wrapper fails on `gh` (AC6).
- No other file outside the pack changed (AC8). `README.md` is unchanged: this changes factory agents, not anything a Myna user sees.

### Oath (author witness)

1. **Architecture:** Two agent definitions changed, both markdown an agent reads. Before: factory-enrich ran six checks and factory-builder had no rule for a script's network calls. After: enrich runs a seventh check on the spec pack (`spec.md`, `questions.md`), and the builder reads a rule it follows when it writes a job's script. No code, no state, no entry point changed. The script's real run at `waiting: apply` is started by the foreman, so the `caffeinate -i` rule sits in the script itself (Q4).
2. **Why this approach:** The spec fixes it: a rule in two agent files, no shared library (#382, AC8). Inside that, the enrich check is a numbered item beside *Complete* so it is run with the others; the builder text is one short block, not a separate file, because every build round that writes a script needs it.
3. **Assumptions:** (a) An agent follows a rule written in its own definition; if it doesn't, a script can still hang, and only review catches it. (b) `gh` keeps ignoring `SIGALRM` and stops on `SIGTERM`; checked below. (c) `perl` ships with macOS; if Apple drops it, the wrapper fails with "command not found" and the builder has to use Node's `timeout` instead.
4. **Races & failure:** Nothing runs from this change itself. The rule it writes asks for the failure handling: a call that still fails stops the script with a named call and a re-run that skips done work. No Myna data is touched, so an older Myna build is not affected.
5. **Proof:** Before the edit, `grep -c` for `60 s`, `2, 4 and 8 s`, `caffeinate -i`, `SIGALRM`, `landed` and `no network calls` gave 0 in both files. After: each phrase is in the file its AC names (`60 s`, `2, 4 and 8 s`, `caffeinate -i`, `landed` in both; `no network calls` in enrich; `SIGALRM`, `spawnSync`, `curl --max-time`, `exit non-zero` in builder). The wrapper, read from `factory-builder.md` itself and run as `perl -e "$W" 2 gh api --input - /zen` with stdin held open, exits 124 after 2 s; `perl -e "$W" 5 sh -c 'exit 3'` exits 3; a missing command exits 127. `git diff --name-only main` lists the two agent files and pack files only (AC8).
6. **Blast radius:** factory-enrich reads every future spec with the new check; a spec with no script passes it unchanged (AC4). factory-builder carries the block into every round; it applies only when a job writes a script with network calls. The foreman's own `gh` and `git push` calls are not covered (out of scope, Q2).
7. **Not tested:** Whether enrich and the builder really follow the new text on a real job; that shows on the next data job. The wrapper's exit for a child killed by a signal (128 plus the signal) I did not re-run; enrich checked it (Q5).

### Gate

gate skipped: no code changed. The diff touches only `.claude/agents/factory-enrich.md`, `.claude/agents/factory-builder.md` and pack files.

Test counts: unchanged (no test run, no test added).

## Round 2

Fixes C10 and C1 (caffeinate guard), C11 and C2 (process-group wrapper, AC6 as the user changed it) and C3 and C12 (how to find out whether a write landed). C4 is left as it is, as the user ruled.

### What changed

- `.claude/agents/factory-builder.md`: the `caffeinate -i` bullet now explains that `caffeinate` execs the command, which leaves nothing in the process tree to check. It gives the guarded one-liner (`MYNA_CAFFEINATED`) to use as the script's first line (C10, C1). The wrapper is now AC6's process-group one-liner, copied character for character, and its sentence describes what it does: its own group, `SIGTERM` to the group, a 2 s wait, then `SIGKILL` and exit 124 (C11, C2). The idempotence bullet names the method: a marker in the title or body, listed or searched for before creating again (C3, C12).
- `.claude/agents/factory-enrich.md`: one sentence saying the spec names that marker method (C3, C12).

### Oath (author witness)

1. **Architecture:** Same two agent definitions as round 1, and nothing else. The builder's network-calls block now gives two runnable snippets (the caffeinate guard and the wrapper) and the marker method. Enrich's check 7 now asks the spec to name the marker method. No code, state or entry point changed.
2. **Why this approach:** The fixes are the ones the trial ruled and the user took. I looked for the caffeinate parent process and rejected that check because C10 showed `caffeinate` execs the script, so there's no parent to find. An env var is the only signal that survives the exec. For idempotence, a marker in what the script makes works with any `gh` write. A local state file would miss a write that landed after a timeout.
3. **Assumptions:** (a) Nothing else in the environment sets `MYNA_CAFFEINATED`. If something did, the script would run without `caffeinate`, and the Mac could sleep partway through. (b) The command the wrapper runs doesn't move its children out of its process group. If it did, the group kill would miss them. (c) `gh` list or search finds a just-created item. Search indexing can lag, so the builder should prefer `list` with a filter. I didn't write that down because it's a per-job choice.
4. **Races & failure:** The marker check races a write that lands after the check. The 60 s timeout plus a fresh list before every retry narrows that window but doesn't close it. Between the wrapper's group `SIGTERM` and its `SIGKILL`, the child has 2 s to clean up. No Myna data is touched.
5. **Proof:** Before the edit, `grep -c` gave 0 for `setpgrp` and `MYNA_CAFFEINATED` and `marker` in the builder, and 0 for `marker` in enrich. After the edit, each gives 1. AC6's perl string, pulled from `spec.md` with a regex, is found verbatim in `factory-builder.md`. I pulled the wrapper from `factory-builder.md` and ran it with a 1 s deadline. Each run had my own 10 s cap that would kill it by PID, and the cap never fired:
   - `sh -c 'trap "" TERM; sleep 30'`: rc 124 after 3.1 s, no `sleep 30` left.
   - `sh -c 'sleep 30 & wait'`: rc 124 after 3.1 s, no `sleep 30` left.
   - `sh -c 'exit 3'`: rc 3 at once. `true`: rc 0 at once.

   I ran a script whose first line was the guarded snippet copied from `factory-builder.md`, as `./caf.sh a b`. It ran once (one line in its output file), `args=a b`, `MYNA_CAFFEINATED=1`, and `pmset -g assertions` showed `caffeinate` holding an assertion during the run. rc 0.
6. **Blast radius:** As in round 1: enrich reads every future spec, and the builder carries the block into every round. Only jobs that write a script with network calls are affected.
7. **Not tested:** The wrapper on a real hanging `gh`. Round 1 ran the older wrapper against `gh api` with stdin held open, and I didn't repeat that run. Whether agents follow the text on a real job. A child that moves its children to a new session.

### Gate

gate skipped: no code changed. The diff touches only `.claude/agents/factory-enrich.md`, `.claude/agents/factory-builder.md` and pack files.

Test counts: unchanged (no test run, no test added). Grep checks: 4 failing, then 0 failing.

Processes left running: none.
