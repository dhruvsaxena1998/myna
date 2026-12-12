## Open

## Answered

### Q41: Older answers still gave numbers and a list that later answers replaced

**Answer:** Q13, Q20 and Q32 now end their headings with `[superseded by …]`: Q39 replaced Q13's A9 (600 ms) and Q20's `audio_ms` of 1200 to 1280, and Q33 replaced Q32's list of tails. Other answers keep a part that still holds, so they stay as they are, and these parts of them are replaced: Q10's, Q18's and Q26's "list of tails" is the one tail slot of Q33 and Q34; Q16's 112 ms window is Q36's 250 ms; Q19's `questions.md:59` for A9 is now `questions.md:23`, the line of Q37's answer, which this entry moved down from line 17; Q36's sounds-off finish of 400 to 520 ms is Q40's 360 to 480 ms. `spec.md` and `design.md` already say the newer values. (enrich)

A builder who reads `questions.md` for the reasons met answers that disagree with the spec and design, with nothing to say which one holds.

### Q40: The first reading could still drop speech going on

**Answer:** A reading whose `latest` audio ends before the stop-sound window's end checks nothing and waits for the next step, so the first reading checks audio that runs to the window's end or past it, and a range drops only when it ends before the window's end. AC2 now runs with sounds on and the mic's audio 20 ms behind the clock, and the fake mic gets a `mic_lag`; AC8's speech ends at 200 ms, inside the window, so the test can't land on the window's edge. `design.md` step 2 says so. (enrich)

Q37 puts the first reading at 250 ms "so the window never drops speech that is still going on". The design timed that reading by the clock, but the mic delivers its audio in buffers, so at 250 ms on the clock the audio may end 10 to 20 ms short of the window's end. A word still sounding then has a range that ends at that audio's end (`proof.md`, A2), inside the window, so it was dropped and the tail ended at 250 ms: the failure Q37 fixed. The fake mic had no lag, so AC2 could not catch it.

### Q39: The pack still said 200 and 600 ms after Q37

**Answer:** The summary, *What changes*, AC1, AC3, AC8, AC19 to AC23, AC29, A2, A8, A9, A11, `TAIL` and `TAIL_MAX` in `design.md`, the fakes, step 5, and the glossary's Tail now say 250 ms growing to at most 650 ms, as Q37's answer asks. `context.md` links Q37. Test names that said 600 ms now say 650 ms. (enrich)

### Q37: A 250 ms stop-sound window stops the tail from growing

**Answer:** The owner's own option: the stop sound plays at the stop (the key let go in Hold mode, the tap that ends a locked dictation), and the mic records on in the background for 250 ms, which can grow up to 650 ms while speech goes on. The first speech check reading comes at 250 ms, when the stop-sound window has ended, so the window never drops speech that is still going on. This replaces Q8's 200 ms and 600 ms; the rest of Q8 (grow until 160 ms of quiet, the stop sound not counted as speech) stays, and Q9's "longest tail" is now 650 ms. (user)

The window now runs past the tail's first 200 ms (Q35). `design.md` step 2 drops each speech range that ends inside the window, and a word still sounding at a reading has a range that ends at that reading's end. So at the 200 ms and 240 ms readings, speech that goes on is dropped as if it were the stop sound, and the tail ends at 200 ms. With sounds on, which is the default, the tail never grows, and AC2 and AC3, whose tests run with sounds on, can't pass. With the old 112 ms window every reading ended past it, so this never came up.

- (a) With sounds on, the first reading comes at 250 ms, when the window has ended: every tail with sounds on is 250 to 600 ms, and AC1 becomes 250 to 330 ms for them.
- (b) A range that runs to its reading's end is speech going on and is never dropped. Only a range that ends before the reading's end and inside the window is dropped. The tail stays 200 ms at least; AC8's finding becomes speech that ends before 200 ms.
- (c) Drop the window, as Q35's option (b): A1 found that the speech check never hears the stop sound. AC8 and *Must never happen* 6's window state go (Q38).
- (d) Go back to 112 ms (Q35's option (c)).

Recommendation: (b). It keeps the 200 ms tail of Q8 and the guard of Q35 for a stop sound the check hears on its own. What it lets through, a stop sound joined to speech that runs on, A1 never saw, and the tail still ends by 600 ms.

### Q38: Cut scope: drop the stop-sound window?

**Answer:** Declined. The owner kept the 250 ms window and moved the tail's numbers instead (Q37). (user)

Cut AC8, the failure state "speech found only in the stop-sound window" of *Must never happen* 6, the `STOP_SOUND` constant and the range drop in `design.md` step 2, and the glossary's stop-sound window. AC7 (the speech check hears no speech in the stop sound alone) and AC9 stay, so the stop sound turning into words or growing the tail is still checked. The cut removes Q37. A new issue would bring the window back if a mic or speakers other than the probe's make the check hear the sound.

- (a) Approve the cut.
- (b) Decline it, and answer Q37.

Recommendation: (b), answer Q37 with its option (b). The window costs a constant and one rule, and the owner chose to keep it in Q35.

### Q36: The pack still said 112 ms after Q35

**Answer:** AC8, A10, `STOP_SOUND` in `design.md` (250 ms, 4000 samples at 16 kHz) and the glossary's stop-sound window now say 250 ms, as Q35's answer asks. AC8's sounds-off case now finishes between 400 and 520 ms, 160 ms of quiet after speech that ends at 250 ms. A10 records proof run 1 and stays probe needed for the main-thread hop the probe didn't have. (enrich)

### Q35: The stop-sound window misses the stop sound (proof A10)

**Answer:** (a) Widen the stop-sound window to 250 ms after the stop; AC8, *Must never happen* 6, `STOP_SOUND` and the glossary change to match. (user)

The proof (`proof.md`, A10) measured the stop sound as the mic records it, on the built-in speakers and mic: it starts 90 to 150 ms after the stop and ends 120 to 170 ms after it (200 ms in one noisy trial). The first sound after launch is the latest. The app adds one more delay the probe didn't have: the sound goes to the main thread first. The spec's window, the first 112 ms after the stop, holds at most the sound's first 20 ms. A1 found that the speech check never heard the sound as speech, alone or after a sentence, and that no model wrote a word for it.

- (a) Widen the window to 250 ms after the stop: 170 ms measured, plus margin for the main-thread hop. AC8, *Must never happen* 6 and the glossary change to 250 ms.
- (b) Drop the window: the speech check doesn't hear the sound, so nothing needs to be ignored. AC8 and the window's failure state go.
- (c) Keep 112 ms.

Recommendation: (a). It costs one constant, keeps the guard Hex has for louder speakers or a different mic than the probe's, and a dropped range only stops the tail from growing: the audio up to 200 ms is in the clip whatever the window drops.

### Q34: The design still described a list of tails after Q33

**Answer:** `design.md` steps 2, 3 and 5 and its *One source* note, and `spec.md` AC30 and *Must never happen* 2, now describe the one tail slot of Q33, `tail: Mutex<Option<(Arc<()>, TailCut)>>`. `start` takes the slot's entry and calls its `TailCut`; a tail that ends by itself empties the slot only when the token in it is its own. When `stop` fills the slot it is empty, because the start that opened this recording emptied it; should it hold an entry, `stop` calls that entry's `TailCut` before it puts its own, so no tail is ever left uncut. (enrich)

The owner answered Q33 with one slot and said the design's list wording changes to match, but `design.md` still declared `Mutex<Vec<…>>`, pushed, drained and called "each" `TailCut`, and AC30 still read "list of tails". A builder could follow either.

### Q33: One tail slot, not a list of tails

**Answer:** One slot. A new press always ends the old tail, so at most one tail runs at a time: `Session` keeps `tail: Mutex<Option<(Arc<()>, TailCut)>>` instead of a list. A tail that ends by itself empties the slot only when the token in it is its own. The design's list wording (steps 2, 3 and the *One source* note) changes to match. (user)

The foreman proposed it after cycle 7: every gap of cycles 2 to 7 in this area (Q18, Q28 to Q32) was bookkeeping around a new press during a tail, and a list kept a case (more than one tail) that can't happen.

### Q32: What the list of tails holds [superseded by Q33]

**Answer:** Each entry of the list of tails is the dictation's token and its `TailCut`, `Mutex<Vec<(Arc<()>, TailCut)>>`, and a tail that ends by itself removes only the entry with its own token (`Arc::ptr_eq`). `design.md` step 3 says so. (enrich)

Step 2 puts the `TailCut` in the list "with this dictation's token", but step 3 declared the list as `Mutex<Vec<TailCut>>`, with no token. A `TailCut` has no identity of its own, so a builder could not tell how a tail removes itself, and a removal by position could take a newer dictation's entry.

### Q31: Where the clip's end is set after a tail cut

**Answer:** The `TailCut`'s frame limit is the one point where the clip's end is set: the callback keeps no frames past it, and `finish` keeps at most the limit's frames too, so a buffer the callback appends while the cut is made is dropped. `design.md` step 1 says so. (enrich)

The clip's end was kept in two places, the limit and the buffer's length. A callback that had read the limit just before the cut stored it could append one more buffer, and `finish` would then return more than AC16 allows.

### Q30: The order of the writes in `stop`

**Answer:** `design.md` step 2 now says `stop` clears `live`, then takes the slot, as today (`session.rs:448`) and as the *One source* note says. (enrich)

Step 2 said "it takes the slot, clears `live`", the reverse of the note. In that order the event tap could read `live` as true with the slot already empty, and swallow an Esc that should reach the app.

### Q29: AC14 measured the old clip from the press, the design cuts it later

**Answer:** AC14 now says the old clip holds no sample from after its tail cut, which comes in the press's own `start`, before `Sound::Start` and before the new recording opens. The design keeps the drain after `start`'s checks. (enrich)

`design.md` step 3 drains the list of tails after `start`'s checks (the voice settings, the pill's place, the mic, Accessibility, the model) and after `front`, so the mic keeps a few milliseconds after the press in the old clip. AC14 said "no sample from after the press", which a test with the fake's clock could not prove. The owner's goal (Q1) is that the start sound and the new words go only into the new clip; both come after the cut, so *Must never happen* 2 holds either way.

### Q28: Where the tail's window ends

**Answer:** `latest` now returns its 16 kHz audio together with the position where that audio ends, both read under the recording's buffer lock, which the callback holds while it appends and counts. The tail places each range against the stop's position with it. `design.md` step 1, step 2 and the fakes say so. (enrich)

The stop-sound window and the 160 ms of quiet are measured in samples from the stop, but the design gave `latest` no end position. A builder would call `heard` again after `latest`, and the mic may have delivered another buffer in between (about 10 ms at 48 kHz), so a range near the 112 ms edge could be dropped or kept by the wrong side. The sample count is kept in two places, the counter and the buffer, with no single point that reads both.

### Q27: Assumptions: the speech check on a helper thread

**Answer:** Added A13, settled at `runtime.rs:93`: `World::speech_check` returns a `Send` closure, made fresh for each call, and the real check keeps its model behind one static lock (`vad.rs:19`), so the tail can run each reading on a helper thread and leave a late one behind. (enrich)

`design.md` step 2 runs each reading on a helper thread and waits with `recv_timeout`; the pack didn't list what that relies on.

### Q26: The *One source* note left out a quick tap

**Answer:** The note now says a quick tap's stop lists no `TailCut`: its clip is thrown away whole, so a start sound that reaches it reaches no text. (enrich)

The note said a start always finds the old dictation in the slot or its `TailCut` in the list, "never neither". Step 2 lists no `TailCut` for a quick tap, so the note was wrong for that case, though nothing breaks.

### Q25: Which "sounds on" the tail reads

**Answer:** The dictation's own `sounds`, read from the setting at its start (`Active.sounds`, `session.rs:123`), decides its stop sound, the stop-sound window and the AC9 fallback; never the setting at the stop. `design.md` step 2 says so. (enrich)

The design said "when sounds are on" in four places, which a builder could read as the setting at the stop. Today the stop sound follows `Active.sounds` ("so its stop sound matches its start sound"). A window read from the setting at the stop would then miss a stop sound that played when the user turned the sounds off mid-dictation, and that sound could grow the tail: *Must never happen* 6.

### Q24: A mic whose `finish` never returns after the tail

**Answer:** Out of scope, as today: the pill stays on Writing until the next press, and the speech thread moves on after `MIC_WAIT`, 10 s, so later dictations still paste. Added to *Out of scope*. (enrich)

Today the same hang leaves the pill on Listening (`session.rs:471`: `finish` runs before any pill shows). With Writing at the stop (Q1), it now stays on Writing, which *Must never happen* 3 names for a tail that doesn't end. The tail itself still ends; only the mic's close hangs, and trial 2 C20 settled that case with `MIC_WAIT` (`session.rs:97`).

### Q23: The meeting notes key during the tail

**Answer:** Out of scope: the tail runs on and the dictation pastes. Added to *Out of scope*. (enrich)

During the tail `live` is false, so the meeting key sends only `Do::ToggleMeeting`, not the `Do::Discard` it sends while a dictation records (`shortcuts.rs:766`). A meeting records through its own capture (`meeting.rs`) and plays no start sound, so nothing of it can reach the old clip but the user's own first words, within at most 600 ms. Q1 leaves meetings out.

### Q22: *Must never happen* 5 left out AC31

**Answer:** Item 5 now lists "a quick tap whose mic never opened" with AC31, which proves that state has no tail and no Writing. (enrich)

### Q21: "Quick tap" already means the shortcut's tap on the dictation page

**Answer:** AC29 and `design.md` step 5 have the page say "a stop with under 0.25 s of audio", not "quick tap", and the glossary's Quick tap row says it is not the shortcut's tap. (enrich)

`docs/wiki/product/stories/04-dictation.md` uses "a quick tap" for a press shorter than Count as a tap under, which a second press locks or which is dropped (its *Decisions*, "A press starts at once, and a quick tap ends silently…"). That is `Do::Drop`, not the spec's quick tap, a stop with under `RATE / 4` samples. AC29 would have written the spec's meaning onto that page under the same words.

### Q20: Existing tests whose clip lengths and times change [superseded by Q39]

**Answer:** `design.md`'s fakes now name them. The fake logs each clip's tail at `finish`; `a_pasted_dictation_saves_its_trace` expects `audio_ms` between 1200 and 1280; seven tests' `heard` asserts compare each dictation clip with its tail taken off, so their numbers stay; and `dictations_paste_in_the_order_they_were_let_go` waits 700 ms, not 20 ms, before it opens the first mic's gate. (enrich)

The design said existing tests keep their values but for one pill change. With a tail on every stop, the clip that reaches the fake model grows by 200 to 280 ms of samples, a length that depends on the clock: `session.rs:974` asserts `audio_ms` 1000, and the `heard` asserts at 1636, 1831, 1853, 2157, 2179, 2218 and 2239 name exact dictation lengths. The 20 ms wait at `session.rs:1850` is shorter than the second dictation's tail, so that test no longer proved what its comment says.

### Q19: Assumptions: the tail's slice of the latest audio, and A9's line

**Answer:** Added A12, settled at `dictation.rs:154`: `latest` can resample only the newest raw frames, because `to_16k_mono` trims the resampler's delay and flushes to `seen × 16000 / rate` samples, so the slice ends where the mic's audio ends. A9 now points at the line of Q9's answer, `questions.md:59`; it pointed at line 5, which holds another entry. (enrich)

### Q18: A start as the tail ends could reach the old clip

**Answer:** A tail that ends by itself calls its own `TailCut` before it leaves the list of tails, then finishes the recording. AC30 says so, *Must never happen* 2 lists the state, and `design.md` step 5 and its *One source* note give the order. (enrich)

The design removed the tail from the list, then called `finish`, which only asks the mic's thread to stop (`dictation.rs:73`). A start between the removal and the stream's close found no tail to cut, played its start sound and could leave its first milliseconds in the old clip: *Must never happen* 2.

### Q17: A quick tap swallowed a mic error

**Answer:** Under `RATE / 4` samples heard, a `finish` that fails shows "Couldn’t add your words" with its error, with no tail, no Writing and no trace, as today. Only a quick tap whose `finish` succeeds shows Idle. Added AC31, and `design.md` step 2 and its fakes say so. (enrich)

Today `stop` checks `audio?` before the length (`session.rs:475`), so a mic that never opened says why. The design's quick-tap path read `heard`, which is 0 for a mic that never opened, and showed Idle whatever `finish` returned.

### Q16: Assumptions the design relies on that the pack didn't list

**Answer:** Added A10 (probe needed: the stop sound, as the mic records it, ends within the 112 ms stop-sound window) and A11 (settled at `vad.rs:19`: every speech check shares one lock, so a tail's reading during a meeting's check or a transcription's cut waits, and counts as a late answer under Q9). (enrich)

The sound goes to the main thread first (`session.rs:687`), then through `NSSound`, the speakers and the mic's buffer, so its recorded end may fall later than 52 ms after the stop. Hex's 60 ms margin is meant for that, but nobody measured it on Myna.

### Q15: The pill when a press comes during the tail

**Answer:** Out of scope, as today: the old dictation's Cleaning, Added or error shows over the new dictation's Listening, as it does for a press during Writing. AC24 now says "Added shows after its paste, with Ask how it went off" instead of "its pill ends on Added", which a press state made unclear. (enrich)

`session.rs:510` and `session.rs:540` show the pill with no check for a newer dictation. The tail makes the overlap more common (AC27 has the owner press within 200 ms), but it doesn't create it, and Q1 asked for nothing about it.

### Q14: Quitting Myna during the tail

**Answer:** Out of scope: the dictation is lost, as quitting during Writing loses it today. Added to *Out of scope*. (enrich)

Nothing of a dictation is stored before its trace is saved, after the paste (`session.rs`, the end of `stop`'s thread).

### Q13: A9 still said Q9 was open [superseded by Q39]

**Answer:** A9 now records the owner's answer to Q9 (600 ms when the check fails or answers late), settled at `questions.md:5`. (enrich)

### Q12: Writing before a mic failure

**Answer:** With Writing at the stop (Q1), a recording whose `finish` fails shows Writing, then "Couldn’t add your words". AC25 says so, and `design.md` names the one existing test whose expected pills change: `a_model_or_mic_failure_says_couldnt_add_your_words_with_the_reason` (`session.rs:1155`), which today expects no Writing for a mic failure. (enrich)

### Q11: "Cut" already names #490's cut

**Answer:** The term is now **Tail cut**, and the handle type is `TailCut`. `runtime::Cut` and the comments at `session.rs:74` and `session.rs:354` already use "the cut" for #490's cut of silence before speech-to-text. (enrich)

### Q10: A start right after a stop could miss the tail

**Answer:** `stop` puts the recording's `TailCut` in the list of tails before it releases the recording slot's lock, and `start` drains the list under that lock. `design.md` has a *One source* note with the order of the writes, and AC30 checks it by reading. (enrich)

The design listed the tail only after `stop` had released the slot. A `start` that took the slot in between (the menu bar's start, on another thread) found an empty list, played its start sound into the old clip, and let the old tail run on over the new words: *Must never happen* 2.

### Q9: The tail when the speech check fails or answers late [superseded by Q37]

**Answer:** (a) 600 ms, the longest tail. Recommendation taken. (user)

The tail grows only while the speech check hears speech (Q8). When the check returns an error, or hasn't answered by the time the tail must decide, Myna can't tell whether you are still talking. How long is the tail then?

- (a) 600 ms, the longest tail.
- (b) 200 ms, the shortest tail.

Recommendation: (a). It keeps a last word that may still sound, as Myna does elsewhere when the check fails: the clip is then transcribed anyway (`session.rs`, the nothing-heard check). The cost is 400 ms more wait on a rare error.

### Q1: The goal, in my words

**Answer:** When a dictation stops, the mic keeps recording a little longer (the tail, Q8), so the last word is in the clip; the stop sound and the pill's change from Listening to Writing… happen at the stop. The stops are Hold mode's: letting go of the key, the tap that ends a locked dictation, and the menu bar's stop (Q4, Q7). Esc while recording cancels at once with no tail; a clip under 0.25 s before the stop is still a tap and gives nothing; the mic stays off between dictations and nothing is recorded before the press. A new press during the tail ends the old clip's tail at that press: the old clip keeps the audio it has, and the new words and start sound go only into the new clip. The trace's `audio_ms` includes the tail. Not in scope: Tap mode (#538), a setting for the tail, meetings. (user)

The problem: people let go of the key while the last word is still sounding, and Myna cuts it. The owner corrected the first restatement: tap mode no longer exists (Q7).

### Q8: A fixed tail, or one that grows while you still talk? [superseded by Q37]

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
