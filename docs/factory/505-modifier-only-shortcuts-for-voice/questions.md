## Open

### Q15: The two new error texts in the recorder

**Blocking:** no — wording only, and a later change is two strings.

The recorder needs a line for one modifier alone, and the meeting notes recorder needs one for a modifier-only key.

- (a) One modifier: "Hold two or more of ⌃ ⌥ ⇧ ⌘, or add a key." Meeting notes: "Modifiers alone can’t start meeting notes. Add another key with them."
- (b) Other words from the owner.

Recommendation: (a). The second line follows today's "fn alone can’t start meeting notes. Add another key with it."

## Answered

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
