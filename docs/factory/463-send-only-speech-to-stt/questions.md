## Open

## Answered

### Q26: Does AC49 test that the quiet word is missed?

**Answer:** (a) Yes. The AC49 test also asserts that the word is missed at -25 dB, where trial 2's sweep found the miss starts (-24 dB still passes). The wiki states the same limit. (user)

Trial 2 charge C211. AC49 said the word at -30 dB is missed, but only a comment recorded it, and `verify.md` marked AC49 proved. Charge C200 found the wiki's "about -30 dB" wrong: the miss starts at -25 dB.

- (a) Assert the miss at -25 dB. AC49 is proved as written, and a more sensitive check would fail the test and prompt a wiki update.
- (b) Reword AC49 so the miss is only recorded.

Recommendation: (a). One line, and it keeps the wiki true.

### Q25: What happens to a lone, quiet short word?

**Answer:** (a) The minimum piece length drops to 0.9 s, and AC49 tests the word at -20 dB. A lone short word at -30 dB stays a known limit: Transcribe again with the Local model is the way back. The threshold stays 0.4. (user)

Build round 2 found AC49 failing with the real model. "Thanks." (0.58 s), cut from `two-speakers.wav`, alone in 30 s of silence: at -20 dB the check finds it but the piece is 0.98 s, under the 1 s minimum. At -30 dB the check finds nothing at threshold 0.4. It finds it at 0.2 (a 0.95 s piece) and at 0.1 (1.27 s). Continuous speech was caught down to -40 dB in trial 1.

- (a) Minimum piece 0.9 s, AC49 at -20 dB, -30 dB is a known limit.
- (b) Also threshold 0.2, so AC49 passes at -30 dB. More noise counts as speech and more minutes are sent.
- (c) Threshold 0.1.
- (d) Keep the values. AC49 becomes a recorded limit.

Recommendation: (a). The threshold changes what every meeting sends, and that cost can't be measured without real recordings. If real Hinglish meetings lose words, (b) is a small follow-up.

### Q24: Can speech that the speech check misses be got back?

**Answer:** (b) Transcribe again with the Local model skips the speech check and transcribes all audio that isn't silent, as before this change: AC48. Add a test with a lone short word at -30 dB: AC49. The owner notes that the Local model can't transcribe Hinglish well, so this is a fallback, not a full fix. (user)

Trial 1 charge C100. When the check runs and misses speech, that audio goes to no model, and Transcribe again ran the same check, so the words were lost for good. Q6 ("no setting") had only weighed a check that can't run. Evidence lost no word from 0 to -40 dB on `two-speakers.wav`; a lone short word and noisy real meetings were not tested.

- (a) Keep it as it is.
- (b) Transcribe again with the Local model skips the check. It costs nothing, and a cloud meeting still sends only speech.
- (c) Only change the words of the "Nobody said anything" page to say that silence was skipped.

Recommendation: (b), with the lone-word test. Retry and Transcribe locally keep the check, so the chunks kept in `endpoint.json` still match.

### Q23: Does the bundled VAD model's hash block the merge?

**Answer:** (a) Yes. The test of AC26 also checks the file's SHA-256, in build round 2. (user)

Trial 1 charge C60, security, guilty at high tier. The test only checked that the file is under 1 MB, so a changed file would pass unseen. Today's file matches the hash in `build.md`.

- (a) Block: one assert in `the_model_and_its_licence_are_bundled`.
- (b) Don't block; leave it in the trial record.

Recommendation: (a). Round 2 runs anyway, and the check is one line.

### Q22: Do uploads go on while the later windows are checked?

**Answer:** (a) Uploads go on from a queue while later windows are checked, 3 at once as today. The transcript's order must not change when uploads finish out of order: AC47. (user)

Today Myna uploads 3 chunks at once (`PARALLEL` in `meeting.rs`). Q10 sends each piece as soon as its window is checked. That leaves two ways to order the work. Both send the same chunks and write the same `endpoint.json`.

- (a) The upload threads take chunks from a queue while the write-up checks the next windows. 3 uploads still run at once, as today. `upload` changes from a finished list to a queue.
- (b) One window at a time: check it, upload its chunks (3 at once), wait for them, then check the next window. Less code. A meeting where people talk without pauses gives one chunk for each window, so its uploads run one after the other and the write-up can take up to 3 times as long as today.

Recommendation: (a). It keeps today's speed, and it is what "as soon as its check ends" says for a piece whose window is checked while an earlier upload still runs. `design.md` step 4 describes (a).

### Q16: Is a very short piece of speech sent? [superseded by Q25]

**Answer:** No. A piece shorter than a minimum length is not sent. The minimum is a named constant that starts at 1 s and is tuned against the test recordings. (user)

The owner asked for it with Q10. The length is measured after the 300 ms padding of Q7, so a lone "yes" (about 0.4 s of speech, about 1 s with padding) is not lost. The builder sets the constant so that the test recording's shortest word is still sent.

### Q8: Where and how does the meeting show the minutes sent?

**Answer:** (a) Add it to the existing line under the transcript: `Transcribed by <model> · <provider> · 34 of 240 min sent · <cost>`. (user)

- (a) Add it to the existing line under the transcript: `Transcribed by <model> · <provider> · 34 of 120 min sent · <cost>`. Show it only when an Endpoint transcribed the meeting and its `stt` record has the new field.
- (b) A separate line or a tooltip.

Recommendation: (a). The line already names the Endpoint and the cost, so the minutes fit beside them. A meeting from before the change has no field and shows the line as today.

### Q9: What are the minutes sent counted against?

**Answer:** (b) Against the audio of both tracks: `34 of 240 min sent`. (user)

Myna sends the Me track and the Them track separately, and the provider bills both. So the minutes sent are the sum over both tracks, and they can be more than the meeting's length: a 2-hour meeting where both sides talk all the time sends 240 minutes.

- (a) Against the meeting's length, as the example of Q8 reads: `34 of 120 min sent`. The first number can be larger than the second.
- (b) Against the audio of both tracks, which is twice the meeting's length: `34 of 240 min sent`. The page computes it from the meeting's length.
- (c) No second number: `34 min sent`.

Recommendation: (b). It is the number the provider would bill with no silence skipped, so the line shows the saving and the first number is never the larger one. Both numbers are whole minutes, rounded, and an amount above zero and under one minute shows as `<1`.

### Q10: How long may the speech check take on a 2-hour track?

**Answer:** No limit for a whole track. The speech check runs on each piece and that piece goes to the Endpoint (or the local model) as soon as its check ends, so the length of the recording does not matter. The time to measure is the check on one piece. (user)

The issue asks how long the VAD takes on a track of 2 hours. Nobody has measured it. The check runs before the first chunk is transcribed, and the progress bar stays at 0% while it runs.

- (a) Under 60 seconds for one track of 2 hours, in a release build on the builder's Mac.
- (b) Another limit.

Recommendation: (a). A 2-hour meeting has two tracks, so the write-up waits at most 2 minutes before the first chunk. If the builder measures more, it stops and reports the time instead of changing the design.

### Q12: Does the app ship the VAD model's licence notice?

**Answer:** (a) Add the MIT notice as a text file beside the model and bundle it. (user)

Silero VAD has the MIT licence, which asks that its copyright notice goes with each copy. The VAD model is the first third-party model file inside the app bundle: the other models are downloaded. The repo has no notices file today.

- (a) Add the MIT notice as a text file beside the model in `src-tauri/resources/`, and list it in `bundle.resources`.
- (b) Ship no notice.

Recommendation: (a). The builder checks the licence text on the model's Hugging Face page (`ggml-org/whisper-vad`) and on `snakers4/silero-vad` before it copies it.

### Q11: What happens on a Retry when the speech check's result changed since the failed try?

**Answer:** (a) Accept it. A finished chunk is not sent again on a Retry with the same build when the speech check gives the same result. No new stored data. (user)

*Must never happen* in `spec.md` says a finished chunk is never sent again on a Retry made with the same build. The design cannot keep this in one case: the speech check fails on one try (all the audio is cut the old way) and runs on the next (the audio is cut into speech pieces), or the other way round. The positions differ, so the chunks kept in `endpoint.json` are not found and the Endpoint is paid for them a second time. Q4 accepted a resend only across the update. With the bundled model on the CPU, the same audio gives the same ranges, so this happens only when the check's failure comes or goes between two tries.

- (a) Accept it. The guarantee becomes: a finished chunk is not sent again on a Retry with the same build when the speech check gives the same result (AC12 already says this). No new stored data.
- (b) Keep the guarantee. Myna saves the pieces of the first try in the meeting's folder (a new field in `endpoint.json` or a new file), and a Retry uses them instead of running the check again. This adds stored data and one or two criteria.

Recommendation: (a). The case needs a check that fails on one try and works on the next, the model is inside the app, and the cost is one more upload of the chunks already done.

### Q1: Skip silence for local Parakeet too?

**Answer:** Yes. The same speech check runs before the local model and before an Endpoint. (user)

Locally it saves no money, but it saves time, and the model does not invent words over silence.

### Q2: How does the VAD model ship?

**Answer:** Bundle `ggml-silero-v5.1.2.bin` (less than 1 MB) inside the app. (user)

The other option was a download in the Models list. Bundling means the file is always there, with no download screen and no failure state for a missing file.

### Q3: What happens when the VAD can't run?

**Answer:** Myna sends the piece as it does today, and the meeting gets a note: "Silence wasn't skipped: <reason>". (user)

A cost saving must never lose speech. The note explains a higher bill.

### Q4: Can a meeting retried across the update send finished chunks again?

**Answer:** Yes, accept it. (user)

`endpoint.json` matches a chunk by its exact position. New piece boundaries make the old chunks miss, so a meeting that failed partway on the old build and is retried on the new one sends those chunks one more time.

### Q5: Does the meeting show how much audio went to the Endpoint?

**Answer:** Yes, show it. The AI log is not what the owner wants for this. (user)

The meeting's `stt` record gets a new field with the milliseconds sent (a new field is allowed by the compatibility rules). The UI shows it beside the model, the provider and the cost. Placement and wording: Q8.

### Q6: A setting to turn silence skipping off?

**Answer:** No setting. (user)

The fallback in Q3 covers a VAD that fails. A setting adds UI for an edge case.

### Q7: VAD settings to start from?

**Answer:** Threshold 0.4, minimum speech 250 ms, speech runs closer than 2 s joined into one piece, 300 ms padding each side. The builder can tune them against test recordings with typing and quiet speech. (user)

Hex uses threshold 0.4 so that quiet speech passes.

### Q13: In which order are speech ranges joined and padded?

**Answer:** Join first (gap under 2 s, measured between the ranges as the check returned them), then pad by 300 ms, then cut at the ends of the stretch. `design.md` step 3 listed the padding before the join and corrected itself in the next sentence; it now gives the one order. (enrich)

AC6 measures the gap between speech ranges, and Q7 says "speech runs closer than 2 s". Joining padded ranges would join gaps of up to 2.6 s.

### Q14: What does the speech check do with a stretch that has no samples?

**Answer:** Nothing: no call to the check, no piece and no reason for the note. `design.md` step 3 says so now. (enrich)

Today `runs` returns one empty run for an empty track (a meeting with no `them.wav`), and `cuts` turns it into one empty piece that the `QUIET` rule skips. Without the rule, the real check could return an error for zero samples, and a meeting with no Them track would get the note `Silence wasn't skipped` for no reason (AC10, AC18).

### Q15: Does the VAD run on the CPU or the GPU?

**Answer:** On the CPU, which is the default of `WhisperVadContextParams` in `whisper-rs` 0.16 (`use_gpu: false`). `design.md` step 2 says to keep the default. (enrich)

AC12 needs the same audio to give the same speech ranges on a Retry. The builder must not turn the GPU on to pass the time limit of Q10 without asking.

### Q17: What does the speech check run on, and when is a piece ready to go?

**Answer:** The check runs on one window (at most the chunk length, 4 minutes, plus 1 s of overlap). This is the "piece" of Q10's answer. A piece of speech goes to the transcriber when no later window can change it: it ends at least the join gap plus the overlap before the end of the window just checked, or its stretch has no more windows. Speech that runs on over many windows gives up its full chunks as soon as it is longer than the chunk length. The pieces are the same ones that checking the whole track first would give. AC25 now measures one window and has no limit to pass. (enrich)

`context.md` defines a piece as what the check finds, so the check cannot run "on a piece". The unit the check gets is the window. Speech across a window border must stay one piece (AC14), and a Retry must find the same chunks (AC12), so the order of the work may not change where a piece starts or ends. `spec.md` gained the group *The order of work* (AC38 to AC40), and `design.md` steps 3 and 4 were rewritten.

### Q18: Where does the minimum piece length of Q16 apply?

**Answer:** To every piece that the speech check found, for an Endpoint and for the Local model alike (Q1). The length is measured after the padding and after the cut at the ends of the stretch. It applies to a piece, not to the chunks of a long piece. It never drops audio of a window whose check failed (Q3). The constant is named in AC24, and the rule is AC35 to AC37. (enrich)

Q1 says the same check runs before both transcribers, so both get the same pieces. Q3 says a check that can't run must never lose speech, so a short stretch whose check failed is still transcribed. Speech of under 0.4 s at the very start or end of a track, or just after a possibly-muted stretch, gets less than 600 ms of padding and can fall under the minimum: the builder tunes the constant with this in view (Q16).

### Q19: What does the progress bar show, now that the number of chunks is not known at the start?

**Answer:** It moves by the audio dealt with, window by window, and never goes back. The out-of-scope line "the progress bar stays at 0% until the check of both tracks is done" is gone, because no such wait exists any more. AC42 holds the rule, and `design.md` step 4 gives the sum. (enrich)

Today the bar counts chunks out of a total that `write_up` knows before it starts. With Q10 the chunks appear as the windows are checked.

### Q20: What happens to uploaded chunks when the Local model fails later in the same write-up?

**Answer:** They are kept. The write-up waits for the uploads that run, writes `endpoint.json`, and then fails with the Local model's error, so a Retry does not send those chunks again (AC41). A chunk that an Endpoint fails on does not stop the other chunks, as today, and the failure text keeps its form `Transcription incomplete (<done> of <all>): <why>`. A quit or a crash during a write-up keeps no chunk, as today: this is in *Out of scope*. (enrich)

Today the Local model does its chunks before the first upload, so its error can lose nothing. With Q10 the work goes by position in the track, and an upload can come before a possibly-muted stretch that the Local model does. Without the rule, the guarantee of Q4 and Q11 (no second upload on a Retry with the same build and the same check result) would break.

### Q21: Do the two wiki pages still hold the not-filled marker?

**Answer:** On this branch, yes. On `main`, no: #467 filled all 18 feature pages. `design.md` step 6 now tells the builder to bring the branch up to `main` first, and gives the rule for both cases. (enrich)

`design.md` said that both pages hold the marker and that the entries go below it. After #467 that would put the entries in the wrong place.
