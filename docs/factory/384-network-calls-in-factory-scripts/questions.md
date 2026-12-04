## Open

## Answered

### Q7: Should AC6's wrapper also stop a child that ignores TERM, and its children?

Trial 1 (C11) showed the wrapper first written in AC6 still blocks past its deadline on a child that ignores `SIGTERM`, and leaves a backgrounded grandchild running. A variant that puts the child in its own process group, sends `TERM` to the group, waits 2 s, then sends `KILL`, returned 124 in 3 s with nothing left running.

Answer: Yes. AC6 now names that variant. (user)

### Q8: Move the defaults to `config.md` so the two agent files can't drift?

Trial 1 (C4) noted the defaults are written out in both `factory-enrich.md` and `factory-builder.md`.

Answer: No. Keep them in both files, as the spec says (AC2, AC5, AC8). (user)

### Q4: Who makes sure the real run is under `caffeinate -i`?

AC7 put the rule in both agent files, but the script's real run happens at `waiting: apply`, and the foreman starts it (job #258's `events.md`: "foreman: apply.sh --apply started"). The foreman reads `SKILL.md`, not `factory-builder.md`, and AC8 keeps `SKILL.md` out of the diff. So a rule only the builder reads would cover its own dry runs, not the long run.

Answer: The script starts itself under `caffeinate -i` when it isn't already running under it, so every run is covered whoever starts it. That keeps Q3 (every run) and AC8 (two files only). Behaviour 4 and AC7 now say so. (enrich)

### Q5: Does the `perl` alarm wrapper in AC6 stop `gh`?

No. Tried on this Mac: `perl -e 'alarm shift; exec @ARGV' 2 gh api --input - /zen` with stdin held open ran 10 s, not 2. `gh` is a Go program, and Go ignores `SIGALRM` unless it asks for it. The same wrapper does stop `cat` (exit 142). Node's `spawnSync` `timeout` stopped the same `gh` call after 2 s (`SIGTERM`, `ETIMEDOUT`).

Answer: AC6 now gives a wrapper that forks, sends `SIGTERM` at the deadline and exits 124, and says why the bare alarm wrapper isn't enough. Checked: a held `gh` stops after 2 s with exit 124; `exit 3` passes through as 3; a child killed by a signal gives 128 plus the signal; a missing command gives 127. (enrich)

### Q6: What does the script do when a call fails after its last retry?

The spec bounded the retries but didn't say what happens after them.

Answer: It stops with a non-zero exit, names the call that failed, and says a re-run continues. That is what #258's `apply.sh` did ("stopped: nothing deleted; re-run to continue"), and Q1's re-run that skips done work is what makes the re-run safe. Added to Behaviour 3 and AC5. (enrich)

### Q3: What counts as a long run for `caffeinate -i`?

The issue says a long run goes under `caffeinate -i`, but not what "long" means.

- **A.** Every run of a script the job writes that makes network calls. Simple to check, and `caffeinate -i` costs nothing on a short run.
- **B.** Only a run expected to take more than some time (for example 5 minutes), which the spec states.

Recommendation: A, because enrich can check it without guessing a run's length.

Answer: A. Every run of a script the job writes that makes network calls goes under `caffeinate -i`. (user)

### Q1: Concrete numbers, or properties only?

The rule says what a script's network calls must have. Should it also give numbers?

Answer: Defaults a spec may override with a reason: each call times out after 60 s, at most 3 retries with 2, 4 and 8 s backoff, and a re-run skips work already done. factory-enrich checks the properties hold. (user)

### Q2: Which network calls does the rule cover?

Answer: Only scripts a job writes (such as `apply.sh`): factory-enrich checks the spec and the builder follows it. The foreman's own `gh` and `git push` calls are out of scope. (user)
