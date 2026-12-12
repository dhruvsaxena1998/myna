# 13: Data and retention

Tracked in GitHub: [milestone “Quality of life”](https://github.com/dhruvsaxena1998/myna/milestone/27).
**Spec stories:** 58–61
**Depends on:** 05

Everything in one folder; media deleted after N days on request; transcripts kept.

**Code:** Rust `storage.rs`, with Keep history in `trace.rs` (story 04); UI `src/lib/ClearAll.svelte`; tests `tests/history.spec.ts`, Rust tests in `storage.rs` and `trace.rs`.

## How it works today

- Myna keeps meetings, models and settings in one data folder. Settings › General › Your data shows its path, with Show in Finder. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d494b002f1c4f5979d2f979b88725a248ae34df8), [commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f))
- A meeting can be deleted from the Meetings list or from its own page, after a confirm. Its transcript, summaries, chat and audio go with it. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f222162838e79010cb7a8dc9e59e12533e5f4b69), [commit](https://github.com/dhruvsaxena1998/myna/commit/ee6af91a1d9f95113cd183f4e1ca5107be686b47), [commit](https://github.com/dhruvsaxena1998/myna/commit/7689538ebd921c8304cf616fee802852b0a2ec88))
- Clear all on the Meetings list deletes every meeting, after a confirm that says it can't be undone. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f222162838e79010cb7a8dc9e59e12533e5f4b69))
- Voice typing history deletes one dictation at a time, and Clear all in Voice typing history or [Stats for nerds](../../../../GLOSSARY.md#stats) deletes them all after a confirm. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ec95775b9bd40bd4b039b289231ee3a6d0319d08), [commit](https://github.com/dhruvsaxena1998/myna/commit/edac303eec3c6343aabcb63ee1034006c589686c))
- Keep history in Voice typing history is Forever by default, or 24 hours, 3 days, 7 days or 1 month. An older dictation loses its text and leaves the history, and Stats for nerds keeps its numbers. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ec8c0b3b32ea4b344368ac1ea3f8b7e2736abe01))

### Requirements

- Delete and Clear all never touch a meeting that is still recording or being written up. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f222162838e79010cb7a8dc9e59e12533e5f4b69))
- An older Myna still opens a database that a newer Myna wrote, so a migration only adds. ([commit](https://github.com/dhruvsaxena1998/myna/commit/eae5f7736d6b8c6b8824d5575a5e2eefb9e3f852))

### Decisions

- **A dev build uses its own data folder, Myna Dev, copied once from Myna, and the models stay shared.** Why: each dev run migrated the installed database, and an older installed build then refused to open it. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e10cee8fbd3d4f7cc64b1c23dcf1ab12ffd3a71a))
- **Deleting a meeting leaves its Markdown file.** Why: the file is in the user's own folder by then. ([#251](https://github.com/dhruvsaxena1998/myna/issues/251), [PR #254](https://github.com/dhruvsaxena1998/myna/pull/254))
- **When Keep history wipes a dictation's text, it keeps the word count and the removed fillers.** Why: the Stats for nerds overview then reads the same. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ec8c0b3b32ea4b344368ac1ea3f8b7e2736abe01))

## Plan (history)

### Stories
- As a user, I want delete-media-after-N-days with transcripts kept, and per-meeting delete of media.

### Done when
- [ ] Retention never touches transcripts, summaries or chats (tested)
- [ ] Per-meeting delete asks for confirmation

### Open questions for you
- none yet
