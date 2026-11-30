// The macOS folder picker, for Save each meeting as Markdown. Main thread only: Rust calls it there.

import AppKit

/// The folder the user picked, as a strdup'd path Rust frees, or null when they cancelled. `start` opens it there.
@_cdecl("myna_pick_folder")
public func pickFolder(_ start: UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>? {
    let panel = NSOpenPanel()
    panel.canChooseFiles = false
    panel.canChooseDirectories = true
    panel.canCreateDirectories = true
    panel.allowsMultipleSelection = false
    panel.prompt = "Choose"
    panel.message = "Pick a folder for your meetings' Markdown files, like an Obsidian vault."
    if let start, let s = String(validatingCString: start), !s.isEmpty { panel.directoryURL = URL(fileURLWithPath: s) }
    NSApp.activate(ignoringOtherApps: true) // Myna lives in the menu bar: bring the panel to the front
    guard panel.runModal() == .OK, let url = panel.url else { return nil }
    return strdup(url.path)
}
