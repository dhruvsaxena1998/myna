## Open

## Answered

### Q11: Sign off AC10 with main words at 4.46:1 over plain white at opacity 0?

**Answer:** Pass as is. (user)

The hand check on the real glass (`research/pill-probe.swift`) met the bars in every case but one: main words over plain white at Glass opacity 0 measured 4.46:1 against the 4.5:1 of Q4. The gap is invisible and on bold words. The other option was raising the clear end from 0.63 to 0.65, at the cost of another build round. The probe also showed that the glass in a transparent window lets white through almost unchanged, so the page's fill carries the words (H5 of the diagnosis).

### Q5: Which words does the 4.5:1 bar cover?

**Answer:** (a) The 4.5:1 bar covers main words straight on the pill's fill; words on a button's own fill and every other word and icon are held to 3:1. The fill stays at 0.63. (user)


Q4 sets the bar at 4.5:1 for the main words (`--hud-fg`) and 3:1 for the grey words (`--hud-2`), at a fill of about 0.63. That holds for words straight on the pill's fill: 4.54:1 over white. Words inside a button with its own light fill (`--hud-fill`: Open, Try again, Fix it, the provider's name in the transcribe question) reach only 3.43:1 at 0.63. The pill without Liquid Glass gets 4.64:1 for them; reaching 4.5:1 with Liquid Glass needs a fill of about 0.73.

- (a) The 4.5:1 bar covers main words straight on the pill's fill. Words on a button's own fill, and every other word and icon, are held to 3:1, the floor the test uses today. The fill stays at 0.63 at the clear end.
- (b) Main words in buttons get 4.5:1 too, which raises the clear end to about 0.73.

Recommendation: (a). It keeps the 0.63 of Q4, and the buttons' words still clear the 3:1 the test holds today.

### Q6: The dictation pill's key at the clear end

**Answer:** (a) With Liquid Glass on, the key's letters are white (`--hud-fg`). The fill stays at 0.63. (user)


At a fill of 0.63 the key in "Release ⌥Space to paste" is grey words (`--hud-2`) on the key's own light fill: 2.56:1 over white, under the 3:1 the test holds. The pill without Liquid Glass gets 3.26:1. Reaching 3:1 by the fill alone needs about 0.71 at the clear end.

- (a) With Liquid Glass on, the key's letters are white (`--hud-fg`), as the button words are: 3.43:1. The fill stays at 0.63.
- (b) Raise the clear end to about 0.71, with no change to the key.

Recommendation: (a). It keeps the 0.63 of Q4, and changes only the pill page, so the pill previews in Settings stay as they are.

### Q1: How should the pill stay readable over a light window?

**Answer:** (a) Keep a dark tint behind the words at every slider position; the slider adds more from there. (user)


With Liquid Glass on, the pill's own fill is fully clear at the default Glass opacity (50) and below, and its glass is macOS's Clear style. Over a white page the white words have nothing dark behind them.

- (a) Keep a dark tint behind the words at every slider position: the clear end of the slider gets a minimum tint that keeps the words readable over white, and the slider adds more from there.
- (b) Switch the pill's glass from Clear to Regular style, as Settings uses. macOS frosts it so its words read on any background, but the pill looks milkier and less like a clear HUD.
- (c) Switch the words to dark when the window behind is light. Myna would have to read the screen behind the pill, which needs Screen Recording permission.
- (d) Only raise the default Glass opacity. Anyone who already set 50 or below stays unreadable.

Recommendation: (a). It is a CSS change and holds for every slider position and every existing setting.

The diagnosis (`research/diagnosis.md`) rules out (b) on its own: Regular glass over white measures 2.06:1 against the white words. How dark (a) has to be is Q4.

### Q2: Which pill states does the fix cover?

**Answer:** (a) Every pill state and the ask bar. (user)


The meeting-detected pill is the one reported, but dictation, recording, the ending countdown, the written-up notes and the ask bar use the same clear fill.

- (a) Every pill state and the ask bar.
- (b) Only the meeting-detected pill.

Recommendation: (a). They share one fill, so fixing one fixes all, and each has the same problem over a white page.

### Q3: What does the clear end of the Glass opacity slider say?

**Answer:** (a) Keep "Clear" and the current description. (user)


With Q1 (a), the slider's clear end is no longer fully clear.

- (a) Keep "Clear" and the current description.
- (b) Rename the end to "Lightest".

Recommendation: (a). It is still the clearest the pill gets, and the description already says Tinted reads better on a busy desktop.

### Q4: Diagnosis: how dark is the tint at the clear end of the slider?

**Answer:** (a) Main words at 4.5:1 and grey words at 3:1 over white: about 0.63 at the clear end, rising to about 0.9 at Tinted. (user)


The diagnosis (`research/diagnosis.md`) confirmed the cause with a failing test in every pill state. Ranked hypotheses:

1. H1, confirmed: the pill's own fill is clear (alpha 0) at Glass opacity 50 and below.
2. H2, confirmed: macOS's Clear glass over white comes out light grey (216), 1.31:1 against the white words; Regular reaches only 2.06:1.
3. H3, confirmed: even at Tinted (100) the fill is alpha 0.45, about 2.6:1.
4. H4, untested: the dark appearance doesn't reach the Clear glass. It changes nothing in the fix.
5. H5, untested: the real pill renders its glass a little differently from the probe. It could shift the alpha needed slightly.

So the clear end needs a dark fill of about 0.6 or more, close to the 0.74 of the pill without Liquid Glass. The glass then shows mostly at the pill's edge and in how it bends what's behind, not as a see-through middle.

- (a) Main words at 4.5:1 and grey words at 3:1 over white, as the pill without Liquid Glass manages today: about 0.63 at the clear end, rising to about 0.9 at Tinted.
- (b) Grey words at 4.5:1 too: about 0.76 at the clear end. Easiest to read, but darker than the pill without Liquid Glass.
- (c) About 0.55, counting on the native glass to darken the rest. Lighter, but it relies on a measurement made outside the real pill (H5).

Recommendation: (a). It matches the bar the pill without Liquid Glass already meets, and the fix's test checks it over a white backdrop in every state.

### Q7: How exact is the fill check of AC8?

**Answer:** The alpha is compared within 0.005, not as an exact string. AC8 now says so, as `design.md` (*The loop test*, step 3) already did. (enrich)

AC8 named exact strings such as `rgba(28, 28, 30, 0.765)`, while the design compares with a tolerance because the browser may store or print the alpha with more digits. The criterion and the design now agree.

### Q8: What does the existing Glass opacity test check?

**Answer:** AC12 now names what the test in `tests/look.spec.ts` checks: the live preview of `--frost`, the saved `frost`, and the slider disabled while Liquid Glass is off. The "Clear" and "Tinted" ends and the description (Q3) moved to AC11, checked by reading: `src/lib/Experimental.svelte` is not in the diff. (enrich)

No test reads the slider's "Clear" or "Tinted" labels or its description, so AC12 as written could not be proved by that test.

### Q9: Which words count as "straight on the pill's fill"?

**Answer:** A word gets the 4.5:1 bar when its colour is `--hud-fg` and no element from its own element up to the pill, the pill itself not counted, has a background. The design's rule now says so. (enrich)

The design said "between the pill and the word", which left out the word's own element: a button's words sit in the button itself, which has the fill. Read literally, button words would have been held to 4.5:1, against Q5 (a).

### Q10: Why not `--hud-bg` for the Liquid Glass fill?

**Answer:** It is a fixed 0.74 the slider can't change, and where the browser lacks `backdrop-filter` it turns solid (`@supports not` in `design/tokens.css`). The design's reason now says so. (enrich)

The design said `--hud-bg` turns solid under any `:root[data-theme]`, which is true only inside the `@supports not` block.
