## Open

## Answered

### Q31: A solid cloud on the pill

**Answer:** The pill's off-device icon is the solid cloud, not the line one. Only on the pill: `HostPill`'s line cloud stays as it is in Settings and the meeting screens. (user)

A one-line CSS rule in `src/lib/Pill.svelte` (`.off :global(svg) { fill: currentColor; }`), made by the foreman after round 3. `pnpm check` passes and the full UI run passes (576). Shown in `exhibits/pill-capsule-transcribe-solid-cloud-dark.png`.

### Q30: One round for F6, F7 and Q29

**Answer:** Merge them: round 3 fixes F6 and builds Q29's icon (which takes in F7) in one pass, and runs the tests once. For Q29 only, the builder may update the frozen tests that name the chip's words (AC13, AC57), listing each changed line in `build.md`; the tests are frozen again after the round. (user)

The factory's order is the test writer first, then the builder. The owner chose one round to save time and tokens.

### Q29: The Off Mac mark is the app's cloud icon, not a text chip

**Answer:** The provider's button shows the same off-device icon as the rest of the app, the cloud of `src/lib/HostPill.svelte` named "Sends audio off this Mac", in place of the "Off Mac" text chip, centred vertically in the button. It still shows whenever the Endpoint is off-device, in either order. This replaces the text chip of #517 Q8 for this slice. (user)

The owner checked AC19's screenshot: the chip reads as a tag, not as the icon used everywhere else, and it sits off centre. The change touches the criteria that name the chip's words (AC13's chip that "shows in full", AC57's 4.5:1 floor for the chip's words, which becomes the icon's 3:1), and takes in F7 of `review-2.md`, the words beside the chip sitting high.

### Q28: One more round for F6 and F7?

**Answer:** Yes: a third build round fixes F6 and F7 (`review-2.md`). (user)

Round 2 was `max_rounds`, and both findings are small CSS faults from round 1: the Stop? button's red lost on hover, and the words of the Transcribe buttons beside the Off Mac chip sitting high.

### Q27: Three frozen tests the builder found wrong in round 1

**Answer:** All three are wrong; the test writer fixes them as below, and the tests are frozen again. (user)

From `build.md` Round 1, checked by the foreman against the test code:

1. `tests/pill-glass-contrast.spec.ts:88` (4 tests): the keycap colour line runs in Waveform too, where Listening has no detail slot (AC8) and AC75 holds the keycap clause to Capsule. Fix: run it for Capsule only.
2. `tests/calls.spec.ts:94`: the second question is sent with `{ off: false }`, so the helper's `default: "local"` holds, yet the test expects "Whisper, default" (AC49). Fix: send `{ default: "endpoint", off: false }`.
3. `tests/pill.spec.ts:92`: `settle()` takes about 212 ms of page time, then `runFor(2500)` passes AC26's 2.6 s. Fix: time from the fallback event with no `settle` before it, or `runFor(2300)`.

### Q26: The proof's results, and Q25's answer, carried into the pack

**Answer:** A17 and A18 are settled by `proof.md`. The Talk hint becomes "Talk, then stop it in the menu"; `pill::ALLOW` keeps its words. A16 is a known risk in `spec.md` *Risk*. (enrich)

After the proof the pack still said `probe needed` for A16 to A18 and carried two "if cut" lines, and *Risk* did not name A16, which Q25 accepts as a known risk.

- `spec.md`, the table *Myna's own error and warning texts*: the menu bar's "Didn’t hear anything" hint is "Talk, then stop it in the menu" (today's words were 215.7 points wide and cut). The "Needs Input Monitoring" hint keeps "Allow it in Settings › Voice typing" (199.5 points, it fits). The "if cut" lines are gone.
- `spec.md`, AC74: `ALLOW` in `src-tauri/src/pill.rs` is unchanged.
- `spec.md`, *Risk*: the known risk of A16, with AC50 as its check after apply.
- `spec.md`, *Assumptions*: A17 and A18 are settled at their entries of `proof.md`. A16 is marked unproven and accepted, so no later proof run probes it again.
- `design.md`: `src-tauri/src/session.rs:789` and its test at `:2158` change for certain; `ALLOW`, the "Needs the Microphone" notification and the tests that name `ALLOW` don't change. Step 1 is done when `cargo test session::` passes too.
- `context.md`: Q25 and `proof.md` under *Decisions and ADRs*.

### Q25: A16 is unproven: accept it as a known risk?

**Answer:** (a) Accept it as a known risk, named in `spec.md` *Risk*; AC50 checks it after apply. Recommendation taken. (user)

The probe (`proof.md`, A16) found the hidden `role="status"` span in WebKit's accessibility tree as a status, with its new text picked up on each change. Only listening with VoiceOver on in a Tauri build can show that VoiceOver speaks it from a panel that never takes focus. AC50 already checks exactly that in the installed app, after apply.

- (a) Accept it as a known risk, named in `spec.md` *Risk*. AC50 checks it after apply, and a miss there is a follow-up fix.
- (b) The owner listens now, in a dev build with VoiceOver on, before the tests are written.

Recommendation: (a). The accessibility tree already holds what VoiceOver reads, and AC50 catches a miss before the job is done.

### Q24: Keep the spec review's fixes?

**Answer:** Keep them all. Recommendation taken. (user)

The spec review settled Q12 to Q20, Q22 and Q23 itself (`(enrich)`). The owner names any to overturn.

Recommendation: keep them all.

### Q23: An error text that carries a model's name or an error from outside Myna

**Answer:** (a) It is cut like any detail, and keeps today's words. Q21's criterion holds the texts whose words are all Myna's. Recommendation taken by the foreman (non-blocking, basic). (enrich)

Q21 says each error or warning text Myna sends shows in full. Two hints of the Error row are not fixed words. "No speech model" carries the model's name: "Download Parakeet TDT v3 in Settings › Understand" (`src-tauri/src/session.rs:576`, `:577`), and the catalogue's longest name is "Parakeet Unified (English) (ONNX)" (`src-tauri/src/models.rs:1019`). "Couldn’t add your words" carries the error macOS gave (`src-tauri/src/session.rs:870`). Neither can be held to 200 points for every name or error. The same text of `active_for` is also the reason of Notes failed, so new words there reach past the pill.

- (a) Cut at 200 points like any detail. "Download" and the model's name come first, so the part that says what to do still shows.
- (b) The pill gets words of its own for the no-model hint, "Download <model>", and the catalogue's names are held to what fits.

Recommendation: (a). The start of the hint says what to do, and a later change is one string.

### Q22: The other texts of Myna's own that are cut, and their words

**Answer:** The title "Couldn’t start meeting notes" becomes "Couldn’t start notes", and its hints become "Try the shortcut or the menu" and "Allow Microphone in Settings". If the probe finds them cut, "Talk, then stop it from the menu bar" becomes "Talk, then stop it in the menu" and "Allow it in Settings › Voice typing" becomes "Allow it in Settings". Recommendation taken by the foreman (non-blocking, basic). (enrich)

Q21 named one warning. The code has one more that is cut every time: "Couldn’t start meeting notes" (28 characters, over 160 points) with "Try the Recording shortcut, or Start in the menu." or "Allow the Microphone in Settings › Meeting notes." (49 characters each, over 200 points), sent when a call's Start notes can't start a recording (`src-tauri/src/meeting_session.rs:154`, `:155`). The new words follow the ones the owner took in Q21: "Allow Microphone in Settings" is shorter than "Allow System Audio in Settings". Two hints are near 200 points and need measuring: the Talk hint, which Q21 shortens only if it is cut, and `pill::ALLOW` (35 characters). A18 is the probe, and `spec.md`'s table *Myna's own error and warning texts* lists every text. AC79 plays the table, and AC80 holds the code to it.

### Q21: Myna's own meeting warning is longer than the pill's text maximums

**Answer:** (b) Shorten them, with the suggested words: the title "Can’t hear the call" and the hint "Allow System Audio in Settings". The "Talk, then stop it from the menu bar" hint is shortened only if it is cut. One criterion more: each error or warning text Myna sends shows in full in both styles. (user)

A label ends in "…" at 160 points and a detail at 200 points (AC13). The pack treats that as the answer to rare long text, and *Out of scope* gives a cut label or detail no tooltip. One text that Myna itself sends is longer every time: the meeting warning's title, "Myna can’t hear the other people on the call" (44 characters, `src-tauri/src/meeting_session.rs:170`), and its hint, "Your mic is still recording. Allow System Audio in Settings › Meeting notes." (76 characters). Both are cut, and the hint loses "Allow System Audio in Settings › Meeting notes". Today the pill shows both in full. The hint "Talk, then stop it from the menu bar" (`src-tauri/src/session.rs:789`) is at about 200 points and may lose its last letters.

- (a) Accept the cut. The warning reads about "Myna can’t hear the oth…" and "Your mic is still recording. All…".
- (b) Shorten Myna's own texts in this job so each fits: the warning's title in 160 points and its hint in 200, and the "Talk, then stop it" hint if it is cut. For example "Can’t hear the call" and "Allow System Audio in Settings". One criterion more: each text Myna sends as an error or a warning shows in full in both styles.
- (c) The Error row's title has no 160-point maximum: it shows in full, and the hint gets what is left of the 480 points, so it is still cut.

Recommendation: (b). The part that says what to do must show, and no later slice adds a tooltip. The owner picks the words.

### Q20: Smaller fixes of spec review cycle 1

**Answer:** Fixed in the pack, each from the code or from an answer already given. (enrich)

- AC19 and AC20 say where the prototype's half of each screenshot comes from (a checkout of `origin/prototype/pill-motion`), and that a row the prototype has no state for is shown alone.
- AC75's keycap clause says "in Capsule": Waveform's Listening has no hint and no keycaps (AC8).
- The note on ids says slice 1a's AC72 is gone and why.
- `context.md` and A15 say Q12 is answered with option (a). Q12's answer ends with `(enrich)`.
- A16, `probe needed`: VoiceOver announces the hidden status span in the pill's panel. AC50 checks it only after apply.
- `design.md`, *Existing tests that change*, lists `tests/pill.spec.ts:329`: after thumbs up the pill gets narrower, and its centre stays.

### Q19: The mockups `docs/index.html` and `docs/settings.html`

**Answer:** They get the Liquid Glass switch's new description, and `docs/settings.html` offers the two styles, with no Orb or Card option, rule or body. Their drawn pill is not redrawn as the prototype. Recommendation taken by the foreman (non-blocking, basic). (enrich)

`design.md` changed the description in the mockups with no criterion, and left the four styles there (`docs/settings.html:177`, `:179`, `:302`, `:400`). AC61 now names both changes, and *Out of scope* names the drawn pill.

### Q18: The longest Shortcut in Capsule's Listening hint

**Answer:** The hint has no 200-point maximum and gives way at 480 points like any detail. The worst-case fixture's Shortcut is the longest the recorder saves, `Ctrl+Alt+Shift+Super+NumpadSubtract`. (enrich)

The fixture's Shortcut, three modifiers and Space, was not the longest one a user can store (`src/lib/shortcut.ts:35` to `42`), and the pack allowed two readings of what shows when the hint doesn't fit. *What changes* already said the detail gives way at 480 points (#517 Q11). AC13 now proves "in full" with `Ctrl+Alt+Shift+Space`, and AC11 and AC12 hold the longest one inside the pill. A17, `probe needed`: the row with `Ctrl+Alt+Shift+Space` is under 480 points.

### Q17: Which dictation shows "Listening, tap" and "Locked"

**Answer:** The two rows are the menu bar's Start dictation only. They are renamed "Listening, menu" and "Listening, last 30 s". (enrich)

Tap mode is gone (`04-dictation.md`, *Decisions*), and a locked dictation there is a double tap that keeps the hold row and has no time limit (`src-tauri/src/session.rs:2623` to `2641`). Only the menu bar's Start dictation sends `hold: false` with a limit. The table's notes and `context.md`'s Glossary say so. The prototype's name for the state, Locked, is kept only as a note.

### Q16: The contrast rows of the Transcribe question, and the Off Mac chip's floor

**Answer:** AC57 plays Transcribe with Local first and with the provider first, the Endpoint off-device in both. The chip's words keep the 4.5:1 floor that job 478's test holds for the off-device badge. Recommendation taken by the foreman (non-blocking, basic). (enrich)

With the provider first the chip sits on the blue primary button, where the prototype's chip is about 2.5:1, and the existing test plays only Local first (`tests/pill-glass-contrast.spec.ts:25`). `tests/calls.spec.ts:196` to `221` holds the badge's words to 4.5:1 over a white and a black desktop.

- (a) The chip keeps 4.5:1. The existing test stays and reads the chip.
- (b) The chip drops to 3:1, as "every other word" of #517 Q7.

Recommendation: (a). It keeps a test that exists, and the chip says that audio leaves the Mac.

### Q15: The buttons' tooltips

**Answer:** They stay as today, the provider's full name on its button included. Recommendation taken by the foreman (non-blocking, basic). (enrich)

Today's buttons carry a `title` (`src/routes/pill/+page.svelte:214` to `244`), and `tests/calls.spec.ts:158` asserts the provider's. The prototype's buttons have none, and the spec says what each button does stays. With the provider's name cut at 110 points, the full name matters more. AC78 holds them. *Out of scope* drops only a tooltip on a cut label or detail.

### Q14: `pillState.ts` imports nothing, and the listening state carries its seconds left

**Answer:** `words(state, keys)` gets the Shortcut's spoken form from the page, and the `listening` state gets `left`, the seconds left in its last 30 s or null. (enrich)

Two faults of `design.md`. `words()` called `spoken()` from `src/lib/shortcut.ts`: Node resolves a relative import only with its `.ts` ending, which `pnpm check` may refuse (no `allowImportingTsExtensions` in `tsconfig.json`), and A5's proof covers a file with no import. And `slots()` and `words()` had no way to tell the last 30 s, which the page derives from the clock (`src/routes/pill/+page.svelte:126`) and `shown()` may not read (AC29), so AC7, AC8 and AC47 could not hold for that row.

### Q13: The buttons of a pill that goes

**Answer:** As today: a button is removed as soon as its pill starts to go. The kept state is drawn with an empty buttons slot. (enrich)

`design.md` drew the kept last state, its buttons included, while the pill fades, and a going pill has no click rect: a button would show and take no click (*Must never happen* 1). Today the thumbs buttons and a meeting pill's buttons are removed at once (`src/routes/pill/+page.svelte:210`, `:227`), and the spec says the show and the hide stay. AC77 holds it. The pill keeping its whole state while it goes is #586's.

### Q12: The pill's one fill, for someone who had moved Glass opacity

**Answer:** (a) One fill for everyone, `rgba(28, 28, 30, 0.765)`. Recommendation taken by the foreman: a basic non-blocking question, which the owner asked the foreman to settle itself (2026-12-15). (enrich)

Q1 says the pill draws the fill it has today with Liquid Glass off, and Q11 says Glass opacity changes only Settings. Today the stored Glass opacity sets the pill's fill also while Liquid Glass is off: the slider is disabled then, and its last value still applies (`src/routes/pill/+page.svelte:322`, `src/lib/Experimental.svelte:34`). With the slider at its default, 50, the fill is `rgba(28, 28, 30, 0.765)`, which is also the prototype's fill.

- (a) One fill for everyone: `rgba(28, 28, 30, 0.765)`. The stored Glass opacity no longer reaches the pill.
- (b) The pill keeps reading the stored Glass opacity, so the slider still changes the pill while Liquid Glass is on.

Recommendation: (a). It is what Q11 says, and it is the prototype's fill. The spec is built on (a): AC75, A15.

### Q1: The goal, in my words (slice 1b)

**Answer:** Confirmed as written. (user)

In both styles, Capsule and Waveform, every state of the pill is one row of five slots (indicator, label, detail, time, buttons), drawn as the approved prototype draws it, with line icons. The thumbs buttons are in the row, so they are always inside the pill and the window. Long text ends in "…" and no pill is wider than 480 points. Each style has one row height. A stored `orb` or `card` shows as Capsule, and Settings offers only Capsule and Waveform. `shown()` in `src/lib/pillState.ts` picks the state to draw. VoiceOver hears each state's words once, from a hidden status element, never the clock. The Settings preview is the same component as the pill. The pill always draws the fill it has today with Liquid Glass off, and the page sends no glass rects. Slice 1a's click rects keep working on the new row. State changes are instant: the springs, the cross-fade and Reduce Motion are #586. Not in this slice: the window and placement (#577), the drag (#578), the live card (#579), Liquid Glass on the pill (#587).

### Q11: The Liquid Glass switch's description, and the opacity slider

**Answer:** (a) The description becomes "Uses macOS's own glass for the Settings window." Glass opacity changes only Settings. Recommendation taken. (user)

Today the switch under Settings › Experimental says "Uses macOS's own glass for the pill and the Settings window", and Glass opacity changes the pill's fill with Liquid Glass on (`src/lib/Experimental.svelte:26`, `src/lib/look.ts:8`). After Q10 neither touches the pill.

- (a) The description becomes "Uses macOS's own glass for the Settings window." Glass opacity stays as it is and changes only Settings.
- (b) Leave the words, and fix them in #587.

Recommendation: (a). The words should say what the switch does.

### Q10: Drop Liquid Glass from the pill in this slice?

**Answer:** (a) Drop it for now: one less thing to build towards, and today's pill looks much the same in both materials. Liquid Glass comes back once the whole rework is done (#587). #576's shared decision is changed to match. (user)

#576's *Shared decisions* say the pill keeps today's material, the flat tint or the native Liquid Glass (Q4 here), and slice 1a (#517) built the glass rects into `pill_frame` for it. The owner understood the pill would go without glass for now.

- (a) Drop it. The pill always draws the flat tint the opacity slider sets, whatever the Liquid Glass switch says; the page sends an empty `glass` in `pill_frame`; Settings' own glass stays. #576's shared decision changes, and a new issue, "Liquid Glass on the rebuilt pill", is filed for later.
- (b) Keep it, as #576 says: the glass follows the new row.

Recommendation: (a). The glass is what made the springs and the rects hard (Q13 and Q35 of #517); without it slice 1b has no native view to keep in step.

### Q9: Slice 1b into two, by outcome

**Answer:** (a) Two slices: this job is 1b, the new pill; the motion is 1c, #586. Recommendation taken. (user)

The cut is by what ships, not by a count of criteria: one new issue only.

- (a) Two slices:
  1. **1b: The new pill** (this job, #581, high). Both styles on the five-slot row, every state of the table, the thumbs buttons in the row, "…", the 480-point limit, icons, `shown()`, the VoiceOver status element, the Settings preview as the same component, and `orb`/`card` read as `capsule`. State changes are instant, as today. About 40 criteria.
  2. **1c: The motion** (new issue, medium). Slot widths on springs, the 170 ms cross-fade, Reduce Motion followed live, a quick run of states settling, and the pill keeping its state while it goes. About 8 criteria. Blocked by 1b. #577 to #579 don't wait for it.
- (b) One job, as the issue says: (a)'s two together, about 48 criteria.

Recommendation: (a). The motion is the part most likely to need fix rounds; on its own it can't hold up the window and the drag.

### Q8: The glass list once the thumbs buttons are in the row [superseded by Q10]

**Answer:** The owner understood the pill would drop Liquid Glass for now, so that it can be reworked later in a structured way, with no patches, and the pill is easier to build. Asked again as Q10, since #576 recorded the opposite. (user)

Slice 1a sends three glass rects with Liquid Glass on: the dictation pill, the thumbs segment and the meeting pill (#517, AC36). In this slice the thumbs buttons move into the row, so the thumbs segment goes.

- (a) Two rects, the dictation pill then the meeting pill. `look::glass` keeps the views that stay (#517, AC43), so the change from three to two shows no fade.
- (b) Keep three rects, with the thumbs rect always `shown: false`.

Recommendation: (a). It sends only what is drawn, and the count stays fixed at two from then on.

### Q7: Slice 1b again? [superseded by Q9]

**Answer:** Split, but not into this many issues: come back with better slices. The limit of about 10 criteria per issue only bloats the issue count on GitHub; the work needs a better rule. (user)

The size check found three signals: the issue names about 50 criteria (AC1 to AC29, AC47 to AC61, AC65 to AC69 of the slice 1 spec), five times the factory's limit of about 10. It mixes a high-risk part, the stored style (`STYLES` and the `pill_style` values), with medium and low parts. And it has more than one outcome that could ship on its own.

- (a) Three slices, in this order:
  1. **1b: The row, in Capsule** (this job, high). One component, five slots, every state of the table, the thumbs buttons in the row, text that ends in "…", no pill wider than 480 points, line icons, `shown()`, the hidden status element, and a stored `orb` or `card` read as `capsule` (Settings offers Capsule and today's Waveform). State changes are instant. About 30 criteria.
  2. **1c: Waveform on the row and the Settings preview** (medium). The badge and the trace, the muted recording, one height per style, and the preview as the same component with its still trace. About 10 criteria. Blocked by 1b.
  3. **1d: The springs** (medium). Slot widths on springs, the 170 ms cross-fade, Reduce Motion followed live, a quick run of states settling, and the glass on a width spring (#517's Q13). About 10 criteria. Blocked by 1b.
- (b) Two slices: 1b as in (a) together with 1c, then 1d. About 40 and 10 criteria.
- (c) One job, as the issue says.

Slices 2 to 4 (#577 to #579) stay blocked by the last of these.

Recommendation: (a). Each slice stays in reach of one build session, and only the first carries the high-risk stored-data change.

### Q6: Answers Q3 to Q25 of the slice 1 spec hold

**Answer:** The answers Q3 to Q25 in `docs/factory/517-rebuild-the-pill-two-styles/questions.md` hold for this slice, and the reviewed and proved slice 1 spec (that pack at commit `e9785105`) is its starting point. Criteria that relied on today's thumbs segment or four styles are reworded for the row. (from #581)

The failing tests written for all of slice 1, not frozen, are on branch `factory/517-tests-wip` (commit `153523ef`), with the draft table in `tests-draft-rows.md`. The test writer starts from them.

### Q5: No database change

**Answer:** The `pill_style` and `pill_place` keys keep their names and the values `capsule` and `wave`. No database change. (from #576)

### Q4: The pill's material [superseded by Q10]

**Answer:** The pill keeps today's material: the flat tint that the opacity slider sets, or the native Liquid Glass. No CSS blur or shadow (#506). (from #576)

### Q3: Line icons, never emoji

**Answer:** The pill uses the prototype's line icons for every button and status mark, never emoji: thumbs up and thumbs down, hide, pause, play, stop, close, check and warning. (from #576)

### Q2: Build the approved prototype

**Answer:** The design to build is the approved prototype: branch `prototype/pill-motion`, route `/prototype-pill` in a dev build. Each slice builds the same look and motion: the same sizes, corners, type, colours, icons, springs and fades. Where the prototype and an issue disagree, the prototype wins and the slice records the difference. (from #576)
