---
tier: high
blocking: [C61]
charges:
  C41: cured
  C50: cured
  C51: cured
  C52: cured
  C53: cured
  C60: guilty
  C61: guilty
---
## Verdict

High tier. Blocking: C61. All five trial-2 charges are cured.

- C61 (compatibility, guilty, spec-change): `install-hook.sh` silently removes a global `core.hooksPath=.githooks`, changing the user's other repos; goes to the user, since the fix changes Q18 and AC20.

## Tier

High, unchanged. Retrial of the round 3 diff (`ed0e85c..c1f34f8`) on C50, C52, C53 (blocking) and C41, C51 (quality).

## Testimony

Author: `build.md` Round 3. No fresh witness in a retrial.

## Charges from trial 2

One opus agent acted as Evidence and as security and correctness reader, in `myna.trial-437` at `0de008c`. `node --test tests/*.node-test.mjs`: 61 pass.

| Charge | Result | Proof |
|---|---|---|
| C50 | fixed | `Fixes.svelte:13` changed to `invoke<Fix[]>(cmd, { keyy })`: fail, "invoke("fix_add") passes keyy, which the command does not take (it takes key)". Renaming `fix_add`'s `key` on the real tree names `Fixes.svelte` and `Correct.svelte`. |
| C51 | fixed | The `go` helper added to `Meetings.svelte`: fail, "an invoke call passes a command name that is not a string literal, in go; list go…". |
| C52 | fixed | INT during a 1 s pause after `fork`: exit 130, nothing left. INT 1.5 s into a 3 s deadline with a child that ignores TERM: exit 130. Removing `alarm 0` turns the gate test red. The two wrapper copies are byte-identical. |
| C53 | fixed | Temp repos, sandboxed HOME: global `/opt/other` and local `other-hooks` exit 1, name scope and value, write no hook; worktree-scope `.githooks` removed, then installed; default installs. C40 repeated: hostile branch's hooks did not run. Outside a git checkout `prepare` exits 0. |
| C41 | fixed | The nyc note sits above the UI table (`coverage.md:85`). |

The real repo's git config has no `core.hooksPath` at any scope and `.git/hooks` holds only samples.

## New charges

### C60: the fork-window guard in the deadline wrapper exits without stopping a child that already exists
- prosecutor: correctness
- class: quality
- where: scripts/gate.sh:32; .claude/agents/factory-builder.md:32
- evidence: `stop` starts with `exit $_[0] unless $p`. A signal after `fork` returns in the parent but before `$p` is assigned leaves the child running. A Ctrl-C to the whole group is fine (the child is still in the group); only INT, TERM or HUP sent to the wrapper's pid alone hits it. The window is about one Perl op.
- experiment: widened the window in a temp copy (`select undef,undef,undef,1` after fork in the parent), INT to the wrapper pid at 0.4 s: exit 130, the child (ignoring TERM) still alive.
- spec-change: no

### C61: `pnpm install` silently deletes a global `core.hooksPath=.githooks`, which changes the user's other repos
- prosecutor: security
- class: compatibility
- where: scripts/install-hook.sh:10-12
- evidence: sandboxed HOME, `git config --global core.hooksPath .githooks`, `scripts/install-hook.sh`: exit 0, "push hook: installed", the global value is gone, no message. `.githooks` is a common convention; a global one serves every repo. Q18 (a) and AC20 say "every scope", so the code matches the spec.
- experiment: done
- spec-change: yes. Remove only the worktree and local scopes; fail with the scope-and-value message for global and system, as for any other value.

## Rebuttal

No rebuttal for C60 or C61: the builder has not seen them.

## Ruling

By the judge agent (opus), verbatim.

C41, C50, C51, C52, C53: cured.

C60: guilty (quality, not blocking)
- why: `stop` begins with `exit $_[0] unless $p` (scripts/gate.sh:32, .claude/agents/factory-builder.md:32). With the fork window widened in a temp copy, INT sent to the wrapper's pid at 0.4 s exited 130 and left the child, which ignores TERM, still running. The window is about one Perl op, and a Ctrl-C to the whole process group still stops the child.
- next: block INT, TERM and HUP with `POSIX::sigprocmask` before `fork` and unblock them once `$p` is assigned. The child unblocks or resets them itself. Apply the change to both copies and keep them byte-identical.

C61: guilty (compatibility)
- why: in a sandboxed HOME with `git config --global core.hooksPath .githooks`, `scripts/install-hook.sh` (lines 10-12) exits 0, prints "push hook: installed", and silently removes the global value. That changes how every other repo on the machine runs hooks. The code does what AC20 and Q18 (a) say ("every scope"), so the fault is in the spec decision, not the build.
- next: remove `.githooks` only at the worktree and local scopes. At the global and system scopes, fail with the same scope-and-value message as for any other value, and change the AC20 wording and the Q18 answer to match.
- spec-change: yes

Blocking: C61. To the user: C61.
