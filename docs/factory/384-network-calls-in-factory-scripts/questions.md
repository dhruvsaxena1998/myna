## Open

## Answered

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
