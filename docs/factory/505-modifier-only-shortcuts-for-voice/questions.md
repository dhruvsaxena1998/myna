## Open

## Answered

### Q54: How to go on after trial 7
**Answer:** A last fix pass for Q53 and C601, C602, C610, C611 and C612, with the gate and no further trial, then the PR. The owner's keyboard check runs once on the PR build. (user)

Trial 7 left no blocking charges. Five small charges stand: the pill's mark sits on the baseline (C601), the pill's screen-reader name has no test (C602), the pill and onboarding may read the key as an image mid-sentence (C610), DESIGN.md's keycap wording (C611), and Keys.svelte's comment doesn't name #505 (C612).

Options:
- (a) Round 8: Q53, and those five charges, then a short trial 8 on that diff.
- (b) Round 8 with Q53 only; the five stay in the record.

Recommended: (a). They're each a few lines, and C610 changes what a screen reader hears.

### Q53: The Listen header at the narrowest window (trial 7 C600)
**Answer:** (a) The header's value wraps to a second line when it doesn't fit, so every key and mark still shows. (user)

With Hyper (⌃⌥⌘⇧ on the left) as the shortcut and Settings at its minimum width (640px), the Listen header reads "Hold ⌃L ⌥L ⌘L ⇧" and cuts the last keycap in half. The L/R marks from Q51 made the keys about 15px too wide. At 700px or wider it fits.

Options:
- (a) The header's value wraps to a second line when it doesn't fit, so every key and mark still shows.
- (b) The header drops the L/R marks only when they don't fit; the shortcut button below always shows them.
- (c) The header never shows the marks; the button and the pill do.

Recommended: (a). Every place still shows the mark, as Q51 asks, and nothing is hidden.

### Q52: How to go on after round 6
**Answer:** (a) Build round 7: C502, Q51, and the small quality charges C500, C503, C521 and C530, then trial 7 on that diff. The owner's keyboard recheck runs on the current build meanwhile. (user)

Trial 6 left one blocking charge (C502, a missing test assertion).

Options:
- (a) Build round 7: C502, Q51, and the small quality charges C500, C503, C521 and C530, then trial 7 on that diff. The owner's keyboard recheck runs on the current build meanwhile, since round 7 doesn't change key handling.
- (b) Stop and merge as it is.

Recommended: (a).

### Q51: Show the L/R mark everywhere a key is shown (trial 6 C501, C520)
**Answer:** (a) Every place that shows a key shows the L/R mark, through one shared keycap component. (user)

The L/R mark shows on the shortcut button only. The Listen header ("Hold ⌥"), onboarding's last step and the pill ("Release ⌥ to paste") show a bare ⌥ for right ⌥.

Options:
- (a) Every place that shows a key shows the mark, through one shared keycap component. That fixes C520 too.
- (b) The shortcut button only, as built.

Recommended: (a). One component, and the key reads the same everywhere.

### Q50: How to go on after round 5
**Answer:** (a) Build round 6: the blocking charges, the answers to Q47–Q49, and the cheap quality charges (C400, C420–C424, C434). Then trial 6 and a short keyboard recheck. (user)

Trial 5 left three blocking charges (C401, C402 and C411: two missing tests and onboarding's Tap wording). None is a recurring charge.

Options:
- (a) Build round 6: the blocking charges, the answers to Q47–Q49 and the cheap quality charges (C400, C420–C424, C434), then trial 6 and a short keyboard recheck.
- (b) Diagnose first.
- (c) Stop the job.

Recommended: (a). The causes are known and the fixes are small.

### Q49: Show which side a recorded modifier is (trial 5 C430)
**Answer:** (a) A small L or R mark on a sided keycap, and the full name ("Right Option") on hover. (user)

Since Q43 removed the Sides rows, right ⌥ and either-side ⌥ show the same ⌥ keycap, so the user can't see what the recorder saved.

Options:
- (a) A small "L" or "R" mark on a sided keycap (⌥ with a small R), and the full name ("Right Option") on hover.
- (b) Only the name on hover.
- (c) Keep it as built.

Recommended: (a). The user sees at a glance what they recorded.

### Q48: Labels and texts of the quick-tap setting (trial 5 C431, C432, C403, C433)
**Answer:** (a) Rename the setting "Count as a tap under". Its description is "A shorter press is a tap: tap twice to lock.", or "A shorter press adds nothing." with the lock off. The choices run from 0.1 s to 0.5 s only. (user)

Since Q44, "Ignore presses shorter than" no longer ignores anything: a shorter press starts at once and counts as a quick tap. Its description says "unless you tap again to lock" even when the lock is off. At 0.0 s no quick tap exists, so the lock can never happen. At 2.0 s, a 1.5 s press where the user talked ends in "Didn't hear anything".

Options:
- (a) Rename it "Count as a tap under", with the description "A shorter press is a tap: tap twice to lock." (or "A shorter press adds nothing." with the lock off). Offer 0.1 s to 0.5 s only, so the lock always works and a spoken press is never thrown away.
- (b) As (a), but keep 0.0 s to 2.0 s, with a note on the lock row at 0.0 s.
- (c) Keep it as built.

Recommended: (a). It fixes all four problems with one change.

### Q47: When a double tap locks, if the second press starts a different shortcut (trial 5 C410, C450)
**Answer:** (a) The second press continues the same dictation at once, with no new start and no sound. The lock takes hold when that press is let go, as Hex does. If another key comes while the second press is held (D, M), the dictation is discarded silently and that shortcut starts. (user)

Dictate ⌥ and cleanup ⌥D: tap ⌥, then press ⌥D within 0.3 s. The second ⌥ press locks the Dictate dictation, the D types ∂ into the app, and cleanup never starts. With a meeting key ⌥M, meeting notes start and a locked dictation keeps recording beside them. Q44 says the second press locks, but didn't consider a second press that is the start of another shortcut.

Options:
- (a) The second press continues the same dictation at once (no new start, no sound, as Q44), and the lock takes hold when that press is let go, as Hex does. If another key comes while the second press is held (D, M), the dictation is discarded silently and that shortcut starts.
- (b) Lock at the second press only when no other key starts with the same modifiers; otherwise as (a).
- (c) Keep Q44 as built.

Recommended: (a). It is Hex's place for the lock, it keeps Q44's one dictation and one sound, and it is one rule for every key.

### Q46: Fix Q43 to Q45 in this job, or in a follow-up
**Answer:** (a) In this job: build round 5, a fifth trial, then a short keyboard recheck. (user)

Options:
- (a) This job, build round 5, then a fifth trial and a short keyboard recheck. The Sides rows and the Tap-mode setting this job adds never ship only to be removed.
- (b) Merge this job now, and file Q43 to Q45 as a new issue.

Recommended: (a). The Sides rows are new in this job, and shipping them only to remove them in the next release is churn for the two beta testers.

### Q45: Remove Tap mode, since double tap covers it
**Answer:** (a) Tap mode is removed. Every key works as Hold, with double-tap to lock. A stored `voice_mode` of `tap` is read as Hold with double-tap to lock on, and stays in the database for older builds. (user)

The owner: "the tap is not needed if double tap exists". This replaces Q28 (keep Tap mode). Hold with double-tap to lock covers hands-free dictation.

Options:
- (a) Remove the Activation setting. Every key works as Hold, with double-tap to lock. A stored `voice_mode` of `tap` is read as Hold with double-tap to lock on, and is left in the database for older builds.
- (b) Keep Tap mode.

Recommended: (a). It is what the owner asked, and Hex has no Tap mode either.

### Q44: One start sound for a double tap
**Answer:** The owner's model, not (a) or (b): "pressing that key should start the sound and dictation". A press of a voice key starts the dictation and its start sound at once, with no 0.3 s wait. What happens next decides only how it ends. Held past 0.2 s: it records until the key is let go, then stops and pastes. Let go within 0.2 s and pressed again within the double-tap window: the same dictation goes on, locked, with no second start sound, until the next press. Let go within 0.2 s with no second press (or with double-tap to lock off): the dictation is dropped with no sound, and the pill shows that nothing was heard. A dictation that is thrown away makes no sound. (user)

With double-tap to lock, the owner hears two start sounds: the first tap starts a dictation (sound), which is discarded when it is let go under 0.3 s, and the second tap starts the locked one (sound). Hex does the same: it plays the start sound at each start.

Options:
- (a) Play the start sound only once a press passes the 0.3 s discard window, or when a double tap locks. A quick tap is then silent, a double tap gives one sound, and a held press gives its sound 0.3 s in.
- (b) Keep the sound at each start (Hex).

Recommended: (a), because a discarded start should make no sound.

### Q43: The modifier's side is read from the key the user presses, with no side toggles
**Answer:** (a) The recorder saves the side of each modifier pressed (right ⌥ saves `RAlt`), and the Sides rows go. A stored key with no side still means either side. Taken from the owner's own words at the keyboard check: "we should be able to detect if user entered left/right control/option/side and not ask user via toggles". (user)

The owner: "we should be able to detect if user entered left/right control/option/side and not ask user via toggles". Today the recorder saves a side-free modifier (either side), and the Sides rows let the user pick Left, Right or Either, as Hex does (`ModifierSideControls`).

Options:
- (a) The recorder saves the side of each modifier pressed: right ⌥ saves `RAlt`. The Sides rows go. Either side is no longer offered for a recorded key.
- (b) As (a), but a key held on both sides of a modifier (left and right ⌥ together) saves that modifier as either side, so "either" can still be set.
- (c) Keep the Sides toggles (Hex).

Recommended: (a). It is what the owner asked, and it is the simplest model. A user who wants either side can re-record, and stored keys without a side still mean either side, so older keys keep working.

### Q42: How to go on after three rounds (trial 3 C200, C201)

**Answer:** (b) One more round: the builder fixes C200, C201 and the cheap quality charges C220, C221, C230 and C231, then a fourth trial checks that diff. If a blocking charge is still open after it, run a diagnosis round. (user)

Round 3 was the last of `max_rounds` 3. The other options were to diagnose first or to stop the job.

### Q41: One button or two for Input Monitoring while the warning shows (trial 3 C232)
**Answer:** (a) As Hex does: while the warning shows, the Input Monitoring row drops its button. AC81 changes. (user)

While Input Monitoring is off, the Input Monitoring row ("Open System Settings") and the warning under it ("Open Input Monitoring Settings") both open the same System Settings page.

Options:
- (a) As Hex does: Hex has no separate Input Monitoring row, only the warning with its button (`PermissionsSectionView.swift`). So while the warning shows, the row drops its button. AC81 changes.
- (b) Keep both buttons, as AC81 and AC88 say.

Recommended: (a), because it is Hex's answer and the page offers one action once.

### Q40: Where Accessibility shows, now that every shortcut needs it (trial 2 C162)
**Answer:** (a) As Hex does: Listen shows Accessibility next to Input Monitoring. On Listen and Meeting notes its reason is "So Myna can hear your shortcut". Write keeps the paste reason. (user)

Every shortcut now needs Accessibility, but Settings › Listen, where the shortcuts are set, shows only Microphone and Input Monitoring. Meeting notes shows the Accessibility row with the paste reason ("So Myna can put your words into your app.").

Options:
- (a) As Hex does (`PermissionsSectionView.swift`, the "Accessibility + Keyboard" card): Listen shows Accessibility next to Input Monitoring. On Listen and Meeting notes its reason is "So Myna can hear your shortcut". Write keeps the paste reason.
- (b) Keep *Out of scope*: the Accessibility row stays as it is today.

Recommended: (a), because it is Hex's answer.

### Q38: How Myna tells a user that Input Monitoring is missing (trial 2 C160)
**Answer:** (a) As Hex does: Myna checks the permissions at start and whenever a window comes to the front. While Input Monitoring isn't allowed, Settings shows a warning, "Input Monitoring is required so Myna can hear your shortcut", with a button that opens System Settings. The pill hint stays for the keys it can catch. (user)

Without Input Monitoring, a Dictate key with no modifier (F5, End) and meeting notes' key send Myna no event at all, so the pill's once-per-run hint (item 12) can never fire for them. Evidence proved both cases.

Options:
- (a) As Hex does (`SettingsView.swift`, `PermissionsSectionView.swift`): Myna checks the permissions when it starts and each time a window comes to the front. While Input Monitoring isn't allowed, Settings shows a warning, "Input Monitoring is required so Myna can hear your shortcut", with a button that opens System Settings. The pill hint stays for the keys it can catch.
- (b) Keep only the pill hint, and accept that F5-style keys and the meeting key fail silently.

Recommended: (a), because it is Hex's answer and it needs no key event.

### Q39: Show "Ignore presses shorter than" in Tap mode (trial 2 C161) [superseded by Q45]
**Answer:** (a) Show "Ignore presses shorter than" in Hold and in Tap. The two double-tap switches stay Hold-only. (user)

Q29 applies the minimum press time in Tap mode, but AC62 hides the setting there, so a Tap user whose quick taps are ignored has no way to change it.

Options:
- (a) As Hex does (`HotKeySectionView.swift`): Hex shows its minimum time whenever it applies, in every mode. In Myna it applies in both modes, so the row shows in Hold and in Tap. The two double-tap switches stay Hold-only.
- (b) Keep AC62: Hold only.

Recommended: (a), because it is Hex's rule and it fixes Q29's named cost.

### Q31: What "double-tap only" does

**Answer:** (a) Two taps, as Hex's comments say. (user)

Hex's source gives two answers. Its comments and the setting's name say two taps: the first press only records its time, and a quick second press starts the locked dictation. Its code does something else: one press and release starts the locked dictation, however long the press was held, and the next press, or any moment when no key and no modifier is down (typing a letter is enough), stops it. The code has no test for either.

- (a) **Two taps, as Hex's comments say.** One press does nothing. A second press less than 0.3 s after the first starts a locked dictation, and the next press stops it.
- (b) Hex's code as it runs: one press and release starts, and the next press or any full release stops. This is close to Tap mode, which Myna already has.
- (c) Leave "double-tap only" out. The double-tap lock and Tap mode stay.

Recommendation: (a). It is what Hex says the option does, and (b) copies what looks like a bug. The spec is written for (a) (AC35, `design.md` *Where Hex's code and Hex's rule differ*).

### Q32: Q29 and Q30 carried into the pack

**Answer:** The spec and the design now follow both answers. (enrich)

- Q30 (b): AC37 says a Lock changes nothing in the Dictation session: the Hold pill, no time limit. The design's `lock` step is gone. *Out of scope* names the cost: a lock the user forgot records until the shortcut or Esc is pressed.
- Q29 (b): in Tap mode a press toggles only when it lasted Hold mode's minimum (AC47, AC48). AC26, AC40 and AC85 use presses that are long enough.

### Q33: Esc from the tap does not settle #507

**Answer:** The spec follows Hex and says so: Esc with any modifiers is consumed while a dictation records, so ⌥⌘⎋ still cancels the dictation and is not passed on. #507 stays open, and *Out of scope* names the cost. (enrich)

The spec said that reading Esc from the tap settles #507 (Force Quit taken during a dictation). It doesn't. Hex's `startHotKeyMonitoringEffect` returns `true` for a cancel, which drops the event, and `HotKeyProcessor` cancels on Esc with any modifiers. Under that rule ⌥⌘⎋ is taken with any Dictate key, where round 1 took it only when the key's modifiers were ⌥⌘. A second ⌥⌘⎋ reaches macOS, because no dictation records by then.

The tap is not a listen-only tap. As in Hex, it drops the key press of a keyed shortcut, the Esc that cancels, and the meeting key's press. It changes no event and drops nothing else (AC71).

AC85 has the owner check both presses on a real keyboard.

### Q34: After another key or modifier, a Hold dictation stops at the full release

**Answer:** As Hex's `HotKeyProcessor` does. AC15, AC21, AC39 and AC42 said the dictation stops when the shortcut's own key is let go. They now say it stops when every key and modifier is let go. (enrich)

A press that sees another key or modifier goes dirty, also after the 0.3 s or the 1 s when it keeps recording. A dirty processor ignores every event until no key and no modifier is down, so that is where the stop comes (Hex's `pressAndHold_staysDirtyAfterTwoSeconds`). The four criteria broke that rule and would have forced a change to the port.

The design also asked macOS for the shortcut's key on every event, because "typing during a keyed hold stops it" in Hex. It doesn't: the press is dirty by then. An event's key is now Hex's (key presses only). Myna asks macOS about a key in one place, the catch-up event, which Hex doesn't have (AC74).

### Q35: Esc before the session's start has landed

**Answer:** In Hold mode a press in progress is enough for Esc to cancel and be consumed, as Hex's processor does. (enrich)

The design cancelled only when the session said a dictation was recording. The session's start runs on another thread and opens the mic, so an Esc pressed just after the shortcut would only reset the processors, and the dictation would then record with nothing held (*Must never happen*, items 2 and 6). AC23, AC27 and AC71 say the new rule. The design's *One source* note now covers the recording flag the callback reads.

### Q36: fn in meeting notes' key

**Answer:** Refused, Myna's own. `meeting::set` accepts only a key that parses as a `Shortcut`, as today. (enrich)

The spec let fn be a modifier of any keyed shortcut. An older build reads `meeting_key` with no check and sends it back with every meeting notes save, where its own `meeting::set` refuses it. So `Fn+KeyM` stored by this build would make an older build refuse every meeting notes save (`AGENTS.md`, *Compatibility*; *Must never happen*, item 9). Voice typing's keys are different: an older build drops one it can't read (Q6). AC49 and AC57 say the refusal.

### Q37: Smaller fixes to the pack

**Answer:** Seven fixes, none of which changes what the owner decided. (enrich)

- AC32 says the key press that stops a locked dictation is consumed. The design said a stop is never consumed. The design now follows AC32 and says why Myna differs from Hex there: ⌘A would select everything in the app in front just before the paste.
- AC22 and the design say, as Hex does, that a key press of the exact shortcut is consumed also while the shortcut is dirty.
- AC35 says the release of the second press answers nothing.
- AC71 (the property test for the security item) now covers catch-up events and runs with no key events, as with Input Monitoring missing or Secure Input on.
- AC74 covers a keyed shortcut still held when the tap comes back: the dictation keeps recording.
- *Out of scope* names again the cost Q19 named and the rewrite dropped: an older build's fallback to `Alt+Space` beside another key on `Alt+Space`. It also says Esc does not cancel a dictation that is being written, which Hex's does.
- *Risk*: the IPC row names `voice_get` and `voice_set`, and the Concurrency row names the recording flag.

### Q29: Tap mode and Hex's minimum times [superseded by Q45]

**Answer:** (b) Hex's minimum times apply in Tap mode too: a modifier-only press under 0.3 s and a keyed press under the minimum key time toggle nothing. Otherwise a quick tap would leave the bug for Tap mode users. (user)

Hex has no Tap mode, so its source does not say whether its minimum times apply there. [Q28](questions.md) keeps Tap mode. [Q24](questions.md) says the 0.3 s rule keeps quick taps of one modifier from starting a dictation, which is true of Hold mode. Both options keep Hex's other rules in Tap mode: a press with another key, a click or another modifier in its first 0.3 s toggles nothing.

- (a) **A press of any length toggles, as today.** A quick tap of fn or of ⌥Space still starts and stops a dictation. Cost: with one modifier alone as the key, every bare tap of that modifier toggles a dictation.
- (b) Hex's minimum times apply. A modifier-only press under 0.3 s and a keyed press under the minimum key time (0.2 s) toggle nothing. Cost: users of Tap mode today, who tap in about 0.1 s, must press for longer.

Recommendation: (a). It changes nothing for the users of Tap mode today. The spec is written for (a) (AC47, AC48).

### Q30: A time limit for a locked dictation

**Answer:** (b) No limit, as Hex does. A locked dictation records until the shortcut is pressed again, and the pill keeps its Hold form. (user, Q22)

Hex's double-tap lock records until the shortcut is pressed again, with no limit. Myna's other hands-free recording, Tap mode, stops after 5 minutes and shows a countdown on the pill.

- (a) **A locked dictation gets Tap mode's pill and its 5-minute limit.**
- (b) No limit, as Hex does. The pill keeps its Hold form.

Recommendation: (a). A lock that the user forgot would record with no end. The spec is written for (a) (AC37).

### Q28: Hex's activation modes and minimum key time [superseded by Q45]

**Answer:** As Hex does: Hold gains Hex's double-tap lock (tap twice within 0.3 s to keep recording hands-free, then press again to stop) and its "double-tap only" option, and the minimum key time (default 0.2 s) is a setting. Myna's Tap mode stays, because Hex has no single-press toggle to copy and removing it would take a feature away. (user, Q22)

### Q23: Input Monitoring for every shortcut

**Answer:** As Hex does: one tap sees key presses and modifier changes. If macOS needs Input Monitoring for key presses, Myna asks for it like the Microphone and Accessibility (a Permissions row, onboarding, the pill). Until it is granted, fn and modifier-only keys still work. (user, Q22)

Under Hex's model, one tap watches key presses as well as modifier changes, and every shortcut goes through it. Apple's header says Accessibility is enough for key presses. Hex's code says current macOS also wants Input Monitoring, and holds key presses back without it (modifier changes still arrive). The build tests this first (`research/macos-modifier-shortcuts.md`, section 4).

- (a) **Test first. If Input Monitoring is needed, ask for it like the Microphone and Accessibility:** a row in Permissions, onboarding asks for it, and the pill says so when a shortcut is pressed without it. A user who updates keeps fn and modifier-only keys working (they only need modifier changes), and the pill tells them to allow Input Monitoring the first time a keyed shortcut can't be heard.
- (b) Never ask for Input Monitoring. If key presses need it, keyed shortcuts stay on macOS's global shortcuts. That brings back the two-system design.

Recommendation: (a). It is Hex's model, and the only one-system design.

### Q21: Older builds and a modifier-only first cleanup key

**Answer:** (a) Store the keyed cleanup key first. Hex has nothing to copy here: this is Myna's rule that older builds keep working (`AGENTS.md`, *Compatibility*). (user, Q22)

If the first Dictate with cleanup key is modifier-only (⌃⌥) and the second is a normal key (⌥C), an older Myna can't read the first and keeps the second. It then refuses every voice typing change with "Set the first Dictate with cleanup key before a second one." No data is lost, and clearing the second key fixes it. Trial 1 proved this against beta.28.

- (a) **Swap them when saving.** Both are cleanup keys and do the same thing, so Myna stores the keyed one first and the modifier-only one second. An older build then reads the keyed one as the first and works. Settings shows them in that order.
- (b) Refuse a modifier-only first cleanup key while a second one is set.
- (c) Accept it, and add it to *Out of scope* beside Q6's cost.

Recommendation: (a). No refusal, nothing for the user to do, and the older build keeps working. The only visible change is the order of the two cleanup keys.

### Q24: One modifier alone

**Answer:** As Hex does: one modifier alone (⌥, ⌘, ⌃, ⇧) can be a shortcut. The 0.3 s rule keeps quick taps from starting it. This replaces Q1's refusal of one modifier and Q15's one-modifier error. (user, Q22)

Hex allows one modifier alone (⌥). You said earlier that one modifier alone should be refused.

- (a) **Keep it refused.** Two or more modifiers, or modifiers with a key.
- (b) Allow it, as Hex does. The 0.3 s rule covers quick ⌥ taps.

Recommendation: (a), your earlier rule.

### Q25: Left and right modifiers, fn as a modifier

**Answer:** As Hex does: fn is a modifier like the others, and ⌘, ⌥, ⌃ and ⇧ can each be set to left, right or either side. fn has no side. This replaces Q8 and Q9. (user, Q22)

- (a) **fn counts as a modifier** (fn⌃ is a set). Left and right are the same.
- (b) Both, as Hex does: also choose left ⌥ or right ⌥.

Recommendation: (a). It covers your request, and choosing a side needs new recorder UI.

### Q26: Meeting notes' key

**Answer:** The same tap and rules for meeting notes' key. Hex has no meetings. Modifier-only keys stay voice typing only (Q5). (user, Q22)

- (a) **Through the same tap**, with the same rules for keyed shortcuts. Modifier-only keys stay voice typing only, as today.
- (b) Leave meeting notes on macOS's global shortcuts.

Recommendation: (a). One system for every shortcut, as Hex does.

### Q27: Shortcuts in password fields

**Answer:** As Hex does: no special handling. In a password field, fn and modifier-only keys work and keyed shortcuts don't. (user, Q22)

While a password field has focus, macOS hides key presses from every tap (Secure Input). Modifier changes still arrive. So fn and modifier-only keys work there, and keyed shortcuts don't.

- (a) **Accept it.**
- (b) Fall back to macOS's global shortcuts during Secure Input, as VoiceInk does.

Recommendation: (a). Dictating into a password field is rare, and (b) brings back the second system.

### Q22: Copy Hex's shortcut model

**Answer:** Copy Hex's model: one event tap watches every shortcut (key presses and modifier changes), with Hex's timing rules. No hacky, patchy work. (user)

Replaces the scope in Q14 and the answers built on it (Q2, Q3, Q12). Trial 1 showed that Q14's two-system design (macOS global shortcuts for keyed shortcuts, the fn tap for modifier sets) breaks where the two meet (C10, C11, C12, C60). Hex's rules (`docs/hotkey-semantics.md` in kitlangton/Hex):

- Modifier-only: recording starts on press. In the first 0.3 s, a release, a click, another key or another modifier discards it silently. After 0.3 s, only Esc cancels, and a release stops and transcribes.
- Keyed: a press shorter than 0.2 s is discarded silently. Between 0.2 s and 1 s, another key or another modifier stops it. After 1 s, other keys are ignored. A release or Esc always stops.
- Esc is read from the tap, so no `<set>+Escape` is registered (this also settles #507).

### Q20: A keyed shortcut on the same modifiers as a modifier-only one [superseded by Q22]

**Answer:** Not needed. Under Hex's model (Q22), pressing C within 0.3 s of ⌃⌥ discards the ⌃⌥ press, and ⌃⌥C then fires as its own key. (user, Q22)

With Dictate ⌃⌥ and Dictate with cleanup ⌃⌥C, Settings saves both with no error, and then cleanup never works. Holding ⌃⌥ already starts plain Dictate, so pressing C can't switch it to cleanup. In Tap mode, cleanup starts and stops at once. The meeting key does the same (⌃⌥M beside Dictate ⌃⌥). Trial 1 proved this with a test.

- (a) **Refuse it.** Settings refuses a shortcut whose modifiers are exactly another key's modifier-only set, in either order of setting them: "Control Option is already the Dictate shortcut, so Control Option C can't work. Pick another key."
- (b) Allow it, and add this to *Out of scope* as a known cost.

Recommendation: (a). Two of Myna's own keys breaking each other with no message looks like a bug.

### Q15: The two new error texts in the recorder [superseded by Q22]

**Answer:** (a). One modifier: "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." Meeting notes: "Modifiers alone can’t start meeting notes. Add another key with them." (user)

The recorder needs a line for one modifier alone, and the meeting notes recorder needs one for a modifier-only key.

- (a) One modifier: "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." Meeting notes: "Modifiers alone can’t start meeting notes. Add another key with them."
- (b) Other words from the owner.

Recommendation: (a). The second line follows today's "fn alone can’t start meeting notes. Add another key with it."

### Q14: Scope of the job [superseded by Q22]

**Answer:** Keep shortcuts as they work today. Add one thing: two or more modifiers held together, the Hyper key (⌃⌥⌘⇧) included, can be a voice typing shortcut. (user)

The owner cut the job to this after Q1 to Q13 were asked ("you are overthinking and deviating a lot"). Q1 to Q13 below are answered from it: the smallest change that adds modifier combos and changes nothing else.

### Q1: The full rule for what can't be a shortcut [superseded by Q22]

**Answer:** Today's rule stays, with one addition: two or more modifiers alone (⌃⌥, ⌘⇧, ⌃⌥⌘, ⌃⌥⌘⇧…) are allowed. One modifier alone stays refused. (user, Q14)

### Q2: When does a modifier-only shortcut start in Hold mode? [superseded by Q22]

**Answer:** Like any shortcut today: it starts when the set is held and stops when it's let go. No hold threshold and no cancel on another key. (user, Q14)

Known cost: holding the set for another app's shortcut (⌃⌥⌘← in a window manager) starts a dictation too, because Myna doesn't watch other keys. Accepted with the scope cut.

### Q3: How does a modifier-only shortcut work in Tap mode? [superseded by Q22]

**Answer:** Like any shortcut today: pressing the set starts, pressing it again stops. (user, Q14)

### Q4: Exact set, or the set plus more?

**Answer:** Exact set, as a keyed shortcut matches its exact modifiers today. Letting go of any modifier in the set counts as letting go of the shortcut. (user, Q14)

### Q5: Meeting notes' key too, or only voice typing?

**Answer:** Voice typing only. The meeting notes key stays as it is. (user, Q14)

### Q6: How a modifier-only key is stored, and what older builds do

**Answer:** In the same settings as today, in the same accelerator form (`Ctrl+Alt+Super+Shift`). An older build can't parse it and falls back as it does for any key it can't read. (user, Q14)

### Q7: fn on an external keyboard

**Answer:** Out of scope. fn stays as it is. (user, Q14)

macOS treats fn as a key only on Apple keyboards; most other keyboards never send it (`research/macos-modifier-shortcuts.md`, section 2). No app can fix that.

### Q8: Left and right modifiers [superseded by Q22]

**Answer:** The same: left ⌥ and right ⌥ are both ⌥. (user, Q14)

### Q9: fn as one of the modifiers in a set [superseded by Q22]

**Answer:** No. fn stays a key of its own, alone, as today. (user, Q14)

### Q10: How the recorder takes a modifier-only key

**Answer:** The recorder saves the modifiers held when the last of them is let go, if there were two or more. One modifier alone shows an error. Keyed shortcuts are recorded as today. (user, Q14)

### Q11: One modifier-only key inside another

**Answer:** Not handled. Keys clash only when they are the same, as today. (user, Q14)

### Q12: Watching other keys may need Input Monitoring [superseded by Q22]

**Answer:** Not needed. Myna watches only modifier changes, as the fn tap does today, so Accessibility stays the only permission. (user, Q14)

### Q13: A hint on combos other apps use a lot

**Answer:** No hint. (user, Q14)

### Q16: Does Esc drop a dictation while a modifier-only key is held?

**Answer:** Yes, as it does while a keyed shortcut is held (Q14: shortcuts work as today). `esc_keys` in `session.rs` gives Esc with the whole set for a modifier-only key (AC36). (enrich)

Today `esc_keys` cuts each key at its last `+` to find its modifiers. For `Ctrl+Alt` that gives `Ctrl+Escape`, so Esc pressed with ⌃ ⌥ held would not be caught, and ⌃ Esc would be taken from other apps for no reason. The spec said the job touches nothing in `session.rs`; it now touches this one function.

### Q17: How is the onboarding recorder checked?

**Answer:** By reading. AC8 is now `[reading]`: onboarding builds the shared recorder with `mods: true` and passes key-up to it. (enrich)

The spec asked for a UI test, and the design named "the onboarding UI test". No UI test opens onboarding today (`tests/` has none), and a first one would need fakes for every command the page calls. The recorder is the one AC1 to AC7 test on the voice typing page.

### Q18: One modifier alone in the meeting notes recorder

**Answer:** Nothing happens, as today: no error, and the recorder still listens. (enrich)

The design showed the "Hold two or more…" error for one modifier in every recorder. In meeting notes that text would be wrong, because two or more are refused there too. Q5 says the meeting notes key stays as it is. AC12 says so now.

### Q19: Smaller fixes to the pack

**Answer:** Five fixes, none of which changes what the owner decided. (enrich)

- AC10 named something a UI test can't see ("the shortcuts are back"). It now says `voice_pause` is not called again after the pick.
- AC24 said the last answer is pressed "only when" the exact set is held. It now also says it is pressed whenever the exact set is held.
- `design.md` says the tap's message tells which of fn and the held set changed. Without that, a modifier pressed while fn is held would answer fn's press a second time.
- `design.md` has a *One source* note: where a key change takes effect, and the order of the writes.
- *Out of scope* names the cost of Q6: an older build reads a modifier-only Dictate key as `Alt+Space`, which another action may hold by then.
