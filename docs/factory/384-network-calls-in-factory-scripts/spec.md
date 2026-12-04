---
id: 384
title: "Network calls in factory scripts get timeouts and retries"
issue: https://github.com/dhruvsaxena1998/myna/issues/384
created: 2026-12-04
---

## Problem

In job #258, `apply.sh` hung twice on a `gh` call that had no timeout. About 4 of the 4 h 50 min the apply took went to those hangs (#382). Nothing in the factory asks a script a job writes to bound its network calls, so the next job's script can hang the same way, and the user waits on it.

## Behaviour

1. A job's spec describes a script that makes network calls (such as an `apply.sh` that creates issues with `gh`).
2. factory-enrich checks that the spec gives every network call in that script three properties: a timeout, a bounded number of retries with backoff, and a re-run that skips work already done. The defaults are a 60 s timeout per call and at most 3 retries, waiting 2, 4 and 8 s. A spec may set other numbers if it says why.
3. factory-builder writes the script to those properties, with the spec's numbers when it gives them and the defaults when it doesn't. When a call still fails after its last retry, the script stops with a non-zero exit, names the call that failed, and says a re-run continues from there.
4. Every run of such a script goes under `caffeinate -i` (Q3), so the Mac doesn't sleep partway through. The script starts itself under `caffeinate -i` when it isn't already, because the foreman, not the builder, runs it at `waiting: apply` (Q4).

It is a rule in two agent files, `factory-enrich.md` and `factory-builder.md`. There is no shared library.

## Acceptance criteria

- **AC1** `.claude/agents/factory-enrich.md` has a check that every network call in a script the job writes has a timeout, a bounded number of retries with backoff, and a re-run that can't duplicate work.
- **AC2** That check gives the defaults (60 s timeout per call; at most 3 retries with 2, 4 and 8 s backoff; a re-run skips work already done) and says a spec may override them only with a stated reason.
- **AC3** That check says a retry or re-run of a call that writes (creates, comments, closes, pushes) must first find out whether the earlier attempt landed, so it never makes the same thing twice.
- **AC4** The check says a spec whose job writes no script, or whose scripts make no network calls, passes it with no change.
- **AC5** `.claude/agents/factory-builder.md` tells the builder to write every network call in a script the job writes to the spec's numbers, or the defaults of AC2 when the spec gives none, and that when a call still fails after its last retry the script exits non-zero, names the failed call and says a re-run continues.
- **AC6** `factory-builder.md` says macOS has no `timeout` command and names what to use instead: the caller's own timeout (Node's `spawnSync`/`execFileSync` `timeout` option, `curl --max-time`), and for a command with no timeout flag of its own, such as `gh`, a wrapper that sends `SIGTERM` at the deadline. It also says the bare `perl -e 'alarm shift; exec @ARGV'` wrapper does not stop `gh`, because a Go program ignores `SIGALRM` (Q5), and gives one that does, which also stops a child that ignores `SIGTERM` and the child's own children (Q7): `perl -e '$t=shift; $p=fork // die; if(!$p){setpgrp 0,0; exec @ARGV or exit 127} $SIG{ALRM}=sub{kill TERM=>-$p; select undef,undef,undef,2; kill KILL=>-$p; waitpid $p,0; exit 124}; alarm $t; waitpid $p,0; $s=$?; kill KILL=>-$p; exit($s & 127 ? 128+($s & 127) : $s >> 8)' 60 gh …`.
- **AC7** Both files say every run of a script the job writes that makes network calls goes under `caffeinate -i`, with no length threshold. `factory-builder.md` says the script starts itself under `caffeinate -i` when it isn't already running under it, so a run the foreman or the user starts is covered too.
- **AC8** The change adds no shared script or library: the diff outside the pack touches only `factory-enrich.md` and `factory-builder.md`.

## Out of scope

- The foreman's own `gh` and `git push` calls (Q2).
- A shared apply or retry library (#382 dropped it).
- Changing `apply.sh` from job #258 or any other finished job's script.
- A test harness that runs a job's script against a hanging stub; each job's own spec decides how its script is tested.

## Expected risk

Low. The diff touches only agent definitions (docs), which match no row of `.claude/skills/trial/risk.md` above *Low*.
