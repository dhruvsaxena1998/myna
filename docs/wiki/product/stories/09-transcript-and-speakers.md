# 09: Speakers and transcript

Tracked in GitHub: [milestone “Speaker editing”](https://github.com/dhruvsaxena1998/myna/milestone/29).
**Spec stories:** 30–35, 38
**Depends on:** 05

Speakers separated automatically; rename once and the whole meeting follows; remembered voices suggested later.

**Code:** Rust `speakers.rs`, with diarization in `runtime.rs` (story 03); UI the transcript and speaker popover in `src/lib/Meeting.svelte`; tests the speaker tests in `tests/meetings.spec.ts`, Rust tests in `speakers.rs`.

## How it works today

- After a meeting is written up, Myna tells the voices on the other side apart and labels them Speaker 2, Speaker 3 and on, in the order they first speak. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f55f9872078bb9bdb08429c9fca40bf234cdb274), [PR #166](https://github.com/dhruvsaxena1998/myna/pull/166))
- The voice model is the one picked in Settings › Meeting notes, for example Who, which needs macOS 15 or later, or Sortformer. Myna falls back to Sortformer when the picked one is not downloaded or does not load. ([commit](https://github.com/dhruvsaxena1998/myna/commit/cb65004ed281c8fb6acb6ca30f9f8a5cca42f649))
- When the browser add-on reads the call's captions in Teams or Google Meet, a voice takes the name that a clear majority of its captions carry. The user's own captions never name a voice. When the add-on finds no captions, the meeting page says that the voices are numbered. ([PR #166](https://github.com/dhruvsaxena1998/myna/pull/166), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff), [commit](https://github.com/dhruvsaxena1998/myna/commit/eb901ce10f30a4aa5aa9d37540c16d3a69824351))
- A click on a speaker's name in the transcript opens a popover to rename them. Every line of theirs in the meeting, Copy and each saved Summary version then show the new name. ([commit](https://github.com/dhruvsaxena1998/myna/commit/8a5ad5638a402e429a853202583c42550cdcc722), [commit](https://github.com/dhruvsaxena1998/myna/commit/37aa5ef86aac887c5f6545dfb370778e4b35f6ad), [PR #230](https://github.com/dhruvsaxena1998/myna/pull/230))
- The popover plays the speaker's three longest paragraphs, and each one stops at its end. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2593c0d7e31555f8824ab9ddd6a927dafd4f8c91), [PR #230](https://github.com/dhruvsaxena1998/myna/pull/230))
- Merge into, or a rename to another speaker's name, joins two speakers into one after a confirm that says their lines can't be told apart again. ([commit](https://github.com/dhruvsaxena1998/myna/commit/8f0da90925e325c2efd18efe403c606d820c0974), [PR #230](https://github.com/dhruvsaxena1998/myna/pull/230))

### Requirements

- A rename changes the lines of that one meeting only. ([#375](https://github.com/dhruvsaxena1998/myna/issues/375))
- Me can't be renamed, and no speaker gets an empty name or the name Me. ([#375](https://github.com/dhruvsaxena1998/myna/issues/375))
- A clip to hear is never a line that was left out of the notes. ([#376](https://github.com/dhruvsaxena1998/myna/issues/376))
- When the voice model fails or is missing, the meeting keeps its Me and Them transcript and its page says why. ([PR #166](https://github.com/dhruvsaxena1998/myna/pull/166))

### Decisions

- **A speaker's name is stored in a new nullable `segment.label`, and `segment.speaker` stays Me or Them.** Why: an older Myna still reads Me and Them, and shows the label as the line's name. ([PR #166](https://github.com/dhruvsaxena1998/myna/pull/166), [PR #230](https://github.com/dhruvsaxena1998/myna/pull/230))
- **The [AI provider](../../../../GLOSSARY.md#ai) gets the speaker names as the transcript shows them.** Why: a Summary can then say who owns which item. ([plan](#plan-history), [commit](https://github.com/dhruvsaxena1998/myna/commit/37aa5ef86aac887c5f6545dfb370778e4b35f6ad))
- **A rename also changes the name in saved Summary versions, as a whole name only, and never changes the word "Them" there.** Why: no regenerate is needed after a rename, and "Them" is also an ordinary word. ([commit](https://github.com/dhruvsaxena1998/myna/commit/37aa5ef86aac887c5f6545dfb370778e4b35f6ad))
- **A merge is a rename onto a name another speaker has, and the page can't undo it.** Why: Myna does not keep the voice model's turns, so it can't split the two voices again. ([PR #230](https://github.com/dhruvsaxena1998/myna/pull/230), [#377](https://github.com/dhruvsaxena1998/myna/issues/377))
- **Writing a meeting up again, by Try again or Transcribe again, sets its speaker labels from the start, so renames are lost.** Why: the PR accepts this until Myna remembers named voices. ([PR #230](https://github.com/dhruvsaxena1998/myna/pull/230))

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
