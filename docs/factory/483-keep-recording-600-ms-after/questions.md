## Open

### Q2: How the stop-sound probe gets its "real clip"

**Blocking:** no — it decides how the proof is run, not what is built; the builder's fallback (cut the tail while the sound plays) is cheap either way.

The issue asks to test, with a real clip and Sounds on, whether the stop sound recorded in the tail turns into words. The sound is 52 ms (`src-tauri/sounds/stop.wav`). The cut sends every sample to the model, so nothing trims it today.

- (a) The prover records through the Mac's mic while the speakers say a sentence (`say`) and then play `stop.wav` where the stop falls, and runs the clip through each installed dictation model. If macOS refuses the mic, it asks the owner for the permission.
- (b) A synthetic mix: spoken words with `stop.wav` added in software, no mic.
- (c) The owner records a few clips by hand with the sound on.

Recommendation: (a). It takes the real path, speaker to mic, with no owner time.

### Q3: A quick tap: skip the tail?

**Blocking:** no — the issue already says a quick tap gives nothing; this only decides whether it waits 600 ms first.

When the audio before the stop is shorter than 0.25 s, the dictation gives nothing. Should it still record the tail?

- (a) No tail: the mic closes at once and the pill goes away, as today.
- (b) Record the tail anyway, show Writing… for 600 ms, then nothing.

Recommendation: (a). The tap's result is known at the stop, so waiting adds a 600 ms flash of Writing… for nothing.

### Q4: The menu bar's stop: tail too?

**Blocking:** no — one more caller of the same stop, cheap to change.

A dictation started from the menu bar stops from the menu bar. The issue names hold mode and tap mode only.

- (a) Yes: every stop that turns the clip into text gets the tail.
- (b) No tail for the menu bar's stop.

Recommendation: (a). The user may still be finishing a word when they click.

### Q5: Esc during the tail

**Blocking:** no — the recommendation keeps today's behaviour.

The issue says Esc cancels at once, with no tail: that's Esc while recording. After the stop, during the 600 ms, Esc today goes on to the app and the dictation still pastes (`shortcuts.rs`, the session is no longer recording).

- (a) Keep that: Esc after the stop doesn't cancel.
- (b) Esc during the tail cancels the dictation.

Recommendation: (a). From the stop on, the pill says Writing…, and Esc has never cancelled a dictation that's writing.

### Q6: Where the trace's paste time starts

**Blocking:** no — one field's starting point, and no stored format changes.

The trace's `paste_ms` counts from the stop to the paste. With the tail, it grows by 600 ms.

- (a) Keep counting from the stop, tail included.
- (b) Count from the end of the tail, when the mic closes.

Recommendation: (a). It is the wait the user feels, so the number stays honest.

## Answered
