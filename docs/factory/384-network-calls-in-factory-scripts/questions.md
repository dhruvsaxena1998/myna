## Open

## Answered

### Q1: Concrete numbers, or properties only?

The rule says what a script's network calls must have. Should it also give numbers?

Answer: Defaults a spec may override with a reason: each call times out after 60 s, at most 3 retries with 2, 4 and 8 s backoff, and a re-run skips work already done. factory-enrich checks the properties hold. (user)

### Q2: Which network calls does the rule cover?

Answer: Only scripts a job writes (such as `apply.sh`): factory-enrich checks the spec and the builder follows it. The foreman's own `gh` and `git push` calls are out of scope. (user)
