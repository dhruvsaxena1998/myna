// The Gather app's toolbar, read through Accessibility. Its buttons have no labels, so the bar is known by its shape:
// the mic button and its menu, then the camera button and its menu. Rust says what the mic button's look and the number
// of buttons mean.

import AppKit
import ApplicationServices

nonisolated(unsafe) private var bar: (pid: pid_t, row: AXUIElement)?
nonisolated(unsafe) private var search: (next: Date, wait: TimeInterval) = (.distantPast, 0)
private let reads = DispatchQueue(label: "myna.gather-bar")

private func value(_ e: AXUIElement, _ attr: String) -> CFTypeRef? {
    var v: CFTypeRef?
    return AXUIElementCopyAttributeValue(e, attr as CFString, &v) == .success ? v : nil
}

private func children(_ e: AXUIElement) -> [AXUIElement] { value(e, kAXChildrenAttribute) as? [AXUIElement] ?? [] }

/// The mic button in `kids`, when they're the toolbar's: an unlabelled button and a menu, twice in a row.
private func mic(_ kids: [AXUIElement]) -> AXUIElement? {
    guard (6...30).contains(kids.count) else { return nil }
    let shape = kids.map { e -> Character in
        switch value(e, kAXRoleAttribute) as? String {
        case "AXPopUpButton": return "m"
        case "AXButton": return [kAXTitleAttribute, kAXDescriptionAttribute].allSatisfy { (value(e, $0) as? String ?? "").isEmpty } ? "b" : "B"
        default: return "-"
        }
    }
    guard let at = String(shape).range(of: "bmbm") else { return nil }
    return kids[String(shape).distance(from: String(shape).startIndex, to: at.lowerBound)]
}

private func find(_ root: AXUIElement) -> AXUIElement? {
    var seen = 0
    func walk(_ e: AXUIElement, _ depth: Int) -> AXUIElement? {
        guard seen < 8000, depth < 80 else { return nil }
        seen += 1
        let kids = children(e)
        if mic(kids) != nil { return e }
        for k in kids { if let hit = walk(k, depth + 1) { return hit } }
        return nil
    }
    return walk(root, 0)
}

/// Whether a Core Audio process of the app whose bundle starts with `prefix` is on the mic: 1 or 0, -1 when it has none.
@_cdecl("myna_gather_on_mic")
public func gatherOnMic(_ prefix: UnsafePointer<CChar>) -> Int32 {
    let prefix = String(cString: prefix)
    let mine = (audioProcesses() ?? []).filter { $0.app.bundleIdentifier?.hasPrefix(prefix) == true }
    return mine.isEmpty ? -1 : mine.contains(where: \.input) ? 1 : 0
}

/// The toolbar of the running app whose bundle starts with `prefix`: `{"app", "pid", "look": [the mic button's classes],
/// "buttons": how many}` as JSON from strdup that Rust frees. Null when the app, its window or the bar isn't there.
@_cdecl("myna_gather_bar")
public func gatherBar(_ prefix: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let prefix = String(cString: prefix)
    guard AXIsProcessTrusted(),
          let app = NSWorkspace.shared.runningApplications.first(where: { $0.bundleIdentifier?.hasPrefix(prefix) == true && $0.activationPolicy == .regular }) else { return nil }
    return reads.sync {
        let pid = app.processIdentifier
        if bar?.pid != pid { (bar, search) = (nil, (.distantPast, 0)) }
        var kids = bar.map { children($0.row) } ?? []
        var button = mic(kids)
        if button == nil, Date() >= search.next {
            let root = AXUIElementCreateApplication(pid)
            AXUIElementSetMessagingTimeout(root, 0.5)
            AXUIElementSetAttributeValue(root, "AXManualAccessibility" as CFString, kCFBooleanTrue) // Electron builds its tree only when asked
            bar = find(root).map { (pid, $0) }
            kids = bar.map { children($0.row) } ?? []
            button = mic(kids)
            let wait = button == nil ? min(max(search.wait * 2, 1), 15) : 0
            search = (Date().addingTimeInterval(wait), wait)
        }
        guard let button else { return nil }
        let out: [String: Any] = ["app": app.localizedName ?? "Gather", "pid": Int(pid), "look": value(button, "AXDOMClassList") as? [String] ?? [], "buttons": kids.count]
        return (try? JSONSerialization.data(withJSONObject: out)).flatMap { strdup(String(decoding: $0, as: UTF8.self)) }
    }
}
