## Cycle 4 (focused, then full)

### Goal, in my words

- **Goal:** with the new switch on (on by default) and Parakeet TDT v3 GGUF active at the press, a held, locked or menu dictation is cut into chunks at pauses while it records, and each chunk is transcribed then on the model pinned at the press. So at the release only the last chunk is left, and the wait to the paste no longer grows with the length. No word it heard is lost: a failed chunk, an empty chunk with speech in it, or a failed speech check sends the dictation to today's path on the whole recording. A mic, load or reader crash fails loudly, as today's failures do. The chunk texts go to the pill as data, not drawn yet.
- **Problem:** Myna transcribes only after the release, so anyone who dictates for more than a few seconds on the default model waits longer the longer they talk: 2.8 s after a 3-minute dictation, 5.4 s of model time after 5:40.
- **Not asked:** drawing the lines (#517), the 1.5 s deadline, the faster fallback and the real-model test (#543), today's cut past 30 s (#519), meetings (#515), other models (#516), true streaming (#267), saving chunk texts on a quit, keeping Myna open after a crash in the shipped app (#544).
- **Unsure:** none.

Difference from Q1: none. Q1 says "while the key is held"; the pack also sends lines for locked and menu dictations, which Q29 settled.

### Gaps

No gaps.

The focused check covered the one change since cycle 3: Q41 was answered "Declined", which changes nothing in the pack. The full check then found no gap.

### Notes for the builder

- In step 8.4, join the reader's thread after setting `closed`, every time and not only when `Live.cut` is poisoned, before reading `Runs.crashed`. Then a crash anywhere in the reader is read before the plan. AC66 passes either way.
- The reader takes `rec.new_audio()` under the `recording` lock (step 6.1). A panic in the resampler there poisons `recording` in dev builds and tests. Keep the resampling cheap and free of panics: no indexing that can go out of bounds and no `unwrap` on the format.

## Cycle 3 (focused)

### Gaps

- Q35's answer was recorded but not carried into the pack: no *What changes* line, *Must never happen* 1 state, criterion or design step for a reader crash that fails the dictation loudly with no fallback, *Out of scope* didn't name #544, and A19 still said Q35 asks. fixed in Q40
- Cycle 3 found a gap, and no `Split into` or `Cut scope` entry exists (Q2 is the interview's slicing): the data for the pill is the one part that stands apart. asked in Q41

### Notes for the builder

- For AC66, run the reader's body under `catch_unwind` with `AssertUnwindSafe`, and keep its `JoinHandle` in `Live` so step 8.4 can wait for it on a poisoned `Live.cut`. Take the message from a `&str` or `String` payload; any other payload can give a fixed text.
- A panic in the fake speech check never touches the real `VAD` lock, so AC66 leaves no poisoned global behind for later tests. Keep the fake's panic out of any lock but `Live.cut`.

## Cycle 2 (focused)

### Gaps

- Q30's answer was recorded but not carried into the pack: no *Must never happen* state, criterion or design step for a pinned model that can't load because it was deleted before it loaded, and AC40's delete read as that case too. fixed in Q36
- Q31's answer was not carried into the pack: the reader still sent lines events once `off` was set, with no criterion. fixed in Q37
- Q32's answer was not carried into the pack: *What changes*, AC24 and step 8.4 still skipped only a silent last chunk under 2 s. fixed in Q38
- Q33's answer was not carried into the pack: no criterion for the switch with no active model or a failed model list. fixed in Q39
- Q34's answer rests on a panic ending only the reader's thread, but the release profile sets `panic = "abort"` (`src-tauri/Cargo.toml:62`), so the `reader_failed` fallback can never run in the shipped app. Not applied until the owner decides. asked in Q35
- Assumptions: the effect of `panic = "abort"` on a reader panic was not listed. fixed as A19 (settled), recorded in Q35

### Notes for the builder

- AC64 needs the fake model's load to fail once its model is marked deleted; the press's load job must wait behind a held job so the delete lands before the load.
- For AC65, check `off` in step 6.7 under the `recording` lock right before `world.lines`, so a failure that lands between working out the lines and sending them still sends nothing.

## Cycle 1 (full)

### Goal, in my words

- **Goal:** with the new switch on (on by default) and Parakeet TDT v3 GGUF active, the wait between letting go and the paste no longer grows with the length of the dictation, because most of the speech is already text when the key goes up. No dictation loses words it heard: any failure falls back to today's whole-recording transcription. While the dictation records, the finished chunk texts go to the pill as data, not drawn yet.
- **Problem:** Myna transcribes only after the release, so everyone who dictates for more than a few seconds on the default model waits longer the longer they talk: 2.8 s after a 3-minute dictation, 5.4 s of model time after 5:40.
- **Not asked:** drawing the lines in the pill (#517), the 1.5 s deadline, the faster fallback and the real-model test (#543), today's cut past 30 s (#519), meetings (#515), other models (#516), true streaming (#267), saving chunk texts on a quit.
- **Unsure:** whether "a fallback ends the token" means the model is unpinned and lines stop at a failure during the hold, or only that no more chunks run; whether "while the key is held" includes locked and menu dictations.

Difference from Q1: Q1 says a dictation "of any length" pastes about as soon after the release as a short one. The pack checked this on one dictation of about 60 s (AC59), not on the 3-minute and 5:40 cases its own *Problem* names.

### Gaps

- Goal compared with Q1: "any length" was checked only on one ~60 s dictation (AC59), not a several-minute one. fixed in Q21 [states]
- Testable, AC59: "within about 1 s of letting go" had no number or start point. fixed in Q21 [format]
- Testable, AC13: the read sizes weren't named, and with 0.5 s reads no read ends at 3.6 s. fixed in Q22 [format]
- Testable, AC5: the enabled switch's description "Transcribes while you talk." (Q8) had no criterion. fixed in Q23 [format] [states]
- ADR: `## New ADR` said `None.` for a decision that passes the three tests (chunks while recording, the pinned model, today's path as the fallback). fixed in Q24 [format]
- Format, *Must never happen*: the items named their questions as plain text, not links. fixed in Q25 [format]
- Promises, *Must never happen* 1 against AC26: one empty chunk with speech among chunks with text was skipped and its words lost; Q2's slice falls back on any such chunk. fixed in Q9 [break]
- A chunk that fails while still queued at the release: the plan was made before it ran, so its `Done(Err)` landed in a `Chunks` plan. fixed in Q10 [break]
- One source: no note named the single point for the fallback state and for the dictation's model, or the order of the writes. fixed in Q11 [break]
- Promises, the token: "a fallback ends the token" against the design, which only sets `off` and unpins at the end; two readings. fixed in Q12 [break] [states]
- Promises, *Must never happen* 5 and *What changes* against AC44: the id on `Listening` changes with the switch off too. fixed in Q13 [break]
- Assumptions: the speech check called from several threads, the mic channel's message, the speech thread's order, and a loaded model whose files are deleted were not listed. fixed in Q14 [break]
- Design, step 2 against AC15: rules 1 and 3 could cut up to 0.3 s past 30 s after the first speech with reads that don't line up. fixed in Q15 [code]
- Consistent, *Locks* against the code and AC58: the list said every lock is taken alone, but today's code and the design nest `transcriber`, `db`, `VAD`, `recording`, `Live.cut` and `runs`. fixed in Q16 [code]
- Compatible, `Model.live` against `a_custom_model_is_saved_with_the_fields_an_older_myna_knows`: the pack didn't say whether `live` stays out of the saved JSON. fixed in Q17 [code]
- Consistent, the wait start with the model loaded and idle: `load_ms` would be 1 ms or more, and Stats for nerds counts that as a cold start; two readings of the wait start. fixed in Q18 [code]
- Design, step 4 against AC40: a `preload` queued before the press could load the new pick over the pinned model. fixed in Q19 [code]
- Design, step 8 against AC40: the release kept `s.active_stt()?`, which fails a dictation whose pinned model was deleted when no other takes over. fixed in Q19 [code] [break]
- Risk: the Concurrency row left out the audio lifecycle work in `dictation.rs`, and Shared frontend state left out `src/lib/models.ts`. fixed in Q20 [code]
- Complete, a second press on another model while the first still pins its model: no criterion. fixed in Q26 [states]
- Complete, the switch turned off or the model changed during a chunks-path dictation: no criterion. fixed in Q26 [states]
- Complete, the speech thread gone and the mic slow to stop on the chunks path: named as failing loudly, with no criterion. fixed in Q27 [states]
- Complete, two dictations started in the same millisecond could share an id. fixed in Q28 [states]
- Words: "while the key is held" left out locked and menu dictations, and the chunk's definition left out the 30 s hard cut. fixed in Q29 [states]
- Words: "dictation slot" and "meeting notes' own slot" were not defined. fixed in Q29 [states]
- Words: the pill strings used a straight apostrophe where the code uses ’. fixed in Q29 [states]
- The pinned model deleted before it loads, or after a failed run freed it: the dictation can't load it, and *Must never happen* 1 and 3 pull opposite ways. asked in Q30 [break]
- Lines events after a failure while the dictation still records: not decided. asked in Q31 [break] [states]
- A silent last chunk of 2 s or more goes to the model, which today's code never does. asked in Q32 [code]
- Complete, the switch with no active voice typing model: shown disabled with no criterion or decision. asked in Q33 [states]
- Complete, the reader thread ends partway (a panic poisons `Live.cut`): no criterion and no `reason`. asked in Q34 [states]

### Notes for the builder

- `start` holds `recording` from its first line, so the pin nests `pins` under `recording`, as *Locks* now allows. Pushing the pin after `drop(rec)` is simpler still.
- `Model.live` is filled by `list` from `runtime::live`; keep it out of what `add` saves, so a stale saved value never decides the path.
- Most of today's session tests compare `listening(hold)` with `assert_eq!` (`session.rs:1249`, used at 1282, 1337, 1344, 1357, 2279, 2554 and 3013). Step 9's "gain `id: _`" fits only the `matches!` ones, at 1418, 1917, 1935 and 2644.
- Have `Recording::new_audio` check `done.try_recv()` before `Samples` returns empty for a format it doesn't know yet, so a mic that never opened reports its error to the reader.
