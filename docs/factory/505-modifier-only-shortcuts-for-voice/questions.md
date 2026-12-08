## Open

### Q1: The full rule for what can't be a shortcut

**Blocking:** yes — it decides every key the recorder takes or refuses.

Today the recorder takes any key with ⌘, ⌥ or ⌃, and a key that doesn't type on its own (F1–F20, Page Up, Page Down, Home, End, Forward Delete). It refuses a key that types (letters, digits, punctuation, Space, Tab, Return, Delete, arrows) alone or with only ⇧. It can't take modifiers alone.

- (a) **Refused:** one modifier alone (⌘, ⌥, ⌃, ⇧); a key that types, alone or with only ⇧; Esc (it cancels the recorder); Caps Lock (macOS sends it as a toggle, with no press and release to hold). **Allowed:** two or more modifiers alone (⌃⌥, ⌘⇧, ⌃⌥⌘…); a modifier other than ⇧ with any key (⌘Space, ⌃⌥⌘D); a key that doesn't type, alone or with any modifiers (F5, ⇧F5); fn alone, for Dictate only.
- (b) As (a), but a key that doesn't type also needs a modifier (F5 alone refused).

Recommendation: (a). It only adds what you asked for, and nobody who set F5 alone loses their key.

### Q2: When does a modifier-only shortcut start in Hold mode?

**Blocking:** yes — it decides whether shortcuts in other apps that start with the same modifiers (⌃⌥⌘←) trigger Myna.

⌃⌥⌘ is also the start of many other apps' shortcuts (window managers, Raycast, a Hyper key). Myna can't tell "held ⌃⌥⌘ to talk" from "about to press ← for Rectangle" until a key comes or time passes.

- (a) **Start after a short hold.** Audio is kept from the moment the set is held, but the pill and start sound wait 250 ms. A key pressed before then cancels silently: no pill, no sound, nothing pasted. A key pressed after then cancels the dictation as Esc does.
- (b) Start at once, and cancel when another key comes. The pill and sound flash on every ⌃⌥⌘ shortcut you use in other apps.
- (c) Start at once, never cancel.

Recommendation: (a). No first word is lost, and other apps' shortcuts never flash the pill.

### Q3: How does a modifier-only shortcut work in Tap mode?

**Blocking:** yes — it is how the shortcut behaves.

- (a) **Fires on release:** press and let go of the set with no other key in between, and dictation starts. Do the same again and it stops. A key pressed while the set is down means it was another app's shortcut, so nothing happens.
- (b) Fires on press, like a keyed shortcut does today. Every ⌃⌥⌘ shortcut in other apps would start dictation.

Recommendation: (a).

### Q4: Exact set, or the set plus more?

**Blocking:** yes — it decides when a shortcut fires and stops.

- (a) **Exact.** Only that exact set held starts it: if Dictate is ⌃⌥, holding ⌃⌥⇧ doesn't start it. The order you press them in doesn't matter. In Hold mode, letting go of any one of them stops and pastes. Adding a modifier while dictating cancels, as Esc does.
- (b) The set plus more starts it too.

Recommendation: (a). With (b), ⌃⌥ would fire inside every ⌃⌥⌘ shortcut.

### Q5: Meeting notes' key too, or only voice typing?

**Blocking:** yes — it is the scope.

Meeting notes' Recording key uses the same recorder and starts or stops recording on a press.

- (a) **Same refusal rule for both, modifier-only for voice typing only.** The recorder for meeting notes refuses modifiers alone with "Meeting notes need a key with the modifiers."
- (b) Modifier-only for both, firing as in Tap mode (Q3).

Recommendation: (a). A meeting starts rarely, and starting one by mistake records people. Voice typing is where a fast key pays off.

### Q6: How a modifier-only key is stored, and what older builds do

**Blocking:** yes — it is stored data (`AGENTS.md`, *Compatibility*).

- (a) **The same settings (`voice_key`, `voice_key_clean`, and the second keys), as `Ctrl+Alt+Super`.** An older Myna can't read it and drops it: Dictate falls back to ⌥Space, and Dictate with cleanup has no key. Nothing locks up. If the user saves voice typing settings in the older build, it writes ⌥Space over their key.
- (b) A new setting for modifier-only keys, beside the current ones. An older build keeps the key it had before and never overwrites the new one. It's more code, and two places to keep in step.

Recommendation: (a). It's the same thing an older build already does with a key it can't parse, and going back a version is rare.

### Q7: fn on an external keyboard

**Blocking:** yes — fixing it or explaining it in Settings are different jobs.

Waiting on research (`research/macos-modifier-shortcuts.md`). This question is filled in when the research returns.

### Q8: Left and right modifiers

**Blocking:** no — a later change adds a choice and doesn't break stored keys.

- (a) **The same:** left ⌥ and right ⌥ are both ⌥.
- (b) Tell them apart, so right ⌥ alone could be a key.

Recommendation: (a). One modifier alone is refused anyway (Q1).

### Q9: fn as one of the modifiers in a set

**Blocking:** no — small, and the tap already sees fn.

- (a) **fn counts as a modifier:** fn⌃ is a valid set, and fn with a key (fn F5) keeps working as macOS sends it.
- (b) fn only alone.

Recommendation: (a).

### Q10: How the recorder takes a modifier-only key

**Blocking:** no — recorder detail, and cheap to change.

- (a) **Live keycaps, saved on release.** The button shows the modifiers as you hold them. When you let go of all of them, it saves the most it saw held at once if that was two or more. One modifier alone gives "Hold two or more modifiers, or add a key."
- (b) Save as soon as two modifiers are down.

Recommendation: (a). With (b) you could never record ⌃⌥⌘, because it would save at ⌃⌥.

### Q11: One modifier-only key inside another

**Blocking:** no — refusing now and allowing later is cheap.

For example, Dictate is ⌃⌥ and Dictate with cleanup is ⌃⌥⌘. Your fingers pass through ⌃⌥ on the way to ⌃⌥⌘.

- (a) **Refuse it** with "⌃⌥ is part of ⌃⌥⌘, the Dictate with cleanup shortcut. Pick another key."
- (b) Allow it. The set held when the 250 ms pass (Q2) decides, and a modifier added after that cancels.

Recommendation: (a). (b) gives a dictation that fails when you press too slowly.

## Answered
