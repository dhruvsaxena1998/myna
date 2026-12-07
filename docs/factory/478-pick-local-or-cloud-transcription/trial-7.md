## Tier

**High** (sixth retrial, after the owner's seventh build round). Target: the round 7 diff, `b3c5402..f495a98` in `src-tauri`, with trial 6's blocking charges C78, C79 and quality C80. Rows of `risk.md` the new lines match:

- Stored data (high): `again` clears the `stt_pick` column inside a transaction that commits only after the pick file is removed.
- Concurrency (high): the transaction runs under the database lock `again` holds.

No UI file changed, so ui and ux don't sit. Panel: correctness, compatibility, architecture, security, evidence, standards. Precedents on the diff's paths: P4, P5, P6, P7. Any charge still open after this trial goes to the owner.
