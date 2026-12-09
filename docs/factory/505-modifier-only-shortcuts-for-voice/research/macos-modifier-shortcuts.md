# macOS modifier-only shortcuts for voice typing

Research for job 505. Question: can Myna use shortcuts made only of two or more modifiers (⌃⌥, ⌘⇧, ⌃⌥⌘), held to talk or tapped?

Verified means I read the source. Unverified means a second-hand report or my inference. Nothing here was run on hardware.

## Short answers

1. The shortcut API cannot register a modifier-only hotkey. A CGEventTap on modifier changes can.
2. fn works on a MacBook because macOS treats fn as a key only for keyboards with Apple's USB vendor ID. Many external keyboards never send it. An app cannot add fn to a keyboard that does not send it.
3. The tap sees left and right modifiers through device bits. It cannot know that ⌃⌥ is "alone" until the user releases or waits. Every dictation app handles this with a hold threshold and a cancel on any other key.
4. A default tap needs Accessibility. The SDK header says that key-down and key-up events need it. One open-source app reports that key events also need Input Monitoring in practice. Test this. Secure Input hides key events from taps but, by two apps' reports, not modifier changes.
5. Avoid ⌘⇧ and ⌃⌘ as the only choices. Hyper (⌃⌥⌘ or ⌃⌥⌘⇧) is common, so a bare ⌃⌥⌘ will clash with it. ⌃⌥ is the least used.

## 1. Can RegisterEventHotKey or global-hotkey register modifiers only?

No.

- `RegisterEventHotKey` takes a key code and a modifier mask. global-hotkey passes `scan_code` and `mods` to it and returns `FailedToRegister` if the call fails. The call is at `src/platform_impl/macos/mod.rs`, `register`. [global-hotkey macOS backend](https://github.com/tauri-apps/global-hotkey/blob/dev/src/platform_impl/macos/mod.rs)
- If `key_to_scancode(hotkey.key)` returns `None`, the function registers nothing. The same file shows the Carbon call uses `kEventHotKeyExclusive`.
- `HotKey::new(mods: Option<Modifiers>, key: Code)` has no optional key. The string parser fails on `"Shift+Ctrl"` with `InvalidFormat`, and a lone `"Shift"` fails with `UnsupportedKey`. [global-hotkey hotkey.rs](https://github.com/tauri-apps/global-hotkey/blob/dev/src/hotkey.rs)
- tauri-plugin-global-shortcut wraps global-hotkey, so it has the same limit. (Inference from the dependency, not read in its source.)
- Carbon only fires a hot key event on a key press. Modifier changes are separate events (`kEventRawKeyModifiersChanged`) that need a different handler. Not verified in Apple docs, because developer.apple.com pages did not load.

Consequence: a modifier-only shortcut needs the same path as fn in `src-tauri/src/fnkey.rs`, a CGEventTap on `flagsChanged`.

Note: global-hotkey's own macOS backend also creates a `CGEventTapCreate` at Session, HeadInsert, Default for media keys. So that crate already uses an Accessibility-class tap for media keys.

## 2. fn on built-in versus external keyboards

What the sources say:

- Apple's built-in keyboards and Apple external keyboards send fn as a key event macOS understands. The flag is `NX_SECONDARYFNMASK` (0x00800000) in `IOLLEvent.h`. [IOLLEvent.h](https://github.com/apple-oss-distributions/IOHIDFamily/blob/main/IOHIDSystem/IOKit/hidsystem/IOLLEvent.h)
- Karabiner's Event Viewer names the key `apple_vendor_top_case_key_code: keyboard_fn` on usage page 0xFF. That is an Apple vendor usage, not a standard HID usage. Source is a kanata issue thread quoting Event Viewer, so second-hand. [kanata #975](https://www.github.com/jtroo/kanata/issues/975)
- Commenters on Michael Tsai's post say macOS allows fn behavior only on keyboards with Apple's USB vendor ID and a matching product ID, and that the behavior "is defined in the macOS kernel". Unverified, but it matches the Logitech facts below. [Tsai, The Hidden Secrets of the Fn Key](https://mjtsai.com/blog/2023/11/20/the-hidden-secrets-of-the-fn-key/)
- Logitech: "Logitech keyboards do not send the Fn/Globe key keycode in a manner that is compatible with Apple's specific shortcuts." Their fn is for F-key and media layers. This covers Logitech in general, with no model list. [Logitech support](https://support.logi.com/hc/articles/29752695205527-Logitech-keyboard-FN-key-behavior-on-macOS-or-iOS)
- Karabiner's Logi Options+ page says Logitech's Fn-Esc and similar function keys are not recognised with Karabiner running. [Karabiner Logi Options+ page](https://karabiner-elements.pqrs.org/docs/help/troubleshooting/logitech-logi-options-plus-compatibility)
- Wispr Flow's own help says fn assigned alone suppresses fn's usual action. Search results quote it saying external keyboards, Microsoft ones included, do not register fn. I did not read that exact line on the page. Its fix for a Mac without an Apple fn key is a Ctrl+Opt hold. [Flow shortcut rules](https://docs.wisprflow.ai/articles/2612050838-supported-unsupported-keyboard-hotkey-shortcuts), [Flow Secure Input page](https://docs.wisprflow.ai/articles/8841649969-fix-flow-shortcuts-blocked-by-macos-secure-keyboard-entry-secure-event-input)
- Hex issue 184: a user reports fn works from an Apple external keyboard. Another says "every other app can use FN regardless of keyboard type". These conflict and have no maintainer reply. [Hex #184](https://github.com/kitlangton/Hex/issues/184)

Which keyboards send fn (best evidence):

| Keyboard | Sends fn flag to macOS | Basis |
| --- | --- | --- |
| MacBook built-in | Yes | Myna's fnkey.rs works there |
| Apple Magic Keyboard | Yes | Hex #184 reporter; Keyboard Maestro thread says it shows as a USB device key. Second-hand. |
| Logitech MX Keys for Mac, MX Keys Mini | Not usable as Apple fn | Logitech support page, Karabiner issue 2012 (reporter's relay of Logitech support: "not fully macOS compatible") |
| Other Logitech | Same | Logitech support page |
| Microsoft and generic keyboards | No | Flow help via search result, unverified on the page |
| QMK/Keychron boards | Only with Apple IDs spoofed | QMK issue 2179 report, anecdotal |

I found no first-party list of keyboards that send fn and none that handle it in firmware. Treat the table as tendencies.

Can software detect it? Partly, and not usefully.

- A tap cannot tell. It only sees whether a `flagsChanged` event ever carried `SecondaryFn`. Absence proves nothing until the user presses fn.
- IOHIDManager can enumerate keyboards and read their vendor ID, and `hidutil list` shows the same on the command line. [hidutil help](https://ss64.com/mac/hidutil.html) (I ran `hidutil help` locally. It lists `property` and `list` commands.) Apple's vendor ID check is an inference from the Tsai comments, not a documented API.
- `hidutil property --set UserKeyMapping` remaps one HID usage to another, but only for usages the keyboard sends. If firmware swallows fn, there is nothing to remap. Not verified from Apple docs.
- Karabiner gets lower access with its own driver, which Myna cannot copy. Per Karabiner's docs and Tsai's commenters it still cannot create fn on non-Apple keyboards.

Practical design: let the user press the key to record it, as Flow does. If a recording of fn yields nothing, tell them to pick a modifier combo.

## 3. What a flagsChanged tap sees

Left and right modifiers.

- The event flags carry device-dependent bits beside the generic mask. From `IOLLEvent.h`: `NX_DEVICELCTLKEYMASK` 0x1, `NX_DEVICELSHIFTKEYMASK` 0x2, `NX_DEVICERSHIFTKEYMASK` 0x4, `NX_DEVICELCMDKEYMASK` 0x8, `NX_DEVICERCMDKEYMASK` 0x10, `NX_DEVICELALTKEYMASK` 0x20, `NX_DEVICERALTKEYMASK` 0x40, `NX_DEVICERCTLKEYMASK` 0x2000. Generic masks: shift 0x20000, control 0x40000, alt 0x80000, command 0x100000.
- The key code of each `flagsChanged` event says which physical key changed (left or right).
- VoiceInk uses both. It tests `modifierKeyIsDown(keyCode, flags, requiringDeviceBit: true)` with the `NX_DEVICE*` masks to tell left from right. [VoiceInk Shortcut.swift](https://github.com/Beingpax/VoiceInk/blob/main/VoiceInk/Features/Shortcuts/Models/Shortcut.swift)
- Flow's rule: "Left and right versions of the same key cannot be combined." That avoids ambiguity.
- Caveat: the device bits are not in Apple's public CGEventFlags docs. Treat them as stable in practice, not as a contract.

"Held alone" versus "about to press a key".

- The tap cannot predict. At the moment ⌃⌥ is down, it is the same event in both cases. Only later events decide: a `keyDown` means a chord, a release means a modifier-only press, time passing means a hold.
- Hex's design, from its docs and code. [Hex hotkey-semantics.md](https://github.com/kitlangton/Hex/blob/main/docs/hotkey-semantics.md)
  - Modifier-only hotkeys start recording on press. Minimum duration 0.3 s ("to prevent conflicts with OS shortcuts"). The setting is `max(minimumKeyTime, 0.3s)`.
  - Before 0.3 s, release, mouse click, another key or another modifier all silently discard the recording.
  - After 0.3 s, other keys, clicks and extra modifiers are ignored. Only Esc cancels, and release stops.
  - Double-tap window: 0.3 s. Esc always cancels.
  - A "dirty" state after cancel stops a re-trigger during a complex chord.
- Hex starts recording at press, then discards. So a ⌃⌥⌘ prefix of a window-manager shortcut starts and stops a recording within 0.3 s, silently.
- VoiceInk instead defers: `requiresStandaloneRelease` marks a modifier-only shortcut as a candidate and sets `isInterrupted` on any `keyDown`, `keyUp` or unrelated `flagsChanged` before release. It also calls an `onStandaloneModifierChord` handler on a non-modifier key so a running recording can be cancelled. [VoiceInk ShortcutMonitor.swift](https://github.com/Beingpax/VoiceInk/blob/main/VoiceInk/Features/Shortcuts/Coordination/ShortcutMonitor.swift)
- VoiceInk also ignores the "globe echo" of an fn tap so it cannot read as a chord.
- Superwhisper: double-tap of a modifier toggles recording, "a double tap owns its key", and press-and-hold records while a quick tap toggles. No thresholds published. [Superwhisper shortcuts](https://superwhisper.com/docs/get-started/settings-shortcuts)
- Wispr Flow: modifier alone is accepted as a binding. Up to three keys. When recording a combo, release the modifier last or only the modifier is saved.

Cost of the tap passing events through: the tap sees the prefix keys but must return the event unchanged (Myna's fn tap already returns `Keep`). Other apps still get ⌃⌥⌘+key.

## 4. Permissions and Secure Input

Permission for a default tap.

- Apple's SDK header comment on `CGEventTapCreate`: taps at `kCGHIDEventTap`, `kCGSessionEventTap`, `kCGAnnotatedSessionEventTap` or on a process "may only receive key up and down events if access for assistive devices is enabled" (Accessibility). If not permitted when the tap is created, "the appropriate bits in the mask are cleared. If that results in an empty mask, then NULL is returned." Read from `CGEvent.h` in the local macOS SDK (version 27.0). I could not load the matching developer.apple.com page.
- That comment names key-down and key-up only. It does not mention `flagsChanged`. Myna's fn tap has only `flagsChanged` in its mask, and it works under Accessibility, which matches.
- The same header has `CGPreflightListenEventAccess` and `CGRequestListenEventAccess` ("event listening access", macOS 10.15), which is Input Monitoring. The Apple pages for these did not load.
- Hex's code comment, for a `.defaultTap` at `cghidEventTap` with `keyDown`, `keyUp` and `flagsChanged`: "The tap only needs Accessibility to exist; without Input Monitoring, macOS simply withholds key events (modifiers still arrive), and creating the tap is what triggers the permission prompt." It also says `IOHIDCheckAccess` returns stale denials. [Hex KeyEventMonitorClient.swift](https://github.com/kitlangton/Hex/blob/main/Hex/Clients/KeyEventMonitorClient.swift)
- These two sources disagree. The header says Accessibility is enough for key events. Hex says key events also need Input Monitoring on current macOS. Risk for 505: if Myna adds `keyDown` to cancel on other keys, users may need an Input Monitoring grant on top of Accessibility. Test on the target macOS with Accessibility granted and Input Monitoring denied. Open question, not settled.

Secure Input (password fields, some terminals).

- Apple TN2150: when any process enables secure event input, the system stops passing keyboard events to every event tap, foreground or background. "The fix for this problem is to stop passing keyboard events to any intercept process whenever any process has enabled secure event input, whether that process is in the foreground or background." [TN2150](https://developer.apple.com/library/archive/technotes/tn2150/_index.html) The note is old and does not say whether it covers modifier changes.
- Wispr Flow's docs: under Secure Input, Fn hold and "Ctrl+Opt hold still work, since secure input blocks Ctrl+Opt+Space but not the Ctrl+Opt hold." Shortcuts with a non-modifier key are blocked. This is a vendor's observation, not Apple's. [Flow Secure Input page](https://docs.wisprflow.ai/articles/8841649969-fix-flow-shortcuts-blocked-by-macos-secure-keyboard-entry-secure-event-input)
- VoiceInk PR 929 says Apple documents that Secure Input withholds keyboard events from taps, and keeps modifier-only shortcuts on the tap and moves keyed shortcuts to Carbon during Secure Input. [VoiceInk #929](https://github.com/Beingpax/VoiceInk/pull/929)
- Result: under Secure Input, a modifier-only hold probably still starts. Cancel-on-other-key does not run because the `keyDown` is hidden. The user types into the password field, and the recording runs on. Design the hold to stop on release, and add a time limit.

## 5. Collisions

macOS shortcuts, from Apple's list. [Apple Mac keyboard shortcuts](https://support.apple.com/en-us/102650)

- ⌃⌘ prefix: F, N, Q (lock screen), T, A, D, Up Arrow, Space (Character Viewer).
- ⇧⌘ prefix: 3, 4, 5 (screenshots), 6, Space, N, Z, Q (log out), Delete, S, P, T, many Finder go-to letters.
- ⌃⌥⌘ prefix: 8 (invert colors), comma and period (contrast).
- ⌃⌥ prefix: Space (next input source).
- Modifier-only macOS actions: Fn-Fn (Character Viewer), ⌘ pressed twice (Type to Siri), ⌃⇧ held over the Dock (magnification), ⌥ and ⌘ held during drags and clicks. ⌘⌥ held while dragging makes an alias.
- Holding the modifier while another app does a click or drag is a real chord. A hold-to-talk on ⌘⇧ would start during ⌘⇧-click selection in Finder. Hex discards on a mouse click inside 0.3 s for this reason.

Third-party.

- Raycast Hyper Key: ⌃⌥⌘, optional Include Shift for ⌃⌥⌘⇧, bound to Caps Lock or a modifier or an F key. While on, Right Control is reserved, and under Secure Input only Raycast's Hyper shortcuts fire. [Raycast Hyper Key](https://manual.raycast.com/hyper-key)
- Caps Lock remapped to ⌃⌥⌘⇧ is the common Hyper setup (Karabiner and Raycast). A user on Hyper who also picks ⌃⌥⌘ for dictation fires dictation on every Hyper shortcut. I did not find a Karabiner doc stating the Hyper definition, so this is general practice.
- Rectangle and Magnet bind window moves to ⌃⌥+arrows and similar. I did not confirm Rectangle's defaults from its repo. Its README says to resolve conflicts by changing shortcuts or ignoring apps. [Rectangle](https://github.com/rxhanson/Rectangle)
- Flow bans reserved combos such as Cmd+C and Cmd+Tab, but accepts a lone modifier. VoiceInk's validator rejects a modifier-only shortcut only when its flag set is empty, and keeps a list of system-reserved keyed combos. [VoiceInk ShortcutValidator.swift](https://github.com/Beingpax/VoiceInk/blob/main/VoiceInk/Features/Shortcuts/State/ShortcutValidator.swift)

Suggestion from the evidence: allow any combo of two or more modifiers, with the 0.3 s threshold. Warn on ⌃⌥⌘ and ⌃⌥⌘⇧ (Hyper) and on ⌘⇧ and ⌃⌘ (heavy prefix use). Default to nothing or ⌃⌥.

## Open questions for the build

1. Does adding `keyDown` to the mask need Input Monitoring on macOS 15 and later with only Accessibility granted? Test it.
2. Do `flagsChanged` events still arrive during Secure Input on the target macOS? Flow and VoiceInk say yes. No Apple page confirms it.
3. Do device bits (`NX_DEVICE*`) appear in events from Bluetooth and non-Apple keyboards? Not checked.

## Sources used

Apple: SDK `CGEvent.h` (local, macOS 27.0 SDK), TN2150, Mac keyboard shortcuts. Apple developer.apple.com function pages did not load.
Code: global-hotkey (`hotkey.rs`, macOS `mod.rs`), IOHIDFamily `IOLLEvent.h`, Hex (`hotkey-semantics.md`, `KeyEventMonitorClient.swift`, issue 184), VoiceInk (`ShortcutMonitor.swift`, `Shortcut.swift`, `ShortcutValidator.swift`, PR 929), Rectangle README.
Vendor docs: Wispr Flow (two help articles), Superwhisper, Raycast, Logitech support, Karabiner (Logi Options+ page, issue 2012).
Second-hand: Tsai blog comments, kanata issue 975, QMK issue 2179, ss64 `hidutil` page.
