## Tier

**High** (fifth retrial, after the owner's sixth build round). Target: the round 6 diff, `e90cda0..b3c5402` without `docs/factory` and the precedents file, with trial 5's blocking charges C69, C70, C71, the owner's rulings Q34 (b) and Q35 (a) (AC76 changed, AC80 and AC81 added), and quality C72, C73/C77, C76. Rows of `risk.md` the new lines match:

- Stored data (high): the pick file's `started` now comes from the session (`Pending`, the unsaved map), not the database; `again` writes the previous column pick back when the file removal fails; the unread-pick failure text changes its suffix.
- Concurrency (high): `write_up` reads the pick under the database lock again; `file_pick` and `unsaved` take the caller's `&Connection`; `Meetings::stop` returns the start time.
- UI (medium): focus after the Transcribe again dialog opened from the list (Meeting.svelte).

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Precedents on the diff's paths: P4, P5, P6, P7. Any charge still open after this trial goes to the owner.
