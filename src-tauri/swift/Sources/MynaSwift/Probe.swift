// Debug probe for the meeting tap: set MYNA_PROBE=<file> and every line goes to that file. Off when unset.
// Logs formats, devices, processes and the call app's mute controls, never audio or text said.

import AppKit
import ApplicationServices
import CoreAudio

let probePath = ProcessInfo.processInfo.environment["MYNA_PROBE"].flatMap { $0.isEmpty || $0 == "0" ? nil : $0 }
private let probeQueue = DispatchQueue(label: "myna.probe")
private let probeStart = Date()

func probe(_ line: @autoclosure () -> String) {
    guard let path = probePath else { return }
    let text = String(format: "%8.3f swift ", Date().timeIntervalSince(probeStart)) + line() + "\n"
    probeQueue.async {
        if !FileManager.default.fileExists(atPath: path) { FileManager.default.createFile(atPath: path, contents: nil) }
        guard let h = FileHandle(forWritingAtPath: path) else { return }
        h.seekToEndOfFile()
        h.write(Data(text.utf8))
        try? h.close()
    }
}

/// Counters the IO block bumps and the poll reads. Racy on purpose: a probe, not a meter.
final class ProbeStats {
    var callbacks = 0
    var frames = 0
    var buffers = 0
    // The first two buffers only, so the IO block never allocates.
    var ch0: UInt32 = 0, bytes0: UInt32 = 0, ch1: UInt32 = 0, bytes1: UInt32 = 0
    var since = Date()
}

private func scoped<T>(_ obj: AudioObjectID, _ sel: AudioObjectPropertySelector, _ scope: AudioObjectPropertyScope, _ value: T) -> T? {
    var addr = AudioObjectPropertyAddress(mSelector: sel, mScope: scope, mElement: kAudioObjectPropertyElementMain)
    var v = value
    var size = UInt32(MemoryLayout<T>.size)
    let err = withUnsafeMutablePointer(to: &v) { AudioObjectGetPropertyData(obj, &addr, 0, nil, &size, $0) }
    return err == noErr ? v : nil
}

func describe(_ f: AudioStreamBasicDescription) -> String {
    let float = f.mFormatFlags & kAudioFormatFlagIsFloat != 0
    let nonInterleaved = f.mFormatFlags & kAudioFormatFlagIsNonInterleaved != 0
    return "rate=\(f.mSampleRate) ch=\(f.mChannelsPerFrame) bits=\(f.mBitsPerChannel) float=\(float) nonInterleaved=\(nonInterleaved) bytesPerFrame=\(f.mBytesPerFrame) id=\(f.mFormatID)"
}

func describeDevice(_ id: AudioObjectID) -> String {
    let g = kAudioObjectPropertyScopeGlobal
    let name = scoped(id, kAudioObjectPropertyName, g, "" as CFString) as String? ?? "?"
    let rate = scoped(id, kAudioDevicePropertyNominalSampleRate, g, Float64(0)) ?? -1
    let inFmt = scoped(id, kAudioDevicePropertyStreamFormat, kAudioObjectPropertyScopeInput, AudioStreamBasicDescription()).map(describe) ?? "none"
    let outFmt = scoped(id, kAudioDevicePropertyStreamFormat, kAudioObjectPropertyScopeOutput, AudioStreamBasicDescription()).map(describe) ?? "none"
    return "device=\(id) name=\"\(name)\" nominal=\(rate) in[\(inFmt)] out[\(outFmt)]"
}

/// Default input and output devices, and every Core Audio process with its responsible app, kept or not.
func probeSystem() {
    guard probePath != nil else { return }
    let sys = AudioObjectID(kAudioObjectSystemObject)
    let g = kAudioObjectPropertyScopeGlobal
    if let out = scoped(sys, kAudioHardwarePropertyDefaultOutputDevice, g, AudioObjectID(0)) { probe("default output: " + describeDevice(out)) }
    if let inp = scoped(sys, kAudioHardwarePropertyDefaultInputDevice, g, AudioObjectID(0)) { probe("default input: " + describeDevice(inp)) }
    var addr = AudioObjectPropertyAddress(mSelector: kAudioHardwarePropertyProcessObjectList, mScope: g, mElement: kAudioObjectPropertyElementMain)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(sys, &addr, 0, nil, &size) == noErr else { probe("process list: unreadable"); return }
    var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
    guard AudioObjectGetPropertyData(sys, &addr, 0, nil, &size, &ids) == noErr else { probe("process list: unreadable"); return }
    let responsible = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "responsibility_get_pid_responsible_for_pid").map { unsafeBitCast($0, to: (@convention(c) (pid_t) -> pid_t).self) }
    for id in ids {
        let pid = scoped(id, kAudioProcessPropertyPID, g, pid_t(0)) ?? -1
        let input = scoped(id, kAudioProcessPropertyIsRunningInput, g, UInt32(0)) ?? 9
        let output = scoped(id, kAudioProcessPropertyIsRunningOutput, g, UInt32(0)) ?? 9
        guard input == 1 || output == 1 else { continue }
        let bundle = scoped(id, kAudioProcessPropertyBundleID, g, "" as CFString) as String? ?? ""
        let owner = responsible?(pid) ?? -1
        let ownerApp = NSRunningApplication(processIdentifier: owner)
        let policy = ownerApp.map { $0.activationPolicy == .regular ? "regular" : "\($0.activationPolicy.rawValue)" } ?? "none"
        probe("process obj=\(id) pid=\(pid) bundle=\(bundle) owner=\(owner) ownerBundle=\(ownerApp?.bundleIdentifier ?? "?") policy=\(policy) input=\(input) output=\(output)")
    }
}

private let axQueue = DispatchQueue(label: "myna.probe.ax")

/// The call app's buttons whose labels mention the mic or muting, so we can see whether its mute state is readable.
/// Buttons only: captions and chat are text elements, and what people say never goes in the file.
func probeMuteControls(pids: [pid_t]) {
    guard probePath != nil else { return }
    axQueue.async {
        probe("ax trusted=\(AXIsProcessTrusted())")
        for pid in Set(pids) {
            let app = AXUIElementCreateApplication(pid)
            // Electron and Chrome build their tree only when asked.
            AXUIElementSetAttributeValue(app, "AXManualAccessibility" as CFString, kCFBooleanTrue)
            AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
            var seen = 0, hits = 0
            func text(_ e: AXUIElement, _ attr: String) -> String {
                var v: CFTypeRef?
                guard AXUIElementCopyAttributeValue(e, attr as CFString, &v) == .success, let v else { return "" }
                if let s = v as? String { return s }
                if let n = v as? NSNumber { return n.stringValue }
                return ""
            }
            func walk(_ e: AXUIElement, _ depth: Int) {
                guard seen < 8000, depth < 80 else { return }
                seen += 1
                let fields = ["AXRole", "AXTitle", "AXDescription", "AXHelp", "AXIdentifier"].map { text(e, $0) }
                let label = fields[1...].joined(separator: " ").lowercased()
                if ["AXButton", "AXCheckBox"].contains(fields[0]), ["mic", "mute"].contains(where: label.contains) {
                    hits += 1
                    probe("ax pid=\(pid) depth=\(depth) role=\(fields[0]) title=\"\(fields[1])\" desc=\"\(fields[2])\" help=\"\(fields[3])\" id=\"\(fields[4])\"")
                }
                var kids: CFTypeRef?
                guard AXUIElementCopyAttributeValue(e, kAXChildrenAttribute as CFString, &kids) == .success, let list = kids as? [AXUIElement] else { return }
                for k in list { walk(k, depth + 1) }
            }
            walk(app, 0)
            probe("ax pid=\(pid) walked=\(seen) hits=\(hits)")
        }
    }
}
