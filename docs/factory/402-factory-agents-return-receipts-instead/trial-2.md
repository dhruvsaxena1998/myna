# Trial 2: retrial of round 2 (#402)

Target: round 2's diff (`754446d`) plus the charges left from `trial-1.md`. Tier: **low** (unchanged; still Markdown only). Panel: evidence (Verify for AC1–AC27, and the C1/C3 experiment again). Retrial scope: C1, C3, S2 and the spec changes AC13, AC26, AC27.

## Charges carried from trial 1

C1 (guilty, correctness), C3 (guilty, quality), S2 (guilty, security; spec changed by the user in Q13). Blocks as in `trial-1.md`.

## Evidence

### Verify

27/27 proved by reading; matrix in `verify.md` *Round 2*.
- C1: `SKILL.md:60` (step 1.4) and `SKILL.md:87` (step 3) give the router the current local time; `factory-router.md:10` lists it in the brief, `:29` uses it for the `events.md` line.
- C3: `factory-router.md:27` "Set `heartbeat` to the time in your brief (`YYYY-MM-DDTHH:MM:SS`). Change nothing else in `state.md`."
- S2: `factory-builder.md:26` lists processes in `build.md` "by pid and command name, paths relative to the worktree, no absolute paths or flag values (the full command goes only on the receipt's `next` line)"; "in full" is gone; `:34` puts `left running: <pid> <command>` on `next`. `grep /Users build.md`: no match.

### Experiment (coordinator; haiku given round 2's `factory-router.md`, Read/Grep/Glob/Edit/Write only)

Post-enrich run with `Current local time: 2026-12-03T17:46:54` in the brief, on a fixture `state.md` with `spec`, `enrich`, `research`:
- `events.md` line: `2026-12-03 17:46 router: builder sonnet, prosecutor sonnet, judge opus` (correct time, format.md shape).
- `state.md`: `heartbeat: 2026-12-03T17:46:54`; the three old entries kept, `builder`/`prosecutor`/`judge` added; `frontmatter()` (`factory/dashboard/server.mjs:22`) parses all six keys.

## Rebuttal

Not needed: the author's round 2 fixes are the subject; Evidence's results above are the record.

## Ruling (judge, opus; verbatim)

```
C1: acquitted
- why: SKILL.md:60 (step 1.4) and SKILL.md:87 (step 3) now give the router the current local time, and factory-router.md:10 and :29 use it. In the Trial 2 haiku run, given `2026-12-03T17:46:54`, the router wrote `2026-12-03 17:46 router: ...`, the correct time in the format.md:50 shape.
- next: none

C3: acquitted
- why: factory-router.md:27 now says "Set `heartbeat` to the time in your brief (`YYYY-MM-DDTHH:MM:SS`)", which matches format.md:81. In the Trial 2 run, `state.md` ended with `heartbeat: 2026-12-03T17:46:54`, and server.mjs:22 parsed all six `models` keys.
- next: none

S2: acquitted
- why: factory-builder.md:26 now lists processes "by pid and command name, paths relative to the worktree, no absolute paths or flag values", and "in full" is gone. The full command goes only on the receipt `next` line (:34), as Q13 and AC13 now require. `grep /Users build.md` found no match.
- next: none
```

Remarks:
- SKILL.md:87 (step 3) doesn't repeat the time format (`date +%Y-%m-%dT%H:%M:%S`) the way step 1.4 does. factory-router.md:27 names the format, so this is not a charge.

## Verdict

Tier **low**. No blocking charges. Left in the record from trial 1, not blocking: C2 (unproven, quality: no rule for a missing or malformed receipt) and S1 (unproven; mitigated by AC26's guard line). No architecture debt filed, no precedents proposed.
