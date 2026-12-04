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
