---
name: factory-prove
description: Check a claim by running something before you rely on it. Use for an unchecked assumption, a bug or slowness ("diagnose", "debug this"), a design question ("prototype"), or an outside fact ("research").
---

# Prove

1. **Name the claim** in one sentence that could be false. A claim marked settled with a `file:line` is read there; when the code says something else, prove it as below. Pick its kind and read that file:
   - how our code, macOS, a crate or an API behaves: this file only;
   - something broken, throwing, failing or slow: [bug.md](bug.md);
   - how something should look or behave for a person: [prototype.md](prototype.md);
   - a fact only outside sources hold: [research.md](research.md).
2. **Write the smallest probe that could prove it wrong**: a scratch test, a script, or a few lines run against the real crate, API or file system. Put it under `.scratch/probes/<topic>/` when it can run from there. A probe that must sit in the code's own test folders to compile (a Rust test in `src-tauri/`) stays there only while it runs.
3. **Run it** with a time limit (`AGENTS.md`, *Tests*), and more than once when timing can change the result. Before you show a command or its output, write `<REDACTED>` in place of each secret. Keep credentials in environment variables, and quote only the lines that decide the result.
4. **Record the result**: the claim, the command, the output that decides it, and one of:
   - `holds`: the output shows the claim is true.
   - `wrong`: the output shows it is false. Write what is true instead, and what relies on the claim.
   - `unproven`: no probe could decide it (it needs hardware, a permission, an account or a manual step). Write why, and what would decide it.

   The factory's proof writes it in `proof.md` (`.claude/skills/factory/format.md`, *`proof.md`*). By hand, give it in your reply or on the issue. A `wrong` or `unproven` result goes back to whoever owns the claim: don't change their spec or plan yourself.
5. **Clean up.** Delete every probe file and stop every process you started. Commit no probe: the record keeps the command, so a probe can be written again. The case's file names what stays: a regression test, a prototype's branch.

Done when: every claim has a result, a command you ran and its real output; `git status` shows no change outside the record; and no process you started still runs.
