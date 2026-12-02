# Read-back across apps

Question: after Myna pastes, can it read the focused field back through the Accessibility (AX) API, reliably and without disturbing the app? See the ticket (the issue “Read-back across apps” (milestone Learn from bad dictations)).

Method: docs and public sources only. Nothing was run on this Mac. Per-app rows for native apps are mostly **unconfirmed**: Apple publishes attribute names, not a per-app support matrix, and no public source states it for Mail, Notes, Messages or Terminal.

## Verdict

- Native Cocoa text views (Notes, Mail composer, Messages, Terminal): very likely yes. Unconfirmed per app.
- Chromium and Electron apps (Chrome, Slack, VS Code, Notion, WhatsApp if Electron): partial. The tree only exists after something turns accessibility on, and each read costs an IPC hop.
- Safari: likely yes for textarea and contenteditable (WebKit has its own AX tree). Unconfirmed.
- Google Docs: no. Canvas rendering; text reaches AX only if the user turns on screen reader support in Docs.
- Password fields: skip when the subrole is the secure text field subrole.

## Per-app table

| App | Verdict | How | Caveats | Source |
|---|---|---|---|---|
| Notes, Mail, Messages | Likely yes, unconfirmed | System-wide element, then `AXFocusedUIElement`; read `AXValue`, `AXSelectedTextRange`, `AXNumberOfCharacters` | No per-app confirmation. Mail's composer and Messages' field may be WebKit-backed. Verify on a real build. | Attributes: [Apple AX docs](https://developer.apple.com/documentation/applicationservices/axuielement_h). Speed: ["For most native macOS apps, AX queries return in <1ms"](https://github.com/FuJacob/cotabby/issues/209) (practitioner claim, not a spec) |
| Terminal | Unconfirmed | Same as above; the view is a text area, `AXValue` would likely be scrollback | May return the whole scrollback, not the prompt line. No source found. | none found |
| Safari (textarea, contenteditable) | Unconfirmed, probably yes | WebKit builds its AX tree on demand; no enable flag is documented | No source says whether an enable step is needed. | [WebKit accessibility notes](https://trac.webkit.org/wiki/WebKitAccessibilityPerformance?format=txt) (nothing on text reads) |
| Chrome (textarea, contenteditable) | Partial | Tree is "off by default and enabled automatically on-demand" ([Chromium overview](https://chromium.googlesource.com/chromium/src/+/main/docs/accessibility/overview.md)). Third-party tools set `AXEnhancedUserInterface` on the app element; Chromium debounces updates with a timer ([commit, bug 1509023](https://chromium.googlesource.com/chromium/src/+/34d5b59a67da7b0ea1a3eb90835467eb63e7262e)) | The first read after enabling may see an empty tree (unconfirmed). Textarea vs contenteditable role and value differences: unconfirmed. Enable cost below. | as linked |
| Slack, Notion, WhatsApp (if Electron) | Partial | Set `AXManualAccessibility = true` on `AXUIElementCreateApplication(pid)`. Electron documents this for third-party assistive tech ([docs](https://www.electronjs.org/docs/latest/tutorial/accessibility)); handler in [electron_application.mm](https://github.com/electron/electron/blob/main/shell/browser/mac/electron_application.mm) | System assistive utilities "have priority" and can override. The set can log an AXError yet still work ([2023 fix](https://github.com/dsanders11/electron/commit/22140a68fd58d4b3392a038bf01f1ec47d619306)). Spotify is reported as an exception ([forum](https://community.spotify.com/t5/Spotify-for-Developers/enable-Accessibility-programmatically-on-macOS/td-p/5410113)). Whether WhatsApp desktop is Electron or exposes its field: unconfirmed. | as linked |
| VS Code editor | Partial to no | Monaco has a screen-reader mode, `editor.accessibilitySupport` (`auto` detects VoiceOver) ([docs mirror](https://vscode-docs-arc.readthedocs.io/en/latest/editor/accessibility/)) | Docs say VoiceOver support for the editor is limited on macOS. Whether editor text reaches `AXValue` without that mode: unconfirmed. | linked |
| Google Docs | No | None reliable | Canvas-based rendering since 2021 ([Google](https://workspaceupdates.googleblog.com/2021/05/Google-Docs-Canvas-Based-Rendering-Update.html)). Assistive tech sees text only after the user ticks "Turn on screen reader support" ([Google help](https://support.google.com/docs/answer/6282736)). WebAIM found only rudimentary support ([WebAIM](https://webaim.org/blog/seismic-change-to-docs/)). | as linked |

## Answers to the ticket's questions

### Getting the right element

Ask the system-wide element (or the frontmost app element) for `AXFocusedUIElement`, then read `AXValue` and `AXSelectedTextRange`. Names are in the [AXUIElement reference](https://developer.apple.com/documentation/applicationservices/axuielement_h). I could not fetch the per-attribute pages, so which apps implement `AXNumberOfCharacters` is **unconfirmed**. The length of `AXValue` is the fallback.

### Enabling the tree, and its cost

- Electron: `AXManualAccessibility`. Electron turns on `ui::kAXModeComplete`, the heaviest mode ([source](https://github.com/electron/electron/blob/main/shell/browser/mac/electron_application.mm)).
- Chrome: `AXEnhancedUserInterface`. Electron's handler waits 2 s to debounce ([source](https://github.com/electron/electron/blob/main/shell/browser/mac/electron_application.mm)); Chromium added a timer for the same reason on Sonoma ([commit](https://chromium.googlesource.com/chromium/src/+/34d5b59a67da7b0ea1a3eb90835467eb63e7262e)).
- `AXEnhancedUserInterface` is undocumented by Apple and is the flag VoiceOver sets. Electron added its own attribute so tools needn't touch it ([Electron 2017 change](https://ayakael.net/mirrors/electron/commit/94dd068e15314ba990fb7b96a6c8e4ff100b19c1), seen only through a search summary).
- Cost: Chromium says enabled accessibility "can impact loading times, performance, and battery life"; its own experiment suggests the degradation is "quite high". About 5-10% of users already have it on, often via password managers ([Chrome blog](https://developer.chrome.com/blog/chromium-accessibility-performance)). A Chromium FAQ reportedly names window managers such as Rectangle as causes of slowdowns and crashes (search summary only, FAQ not opened: unconfirmed).
- Whether the flag should be unset afterwards, and whether it persists for the app's lifetime: unconfirmed.
- Implication: enable once per app, only when read-back is on, and only when the first read finds no tree.

### Read speed and polling

- No official numbers. A practitioner report: native apps under 1 ms, Chromium and Electron apps "10-50ms+" per call, since each web-view read is a cross-process hop; `AXObserver` is described as flaky on web views ([cotabby issue 209](https://github.com/FuJacob/cotabby/issues/209)). Anecdote, not a benchmark.
- Cost on a long field is unmeasured in public sources: unconfirmed. Each `AXValue` read copies the whole string.
- Safer design: one read shortly after the paste, one more after a quiet period or when focus leaves. If Myna polls, do it off the main thread with a timeout (`AXUIElementSetMessagingTimeout` exists in the AX API; I couldn't fetch its page, so default behaviour is unconfirmed).

### Password fields

Check `AXSubrole` against the secure text field subrole (`NSAccessibilitySecureTextFieldSubrole`, "AXSecureTextField") before any value read ([Apple](https://developer.apple.com/tutorials/data/documentation/appkit/nsaccessibility-swift.struct/subrole/securetextfield.md)). One automation tool's release notes say such fields expose no value at all ([GitHub Next desktop-tools](https://github.com/githubnext/desktop-tools/releases/tag/v0.13.1), third-party). Apple's page does not say the value is withheld, so Myna must check the subrole and not rely on an empty value. Browsers expose password inputs; WebKit tests this ([layout test](https://webkit.googlesource.com/WebKit/+/master/LayoutTests/accessibility/password-field-value.html)). Custom fake password fields in web pages carry no such subrole: how to catch them is unconfirmed.

### Same field still focused?

Compare the new `AXFocusedUIElement` with the one captured at paste time using `CFEqual`, not pointer equality. Apple engineers say each call returns a fresh ref and `CFEqual` tells whether it is the same UI object ([2003](https://lists.apple.com/archives/accessibility-dev/2003/Mar/msg00057.html), [2006](https://lists.apple.com/archives/accessibility-dev/2006/Jun/msg00010.html)). A 2003 post reports a failure for menus ([thread](https://lists.apple.com/archives/accessibility-dev/2003/Mar/msg00050.html)), and Chromium web elements may behave differently: unconfirmed. Fallback: compare pid, window and role; on mismatch, stop reading.

## Gaps

- Real behaviour for Notes, Mail, Messages, Terminal, Safari, Notion, WhatsApp and the VS Code editor can only be settled by running the AX calls. The no-driving rule forbids that here. A short Accessibility Inspector pass by the user would settle it.
- I found no open-source dictation or grammar-checker source that documents the read-back recipe. Fetches of Chromium's `browser_accessibility_cocoa.mm` and Apple's per-attribute pages failed with 404.
