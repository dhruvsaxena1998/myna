## Tier

**High** (seventh retrial, after the owner's eighth build round). Target: the round 8 diff, `1c26763..79e835e` in `src-tauri`, with trial 7's blocking C81/C82 (one defect). Rows of `risk.md` the new lines match:

- Stored data (high): `again` puts a held pick back in memory and the pick file when the commit fails.
- Concurrency (high): the put-back runs under the database lock `again` holds.

No UI file changed. Panel: correctness, compatibility, architecture, security, evidence, standards. Precedents: P4, P5, P6, P7.
