# 06: Mute state and private segments

Tracked in GitHub: [milestone “07 · Browser extension”](https://github.com/dhruvsaxena1998/myna/milestone/10) and [#157](https://github.com/dhruvsaxena1998/myna/issues/157).
**Spec stories:** 19–24
**Depends on:** 05

Speech recorded while muted, or while mute state is unknown, stays out of the transcript until the user includes it.

**Code:** no module of its own: the mute timeline, the left-out lines and the mic's silence while muted in the call are in `meeting.rs` (story 05), the mute state arrives through `addon.rs` (story 07), the call app's mute is read by `calls.rs` (`MicWatch`, `BarWatch`) and `MicButton.swift` and `GatherBar.swift` in `swift/Sources/MynaSwift/`, and Keep my voice when muted is in `src/lib/MeetingNotes.svelte`; tests the mute tests in `meeting.rs`, `tests/extension/mute.node-test.mjs`.

## How it works today

- With the browser add-on connected, Myna follows the mute button of a Teams or Meet call and keeps a mute timeline for each meeting. When the add-on drops during a meeting, the state becomes unknown. ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- While Myna follows the mute button, the pill, the menu bar and the live card say "Mic live · mirrored from Teams" or "Muted · mirrored from Teams", or Meet. Otherwise they say "Mic live". ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- After the write-up, the lines of Me said while muted are left out of the notes. A run of them shows as one "Said while muted · left out" row with Include, and an included line keeps a "Said while muted" mark. ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164))
- Only lines said while muted are left out. A line whose mute state is unknown stays in the notes. ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164))
- Settings › Meeting notes › Keep my voice when muted has a switch for Teams and one for Google Meet. A switch that is on keeps those lines, in older meetings too, and the switches need the add-on. ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- A call page that this build does not know still sends its mute state, shown as "mirrored from the browser", and no switch keeps its muted lines. ([commit](https://github.com/dhruvsaxena1998/myna/commit/5e8ccdaebf55580606274d760fcadad92233aaa0))
- Without the add-on, while a meeting records, Myna reads the call app's mic button through Accessibility 4 times a second, in any browser: Google Meet's "Turn on microphone" means muted and "Turn off microphone" means live, in English only. While muted, the mic records silence of the same length and the call keeps recording. macOS can't tell this on its own: Meet keeps the mic open while muted. ([PR #584](https://github.com/dhruvsaxena1998/myna/pull/584))
- The Gather app keeps the mic while the user is muted in a conversation, and its buttons have no labels. Myna finds its toolbar by shape, two buttons that each have a menu, and reads the first one's look. It knows the look of Gather 2 as of December 2026. When a release changes it, Myna learns it after Gather has been off the mic for 10 seconds, which is muted and outside a conversation. When the toolbar can't be read, only Gather letting go of the mic counts as muted: a mute inside a conversation is then recorded. ([PR #584](https://github.com/dhruvsaxena1998/myna/pull/584))
- Browsers go by their mic button alone, Gather in a browser included: a browser also lets go of the mic after a voice search or when the call tab closes. Holding the mic alone says nothing. A button out of sight, such as Meet in another tab, keeps the last state read until the call ends ([story 05](05-meeting-capture.md)). ([PR #584](https://github.com/dhruvsaxena1998/myna/pull/584))
- While Myna reads the call app's mute, the pill, the menu bar and the live card say "Muted in <app>" or "Mic live in <app>". ([PR #584](https://github.com/dhruvsaxena1998/myna/pull/584))

### Requirements

- Lines said while muted, unless the user includes them or a switch keeps them, must stay out of Copy and out of all text sent to an AI provider. ([commit](https://github.com/dhruvsaxena1998/myna/commit/1909a68b3999abd5faa7b8f71564fedcad51c121), [PR #164](https://github.com/dhruvsaxena1998/myna/pull/164))
- Mic audio from a stretch that may be muted must never go to an [Endpoint](../../../../GLOSSARY.md#ai): Myna transcribes it on this Mac. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447))
- When the mute timeline and the mic track do not line up, none of the mic goes to an Endpoint. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d1fa46bce17bd4a92aa3fc790d0d7a5639519715))
- While the call app shows the user muted, the Gather app has let go of the mic, or the pill asks whether to keep recording after a call, the mic track must hold silence for that stretch: nothing said is kept. ([PR #584](https://github.com/dhruvsaxena1998/myna/pull/584))

### Decisions

None yet.

## Plan (history)

### Stories
- As a user, I want a mic-live indicator in the pill and menubar at all times while recording.
- As a user, I want a manual mute toggle and hotkey in Myna.
- As a user, I want muted or unknown speech collapsed, with Play and Include per segment.
- As a user, I want a per-app "always record mic" switch.

### Done when
- [ ] Mute timeline drives segment state (unmuted, muted, unknown)
- [ ] Collapsed groups with Play and Include; included keep a marker
- [ ] Nothing collapsed reaches any AI request (tested)
- [ ] Checked on a real call

### Open questions for you
- Is fail-safe "unknown = hidden" still what you want for apps without mirroring?
