## Open

### Q20: A keyed shortcut on the same modifiers as a modifier-only one

**Blocking:** yes — a spec change from trial 1 (C10, C60): it decides what Settings refuses.

With Dictate ⌃⌥ and Dictate with cleanup ⌃⌥C, Settings saves both with no error, and then cleanup never works. Holding ⌃⌥ already starts plain Dictate, so pressing C can't switch it to cleanup. In Tap mode, cleanup starts and stops at once. The meeting key does the same (⌃⌥M beside Dictate ⌃⌥). Trial 1 proved this with a test.

- (a) **Refuse it.** Settings refuses a shortcut whose modifiers are exactly another key's modifier-only set, in either order of setting them: "Control Option is already the Dictate shortcut, so Control Option C can't work. Pick another key."
- (b) Allow it, and add this to *Out of scope* as a known cost.

Recommendation: (a). Two of Myna's own keys breaking each other with no message looks like a bug.

### Q21: Older builds and a modifier-only first cleanup key

**Blocking:** yes — a spec change from trial 1 (C20): it is what an older build does with this data.

If the first Dictate with cleanup key is modifier-only (⌃⌥) and the second is a normal key (⌥C), an older Myna can't read the first and keeps the second. It then refuses every voice typing change with "Set the first Dictate with cleanup key before a second one." No data is lost, and clearing the second key fixes it. Trial 1 proved this against beta.28.

- (a) **Swap them when saving.** Both are cleanup keys and do the same thing, so Myna stores the keyed one first and the modifier-only one second. An older build then reads the keyed one as the first and works. Settings shows them in that order.
- (b) Refuse a modifier-only first cleanup key while a second one is set.
- (c) Accept it, and add it to *Out of scope* beside Q6's cost.

Recommendation: (a). No refusal, nothing for the user to do, and the older build keeps working. The only visible change is the order of the two cleanup keys.

## Answered

### Q15: The two new error texts in the recorder

**Answer:** (a). One modifier: "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." Meeting notes: "Modifiers alone can’t start meeting notes. Add another key with them." (user)

The recorder needs a line for one modifier alone, and the meeting notes recorder needs one for a modifier-only key.

- (a) One modifier: "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." Meeting notes: "Modifiers alone can’t start meeting notes. Add another key with them."
- (b) Other words from the owner.

Recommendation: (a). The second line follows today's "fn alone can’t start meeting notes. Add another key with it."

### Q14: Scope of the job

**Answer:** Keep shortcuts as they work today. Add one thing: two or more modifiers held together, the Hyper key (⌃⌥⌘⇧) included, can be a voice typing shortcut. (user)

The owner cut the job to this after Q1 to Q13 were asked ("you are overthinking and deviating a lot"). Q1 to Q13 below are answered from it: the smallest change that adds modifier combos and changes nothing else.

### Q1: The full rule for what can't be a shortcut

**Answer:** Today's rule stays, with one addition: two or more modifiers alone (⌃⌥, ⌘⇧, ⌃⌥⌘, ⌃⌥⌘⇧…) are allowed. One modifier alone stays refused. (user, Q14)

### Q2: When does a modifier-only shortcut start in Hold mode?

**Answer:** Like any shortcut today: it starts when the set is held and stops when it's let go. No hold threshold and no cancel on another key. (user, Q14)

Known cost: holding the set for another app's shortcut (⌃⌥⌘← in a window manager) starts a dictation too, because Myna doesn't watch other keys. Accepted with the scope cut.

### Q3: How does a modifier-only shortcut work in Tap mode?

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

### Q8: Left and right modifiers

**Answer:** The same: left ⌥ and right ⌥ are both ⌥. (user, Q14)

### Q9: fn as one of the modifiers in a set

**Answer:** No. fn stays a key of its own, alone, as today. (user, Q14)

### Q10: How the recorder takes a modifier-only key

**Answer:** The recorder saves the modifiers held when the last of them is let go, if there were two or more. One modifier alone shows an error. Keyed shortcuts are recorded as today. (user, Q14)

### Q11: One modifier-only key inside another

**Answer:** Not handled. Keys clash only when they are the same, as today. (user, Q14)

### Q12: Watching other keys may need Input Monitoring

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
