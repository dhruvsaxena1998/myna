# Hex audio capture and preparation (audio in, up to samples handed to the model)

Source: /tmp/hex-research/hex/src (read only). Paths below are relative to that `src/`. "(inferred)" marks anything I did not see stated in code.

## How Hex does it

### Mic open strategy: warm by default, 10 s ring, 450 ms pre-roll
- Default is a warm microphone: `release_microphone_while_idle: false` (app_settings.rs:397). The stream stays open between dictations and a ring buffer is fed continuously. Turning the setting on closes the stream when idle (dictation/audio.rs:1031-1042, `reconcile_input`) and the next press opens it cold.
- Ring: `TIMELINE_BUFFER_DURATION` = 10 s at the device's native rate (dictation.rs:39, 840-867 `keep_warm_for`). Every chunk goes in via `ingest_with_pending` (dictation.rs:~995-1015).
- Pre-roll: `PRE_ROLL_DURATION` = 450 ms (dictation.rs:40). On press, `start_with_pre_roll` (dictation.rs:~935-975) copies that much from the ring into the new recording. It is timestamp-based: it uses the press instant, not "now", and adds `delayed_audio` when the device has not yet delivered audio up to the press (dictation.rs:~915-935). `start_at_press` handles chunks that arrive late (large ALSA periods, #1309).
- Pre-roll is zero when the user has "mute/pause media while dictating" on (dictation.rs:46-52), because audio before the press would contain the music.
- Cold path still works: if the stream is closed, the press is stored as `pending_capture` and `request_open()` is called (dictation/audio.rs:~590-606). When the stream opens, the capture starts back-dated to the press (`pending.at`). A cold stream failure before the hold threshold reopens for the same press (test at dictation/audio.rs:1956).
- Opening on-demand retries the saved device 3 times at 100 ms before falling back (audio.rs:344-349), because a device idle for minutes can fail its first open.
- Linux only: asks for about a 20 ms buffer so chunks are small and pre-roll is accurate (audio/input_format.rs:49-65).
- Hold threshold: `MINIMUM_HOLD_DURATION` = 300 ms (dictation.rs:48). A capture becomes "intentional" only after this; shorter taps are discarded. Side effects (mute output, sleep inhibit, voice filter) start only at that point (dictation.rs:1018-1032).
- Stream health: stall watchdog, 4 s without chunks means reopen (audio.rs:232-236). All-zero audio at finish means the stream is dead, so it reopens at once (dictation.rs:411-416, dictation/audio.rs:1092-1103, #1122).

### Bluetooth / AirPods
- Hex does not try to make HFP fast. It avoids it. `avoid_bluetooth_microphone` defaults to true (app_settings.rs:402). In `resolve_input` (audio.rs:984-1075) a Bluetooth system default is passed over for the built-in mic, then any non-virtual input; Bluetooth is used only if nothing else exists. A mic the user picked by name is never passed over.
- Reason given: opening a Bluetooth mic "switches the headset into low-quality call audio" (audio/transport.rs:14-16). Transport is read from CoreAudio `kAudioDeviceTransportTypeBluetooth(LE)` (audio/transport.rs:100-175).
- Virtual/aggregate and Continuity (iPhone) inputs never stand in as fallback (audio.rs:1044-1048, transport.rs:17-22).
- Glitch tolerance: gaps up to 250 ms in the timeline (a Bluetooth startup hiccup of about 140 ms, #619) are filled with silence instead of failing the capture (dictation/audio.rs:27-29, 801-830). A chunk step over 50 ms counts as a gap (`CHUNK_GAP_TOLERANCE`, :25).
- The warm stream also avoids the HFP switch cost on each press (inferred: if the headset is the chosen mic, the switch happens once, not per dictation).

### Resampling, channels, gain, filtering
- Channel mixing: plain average of interleaved channels per frame (audio.rs:1379-1383, used in the cpal callback at :1439-1452). Ring stores mono at native rate.
- Resampling: rubato `Fft` resampler, BlackmanHarris2 window, chunk 1024, fixed-input (dictation.rs:28-29, 677-690), native rate to 16 kHz. Done at record time, chunk by chunk (`Recording::push`, dictation.rs:~720-745), with delay compensation: output delay is dropped and the length is truncated to `source_samples * 16000 / rate` at finish (dictation.rs:791-818). No resample if the device is already 16 kHz.
- Sample format: converted to f32 in the callback (audio.rs:1451 `convert`); cpal config fallbacks across formats/buffer sizes for stubborn drivers (audio/input_format.rs:44-120, #988).
- Gain/normalization: none found in the slice. Audio goes to the model as-is (inferred from `into_transcription_samples`, dictation.rs:~512, returning `self.samples`).
- Noise filtering: none on the ASR path. `audio/voice_filter.rs` is NOT a denoiser. It is a creative effect (Muffled, Muted, Chipmunk, Robot...; voice_filter.rs:6-20) applied to the virtual "Hex Microphone" driver output so other apps (calls) hear a degraded voice while you dictate. Ignore it for accuracy work.
- Pad: clips shorter than 1.5 s are zero-padded to 1.5 s for Parakeet (`MINIMUM_PARAKEET_DURATION`, dictation.rs:~70 and `pad_for_parakeet`, ~dictation.rs:545).

### Silence / VAD / duration rules
- Level gate: loudest 30 ms window RMS (std-dev) below -50 dBFS means discard without transcribing, to avoid "thank you" hallucinations (dictation.rs:84-89, 489-505, `is_near_silent`).
- Then a Silero VAD pass: `contains_speech(samples[..released])` with threshold 0.4 and min speech 160 ms (transcription/speech_detector.rs:19-26, 44; used at dictation.rs:~452-482). `None` (model not downloaded) falls back to the level gate only. VAD is a keep/drop gate, not a trimmer; leading/trailing silence is not cut (inferred: no trimming code found).
- Min hold 300 ms (see above). No max duration in this slice; the ring is 10 s but the recording is a growing Vec (dictation.rs:INITIAL_RECORDING_CAPACITY 10 s only preallocates).
- Recording gets level/peak meter per chunk via an atomic (audio/input_level.rs) and indicator events (dictation/indicator.rs:71-117), never blocking capture.

### Between release and paste
1. Release triggers `Finish { at, tail }` (dictation/audio.rs:~632-660). First `drain_through(at)` waits at most 100 ms for audio up to the release instant to arrive (dictation/audio.rs:704-726).
2. Tail: `POST_RELEASE_TAIL` = 200 ms kept after release (dictation.rs:~53-55). It is adaptive: if the Silero-style voice track says speech is still going at the end of the 200 ms, the tail grows up to `MAX_RELEASE_TAIL` = 600 ms, ending after 8 quiet 20 ms frames (160 ms) (dictation.rs:56-70, 1186-1232 `release_tail`). The stop tone is accounted for so its leak into the mic is not mistaken for speech (`STOP_TONE_MARGIN` 60 ms).
3. Tail wait is bounded: tail + 100 ms grace (`TAIL_DELIVERY_GRACE`, dictation/audio.rs:23, 728-773). A stream failure inside the tail finishes with what was captured. Escape and short taps skip the tail entirely (test at dictation/audio.rs:1722).
4. The stop sound plays immediately on release when a transcription will follow, not after the tail (dictation/audio.rs:~632-650, `feedback::deferred_stop`), and muted output is restored first. Perceived responsiveness.
5. Streaming recognition during the hold: hotkey captures set `stream_capture = true` (dictation/audio.rs:1044-1058). Audio is fed to a `LiveStream` in blocks of 2560 samples (160 ms) while the user is still talking (dictation.rs:96-99, 779-789 `feed_stream`), with a 500 ms backlog cap that drops to a fresh generation rather than stalling capture (dictation/audio.rs:22, 969-1006). So the model has most of the audio decoded at release; only the tail remains. This is the main "fast stop" trick. Programmatic captures do not stream ("need no speed-up").
6. Final resampler flush, truncate, silence/VAD gate, then `into_transcription_samples`.

### Device selection / fallback / environment
- Priority: `--device` override, then saved mic, then system default, then stand-in (built-in, then first non-virtual) (audio.rs:984-1075). Saved mic missing or unopenable falls back to default and is retried with backoff 250 ms to 5 s (audio.rs:340-350). Lid closed: the built-in mic is switched off in hardware but still listed, so it is skipped (audio.rs:957-960, 1000).
- Device list changes switch the input only when capture is idle (audio.rs:322-330, tests at 2129, 2272). A running capture is never moved.
- "Recording environment" (audio/recording_environment.rs) is not about acoustics. It is the set of side effects while dictating: mute or duck output, pause Music/Spotify/VLC (and browser media), prevent idle sleep (audio/idle_sleep.rs). Applied only after the hold threshold (so taps do no harm) and restored with a guaranteed wait on quit (recording_environment.rs:166-180). `microphone_activity.rs` is about detecting which apps are using the mic (meeting detection), unrelated to dictation capture.

## How Myna does it

- Cold open on press every time. `World::record` is called in `Session::start` (session.rs:~165) after DB reads, permission checks, `active_stt()` (which calls `models::list`) and `pill::place` (session.rs:~140-165). `dictation::record` then spawns a thread that does `default_input_device`, `default_input_config`, `build_input_stream`, `play` (dictation.rs:20-58). No stream exists before the press. Audio before the stream starts delivering is lost (inferred: typically tens to hundreds of ms on wired/built-in, much more on Bluetooth).
- No pre-roll, no timestamps. Recording starts when `play()` returns.
- No tail. Release calls `stop` which immediately sends the stop message and drops the stream (session.rs:~214-225, dictation.rs:63-76). The last word is clipped if the key goes up early.
- Always `default_input_device`. No saved-device selection, no Bluetooth avoidance, no virtual-device filtering, no lid-closed handling, no fallback or retry (dictation.rs:27). AirPods as default means HFP switch on every press, at the lowest quality, and a long first-word gap.
- F32 only; any other sample format is a hard error (dictation.rs:30-32).
- Whole recording is buffered at native rate behind a `Mutex<Vec>` locked in the audio callback (dictation.rs:35-42). Fine at this size but a lock in the real-time callback (inferred risk: glitches under contention).
- Channel mix: average, same as Hex (dictation.rs:81-84).
- Resample: box filter averaging (dictation.rs:77-98), done once after stop, on the stop path. No anti-aliasing beyond the box; the code comment already says to move to sinc if 44.1 kHz accuracy drops. Cost is on the critical path after release (inferred: small for short clips, grows with length; rubato is in the Hex Cargo and would be a drop-in).
- No gain, no VAD, no silence gate. Only guard: clip shorter than 0.25 s is dropped as a tap (session.rs:~232), and empty text after the model gives "Didn't hear anything". Silent or hallucination-prone clips (e.g. "Thank you.") reach the model and get pasted (inferred).
- No min-length padding for models that need one.
- No streaming during the hold. All transcription happens after release (session.rs:~236-250). Model load is started on press in a background thread (session.rs:~190-194), a good trick that Hex's engine side presumably also does; a cold model is the bigger risk (load_ms is traced).
- Level meter: atomic per-buffer loudness, 50 ms poll thread (session.rs:~196-212). Comparable to Hex.
- Stop path blocks on `done.recv()` while the thread drops the stream (dictation.rs:70). Dropping a CoreAudio stream can take tens of ms (inferred).
- fnkey.rs / lib.rs only deliver press/release to `Session::key` (lib.rs:444, 496); nothing audio-specific there. For Fn, press detection is by event tap, so latency there is small (inferred).

## Ranked opportunities for Myna

1. **Warm mic + 10 s ring + 450 ms pre-roll.**
   - What: Open the cpal stream when voice typing is on (or on app start), keep a native-rate ring of about 10 s, and on press copy the last ~450 ms into the recording. Add a "release mic when idle" setting for the orange-dot-averse; default warm like Hex.
   - Why: Removes the open latency from every dictation and fixes first-word clipping, the biggest accuracy and "feels instant" factor. Hex defaults to this.
   - Effort: M. Risk: medium. The macOS orange mic indicator is always on, which needs a clear setting and honest copy; permission and sleep/wake and device-change must reopen the stream; also needs a stall watchdog and an all-zeros check as Hex does. Fits DESIGN/AGENTS approvals, so check them before shipping a persistent indicator.

2. **Release tail (200 ms, adaptive to 600 ms).**
   - What: On release, keep recording about 200 ms more before finishing. Start with a fixed 200 ms; adaptive growth with a VAD is optional later.
   - Why: People release while the last syllable is sounding; Myna cuts it. Needs the stream to be warm (or at least still running), which is trivial since it is just a delayed stop.
   - Effort: S for fixed tail. Risk: low. Adds 200 ms to latency; offset by playing the stop/Writing pill immediately and doing item 5.

3. **Replace box-filter resampling with rubato (or similar sinc) and move it off the stop path.**
   - What: Resample incrementally in the audio thread or a worker while recording, as Hex does with delay compensation (dictation.rs:677-690, 791-818); drop the Mutex-in-callback with a lock-free queue or channel.
   - Why: Aliasing at 44.1 and 48 kHz hurts consonants (accuracy); and it takes work off the post-release critical path.
   - Effort: M (small if only swapping the function; M with streaming). Risk: low-medium; keep the existing unit tests, add a tone-continuity test like Hex's.

4. **Silence gate and optional Silero VAD before the model.**
   - What: Cheap level gate first (loudest 30 ms window below -50 dBFS means skip), then VAD (threshold 0.4, 160 ms min speech) if a VAD model is available; fall back to the gate when not.
   - Why: Stops "Thank you." hallucinations and wasted model time on key taps and quiet rooms. Level gate alone is about 20 lines.
   - Effort: S for gate, M for VAD (model download and ONNX). Risk: low; keep thresholds conservative (whisper stays above -50 dBFS) and respect models-are-placeholders by keeping the gate model-agnostic.

5. **Streaming/early decode during hold.**
   - What: Feed audio to the model in 160 ms blocks while the key is held, so release only finishes the tail. Needs a streaming-capable engine path (Hex has `LiveStream`).
   - Why: This is Hex's real stop-latency win; post-release time becomes tail + last chunk instead of the whole clip. Only worth it if Myna's models (Parakeet, Whisper, Apple Speech) can stream.
   - Effort: L. Risk: high; engine-dependent, and "models are placeholders" argues for designing a trait for it first.

6. **Device selection and Bluetooth avoidance.**
   - What: Pick the input by policy. If the system default is Bluetooth and a built-in mic exists, use the built-in one (keep a setting, default on). Skip virtual/aggregate devices as stand-ins; retry the selected device 3 x 100 ms; fall back to default on failure; skip the built-in mic when the lid is closed.
   - Why: AirPods users get HFP switch on open, lower sample rate (often 16 or 24 kHz), and a long clipped first word. Avoiding it is better than racing it.
   - Effort: M (device enumeration + transport type via CoreAudio; cpal 0.18 gives names but not transport, so need objc2-core-audio or coreaudio-sys calls). Risk: medium; user-visible choice (their headset mic is not used) needs a visible setting and a note on the pill.

7. **Robustness extras from Hex's field bugs.**
   - Fill gaps up to 250 ms with silence (BT startup hiccup); reopen on all-zero audio (#1122) and on 4 s stall (#1206); accept non-f32 sample formats (convert in the callback); fall back across supported configs on open error (#988).
   - Why: each is a real field failure Hex already hit. The non-f32 error in Myna is a hard stop today.
   - Effort: S each (non-f32 convert S; zero-audio check S; gap fill M; stall watchdog M). Risk: low.

8. **Start the mic first in `Session::start`.**
   - What: Move `world.record()` ahead of the DB reads, `active_stt()` (`models::list`) and pill placement, or stop doing those on the press path (cache them).
   - Why: Pure latency win today with no new feature; with item 1 it becomes moot for the audio, but the checks still delay the pill.
   - Effort: S. Risk: low; the "say what's missing before the user talks" rule needs checks to run before recording is surfaced, not before it starts. A discard on missing permission is fine.

9. **Min-length padding when a model needs it.** Hex pads clips under 1.5 s to 1.5 s for Parakeet (dictation.rs:~70). Check whether Myna's Parakeet path needs this (inferred: short clips may misbehave). Effort S, risk low.

Not worth copying: `voice_filter.rs` (a privacy effect for a virtual device), the Hex Microphone driver, recording-environment ducking (unless wanted as its own feature), idle-sleep inhibit (cheap to add if long taps matter).

## Not checked
- Did not read dictation.rs lines 520-620 (StreamingResampler for meetings), dictation/service.rs in depth (it is IPC lifecycle, not audio), or the transcription engines. Line numbers marked `~` are approximate (read from partial views).
- Gain/normalization and trimming were not found by grep; absence is inferred from the sample path, not proven across the whole repo.
