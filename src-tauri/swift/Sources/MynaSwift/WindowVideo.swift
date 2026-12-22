// A meeting's window video: one window of the call's app through ScreenCaptureKit, as H.264 in an MP4. Never the whole
// screen. The audio is recorded apart from this (Tap.swift), so nothing here can hurt it. One recording at a time, and
// Rust calls in from one thread at a time. JSON comes from strdup; Rust frees it.

import AppKit
import AVFoundation
import ScreenCaptureKit

/// Every video is this size: a window is scaled to fit and centred on black, never cropped.
private let canvas = CGSize(width: 1920, height: 1080)
private let fps: CMTimeScale = 30
/// At most 450 MB an hour.
private let bitrate = 1_000_000
/// Smaller than this on a side is a tooltip or a helper, never the call.
private let minSide: CGFloat = 160
private let previewWidth: CGFloat = 480
/// No new picture for this long while the window can't be seen: it's the window, not a still slide.
private let stale = 2.0

private struct Failure: LocalizedError {
    let errorDescription: String?
    init(_ text: String) { errorDescription = text }
}

private final class Box<T>: @unchecked Sendable { var value: T?; init() {} }

private func wait<T>(_ work: @escaping @Sendable () async throws -> T) throws -> T {
    let done = DispatchSemaphore(value: 0)
    let box = Box<Result<T, Error>>()
    Task {
        do { box.value = .success(try await work()) } catch { box.value = .failure(error) }
        done.signal()
    }
    done.wait()
    return try box.value!.get() // set before the signal
}

private func answer(_ work: () throws -> Any) -> UnsafeMutablePointer<CChar> {
    var value: Any
    do { value = try work() } catch { value = ["error": error.localizedDescription] }
    return strdup(String(decoding: (try? JSONSerialization.data(withJSONObject: value)) ?? Data("{}".utf8), as: UTF8.self))
}

// MARK: The windows to pick from

/// The window as a JPEG data URL, kept in memory only. Nil when macOS has no picture of it, as while it's minimised.
private func preview(_ w: SCWindow) async -> String? {
    let cfg = SCStreamConfiguration()
    let scale = min(1, previewWidth / w.frame.width)
    (cfg.width, cfg.height) = (Int(w.frame.width * scale), Int(w.frame.height * scale))
    cfg.scalesToFit = true
    cfg.showsCursor = false
    guard let image = try? await SCScreenshotManager.captureImage(contentFilter: SCContentFilter(desktopIndependentWindow: w), configuration: cfg),
          let jpeg = NSBitmapImageRep(cgImage: image).representation(using: .jpeg, properties: [.compressionFactor: 0.7]) else { return nil }
    return "data:image/jpeg;base64," + jpeg.base64EncodedString()
}

/// The windows of the app `bundle`, the ones on screen first: `{"windows": [{"id", "title", "preview"?}]}` or
/// `{"error": "…"}`. Minimised windows and ones on another Space are in it too. Needs Screen Recording.
@_cdecl("myna_windows")
public func windows(_ bundle: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar> {
    let bundle = String(cString: bundle)
    return answer {
        let found: [[String: Any]] = try wait {
            // On screen only: a browser keeps hidden windows, such as a full-screen video's, with an old tab's title.
            // A minimised call window is offered once it's shown again.
            let all = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true).windows.filter {
                $0.owningApplication?.bundleIdentifier == bundle && $0.windowLayer == 0 && min($0.frame.width, $0.frame.height) >= minSide
            }
            var out: [[String: Any]] = []
            for w in all {
                var one: [String: Any] = ["id": w.windowID, "title": w.title ?? ""]
                one["preview"] = await preview(w)
                out.append(one)
            }
            return out
        }
        return ["windows": found]
    }
}

// MARK: The recording

/// Where a window of `size` goes on the canvas.
private func fit(_ size: CGSize) -> CGRect {
    let k = min(canvas.width / max(1, size.width), canvas.height / max(1, size.height))
    let (w, h) = (size.width * k, size.height * k)
    return CGRect(x: (canvas.width - w) / 2, y: (canvas.height - h) / 2, width: w, height: h)
}

private func rect(_ info: [String: Any]) -> CGRect? {
    (info[kCGWindowBounds as String] as? NSDictionary).flatMap { CGRect(dictionaryRepresentation: $0) }
}

/// Nil when the window isn't in the list asked for. Only `.optionAll` has minimised and hidden ones.
private func info(_ id: CGWindowID, _ option: CGWindowListOption) -> [String: Any]? {
    (CGWindowListCopyWindowInfo(option, id) as? [[String: Any]])?.first { $0[kCGWindowNumber as String] as? CGWindowID == id }
}

private enum Sight: Equatable { case seen(CGSize), hidden, closed }

/// Whether any of the window can be seen. Browsers stop drawing a window that's fully covered, which stills the video.
private func sight(_ id: CGWindowID) -> Sight {
    guard let one = info(id, .optionIncludingWindow), one[kCGWindowIsOnscreen as String] as? Bool == true, let frame = rect(one) else {
        // An app can keep a closed window around; macOS then lists it with no opacity. Minimised and hidden ones keep theirs.
        return info(id, .optionAll).map { $0[kCGWindowAlpha as String] as? Double == 0 } ?? true ? .closed : .hidden
    }
    // Ordinary, floating and modal windows; the Dock's and the menu bar's are screen-wide and see-through.
    let above = (CGWindowListCopyWindowInfo([.optionOnScreenAboveWindow, .excludeDesktopElements], id) as? [[String: Any]] ?? []).filter {
        (0...8).contains($0[kCGWindowLayer as String] as? Int ?? -1) && ($0[kCGWindowAlpha as String] as? Double ?? 0) >= 1
    }.compactMap(rect)
    let n = 20
    for x in 0...n {
        for y in 0...n {
            let p = CGPoint(x: frame.minX + 1 + (frame.width - 2) * CGFloat(x) / CGFloat(n), y: frame.minY + 1 + (frame.height - 2) * CGFloat(y) / CGFloat(n))
            if !above.contains(where: { $0.contains(p) }) { return .seen(frame.size) }
        }
    }
    return .hidden
}

private final class WindowVideo: NSObject, SCStreamOutput, SCStreamDelegate, @unchecked Sendable {
    /// Frames come here, and everything below it is touched only here.
    private let queue = DispatchQueue(label: "myna.window-video")
    private let writer: AVAssetWriter
    private let input: AVAssetWriterInput
    private let adaptor: AVAssetWriterInputPixelBufferAdaptor
    /// The meeting's 0:00 on the clock the frames are stamped with.
    private let zero: CMTime
    private var last = CMTime.zero
    private var stream: SCStream?
    private var config = SCStreamConfiguration()
    private var window: CGWindowID = 0
    private var size = CGSize.zero
    private var drawn = Date()
    private var failure: String?
    /// The user stopped it from the menu bar, so it must not start again by itself.
    private var refused = false

    init(path: String, atMs: Int) throws {
        zero = CMClockGetTime(CMClockGetHostTimeClock()) - CMTime(value: CMTimeValue(atMs), timescale: 1000)
        writer = try AVAssetWriter(url: URL(fileURLWithPath: path), fileType: .mp4)
        // Written out every 10 s, so a crash leaves a file that plays. With frame reordering on, macOS 26 fails such
        // a file soon after a write-out (AVFoundation -11800, -16341).
        writer.movieFragmentInterval = CMTime(value: 10, timescale: 1)
        input = AVAssetWriterInput(mediaType: .video, outputSettings: [
            AVVideoCodecKey: AVVideoCodecType.h264,
            AVVideoWidthKey: Int(canvas.width),
            AVVideoHeightKey: Int(canvas.height),
            AVVideoCompressionPropertiesKey: [
                AVVideoAverageBitRateKey: bitrate,
                AVVideoExpectedSourceFrameRateKey: fps,
                AVVideoMaxKeyFrameIntervalDurationKey: 10,
                AVVideoAllowFrameReorderingKey: false,
            ],
        ])
        input.expectsMediaDataInRealTime = true
        adaptor = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: input, sourcePixelBufferAttributes: nil)
        writer.add(input)
        guard writer.startWriting() else { throw writer.error ?? Failure("Couldn't start the video file.") }
        writer.startSession(atSourceTime: .zero)
        super.init()
        // Black until the first picture, so the video is as long as the audio however late the window was picked.
        if let black = Self.black() { adaptor.append(black, withPresentationTime: .zero) }
    }

    private static func black() -> CVPixelBuffer? {
        var out: CVPixelBuffer?
        CVPixelBufferCreate(nil, Int(canvas.width), Int(canvas.height), kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange, [kCVPixelBufferIOSurfacePropertiesKey: [:]] as CFDictionary, &out)
        guard let b = out, CVPixelBufferLockBaseAddress(b, []) == kCVReturnSuccess else { return nil }
        for (plane, value) in [(0, Int32(16)), (1, Int32(128))] {
            memset(CVPixelBufferGetBaseAddressOfPlane(b, plane), value, CVPixelBufferGetBytesPerRowOfPlane(b, plane) * CVPixelBufferGetHeightOfPlane(b, plane))
        }
        CVPixelBufferUnlockBaseAddress(b, [])
        return b
    }

    /// Records `id` from now on, or nothing at all for 0. The last picture stays until the next one.
    func point(_ id: CGWindowID) async throws {
        let old = queue.sync { () -> SCStream? in
            defer { (stream, window) = (nil, 0) }
            return stream
        }
        // It may have stopped by itself already, which is as good.
        if let old { try? await old.stopCapture() }
        guard id != 0 else { return }
        guard let w = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: false).windows.first(where: { $0.windowID == id }) else { throw Failure("That window is closed.") }
        let cfg = SCStreamConfiguration()
        (cfg.width, cfg.height) = (Int(canvas.width), Int(canvas.height))
        cfg.minimumFrameInterval = CMTime(value: 1, timescale: fps)
        cfg.pixelFormat = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        cfg.scalesToFit = true
        cfg.destinationRect = fit(w.frame.size)
        let next = SCStream(filter: SCContentFilter(desktopIndependentWindow: w), configuration: cfg, delegate: self)
        try next.addStreamOutput(self, type: .screen, sampleHandlerQueue: queue)
        queue.sync { (stream, config, window, size, drawn, failure) = (next, cfg, id, w.frame.size, Date(), nil) }
        do { try await next.startCapture() } catch {
            queue.sync { (stream, window) = (nil, 0) }
            throw error
        }
    }

    func stream(_ from: SCStream, didOutputSampleBuffer buffer: CMSampleBuffer, of type: SCStreamOutputType) {
        // Only these two carry a new picture. A frame of a stream that was just let go of is dropped.
        guard from === stream, let info = (CMSampleBufferGetSampleAttachmentsArray(buffer, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]])?.first,
              let status = (info[.status] as? Int).flatMap(SCFrameStatus.init), status == .complete || status == .started,
              let picture = CMSampleBufferGetImageBuffer(buffer) else { return }
        drawn = Date()
        let at = buffer.presentationTimeStamp - zero
        guard writer.status == .writing, input.isReadyForMoreMediaData, at > last else { return } // a busy encoder drops frames
        if adaptor.append(picture, withPresentationTime: at) { last = at }
    }

    func stream(_ from: SCStream, didStopWithError error: Error) {
        let refused = (error as? SCStreamError)?.code == .userStopped
        queue.async { if from === self.stream { (self.stream, self.failure, self.refused) = (nil, error.localizedDescription, refused) } }
    }

    /// How the video is doing; also follows the window's size, so call it about twice a second.
    func state() -> [String: Any] {
        queue.sync {
            if writer.status == .failed { return ["state": "failed", "error": writer.error?.localizedDescription ?? "The video file couldn't be written."] }
            if window == 0 { return ["state": "off"] }
            let seen = sight(window)
            if seen == .closed { return ["state": "closed"] }
            guard let stream else { return ["state": refused ? "failed" : "lost", "error": failure ?? "The video stopped."] }
            if case .seen(let now) = seen, now != size {
                size = now
                config.destinationRect = fit(now)
                stream.updateConfiguration(config) // if it fails the picture is only off centre
            }
            return ["state": seen == .hidden && Date().timeIntervalSince(drawn) > stale ? "paused" : "recording"]
        }
    }

    /// Closes the file; the video lasts until `atMs` into the meeting.
    func finish(atMs: Int) throws {
        try wait { try await self.point(0) }
        try queue.sync {
            guard writer.status == .writing else { throw writer.error ?? Failure("The video file couldn't be written.") }
            input.markAsFinished()
            writer.endSession(atSourceTime: max(CMTime(value: CMTimeValue(atMs), timescale: 1000), last))
        }
        let done = DispatchSemaphore(value: 0)
        writer.finishWriting { done.signal() }
        done.wait()
        if writer.status != .completed { throw writer.error ?? Failure("The video file couldn't be closed.") }
    }
}

nonisolated(unsafe) private var current: WindowVideo?

/// Starts the video file at `path`, black until `myna_window_video_point`. `atMs` is how far into the meeting this is.
/// `{}` or `{"error": "…"}`.
@_cdecl("myna_window_video_start")
public func windowVideoStart(_ path: UnsafePointer<CChar>, _ atMs: Int) -> UnsafeMutablePointer<CChar> {
    answer {
        current = try WindowVideo(path: String(cString: path), atMs: atMs)
        return [:] as [String: Any]
    }
}

/// Records this window from now on, or nothing for 0 (the meeting is paused). `{}` or `{"error": "…"}`.
@_cdecl("myna_window_video_point")
public func windowVideoPoint(_ window: UInt32) -> UnsafeMutablePointer<CChar> {
    answer {
        guard let video = current else { throw Failure("No video is being recorded.") }
        try wait { try await video.point(window) }
        return [:] as [String: Any]
    }
}

/// `{"state": "recording" | "paused" | "closed" | "off" | "lost" | "failed", "error"?}`: paused is a window that can't
/// be seen, closed is one that's gone, and lost is a capture macOS ended (sleep, a display gone), to point again.
@_cdecl("myna_window_video_state")
public func windowVideoState() -> UnsafeMutablePointer<CChar> {
    answer { current?.state() ?? ["state": "off"] }
}

/// Closes the file. The video lasts until `atMs` into the meeting. `{}` or `{"error": "…"}`: what was written may still play.
@_cdecl("myna_window_video_stop")
public func windowVideoStop(_ atMs: Int) -> UnsafeMutablePointer<CChar> {
    answer {
        defer { current = nil }
        try current?.finish(atMs: atMs)
        return [:] as [String: Any]
    }
}
