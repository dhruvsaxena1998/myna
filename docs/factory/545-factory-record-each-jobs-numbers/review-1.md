---
tier: low
blocking: []
findings:
  F1: follow-up
  F2: follow-up
---

## Verdict

Tier: low. No row of `risk.md` above *Low* matches: the diff touches no file under `src/`, `src-tauri/` or `extension/`. Its `spawnSync` calls start `git` and `caffeinate` from a dev script, and its writes go to the factory's own gitignored state, not a user's data (`spec.md` *Risk*). No blocking findings. The two standards findings are follow-ups in [#550](https://github.com/dhruvsaxena1998/myna/issues/550).

The reviewed range is `94317dc2..9f9293c1`.

## Frozen tests

```
19 frozen tests unchanged
```

## Spec

No findings. The diff does what Q9 says: a local log of numbers per job through hooks, with the stage at each event, the owner and not-owner marking, token counts per model, the day's prices pinned at intake, and one file set per job, with no text stored. The reviewer checked each `[reading]` criterion in the code or docs: AC14 (the counted record is written before the append), AC17 (the four hook entries, the silent wrapper, the kept `SessionStart` entry), AC21 (the timeout and `caffeinate -i`), AC22 (`SKILL.md`, intake, `format.md`, `config.md`), AC23 (the `GLOSSARY.md` *Factory* entries and their *Avoid* lines), AC25 (the order of the claim's writes) and AC26. The three wiki pages say what `context.md` asks. Every changed file traces to a criterion, to the `package.json` scripts `context.md` names, or to ADR 0006, which `context.md` lists under *New ADR*. `node --test` on the claim, state and prices tests: 10 pass, 0 fail.

## Standards

No rule of `CODE_STANDARDS.md` has `paths` that match a changed file, so the reviewer checked `smells.md` only.

### F1: The job-id check is repeated five times

- axis: standards
- where: .claude/hooks/factory-log.mjs:70, .claude/hooks/factory-log.mjs:77, .claude/hooks/factory-log.mjs:100, scripts/factory-claim.mjs:42, scripts/factory-prices.mjs:37
- failure: Each site tests the id with its own `/^\d+$/`. A change of the id format needs five edits, and a missed site accepts or refuses the wrong ids.
- source: Duplicated code.
- ruling: follow-up. A smell with no failure today; filed in #550.

### F2: The token-field list is spelled out in two files

- axis: standards
- where: .claude/hooks/factory-log.mjs:243, scripts/factory-prices.mjs:21
- failure: A token class added to one file and not the other drops that class from a cost with no error.
- source: Data clumps.
- ruling: follow-up. A smell with no failure today; filed in #550.

## Correctness

No findings. The reviewer also applied `security.md`, because hook input reaches file paths. Only hashes, `NAME`-checked names and integer counts reach any file; the prompt is used only for a prefix test. Every path piece from hook input is a hash, a digit-only job id or an agent id that matches `/^[A-Za-z0-9_-]{1,64}$/`, checked before use. An agent goes to its start record's job, and a session's claim counts only when the job's `session` file names it. The wrapper sends all output to `/dev/null` and always exits 0. A message id is counted once, and each record is written through a temporary file and a rename. The reviewer named three windows the spec accepts (Q6, Q13, Q52) and filed none: a hook killed between a record write and its line loses that event's calls, a killed hook's lock stays up to 30 s, and the stale-lock takeover needs a killed hook and two stops in the same instant.

## Manual checks

None.
