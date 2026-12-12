# 07: Browser extension (Teams, then Meet)

Tracked in GitHub: [milestone “07 · Browser extension”](https://github.com/dhruvsaxena1998/myna/milestone/10) and [#155](https://github.com/dhruvsaxena1998/myna/issues/155).
**GitHub:** milestone "07 · Browser extension"
**Spec stories:** 20, 36
**Depends on:** 05 (and the core of 06, built here as ticket 2)

A Chromium extension mirrors the mute button, records only the call tab's audio and reads caption speaker names, sending them to Myna over a paired localhost channel. Teams web first, because that's what the user's calls run on; Meet follows.

**Code:** Rust `addon.rs`; add-on `extension/`; UI `src/lib/BrowserAddon.svelte`; tests `tests/extension/`, Rust tests in `addon.rs`.

## How it works today

- Settings › Meeting notes › Browser add-on shows Connected or Not connected, the steps to load the add-on unpacked in Chrome with Show folder, and a pairing code with Copy. Disconnect makes a new code. ([PR #163](https://github.com/dhruvsaxena1998/myna/pull/163), [commit](https://github.com/dhruvsaxena1998/myna/commit/3826d72cfae5e328f7730a3386a7cd083b47fcc2))
- The add-on's popup takes the pairing code and says Connected, Waiting for Myna or Wrong code. It tries each Myna on this Mac, so it also pairs with a dev build next to the installed app. ([commit](https://github.com/dhruvsaxena1998/myna/commit/70c535d78fe270ceb515475cfb9ccc9fc0929b77), [commit](https://github.com/dhruvsaxena1998/myna/commit/d5cd4708ffd4153a7a92f7eb4188d6d364b3a128))
- On Teams web and Google Meet, the add-on sends the state of the call's mute button to Myna, which uses it as [page 06](06-mute-and-privacy.md) says. ([PR #164](https://github.com/dhruvsaxena1998/myna/pull/164), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- Record this tab in the popup sends the call tab's sound to Myna as the other side of the meeting, and the tab keeps playing. With no meeting recording, it starts one. ([PR #165](https://github.com/dhruvsaxena1998/myna/pull/165), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- When the tab's sound stops, the process tap records the other side again, and when the meeting stops, the add-on stops capturing the tab. ([PR #165](https://github.com/dhruvsaxena1998/myna/pull/165), [PR #185](https://github.com/dhruvsaxena1998/myna/pull/185))
- After the write-up, Myna splits the other side into Speaker 2, Speaker 3 and on, and gives a voice the name from the call's live captions that clearly overlaps it. When the add-on finds no captions, the meeting says so and the voices keep their numbers. ([PR #166](https://github.com/dhruvsaxena1998/myna/pull/166), [commit](https://github.com/dhruvsaxena1998/myna/commit/bcfeafc37ac5a74df06316922d173f2cd3af6eff))
- The add-on fetches its selector table from the repo once a day, and uses the copy it ships with when the fetch fails. ([PR #167](https://github.com/dhruvsaxena1998/myna/pull/167))

### Requirements

- Myna's socket for the add-on must listen on 127.0.0.1 only, and only while meeting notes are on. ([PR #163](https://github.com/dhruvsaxena1998/myna/pull/163))
- Myna must refuse a connection whose Origin is not the add-on's own, and close one whose first message does not carry the right pairing code. ([PR #163](https://github.com/dhruvsaxena1998/myna/pull/163))
- Text messages and audio frames must each stay under their own size cap. ([PR #163](https://github.com/dhruvsaxena1998/myna/pull/163))
- When a selector finds nothing, the add-on must report the mute state as unknown or the captions as unavailable, never a guess. ([PR #167](https://github.com/dhruvsaxena1998/myna/pull/167), [plan](#plan-history))

### Decisions

- **A fixed `key` in the manifest keeps the add-on's id the same on every install.** Why: Myna can then check the Origin exactly. ([PR #163](https://github.com/dhruvsaxena1998/myna/pull/163), [plan](#plan-history))
- **Tab audio starts only from a click in the add-on's popup.** Why: Chrome's `tabCapture` needs that click from the user. ([PR #165](https://github.com/dhruvsaxena1998/myna/pull/165), [plan](#plan-history))
- **The selectors live in one JSON file that the add-on fetches from GitHub.** Why: a change to the Teams or Meet page can be fixed without an app release. ([PR #167](https://github.com/dhruvsaxena1998/myna/pull/167), [plan](#plan-history))
- **Captions that Meet credits to "You" never name a voice on the other side.** Why: they are the user's own words. ([commit](https://github.com/dhruvsaxena1998/myna/commit/eb901ce10f30a4aa5aa9d37540c16d3a69824351))

## Plan (history)

### Stories
- As a user, I want installing the extension guided from inside Myna.
- As a user, I want my Teams/Meet mute state mirrored, showing "mirrored from Teams".
- As a user, I want only the call tab recorded as the other side, so other tabs' sound stays out.
- As a user, I want the other side split into speakers, named from the call's captions.
- As a user, I want "mute unknown" rather than a guess when the page changes.

### Done when
- [ ] Install steps in Settings, with Show folder and connection code (onboarding gets them when story 02 is built)
- [ ] Localhost only, token auth, Origin rejected, size caps (security reviewed)
- [ ] Mute mirrored on a real Teams call (Meet after)
- [ ] Them recorded from the call tab only
- [ ] Them lines split into speakers, named from captions when captions are on
- [ ] Selectors updatable without an app release

### Decisions
- Teams web (`teams.microsoft.com`, `teams.live.com`, `teams.cloud.microsoft`) first; Meet is its own ticket after.
- Load unpacked for now: the extension lives in `extension/` in the repo, Settings has Show folder. A fixed manifest `key` keeps the extension id stable, so Myna can check the Origin exactly. Chrome Web Store is a later decision.
- Channel: a WebSocket on 127.0.0.1 only, started while Meeting notes is on. The connection code (design: `MYNA-XXXX-XX`) is the token; the extension sends it first, anything else is dropped. Origin must be the extension's `chrome-extension://<id>`. Messages are size-capped; audio frames have their own cap.
- Settings › Meeting notes gets the design's "Browser add-on" group: Status (Connected / Not connected, Connect / Disconnect) and Connection code.
- Mute: the extension reports `unmuted` / `muted` / `unknown` with a time; Myna keeps a mute timeline per meeting. The core of story 06 comes in here: Me lines said while mirrored-muted are left out of the transcript and shown as "Said while muted · left out" with Include. Only mirrored `muted` hides speech for now; `unknown` (no extension, page changed) keeps speech shown until story 06 settles "unknown = hidden" (its open question).
- Pill and menu say "Mic live · mirrored from Teams" / "Muted · mirrored from Teams" while mirroring.
- Tab audio: clicking the extension's icon on the call tab (Chrome needs that click for `tabCapture`) streams the tab's audio to Myna, which uses it as the Them track for the meeting instead of the process tap. The tab keeps playing out loud. Without the click, the process tap from 05.2 stays the fallback. Clicking the icon with no meeting recording starts one.
- Speakers: after Stop, the Them track is diarized with the active diarization model through `runtime::diarizer` (Sortformer now; Desert Ant Who plugs in behind the same trait with 03.4). Them lines become Speaker 2, Speaker 3… With Teams live captions on, the extension sends "name spoke at time" events, and each speaker takes the caption name it overlaps most. No captions: Speaker N. Renaming and remembered voices stay in story 09.
- Selectors live in one JSON the extension fetches from the repo's raw GitHub URL (cached, with a bundled copy as fallback), so a Teams UI change is fixed without an app release. When a selector misses, the extension reports `unknown` / "captions unavailable" rather than guessing.

### Tickets
1. Add-on pairing: extension skeleton, localhost WebSocket with code + Origin + caps, Settings "Browser add-on" group, Show folder
2. Teams mute mirroring + the core of 06: mute timeline, muted Me lines left out with Include, "mirrored from Teams" in pill and menu
3. Teams tab audio as the Them track: icon click → tabCapture → Myna, process tap as fallback
4. Speakers on the Them track: diarize with Sortformer (Who via 03.4), named from Teams captions when on
5. Selectors updatable without a release
6. Meet: mute, tab audio and captions for meet.google.com
7. Real Teams call check (human)

### Open questions for you
- Chrome Web Store listing instead of Load unpacked?
- Native Teams later? (The user's calls are Teams in Chrome.)
