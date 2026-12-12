## Open

### Q9: The tail when the speech check fails or answers late

**Blocking:** no — a default for a rare error state, and a later change is one constant.

The tail grows only while the speech check hears speech (Q8). When the check returns an error, or hasn't answered by the time the tail must decide, Myna can't tell whether you are still talking. How long is the tail then?

- (a) 600 ms, the longest tail.
- (b) 200 ms, the shortest tail.

Recommendation: (a). It keeps a last word that may still sound, as Myna does elsewhere when the check fails: the clip is then transcribed anyway (`session.rs`, the nothing-heard check). The cost is 400 ms more wait on a rare error.

## Answered

### Q1: The goal, in my words

**Answer:** When a dictation stops, the mic keeps recording a little longer (the tail, Q8), so the last word is in the clip; the stop sound and the pill's change from Listening to Writing… happen at the stop. The stops are Hold mode's: letting go of the key, the tap that ends a locked dictation, and the menu bar's stop (Q4, Q7). Esc while recording cancels at once with no tail; a clip under 0.25 s before the stop is still a tap and gives nothing; the mic stays off between dictations and nothing is recorded before the press. A new press during the tail ends the old clip's tail at that press: the old clip keeps the audio it has, and the new words and start sound go only into the new clip. The trace's `audio_ms` includes the tail. Not in scope: Tap mode (#538), a setting for the tail, meetings. (user)

The problem: people let go of the key while the last word is still sounding, and Myna cuts it. The owner corrected the first restatement: tap mode no longer exists (Q7).

### Q8: A fixed tail, or one that grows while you still talk?

**Answer:** (b) The tail grows, as Hex does: 200 ms after the stop; when the speech check still hears speech at its end, it goes on until 160 ms of quiet, at most 600 ms. The stop sound is not counted as speech. Recommendation taken. This replaces the issue's fixed 600 ms. (user)

- (a) Fixed: the mic records 600 ms more after every stop, as the issue says.
- (b) Grows, as Hex does: 200 ms after the stop; when the speech check still hears speech at its end, the tail goes on until 160 ms of quiet, at most 600 ms. The stop sound is not counted as speech.

Recommendation: (b). Most stops come after the last word ends, so most dictations wait 200 ms, not 600 ms. A cut-off word still gets up to 600 ms. It costs more code: the speech check (`vad.rs`) runs on the tail's audio as it comes in.

### Q2: How the stop-sound probe gets its "real clip"

**Answer:** (a) The prover plays a spoken sentence (`say`) then `stop.wav` through the speakers, records it with the Mac's mic, and runs the clip through each installed dictation model and the speech check. If macOS refuses the mic, it asks the owner. Recommendation taken. (user)

The issue asks to test, with a real clip and Sounds on, whether the stop sound recorded in the tail turns into words. The sound is 52 ms (`src-tauri/sounds/stop.wav`). The cut sends every sample to the model, so nothing trims it today.

- (a) The prover records through the Mac's mic while the speakers say a sentence (`say`) and then play `stop.wav` where the stop falls, and runs the clip through each installed dictation model. If macOS refuses the mic, it asks the owner for the permission.
- (b) A synthetic mix: spoken words with `stop.wav` added in software, no mic.
- (c) The owner records a few clips by hand with the sound on.

Recommendation: (a). It takes the real path, speaker to mic, with no owner time.

### Q3: A quick tap: skip the tail?

**Answer:** (a) No tail for a quick tap: the mic closes at once and the pill goes away, as today. Recommendation taken. (user)

When the audio before the stop is shorter than 0.25 s, the dictation gives nothing. Should it still record the tail?

- (a) No tail: the mic closes at once and the pill goes away, as today.
- (b) Record the tail anyway, show Writing… for 600 ms, then nothing.

Recommendation: (a). The tap's result is known at the stop, so waiting adds a 600 ms flash of Writing… for nothing.

### Q4: The menu bar's stop: tail too?

**Answer:** (a) The menu bar's stop gets the tail too: every stop whose clip becomes text does. Recommendation taken. (user)

A dictation started from the menu bar stops from the menu bar. The owner named the stops of Hold mode: letting go of the key, and the tap that ends a locked dictation (Q7).

- (a) Yes: every stop that turns the clip into text gets the tail.
- (b) No tail for the menu bar's stop.

Recommendation: (a). The user may still be finishing a word when they click.

### Q5: Esc during the tail

**Answer:** (a) Esc after the stop doesn't cancel; it goes on to the app, as today. Recommendation taken. (user)

The issue says Esc cancels at once, with no tail: that's Esc while recording. After the stop, during the 600 ms, Esc today goes on to the app and the dictation still pastes (`shortcuts.rs`, the session is no longer recording).

- (a) Keep that: Esc after the stop doesn't cancel.
- (b) Esc during the tail cancels the dictation.

Recommendation: (a). From the stop on, the pill says Writing…, and Esc has never cancelled a dictation that's writing.

### Q6: Where the trace's paste time starts

**Answer:** (a) `paste_ms` keeps counting from the stop, tail included. Recommendation taken. (user)

The trace's `paste_ms` counts from the stop to the paste. With the tail, it grows by 600 ms.

- (a) Keep counting from the stop, tail included.
- (b) Count from the end of the tail, when the mic closes.

Recommendation: (a). It is the wait the user feels, so the number stays honest.

### Q7: Which stops get the tail, and tap mode

**Answer:** The tail applies to Hold mode's stops: letting go of the key, and the tap that ends a dictation locked by a double tap. Tap mode was removed by job #505 (Q45); bringing it back as a switch beside Hold is its own job, #538, which reverses Q45. Its stop gets the tail too, since the tail is on every stop. (user)

The owner, on the restatement: "in hold mode, letting go of the key, in normal hold and double tap to lock mode. There is no tap mode as of now, it was removed earlier. I think we should add that mode so there will be 2 modes", then agreed to slice it into its own issue.
