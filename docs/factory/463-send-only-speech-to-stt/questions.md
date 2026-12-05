## Open

### Q8: Where and how does the meeting show the minutes sent?

**Blocking:** no — wording and placement only, and a later change is one line of UI.

- (a) Add it to the existing line under the transcript: `Transcribed by <model> · <provider> · 34 of 120 min sent · <cost>`. Show it only when an Endpoint transcribed the meeting and its `stt` record has the new field.
- (b) A separate line or a tooltip.

Recommendation: (a). The line already names the Endpoint and the cost, so the minutes fit beside them. A meeting from before the change has no field and shows the line as today.

### Q9: What are the minutes sent counted against?

**Blocking:** no — it changes one number in a line of UI text; the stored field is the same for every option.

Myna sends the Me track and the Them track separately, and the provider bills both. So the minutes sent are the sum over both tracks, and they can be more than the meeting's length: a 2-hour meeting where both sides talk all the time sends 240 minutes.

- (a) Against the meeting's length, as the example of Q8 reads: `34 of 120 min sent`. The first number can be larger than the second.
- (b) Against the audio of both tracks, which is twice the meeting's length: `34 of 240 min sent`. The page computes it from the meeting's length.
- (c) No second number: `34 min sent`.

Recommendation: (b). It is the number the provider would bill with no silence skipped, so the line shows the saving and the first number is never the larger one. Both numbers are whole minutes, rounded, and an amount above zero and under one minute shows as `<1`.

### Q10: How long may the speech check take on a 2-hour track?

**Blocking:** no — it is a limit for one measurement (AC25); the builder reports the time it measured, and a slower result stops the build round instead of shipping.

The issue asks how long the VAD takes on a track of 2 hours. Nobody has measured it. The check runs before the first chunk is transcribed, and the progress bar stays at 0% while it runs.

- (a) Under 60 seconds for one track of 2 hours, in a release build on the builder's Mac.
- (b) Another limit.

Recommendation: (a). A 2-hour meeting has two tracks, so the write-up waits at most 2 minutes before the first chunk. If the builder measures more, it stops and reports the time instead of changing the design.

## Answered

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
