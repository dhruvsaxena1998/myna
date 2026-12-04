# Trial 2: job #384, retrial

## Tier

Low, as trial 1. Retrial on the charges of trial 1 only (C1, C2, C3, C10, C11, C12) plus the round 2 diff; Evidence re-checks them, a judge rules.

## Evidence

The fix is commit 9990d15. Runs in a fresh temp dir:

- **C10, C1:** the `MYNA_CAFFEINATED` guard from `factory-builder.md:27`, as a script's first line, ran once and exited 0. No loop (trial 1: 6 runs).
- **C11, C2:** the wrapper from `factory-builder.md`, matched byte for byte, 1 s deadline:

  | Child | Exit | Time | Orphans |
  |---|---|---|---|
  | `sh -c 'trap "" TERM; sleep 30'` | 124 | 3 s | none |
  | `sh -c 'sleep 30 & wait'` | 124 | 3 s | none |
  | `sh -c 'exit 3'` | 3 | 0 s | none |
  | `true` | 0 | 0 s | none |

- **C3, C12:** `factory-builder.md:22` now says to write a marker (job id and step name) into the title or body and to list or search for it before creating again; `factory-enrich.md:24` says the spec must name that method.

No new charges. `verify.md`: 8/8 proved, AC6 and AC7 re-checked against the new text.

## Rebuttal

Not needed: the charges are the author's own fixes, re-tested.

## Rulings

- **C10: acquitted (correctness).** `factory-builder.md:27` has the `MYNA_CAFFEINATED` guard as the script's first line and says why; the guarded script ran once (trial 1: 6 runs).
- **C1: acquitted (quality).** Same fix as C10.
- **C11: acquitted (correctness).** The wrapper puts the command in its own process group, sends TERM to the group, waits 2 s, sends KILL, exits 124. Matched byte for byte: 124 in 3 s with no orphans on both hang cases; `exit 3` gives 3, `true` gives 0. The fix the user chose for AC6 (Q7).
- **C2: acquitted (quality).** Duplicates C11; same evidence.
- **C3: acquitted (quality).** `factory-builder.md:22` names the method (a marker with the job id and step name in the title or body, listed or searched before creating again); `factory-enrich.md:24` requires the spec to name it.
- **C12: acquitted (quality).** Duplicates C3.

C4 was not retried: the user rejected it (Q8).

## Verdict

Tier low. No blocking charges. 8/8 criteria proved.
