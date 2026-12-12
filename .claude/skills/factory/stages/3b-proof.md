# 3b. Proof

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

The proof shows that the spec can work before anything is built. Set `stage: proof` (*Every step*).

When `spec.md` *Assumptions* has no item marked `probe needed` (or the spec has no *Assumptions*, as before #521), write `proof.md` with the line `Nothing to probe.`, append `<time> [proof] foreman: nothing to probe` to `events.md`, and go on below.

Otherwise start `factory-prover` with the worktree path and the pack path. It runs a throwaway probe for each assumption, writes `proof.md`, deletes the probes and returns a receipt.

- **`pass`** (every probe holds): go on below.
- **`fail`** (a result is `wrong` or `unproven`): the spec rests on something false or unchecked. For each such entry, write an open question in `questions.md` with the probe's output, what it means for the criteria it names, and your recommended spec change. For an `unproven` entry, the options include accepting it as a known risk, which `spec.md` *Risk* then names. Set `stage: enrich` and ask them (*Every step*, *Questions*, *Asking*). Once each one is answered, run the spec review again from the next cycle number: the spec changed, so it must pass a clean cycle, then the proof runs again (step 3 → 3b).
- **`blocked`**: see *Permissions*.

Then go to step 3c.

Done when: `proof.md` exists, and every probe holds or the owner accepted it as a known risk.
