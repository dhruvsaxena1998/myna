## Tier

**High** (third retrial, after the owner's fourth build round). Target: the round 4 diff, `4f09c5c..HEAD` without `docs/factory`, with trial 3's blocking charges C37, C42, C43, C44, the owner's rulings Q26 (a) and Q27 (a) (AC71 to AC75), and quality C35, C39, C41, C45. Rows of `risk.md` the new lines match:

- User data loss (high): `Meetings::start` now empties an existing meeting folder, entry by entry.
- Stored data (high): the write-up ignores `stt_pick.json` and `endpoint.json` older than the meeting (`meeting::older`, by mtime); `Row.unread_pick`; a meeting failed with `meeting::UNREAD_PICK`.
- Concurrency (high): `Meetings::delete` returns the ids it deleted and the session drops exactly those; a new `notes` map under its own lock.
- IPC (medium): new command `meeting_stt_unsaved`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards. Any charge still open after this trial goes to the owner.

## Testimony

### Author witness

The oath in build.md `## Round 4`, unedited.
