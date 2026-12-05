---
tier: high
blocking: []
charges:
  C60: cured
  C61: cured
---
## Verdict

High tier. No blocking charges. C60 and C61 are cured; every charge from trials 1 to 3 is cured or ruled non-blocking.

## Tier

High, unchanged. Retrial of the round 4 diff (`0de008c..4c9d909`) on C61 (blocking) and C60 (quality). Round 4 was allowed by the owner past `max_rounds` (Q19).

## Testimony

Author: `build.md` Round 4. No fresh witness in a retrial.

## Charges from trial 3

One opus agent acted as Evidence and as reader, in `myna.trial-437` at `4c9d909`. `node --test tests/*.node-test.mjs`: 62 pass. Restoring round 3's `install-hook.sh` and `gate.sh` fails 3 tests (C52 identity, C60, C61).

| Charge | Result | Proof |
|---|---|---|
| C61 | fixed | Sandboxed HOME: global `.githooks` exits 1, "core.hooksPath is set to ".githooks" at global scope", no hook, value still set; global `/opt/x` exits 1; local and worktree-scope `.githooks` removed, then installed; default installs. C40 repeat: hostile branch's hooks did not run, main's hook did. |
| C60 | fixed | Fork window widened to 1 s, INT to the wrapper pid alone at 0.4 s, child ignoring TERM: exit 130, child gone. Same experiment on round 3's wrapper leaves the child alive. Deadline still exits 124 and kills a detached grandchild; INT exits 130. Both copies byte-identical (733 bytes). |

The exec'd check's signal mask is clear (INT, TERM, HUP unblocked) and it still receives INT. The real repo's git config has no `core.hooksPath` and `.git/hooks` holds only samples.

## New charges

None.

## Rebuttal

Not needed: no new charges.

## Ruling

By the judge agent (opus), verbatim.

C61: cured. Why: a global `.githooks` gives exit 1 with the scope and value named, installs no hook, and leaves the setting in place. A global `/opt/x` also exits 1. A `.githooks` set at local or worktree scope is removed and the hook is installed. That matches AC20 as amended by Q19(a). Restoring round 3's scripts fails the C61 test.
C60: cured. Why: with the fork window widened to 1 s, an INT sent only to the wrapper at 0.4 s gives exit 130 and leaves no child, even one that ignores TERM. Round 3's wrapper leaves that child alive in the same experiment. The deadline path still exits 124 and kills a detached grandchild. Both copies are byte-identical. 62 tests pass.
Blocking: none
