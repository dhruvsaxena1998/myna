---
status: accepted
---

# A dictation is transcribed in chunks while it records

With Transcribe while you talk on and Parakeet TDT v3 (GGUF) active, Myna cuts a dictation at pauses while it records and transcribes each chunk on the one speech thread, on the model pinned at the press, so the wait after the release no longer grows with the length of the dictation (job 518). Any failure, a chunk that fails, a chunk with speech in it that comes back empty or a speech check that fails, sends the dictation to today's path on the whole recording, because no word the mic heard may be lost (Q2, Q9).

## Considered options

- True streaming on a model that streams: Parakeet TDT v3 doesn't, so it waits for #267.
- Rerunning only a failed chunk: faster than the whole recording, but left to #543 with the fallback's deadline.
- A cut every few seconds: it splits words, so the cut waits for a pause of 0.6 s, up to 30 s after the chunk's first speech (Q6, Q7).

## Consequences

- While a chunks-path dictation lives, a model pick, a download, a delete and the unload timer load and free nothing in the dictation slot; the pick loads once the dictation ends (Q19).
- A meeting chunk on another model uses meeting notes' own slot while a dictation pins its model (A12).
- The trace's speech-to-text step says which path ran (`path`, `reason`) and the model's own time (`model_ms`), which Stats for nerds' speed reads.
