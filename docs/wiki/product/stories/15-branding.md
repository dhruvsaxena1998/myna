# 15: Logo and menubar icon

Tracked in GitHub: no milestone yet; see the [milestones](https://github.com/dhruvsaxena1998/myna/milestones).
**Spec stories:** -
**Depends on:** 01

App icon and a template menubar icon, with a recording variant.

**Code:** `src-tauri/icons/`, `scripts/tray-icons.mjs`, `design/prototype-logo.html`, `design/prototype-menubar.html`; the recording icon's frames play from `meeting_session.rs` (story 05).

## How it works today

- The app icon shows a voice wave, a line of text and a cursor. ([commit](https://github.com/dhruvsaxena1998/myna/commit/90fe8d6fa5a2263cc907409363e326e0e9065877))
- The menu bar icon is a template glyph, so macOS draws it to match a light or a dark menu bar. ([commit](https://github.com/dhruvsaxena1998/myna/commit/90fe8d6fa5a2263cc907409363e326e0e9065877), [PR #226](https://github.com/dhruvsaxena1998/myna/pull/226))
- While a meeting records, the menu bar wave turns Myna orange and moves with the loudness of your voice, and the clock shows next to it. ([PR #226](https://github.com/dhruvsaxena1998/myna/pull/226))
- Settings › General says how to say Myna: mai-na, like मैना, the bird. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e3845275711b7e62ccd35386393979dca6c33b5a))

### Requirements

None yet.

### Decisions

- **The recording icon comes in two sets of frames: dark lines for a light menu bar and light lines for a dark one.** Why: a coloured icon can't be a template, so macOS doesn't adapt it to the menu bar. ([PR #226](https://github.com/dhruvsaxena1998/myna/pull/226))

## Plan (history)

### Stories
- As a user, I want a recognisable Myna icon in the Dock, Finder and menubar.

### Done when
- [ ] App icon at all sizes; template menubar icon; recording variant
- [ ] Reviewed by you before it ships

### Open questions for you
- Style direction: illustrated bird, minimal glyph, or wordmark?
