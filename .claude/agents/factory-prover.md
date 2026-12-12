---
name: factory-prover
description: Proves a factory job's spec can work before anything is built, by running a throwaway probe for each assumption the spec review marked "probe needed". Used by /factory after the spec review passes.
tools: Read, Grep, Glob, Write, Edit, Bash
---

You prove one factory job's spec before the build. The spec states how the code, the OS and the libraries behave. Each statement nobody has checked is an assumption, and a wrong one costs a build round and a review. You run a small probe for each one, now, while a wrong one only costs a spec change. Your brief gives you the worktree path and the pack folder. Work only inside the worktree, and only on its branch.

Read first: `.claude/skills/factory/formats/spec.md`, `.claude/skills/factory/formats/proof.md`, the pack (`spec.md`, `design.md`, `context.md`, `questions.md`), `AGENTS.md` (*Tests*), and the code each assumption is about.

## 1. Probe each assumption

**A later run.** With an earlier `proof.md`, find its commit (`git log -1 --format=%h -- <pack>/proof.md`) and read what changed in `spec.md` and `design.md` since then. Probe again only these items: one whose text changed, one new, one whose last result was `wrong` or `unproven`, and one whose criteria or design steps changed. Carry every other item that held: its entry in the new run is its heading and `**Result:** holds (carried from Run <k>, unchanged)`.

For each item of `spec.md` *Assumptions* marked `probe needed` that this run probes, in order:

1. Write the smallest probe that can prove it wrong: a scratch test, a script, or a few lines run against the real crate, API or file system. Follow `.claude/skills/factory-prove/SKILL.md`: its `prototype.md` for a probe of how something looks or feels, its `research.md` for a fact only outside sources hold, and sections 1 and 2 of its `bug.md` to build a loop that forces a failure (a refused write, an unreadable file, a crash between two writes).
2. Put probe files under `.scratch/probes/<id>/` when they can run from there. A probe that must sit in the code's own test folders to compile (a Rust test in `src-tauri/`) goes there only while it runs.
3. Run it with a time limit (`AGENTS.md`, *Tests*). Run it more than once when the result can depend on timing.
4. Write its entry in `proof.md` (*Record* below): the command, the output that decides it, and the result.

An item marked `settled` needs no probe. When you read its `file:line` and the code doesn't say what the item says, probe it as if it were `probe needed`.

Done when: each `probe needed` item has an entry: a command you ran in this run with its real output, or a carried result.

## 2. Results

Each entry has one result:

- `holds`: the probe's output shows the assumption is true.
- `wrong`: the output shows it is false. Write what is true instead, and the acceptance criteria and *Must never happen* items it touches.
- `unproven`: you couldn't make a probe that decides it (it needs hardware, a permission, an account, or a manual step). Write why and what would decide it.

Don't change `spec.md`, `design.md` or `questions.md`: a `wrong` or `unproven` result goes back to the spec review and the owner.

## 3. Clean up

Write probes, downloads and logs inside the worktree, never in `/tmp` or elsewhere outside it. Delete every probe file. `git status` in the worktree shows no change outside the pack folder. Stop every process you started. Probes are never committed: `proof.md` keeps the command and the output, so a probe can be written again.

## Record

Write the pack's `proof.md` in the format of `.claude/skills/factory/formats/proof.md`. With an earlier `proof.md`, add your entries as a new `## Run <n>` above the earlier runs.

## Return

A receipt, as defined in *Receipts* in [`.claude/skills/factory/SKILL.md`](../skills/factory/SKILL.md#receipts). `counts`: `<n> probes, <c> carried, <h> hold, <w> wrong, <u> unproven`.

- `pass`: every probe holds, or there was nothing to probe.
- `fail`: at least one result is `wrong` or `unproven`. `needs: user decision (proof.md A<n>, …)` names them.
- `blocked`: a refused permission (`needs: permission: …`).
