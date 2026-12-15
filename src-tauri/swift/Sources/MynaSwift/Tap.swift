// A meeting's Them track: a Core Audio process tap on the apps using the microphone, never the whole Mac,
// so music in another app stays out. Kept thin: Rust resamples, lines it up and writes it.

import AppKit
import CoreAudio

private let system = AudioObjectID(kAudioObjectSystemObject)

private func address(_ sel: AudioObjectPropertySelector) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress(mSelector: sel, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain)
}

private func read<T>(_ obj: AudioObjectID, _ sel: AudioObjectPropertySelector, _ value: T) -> T? {
    var addr = address(sel)
    var v = value
    var size = UInt32(MemoryLayout<T>.size)
    let err = withUnsafeMutablePointer(to: &v) { AudioObjectGetPropertyData(obj, &addr, 0, nil, &size, $0) }
    return err == noErr ? v : nil
}

private typealias Responsible = @convention(c) (pid_t) -> pid_t
// The app a helper process works for (Chrome's audio helper is Google Chrome). Private, so only if it's there.
private let responsible = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "responsibility_get_pid_responsible_for_pid").map { unsafeBitCast($0, to: Responsible.self) }

struct AudioProcess {
    let id: AudioObjectID
    let app: NSRunningApplication
    let input: Bool
    let output: Bool
}

/// Every Core Audio process object of a regular app (not Myna), folded into the app it works for, with whether it's
/// using the mic and playing sound right now. Nil when Core Audio can't be read. System listeners like Siri's aren't
/// regular apps, so they're left out. The tap and the call watcher share this one read.
func audioProcesses() -> [AudioProcess]? {
    var addr = address(kAudioHardwarePropertyProcessObjectList)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(system, &addr, 0, nil, &size) == noErr else { return nil }
    var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
    guard AudioObjectGetPropertyData(system, &addr, 0, nil, &size, &ids) == noErr else { return nil }
    let me = getpid()
    return ids.compactMap { id in
        guard let pid = read(id, kAudioProcessPropertyPID, pid_t(0)) else { return nil }
        let app = responsible?(pid) ?? pid
        guard pid != me, app != me, let running = NSRunningApplication(processIdentifier: app), running.activationPolicy == .regular else { return nil }
        return AudioProcess(id: id, app: running, input: read(id, kAudioProcessPropertyIsRunningInput, UInt32(0)) == 1,
                            output: read(id, kAudioProcessPropertyIsRunningOutput, UInt32(0)) == 1)
    }
}

/// The process objects to tap, with the app names: every process of each app whose mic is running.
private func micApps() -> [AudioObjectID: String] {
    let all = audioProcesses() ?? []
    let live = Set(all.filter(\.input).map(\.app.processIdentifier))
    var out: [AudioObjectID: String] = [:]
    for p in all where live.contains(p.app.processIdentifier) { out[p.id] = p.app.localizedName ?? p.app.bundleIdentifier ?? "An app" }
    return out
}

/// The apps using the mic or playing sound, one entry per app: `[{"bundle", "name", "input", "output"}]`, as JSON
/// from strdup that Rust frees. Null when Core Audio can't be read, so Rust can tell a failed read from "none".
@_cdecl("myna_audio_apps")
public func audioApps() -> UnsafeMutablePointer<CChar>? {
    guard let all = audioProcesses() else { return nil }
    var apps: [pid_t: [String: Any]] = [:]
    for p in all where p.input || p.output {
        var a = apps[p.app.processIdentifier] ?? ["bundle": p.app.bundleIdentifier ?? "", "name": p.app.localizedName ?? "", "input": false, "output": false]
        if p.input { a["input"] = true }
        if p.output { a["output"] = true }
        apps[p.app.processIdentifier] = a
    }
    return strdup(json(Array(apps.values)))
}

/// The default input device's UID, from strdup that Rust frees; null when it can't be read.
@_cdecl("myna_default_mic")
public func defaultMic() -> UnsafeMutablePointer<CChar>? {
    guard let dev = read(system, kAudioHardwarePropertyDefaultInputDevice, AudioObjectID(kAudioObjectUnknown)), dev != kAudioObjectUnknown,
          let uid = read(dev, kAudioDevicePropertyDeviceUID, "" as CFString) else { return nil }
    return strdup(uid as String)
}

/// Whether a WebKit process (Safari's, or any app built on WebKit) is using the mic. WebKit's voice processing turns
/// the built-in mic down by about 40 dB for every other app while it does.
@_cdecl("myna_webkit_on_mic")
public func webkitOnMic() -> Bool {
    var addr = address(kAudioHardwarePropertyProcessObjectList)
    var size: UInt32 = 0
    guard AudioObjectGetPropertyDataSize(system, &addr, 0, nil, &size) == noErr else { return false }
    var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
    guard AudioObjectGetPropertyData(system, &addr, 0, nil, &size, &ids) == noErr else { return false }
    return ids.contains { id in
        read(id, kAudioProcessPropertyIsRunningInput, UInt32(0)) == 1 && (read(id, kAudioProcessPropertyBundleID, "" as CFString) as String? ?? "").hasPrefix("com.apple.WebKit")
    }
}

private func json(_ value: Any) -> String {
    String(decoding: (try? JSONSerialization.data(withJSONObject: value)) ?? Data("{}".utf8), as: UTF8.self)
}

public typealias Audio = @convention(c) (UnsafeMutableRawPointer, UnsafePointer<Float>, Int, UInt32, Double) -> Void
public typealias Event = @convention(c) (UnsafeMutableRawPointer, UnsafePointer<CChar>) -> Void

/// The rate the call's audio really comes at, which the IO block reads.
private final class Rate: @unchecked Sendable {
    var hz: Double
    init(_ hz: Double) { self.hz = hz }
}

private final class Recording {
    let ctx: UnsafeMutableRawPointer
    let audio: Audio
    let event: Event
    var timer: DispatchSourceTimer?
    /// Only grows: an app that stops its mic (muted in Meet) stays tapped, so the other people stay in.
    var tapped: [AudioObjectID: String] = [:]
    var tap = AudioObjectID(kAudioObjectUnknown)
    var device = AudioObjectID(kAudioObjectUnknown)
    var proc: AudioDeviceIOProcID?
    let rate = Rate(48_000)
    var follow: AudioObjectPropertyListenerBlock?
    let stats = ProbeStats()
    var polls = 0

    init(_ ctx: UnsafeMutableRawPointer, _ audio: @escaping Audio, _ event: @escaping Event) {
        self.ctx = ctx
        self.audio = audio
        self.event = event
    }

    func say(_ value: [String: Any]) {
        json(value).withCString { event(ctx, $0) }
    }

    /// Picks up apps that started using the mic, and taps them all afresh: simpler than changing a live tap,
    /// and the gap is a few milliseconds that Rust fills with silence.
    func poll() {
        report()
        let now = micApps()
        guard !now.keys.allSatisfy({ tapped[$0] != nil }) else { return }
        tapped.merge(now) { a, _ in a }
        stop()
        do {
            try start(Array(tapped.keys))
            var names: [String] = []
            for n in tapped.values.sorted() where !names.contains(n) { names.append(n) }
            say(["apps": names])
        } catch {
            stop()
            say(["error": "\(error)"])
        }
    }

    /// MYNA_PROBE only: what the IO block saw since the last poll, the devices and processes, and every 10 s the call app's mute controls.
    func report() {
        guard probePath != nil else { return }
        polls += 1
        let secs = Date().timeIntervalSince(stats.since)
        probe(String(format: "io callbacks=%ld frames=%ld frames/s=%.0f buffers=%ld buf0=%dch/%dB buf1=%dch/%dB tapped=%@", stats.callbacks, stats.frames, Double(stats.frames) / max(secs, 0.001), stats.buffers, stats.ch0, stats.bytes0, stats.ch1, stats.bytes1, "\(tapped)"))
        (stats.callbacks, stats.frames, stats.since) = (0, 0, Date())
        if device != kAudioObjectUnknown { probe("aggregate: " + describeDevice(device)) }
        if tap != kAudioObjectUnknown, let f = read(tap, kAudioTapPropertyFormat, AudioStreamBasicDescription()) { probe("tap format now: " + describe(f)) }
        probeSystem()
        if polls % 5 == 1 {
            let pids = (audioProcesses() ?? []).filter(\.input).map(\.app.processIdentifier)
            probeMuteControls(pids: pids)
        }
    }

    struct Failed: Error, CustomStringConvertible {
        let description: String
    }

    func check(_ status: OSStatus, _ what: String) throws {
        if status != noErr { throw Failed(description: "Couldn't \(what) (Core Audio error \(status)).") }
    }

    func start(_ processes: [AudioObjectID]) throws {
        let desc = CATapDescription(stereoMixdownOfProcesses: processes)
        desc.isPrivate = true
        desc.muteBehavior = .unmuted
        try check(AudioHardwareCreateProcessTap(desc, &tap), "tap the call's audio")
        guard let format = read(tap, kAudioTapPropertyFormat, AudioStreamBasicDescription()) else { throw Failed(description: "Couldn't read the call audio's format.") }
        probe("tap start processes=\(processes) format: " + describe(format))
        // shortcut: assumes Float32 like every tap seen so far; convert in Rust if one ever reports another format.
        guard format.mFormatID == kAudioFormatLinearPCM, format.mFormatFlags & kAudioFormatFlagIsFloat != 0, format.mBitsPerChannel == 32 else { throw Failed(description: "The call's audio comes in a format Myna can't read yet.") }
        // The default output device clocks the private aggregate device that carries the tap.
        guard let out = read(system, kAudioHardwarePropertyDefaultSystemOutputDevice, AudioObjectID(kAudioObjectUnknown)),
              let uid = read(out, kAudioDevicePropertyDeviceUID, "" as CFString) else { throw Failed(description: "Couldn't find the Mac's sound output.") }
        let spec: [String: Any] = [
            kAudioAggregateDeviceNameKey: "Myna meeting",
            kAudioAggregateDeviceUIDKey: UUID().uuidString,
            kAudioAggregateDeviceMainSubDeviceKey: uid as String,
            kAudioAggregateDeviceIsPrivateKey: true,
            kAudioAggregateDeviceIsStackedKey: false,
            kAudioAggregateDeviceTapAutoStartKey: true,
            kAudioAggregateDeviceSubDeviceListKey: [[kAudioSubDeviceUIDKey: uid as String]],
            kAudioAggregateDeviceTapListKey: [[kAudioSubTapDriftCompensationKey: true, kAudioSubTapUIDKey: desc.uuid.uuidString]],
        ]
        try check(AudioHardwareCreateAggregateDevice(spec as CFDictionary, &device), "set up the call's audio")
        probe("aggregate created, main output: " + describeDevice(out) + " | aggregate: " + describeDevice(device))
        // The aggregate device runs at its main device's rate, which can differ from the tap's own format: AirPods in
        // a call run at 24 kHz while the tap says 48 kHz. The device's rate is the one the audio comes at, and it
        // changes when the AirPods switch between music and calls.
        let (device, live) = (device, rate)
        live.hz = read(device, kAudioDevicePropertyNominalSampleRate, Float64(0)).flatMap { $0 > 0 ? $0 : nil } ?? format.mSampleRate
        probe("call audio rate: \(live.hz) (tap says \(format.mSampleRate))")
        let follow: AudioObjectPropertyListenerBlock = { _, _ in
            if let hz = read(device, kAudioDevicePropertyNominalSampleRate, Float64(0)), hz > 0 {
                live.hz = hz
                probe("call audio rate changed: \(hz)")
            }
        }
        var changed = address(kAudioDevicePropertyNominalSampleRate)
        if AudioObjectAddPropertyListenerBlock(device, &changed, rateQueue, follow) == noErr { self.follow = follow }
        let (ctx, audio, stats) = (ctx, audio, stats)
        try check(AudioDeviceCreateIOProcIDWithBlock(&proc, device, nil) { _, input, _, _, _ in
            if probePath != nil {
                let list = UnsafeMutableAudioBufferListPointer(UnsafeMutablePointer(mutating: input))
                stats.callbacks += 1
                stats.buffers = list.count
                if list.count > 0 { (stats.ch0, stats.bytes0) = (list[0].mNumberChannels, list[0].mDataByteSize) }
                if list.count > 1 { (stats.ch1, stats.bytes1) = (list[1].mNumberChannels, list[1].mDataByteSize) }
                if let b = list.first, b.mNumberChannels > 0 { stats.frames += Int(b.mDataByteSize) / (4 * Int(b.mNumberChannels)) }
            }
            // Interleaved, or just the first channel when a tap ever hands them over separately.
            guard let b = UnsafeMutableAudioBufferListPointer(UnsafeMutablePointer(mutating: input)).first, let data = b.mData else { return }
            audio(ctx, data.assumingMemoryBound(to: Float.self), Int(b.mDataByteSize) / MemoryLayout<Float>.size, b.mNumberChannels, live.hz)
        }, "listen to the call's audio")
        try check(AudioDeviceStart(device, proc), "start listening to the call")
    }

    /// Stops and removes everything; no audio comes after it returns.
    func stop() {
        if let f = follow {
            var changed = address(kAudioDevicePropertyNominalSampleRate)
            AudioObjectRemovePropertyListenerBlock(device, &changed, rateQueue, f)
            follow = nil
        }
        if let p = proc {
            AudioDeviceStop(device, p)
            AudioDeviceDestroyIOProcID(device, p)
            proc = nil
        }
        if device != kAudioObjectUnknown {
            AudioHardwareDestroyAggregateDevice(device)
            device = AudioObjectID(kAudioObjectUnknown)
        }
        if tap != kAudioObjectUnknown {
            AudioHardwareDestroyProcessTap(tap)
            tap = AudioObjectID(kAudioObjectUnknown)
        }
    }
}

private let queue = DispatchQueue(label: "myna.tap")
/// Rate changes are heard on their own queue: removing a listener from the queue it runs on can wait on itself.
private let rateQueue = DispatchQueue(label: "myna.tap.rate")
nonisolated(unsafe) private var current: Recording?

/// Starts listening for apps using the mic, every 2 s, and taps them. `audio(ctx, samples, count, channels, rate)`
/// gets interleaved Float32; `event(ctx, json)` gets `{"apps": [names]}` when they change, or `{"error": "…"}`.
@_cdecl("myna_tap_start")
public func tapStart(_ ctx: UnsafeMutableRawPointer, _ audio: @escaping Audio, _ event: @escaping Event) {
    queue.sync {
        let r = Recording(ctx, audio, event)
        let timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: .now(), repeating: .seconds(2))
        timer.setEventHandler { r.poll() }
        r.timer = timer
        current = r
        timer.resume()
    }
}

/// Stops the tap. Neither callback runs after this returns.
@_cdecl("myna_tap_stop")
public func tapStop() {
    queue.sync {
        current?.timer?.cancel()
        current?.stop()
        current = nil
    }
}

// What macOS lets Myna record from other apps. There's no public way to check or ask, so this uses TCC's private
// calls when they're there; without them the answer is "can't tell" (-1) and the first tap asks instead.
private typealias Preflight = @convention(c) (CFString, CFDictionary?) -> Int
private typealias Request = @convention(c) (CFString, CFDictionary?, @escaping @convention(block) (Bool) -> Void) -> Void
private let tcc = dlopen("/System/Library/PrivateFrameworks/TCC.framework/Versions/A/TCC", RTLD_NOW)
private let service = "kTCCServiceAudioCapture" as CFString

/// 0 allowed, 1 denied, 2 not asked yet, -1 can't tell.
@_cdecl("myna_audio_capture_state")
public func audioCaptureState() -> Int {
    guard let f = dlsym(tcc, "TCCAccessPreflight") else { return -1 }
    let r = unsafeBitCast(f, to: Preflight.self)(service, nil)
    return (0...2).contains(r) ? r : -1
}

/// Shows macOS's pop-up and waits for the answer; false if it can't be asked.
@_cdecl("myna_audio_capture_ask")
public func audioCaptureAsk() -> Bool {
    guard let f = dlsym(tcc, "TCCAccessRequest") else { return false }
    let done = DispatchSemaphore(value: 0)
    unsafeBitCast(f, to: Request.self)(service, nil) { _ in done.signal() }
    done.wait()
    return true
}
