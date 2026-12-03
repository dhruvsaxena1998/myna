# Hex and Granola: how they capture meeting audio, and why Myna's sounds worse

Scope: how Hex and Granola capture the microphone and the call on macOS, what they do about the mic hearing the speakers, what they save and send to the model, and what Myna should change to get cleaner audio.

Sources:
- Hex. `kitlangton/Hex` is now the archived Swift app. Its README sends current work to `anomalyco/hex` (`kitlangton/Hex/README.md:34-37`), and the Swift tree has no meeting feature (grep for `meeting`, `ProcessTap` and `VoiceProcessing` under `Hex/` and `HexCore/` finds nothing). Both were cloned fresh on 2026-11-18 into `/tmp/hexmeet/Hex` (commit `3e30072`) and `/tmp/hexmeet/hex-rs` (commit `7460e7a`). Neither was built or run. Paths below without a prefix are relative to `hex-rs`.
- Granola 7.786.3 at `/Applications/Granola.app` (Electron 45.2.3), read only: Info.plist, `codesign -d --entitlements`, `otool -L` and `strings` over `Resources/native/*.node` and the Electron framework, and byte offsets into `Resources/app.asar`. Offsets are build-specific. Help center: [transcription](https://docs.granola.ai/help-center/taking-notes/transcription.md).
- Apple: the macOS SDK headers `AVFAudio/AVAudioIONode.h`, `AudioToolbox/AUComponent.h` and `AudioToolbox/AudioUnitProperties.h` (CommandLineTools SDK), and WWDC23 session 10235, [What's new in voice processing](https://developer.apple.com/videos/play/wwdc2023/10235/).
- W3C/MDN: [echoCancellation constraint](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints/echoCancellation).
- Myna: paths start with `myna/`, read on branch `feat/pill-fixes` with uncommitted changes, so line numbers may move.

"(inferred)" marks my reading, not something the code, binary or docs state.

## TL;DR

- **Neither app has a secret for the saved file.** Hex saves the same thing Myna does: two mono 16 kHz WAV tracks, raw cpal mic and a Core Audio process tap, with no echo cancellation, noise suppression or gain (`src/meeting.rs:17,871-878`, `docs/features/meetings.md:1049-1050`). Hex looked at Apple's voice processing and decided against it (`ROADMAP.md:240-246`). Granola saves no audio at all. It streams 16 kHz audio to Deepgram or AssemblyAI and keeps only the transcript ([transcription](https://docs.granola.ai/help-center/taking-notes/transcription.md); `app.asar` offsets 26370290, 38553677).
- **Granola does cancel echo, through Chromium.** Its mic is `getUserMedia` with `echoCancellation: {ideal: "all"}` by default, and Chromium's AGC and noise suppression stay on unless a feature flag turns them off (`app.asar` offset ~28264203). "all" means "all user system-generated audio captured by the user's microphone is removed" ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints/echoCancellation)). Chromium's framework contains `OpenVoiceProcessingAU` and `kEnforceSystemEchoCancellation`, so on macOS this is most likely Apple's voice processing unit **(inferred)**. The call audio is a Chromium Core Audio tap of the whole system (`MacCatapSystemAudioLoopbackCapture`, offset 40375372).
- **The biggest cause of Myna's bad audio is its own resampler, not missing AEC.** `to_16k_mono` (`myna/src-tauri/src/dictation.rs:80-95`) averages each group of about three 48 kHz samples. That is a 3-tap box filter. It cuts 7.5 kHz by 3.1 dB and lets 9 to 12 kHz through at only 4.6 to 9.5 dB down, folded back to 4 to 7 kHz. Sibilants ("s", "sh", "f") come out muffled and hissy at once. Both tracks and dictation use it (`myna/src-tauri/src/meeting.rs:149`, `dictation.rs:73`). Hex uses a windowed FFT resampler, rubato `Fft` with BlackmanHarris2 (`src/dictation.rs:821-837`).
- **Two smaller Myna causes.** Myna records the system default mic (`meeting.rs:95`), while Hex records the input the call app itself uses (`src/meeting/capture.rs:372-380`, `src/microphone_activity.rs:210,248`). And the playback file `mix.wav` sums mic and call (`meeting.rs:507-511,770`), so on speakers every remote voice plays twice, a few tens of ms apart.
- **16 kHz is what everyone sends to the model,** and it is enough for transcription. It caps the recording at 8 kHz, which sounds like a good phone call. Only a separate listening copy at the device rate fixes that.
- **Top recommendation:** replace `to_16k_mono` with a proper low-pass resampler (rubato, as Hex does). It is about 30 lines and a crate, and every recording and dictation gets cleaner. Next, follow the call app's mic. Voice processing (VPIO) as an opt-in for laptop speakers comes after those.

## How Hex does it

### Capture
- **Call audio.** A Core Audio process tap on the whole system, minus Hex itself: `CATapDescription initMonoGlobalTapButExcludeProcesses` with Hex's own process object, private, `CATapMuteBehavior::Unmuted`, on a private aggregate device with an IOProc block (`src/meeting/macos.rs:176-271`). The format must be 32-bit float. Hex reads the rate from `kAudioTapPropertyFormat` and resamples to 16 kHz (`macos.rs:211-220`). If the tap can't start and Screen Recording is allowed, ScreenCaptureKit takes over with `capturesAudio`, `excludesCurrentProcessAudio`, 16 kHz and 1 channel requested (`macos.rs:127-156,510-582`). Myna's tap covers only the call apps (`stereoMixdownOfProcesses`, `myna/src-tauri/swift/Sources/MynaSwift/Tap.swift:130`). Hex's covers everything that plays, music included.
- **Mic.** cpal, the same input dictation uses, resampled to 16 kHz (`docs/features/meetings.md:1050`; `src/meeting/capture.rs:491-608`, `describe() -> "cpal"` at 796). No AVAudioEngine, no voice processing: grep for `VoiceProcessing`, `voice_processing` and `setVoiceProcessing` over the tree finds only docs and the roadmap.
- **The mic follows the call app.** When a call app is detected, Hex reads which input device that app records from (Core Audio `kAudioProcessPropertyDevices`, `src/microphone_activity.rs:210,248`) and opens that device ahead of the saved mic and the default. It rechecks once a second and follows a switch mid-call (`src/meeting/capture.rs:352-380,641-720`; `docs/features/meetings.md:1051-1057`).
- **The call app's voice processing can silence Hex's mic.** Hex watches for 3 s of exact zeros while the call app holds the same input, then reopens with a sample-rate renegotiation, at most twice per recording (#1518; `docs/features/meetings.md:1066-1100`; `src/meeting/capture.rs:611-616`). The docs say this is "not verified on a live device or call app that holds the microphone with voice processing" (`meetings.md:1200-1202`).

### Processing, saved files, model input
- Both tracks go through `To16k`, a wrapper on `StreamingResampler` (`src/meeting/capture.rs:296-314`). That is rubato `Fft`, chunk 1024, BlackmanHarris2 window, delay-compensated (`src/dictation.rs:39,672-715,821-837`).
- Saved files are `system.wav` and `microphone.wav`: mono, 16 kHz, 32-bit float, owner-only (`src/meeting.rs:17,869-882,920-921`; `docs/features/meetings.md:843`). Gaps are padded with zeros (`src/meeting.rs:890-906`). Hex never mixes the tracks on macOS. `mix()` exists only for Linux and Windows outputs (`src/meeting/capture.rs:264-294`).
- No noise suppression and no AGC on the recording. A quiet mic chunk (under -35 dBFS for a minute) is raised toward -20 dBFS, at most 30 dB, but only in the copy sent to the speech detector and the model. "The recording, the system track and the echo envelope keep their audio" (`docs/features/meetings.md:1244-1269`; `src/meeting/chunk_level.rs`).
- The model gets 16 kHz chunks of 6 to 12 s per track. Silent chunks (no 20 ms frame at or above -60 dB) are skipped, and Silero VAD gates the rest (`meetings.md:1238-1273`).

### The mic hearing the speakers
- Hex detects bleed after capture, the same way Myna's `echo.rs` does. It compares 20 ms energies of both tracks, finds lag and coupling per 10 s block, and calls a mic frame local when it is 9 dB above the predicted bleed. Mostly-bleed segments are dropped, and word matching decides the rest (`src/meeting/echo.rs:1-58`; `docs/features/meetings.md:1450-1471`). The audio files keep the bleed.
- Hex rejected AEC on purpose: "Acoustic echo cancellation (Voice Processing IO) was evaluated and deferred: it would replace ScreenCaptureKit's raw microphone with an AVAudioEngine or `kAudioUnitSubType_VoiceProcessingIO` input, which ducks other audio, switches Bluetooth headsets to the low-quality call profile, applies its own gain and noise suppression to the transcribed track, runs a second voice processor beside the call app's, and drops ScreenCaptureKit's shared capture clock. Revisit only if signal-level suppression proves insufficient, with a per-device opt-in" (`ROADMAP.md:240-246`; also `docs/features/meetings.md:1503-1507`). The ROADMAP also says the echo detector is "tuned on one real speaker-mode call" (`ROADMAP.md:235-236`).

## How Granola does it (closed source)

### What's on disk
- Electron 45.2.3 (`Frameworks/Electron Framework.framework/Resources/Info.plist`). `LSMinimumSystemVersion` 13.0. Usage strings: microphone ("Granola transcribes your microphone"), `NSAudioCaptureUsageDescription` ("Granola transcribes your system audio output"), and screen capture ("uses screen capture to transcribe system audio") (`Info.plist`).
- Entitlements include `com.apple.security.device.audio-input`, camera, calendars and system-extension install. There is no sandbox entitlement (`codesign -d --entitlements`).
- No native module captures audio. `screen_capture.node` links ScreenCaptureKit but only for screenshots (strings: `captureScreenshot`, `SCScreenshotOutput`, `image/png`). `microphone_mode.node` reads `AVCaptureDevice` mic modes (`activeMicrophoneMode`, `preferredMicrophoneMode`), the Control Center Voice Isolation setting **(inferred** from the API names). No `.node` file contains `VoiceProcessing`, `AudioUnit` or `AudioHardwareCreateProcessTap`. Granola captures in Chromium.

### Capture, from `app.asar`
- **Mic (offset ~28263700-28264400).** `navigator.mediaDevices.getUserMedia({audio: {echoCancellation: {ideal: "all"}, deviceId, sampleRate}})` by default. A remote setting `ce` can pick `disable_echo_cancellation`, `disable_noise_suppression`, `disable_echo_and_noise_suppression` or `disable_all_voice_processing`, and flag `Fe` turns off `autoGainControl`. Noise suppression and AGC are not set in the default case, so Chromium's defaults (on) apply **(inferred** from Chromium's defaults, not stated in the bundle**)**.
- **AEC is dropped after repeated failures.** On a re-acquire, `useEchoCancellation` is `!disabled && trackEndCount <= 1`, so after the mic track ends twice Granola reopens it without echo cancellation (offset 28270375). There is also a remote flag `disable_echo_cancellation_on_headphones`, default false (offset 1412707). The main process sends `disableEchoCancellationOnHeadphones: false` and `useCoreAudio: false` with every start (offset 39134110).
- **Who does the cancelling.** "all" asks the browser to remove all system-generated audio from the mic ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints/echoCancellation)). Granola itself plays no call audio, so cancelling only Chromium's own playback would do nothing. The Electron framework contains `OpenVoiceProcessingAU`, `kEnforceSystemEchoCancellation` and `GetUserMediaEchoCancellationModes`. So on macOS this most likely runs Apple's voice processing unit against the device output **(inferred)**.
- **Call audio (offsets 38970918, 40375372, 40414617).** `bO` is "macOS major version >= 14". On 14 and later, Granola starts Chromium with `--enable-features=MacCatapSystemAudioLoopbackCapture,MacLoopbackAudioForScreenShare`. Its `setDisplayMediaRequestHandler` answers `getDisplayMedia({audio: {sampleRate}})` with `{audio: {name: "All loopback devices", id: "loopbackAllDevices"}}`. On macOS 13 it uses `MacSckSystemAudioLoopbackOverride`, the ScreenCaptureKit route. It is one system-wide tap, and the help center confirms it: "Granola cannot isolate audio from individual applications" ([transcription](https://docs.granola.ai/help-center/taking-notes/transcription.md)).
- **Rate and tracks.** `Wm=16e3` (offset 38553677) is passed as `sampleRate` to `start-audio-capture` (offset 39134110) and to `new AudioContext({sampleRate})` (offset 28264789). An `AudioWorkletNode("audio-capture-processor")` batches float frames (offset 1077907). Each buffer is tagged `microphone` or `system` and sent separately (offset 28276921). The help center describes the two tracks as green (mic) and grey (system) bubbles.
- **What the model gets.** Deepgram `model=nova-3&encoding=linear16&sample_rate=16000`, or AssemblyAI `sample_rate=16000&speech_model=universal-3-5-pro`, over WebSocket (offset 26370290). The live options switch `encoding` to `opus` when `useOpusStreaming()` is true, with `channels: 1` (offset 39364976). Local engines (Parakeet through sherpa, Whisper) exist too (offset 39490724).
- **Saved audio: none.** "It does not record or save audio or video at any point during the call" ([transcription](https://docs.granola.ai/help-center/taking-notes/transcription.md)). The help center's advice for quality is a headset and a mic input level that "isn't too low".

## What Apple's voice processing does

- `setVoiceProcessingEnabled:` on an AVAudioEngine IO node: "the input node does signal processing on the incoming audio (taking out any of the audio that is played from the device at a given time from the incoming audio)". Enabling it on one IO node enables it on the other. It works only when rendering to a device, not in manual rendering, and only while the engine is stopped. The input node's output format must equal the output node's input format (`AVAudioIONode.h:141-164`). `kAudioUnitSubType_VoiceProcessingIO` (`'vpio'`) has the same description (`AUComponent.h:290-300`).
- Apple lists "echo cancellation, noise suppression, automatic gain control, among others" ([WWDC23 10235](https://developer.apple.com/videos/play/wwdc2023/10235/)). AGC is on by default (`voiceProcessingAGCEnabled`, `AVAudioIONode.h:228-235`). `voiceProcessingBypassed` turns all uplink processing off (`:220-226`). The AU form has `kAUVoiceIOProperty_BypassVoiceProcessing`, `_VoiceProcessingEnableAGC`, `_DuckNonVoiceAudio` and `_VoiceProcessingQuality` (`AudioUnitProperties.h:2624-2759`).
- **Ducking.** "All the audio streams other than the voice audio stream from your app are considered as 'other audio'", and "we duck the volume level of other audio" by a fixed amount by default ([WWDC23 10235](https://developer.apple.com/videos/play/wwdc2023/10235/)). On macOS 14+, `voiceProcessingOtherAudioDuckingConfiguration` takes `enableAdvancedDucking` (more ducking while either side talks) and a level of Default, Min, Mid or Max. The default is advanced ducking off at Default level (`AVAudioIONode.h:67-95,259-267`). For a meeting recorder, "other audio" is the call itself, so Myna would turn Zoom down for the user **(inferred)**. Min is the smallest setting. Apple documents no "off" value.
- Does it cancel another app's playback? The header says it removes audio "played from the device", which suggests the whole device output, not only the app's own playback **(inferred)**. Granola's default mic setup relies on this working **(inferred)**. Hex never measured it. One test recording on laptop speakers would settle it.
- **Known downsides,** from Hex's evaluation (`ROADMAP.md:240-246`) and the header. It ducks other audio. It forces Bluetooth headsets into the call profile, because VPIO opens input and output together. It adds its own AGC and noise suppression to the track, which can pump levels and smear quiet speech. It runs a second voice processor beside the call app's. It changes the capture clock. The mic format is fixed while the engine runs. And per Hex #1518, one app's voice processing can hand other readers of the same mic exact zeros (`docs/features/meetings.md:1066-1071`), so Myna's own VPIO could in principle do that to the call app **(inferred)**.

## How Myna does it today

- **Mic.** cpal `default_host().default_input_device()` with its default config, f32 only (`myna/src-tauri/src/meeting.rs:86-106`). The device is chosen once at open.
- **Call.** A process tap on the call apps, stereo mixdown, private, unmuted, on a private aggregate device with drift compensation (`Tap.swift:130-148`).
- **Both tracks** pass through `Chunks` in 100 ms pieces to `to_16k_mono` (`meeting.rs:130-149`). That function averages channels, then averages each window of `rate/16000` samples (`dictation.rs:80-95`). At 48 kHz this is a 3-tap box filter. Its response, computed from the formula:

  | Input frequency | Gain | Lands at |
  |---|---|---|
  | 4 kHz | -0.8 dB | 4 kHz |
  | 6 kHz | -1.9 dB | 6 kHz |
  | 7.5 kHz | -3.1 dB | 7.5 kHz |
  | 9 kHz | -4.6 dB | 7 kHz (alias) |
  | 10 kHz | -5.9 dB | 6 kHz (alias) |
  | 12 kHz | -9.5 dB | 4 kHz (alias) |

  A proper resampler keeps everything below about 7.5 kHz flat and pushes everything above 8 kHz down by 60 dB or more. At 44.1 kHz the windows alternate between 2 and 3 samples, which adds jitter on top.
- **Saved files.** `mic.wav` and `them.wav`, mono 16 kHz 16-bit int (`meeting.rs:228-244`). 16-bit is enough at normal levels.
- **Playback** is `mix.wav`, the two tracks summed and clipped (`meeting.rs:507-511,752-776`). On speakers, the mic track carries the call 50 to 300 ms late, so the mix plays every remote sentence twice **(inferred** from the lag range in `myna/src-tauri/src/echo.rs:10`**)**. `echo.rs` judges transcript lines (`echo.rs:49`) and does not touch audio.
- **Model.** 16-bit 16 kHz WAV chunks to the endpoint (`meeting.rs:1039-1049`), or 16 kHz f32 to the local model (`myna/src-tauri/src/runtime.rs:145`).

## What Myna should change, ranked by gain for effort

1. **Replace `to_16k_mono` with a real resampler.** High gain, small effort.
   - Where: `myna/src-tauri/src/dictation.rs:80-95`. `Chunks` (`meeting.rs:130-150`) must own one resampler per stream, because a windowed resampler carries state across chunks. The mic and the tap each already have their own `Chunks`.
   - How: rubato `Fft` with `FixedSync::Input`, chunk 1024, as Hex does (`src/dictation.rs:821-837`), with the delay trimmed as in `StreamingResampler` (`:672-715`). Myna has no rubato today (`myna/src-tauri/Cargo.toml`). The other route is `AVAudioConverter` in the Swift bridge, but that only covers the tap, so rubato is simpler.
   - Check: a test that feeds a 10 kHz sine at 48 kHz and asserts the 16 kHz output is under -50 dBFS. A 3 kHz sine should come out at the same level.
   - It fixes old recordings? No. It fixes every new meeting and every dictation, and it should help word accuracy on sibilants too **(inferred)**.

2. **Record the mic the call app uses.** Medium to high gain when the user's call mic is not the macOS default, small to medium effort.
   - Where: `Cpal::open` (`meeting.rs:95`). Today it opens the default input.
   - How: read `kAudioProcessPropertyDevices` for the call app's process objects. `Tap.swift:26-47` already walks that list for input and output flags. Then open that device by UID through cpal and recheck once a second, as Hex does (`src/meeting/capture.rs:352-380,641-720`).
   - Why it matters: if Zoom uses a headset mic while macOS's default is the laptop mic, Myna records a far-away mic. That mic picks up the room and the speakers, while the headset mic, which actually has the user's voice, goes unrecorded.

3. **Stop doubling voices in playback.** Medium gain on speakers, small effort.
   - Where: `mix` and the `mix.wav` builder (`meeting.rs:507-511,752-776`).
   - How: build the mix after `echo.rs` has judged lines. Mute the mic outside "Me" lines that `judge` kept, with a 20 ms fade at each edge (`echo.rs:49`). This reuses data Myna already has. The cheaper fallback is a stereo `mix.wav` with Me on the left and Them on the right. That doesn't remove the echo, but it makes it easier to hear past.
   - Limit: a muted mic between lines also drops laughs and short replies that never became a line. That is acceptable for notes playback.

4. **Optional voice processing on the mic, for laptop speakers only.** High gain for speaker users, medium to high effort, real risks.
   - What Granola does: Chromium's `echoCancellation: "all"`, most likely Apple's VPIO underneath **(inferred)**. What Hex does: nothing, by choice.
   - Where: a new mic source in the Swift package (`myna/src-tauri/swift/Sources/MynaSwift/`) behind the existing `Mic` trait (`meeting.rs:82`). It uses `AVAudioEngine`, `inputNode.setVoiceProcessingEnabled(true)` before start, and `voiceProcessingOtherAudioDuckingConfiguration = (enableAdvancedDucking: false, duckingLevel: .min)` (macOS 14+, and Myna's minimum is 14.2, `myna/src-tauri/tauri.conf.json:129`). Consider `voiceProcessingAGCEnabled = false` so the level stays steady. Use it only when the default output is the built-in speakers, and fall back to cpal otherwise.
   - Before building it, record one call on speakers and check three things. Does VPIO remove Zoom's or Chrome's audio, not just Myna's own? How much does `.min` ducking turn the call down? Does the call app's mic stay live while Myna runs a second voice processor (Hex #1518)?
   - Keep `echo.rs` either way. VPIO leaves residual echo during double-talk.

5. **A full-band listening copy, only if playback quality matters to users.** Medium gain for listening, medium effort, 3x the disk.
   - 16 kHz is the standard model rate. Hex sends and saves 16 kHz, and Granola sends 16 kHz and saves nothing. Sending more to the model gains nothing, since nova-3, AssemblyAI and Parakeet take 16 kHz. But 16 kHz cuts everything above 8 kHz, so voices lose their "air" even with a perfect resampler.
   - If wanted: write the mic and tap at the device rate to a separate file (AAC through `AVAudioFile` in the Swift bridge keeps it small), use it for `mix.wav`, and keep the 16 kHz WAVs for the model. Do item 1 first and listen again. The box filter's -3 dB at 7.5 kHz and its aliasing are likely most of what sounds bad today **(inferred)**.

Not worth doing: 32-bit float WAVs like Hex. Myna's 16-bit int at normal speech levels loses nothing audible. Also not worth it: Hex's quiet-chunk raise, which only helps the model and is a separate accuracy change. For the call track, a whole-system tap like Hex's or Granola's would pick up music and notifications, and Myna's per-app tap is the better choice there.

## Not checked

- Nothing was built, run or recorded. The VPIO behaviour against another app's output on macOS is unverified, by me and by Hex.
- Granola findings come from minified JS and string tables. Names like `hqr`, `Wm` and `bO` and all byte offsets change with each build. What Chromium does with `echoCancellation: "all"` on macOS is inferred from symbol names in the Electron framework, not from Chromium source.
- I did not read Myna's `Chunks` handling of odd chunk lengths at 44.1 kHz beyond `dictation.rs:80-95`, or measure the resampler on real audio. The response table is computed from the formula.
- I did not check whether Myna's cpal default config ever delivers 16 kHz directly (for example, AirPods on the HFP profile). In that case `to_16k_mono` passes the audio through and the filter problem does not apply.
