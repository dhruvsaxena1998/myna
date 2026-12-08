## Open

### Q1: How should the pill stay readable over a light window?

**Blocking:** yes — the choice changes how the pill looks and which code changes (CSS fill or the native glass style).

With Liquid Glass on, the pill's own fill is fully clear at the default Glass opacity (50) and below, and its glass is macOS's Clear style. Over a white page the white words have nothing dark behind them.

- (a) Keep a dark tint behind the words at every slider position: the clear end of the slider gets a minimum tint that keeps the words readable over white, and the slider adds more from there.
- (b) Switch the pill's glass from Clear to Regular style, as Settings uses. macOS frosts it so its words read on any background, but the pill looks milkier and less like a clear HUD.
- (c) Switch the words to dark when the window behind is light. Myna would have to read the screen behind the pill, which needs Screen Recording permission.
- (d) Only raise the default Glass opacity. Anyone who already set 50 or below stays unreadable.

Recommendation: (a). It is a CSS change, keeps the clear look, and holds for every slider position and every existing setting.

### Q2: Which pill states does the fix cover?

**Blocking:** yes — it sets the scope.

The meeting-detected pill is the one reported, but dictation, recording, the ending countdown, the written-up notes and the ask bar use the same clear fill.

- (a) Every pill state and the ask bar.
- (b) Only the meeting-detected pill.

Recommendation: (a). They share one fill, so fixing one fixes all, and each has the same problem over a white page.

### Q3: What does the clear end of the Glass opacity slider say?

**Blocking:** no — wording only, and a later change is one string.

With Q1 (a), the slider's clear end is no longer fully clear.

- (a) Keep "Clear" and the current description.
- (b) Rename the end to "Lightest".

Recommendation: (a). It is still the clearest the pill gets, and the description already says Tinted reads better on a busy desktop.

## Answered
