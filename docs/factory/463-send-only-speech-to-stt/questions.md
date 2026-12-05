## Open

### Q8: Where and how does the meeting show the minutes sent?

**Blocking:** no — wording and placement only, and a later change is one line of UI.

- (a) Add it to the existing line under the transcript: `Transcribed by <model> · <provider> · 34 of 120 min sent · <cost>`. Show it only when an Endpoint transcribed the meeting and its `stt` record has the new field.
- (b) A separate line or a tooltip.

Recommendation: (a). The line already names the Endpoint and the cost, so the minutes fit beside them. A meeting from before the change has no field and shows the line as today.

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
