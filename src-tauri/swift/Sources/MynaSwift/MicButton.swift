// The call app's own mic button, read through Accessibility: macOS can't say an app holding the mic has muted it
// (Meet keeps the mic open and sends silence), but the button's label can. Rust owns the labels and what they mean.

import AppKit
import ApplicationServices

private final class Found {
    let element: AXUIElement
    init(_ element: AXUIElement) { self.element = element }
}

/// The button found per app, and when each app's tree may next be walked, so a missing button isn't searched for on
/// every read.
nonisolated(unsafe) private var found: [pid_t: Found] = [:]
nonisolated(unsafe) private var walked: [pid_t: (next: Date, wait: TimeInterval)] = [:]
/// The apps given AXEnhancedUserInterface, which is turned off again when the recording ends.
nonisolated(unsafe) private var enhanced: Set<pid_t> = []
/// Myna is quitting: no read after the last cleanup turns AXEnhancedUserInterface back on.
nonisolated(unsafe) private var quitting = false
private let buttons = DispatchQueue(label: "myna.mic-button")
/// A tree walk is up to a few thousand reads. While an app's button can't be found (Zoom, Slack: no known label),
/// the wait between walks doubles from 2 s to 30 s.
private let firstWait: TimeInterval = 2
private let longestWait: TimeInterval = 30

private func label(_ e: AXUIElement) -> String? {
    for attr in [kAXTitleAttribute, kAXDescriptionAttribute] {
        var v: CFTypeRef?
        if AXUIElementCopyAttributeValue(e, attr as CFString, &v) == .success, let s = v as? String, !s.isEmpty { return s }
    }
    return nil
}

private func known(_ text: String?, _ labels: [String]) -> Bool {
    guard let t = text?.lowercased() else { return false }
    return labels.contains { t.hasPrefix($0) }
}

/// The first button in `app`'s tree whose label is one of `labels`, within a bounded walk.
private func search(_ app: AXUIElement, _ labels: [String]) -> AXUIElement? {
    var seen = 0
    func walk(_ e: AXUIElement, _ depth: Int) -> AXUIElement? {
        guard seen < 8000, depth < 80 else { return nil }
        seen += 1
        var role: CFTypeRef?
        if AXUIElementCopyAttributeValue(e, kAXRoleAttribute as CFString, &role) == .success, role as? String == kAXButtonRole as String, known(label(e), labels) { return e }
        var kids: CFTypeRef?
        guard AXUIElementCopyAttributeValue(e, kAXChildrenAttribute as CFString, &kids) == .success, let list = kids as? [AXUIElement] else { return nil }
        for k in list { if let hit = walk(k, depth + 1) { return hit } }
        return nil
    }
    return walk(app, 0)
}

/// The mic button labels shown now by the apps using the mic: `[{"app", "label"}]` as JSON from strdup that Rust frees,
/// for buttons whose label starts with one of `labelsJSON` (a JSON array of lowercase labels). An app whose button
/// can't be found isn't listed. Null without the Accessibility permission or when Core Audio can't be read.
@_cdecl("myna_mic_buttons")
public func micButtons(_ labelsJSON: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    guard AXIsProcessTrusted(),
          let labels = (try? JSONSerialization.jsonObject(with: Data(String(cString: labelsJSON).utf8))) as? [String],
          let all = audioProcesses() else { return nil }
    var apps: [pid_t: String] = [:]
    for p in all where p.input { apps[p.app.processIdentifier] = p.app.localizedName ?? p.app.bundleIdentifier ?? "the call app" }
    let out: [[String: String]]? = buttons.sync {
        if quitting { return nil }
        found = found.filter { apps[$0.key] != nil } // apps that left the mic are forgotten
        walked = walked.filter { apps[$0.key] != nil }
        var out: [[String: String]] = []
        for (pid, name) in apps {
            if let f = found[pid], let l = label(f.element), known(l, labels) {
                out.append(["app": name, "label": l])
                continue
            }
            found[pid] = nil
            let wait = walked[pid]?.wait ?? 0
            if let w = walked[pid], Date() < w.next { continue }
            let app = AXUIElementCreateApplication(pid)
            AXUIElementSetMessagingTimeout(app, 0.5) // a hung app never holds Myna up for long
            // Electron apps and Chromium browsers build their tree for outside readers only when asked. The older
            // switch is a last resort: it's known to slow a browser's window animations.
            AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
            var hit = search(app, labels)
            if hit == nil, !enhanced.contains(pid) {
                AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
                enhanced.insert(pid)
                hit = search(app, labels)
            }
            if let e = hit, let l = label(e) {
                found[pid] = Found(e)
                walked[pid] = nil
                out.append(["app": name, "label": l])
            } else {
                let next = min(max(wait * 2, firstWait), longestWait)
                walked[pid] = (Date().addingTimeInterval(next), next)
            }
        }
        return out
    }
    guard let out else { return nil }
    return strdup(String(decoding: (try? JSONSerialization.data(withJSONObject: out)) ?? Data("[]".utf8), as: UTF8.self))
}

/// The recording ended, or Myna quits (`last`): the apps given AXEnhancedUserInterface get it back off, and the
/// buttons are forgotten. After the last one, no read sets it again.
@_cdecl("myna_mic_buttons_done")
public func micButtonsDone(_ last: Bool) {
    buttons.sync {
        if last { quitting = true }
        for pid in enhanced {
            let app = AXUIElementCreateApplication(pid)
            AXUIElementSetMessagingTimeout(app, 0.5)
            AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanFalse)
        }
        (enhanced, found, walked) = ([], [:], [:])
    }
}
