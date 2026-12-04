# 09: Speakers and transcript

Tracked in GitHub: no milestone yet; see the [milestones](https://github.com/dhruvsaxena1998/myna/milestones).
**Spec stories:** 30–35, 38
**Depends on:** 05

Speakers separated automatically; rename once and the whole meeting follows; remembered voices suggested later.

## How it works today

Not filled yet: the backfill job writes this section from shipped work. Until then, read *Plan (history)* below.

## Plan (history)

### Stories
- As a user, I want speakers separated on the system track.
- As a user, I want to rename a speaker once, hearing their longest clips, and merge split speakers.
- As a user, I want remembered voices suggested in later meetings until I confirm.
- As a user, I want to play any segment and export Markdown or text.

### Decisions
- Speaker names are sent to the AI as the transcript shows them, so a Summary can say who owns what (decided 2026-11-17, story 16). A rename changes the input of every chunk that speaker is in, so the next Summary run re-does those chunk notes.

### Done when
- [ ] Diarization runs with the chosen model
- [x] Rename, hear their clips, merge (the milestone “Speaker editing”, 2026-11-18)
- [ ] Remember and suggest voices across meetings (the issue “04: Remember a named voice and suggest it in later meetings” (milestone Speaker editing))
- [ ] Checked on a real multi-person call

### Open questions for you
- Default diarizer: Who (Desert Ant) or Sortformer?
