## Open

## Answered

### Q45: Where the switch lives: Listen or Understand?

**Answer:** (a) Move it to Understand: the last row of the Speech-to-text section, after Unload after, shown while voice typing is on. Recommendation taken. (user)

**Blocking:** yes — it moves what the user sees, so AC5, AC6 and the AC5 test change.

At the AC6 check, the owner asked whether the switch belongs on Understand instead of Listen. The issue says "the Voice typing page", the sidebar group that holds Listen, Understand and Write; the spec put it as the last row of Listen's Shortcuts. Understand's Speech-to-text section holds the model row and "Unload after", and the switch depends on the model: it is greyed out for every model but Parakeet TDT v3 GGUF.

- (a) Move it to Understand: the last row of the Speech-to-text section, after "Unload after", shown only while voice typing is on (as Words and Fixes are). AC5 and AC6 name Understand; the test writer rewrites the AC5 test, the owner signs it off, and build round 2 moves the row.
- (b) Keep it on Listen, as built.

Recommendation: (a). The switch sits next to the model it depends on, so "Not available for this model" reads beside the model that causes it. The move is one row and one test.

### Q44: The frozen tests of AC38 and AC61 are wrong

**Answer:** Wrong tests. Both check "the first still has chunks queued" 400 ms after the stop with 100 ms model runs, but chunks run during the hold (AC9), so every run has ended by then and the check fails before the criterion is reached. The test writer raises `run_hold` to 150 ms in both tests and clears the three clippy warnings in frozen test code (`chunks.rs:254`, `session.rs:4234`, `session.rs:4321`); then the tests are signed and frozen again, and build round 1 runs again. (user)

**Blocking:** yes — the build can't pass with a wrong frozen test.

Found by build round 1 (`build.md` Round 1). With `run_hold` at 150 ms in a scratch copy, every assert of both tests passed in 3 of 3 runs.

### Q43: The test table in the PR body

**Answer:** The PR body lists every criterion's test with its result after the build (passed, or still failing), not only the reason it was red before the build, so a reader doesn't take a passing test for a failing one. The table goes in a collapsible `<details>` block. Then, at the owner's request, this became the factory's rule for every PR (`stages/6-pr.md` step 2), shipped in this PR. (user)

**Blocking:** no — the PR body's form only.

The owner asked for this at the test sign-off: `tests.md` shows only why each test was red before the build.

### Q42: Keep the spec review's fixes?

**Answer:** (a) Keep them all. Recommendation taken. (user)

**Blocking:** yes — the spec review passed, and the owner confirms its fixes before the proof.

The spec review made 32 fixes, Q9 to Q40, each recorded as `(enrich)` under `

`. Q36 to Q40 carry the owner's answers to Q30 to Q35 into the pack. The rest settle gaps from the code and earlier answers.

- (a) Keep them all.
- (b) Overturn some: name them.

Recommendation: (a). Each one follows the code or an answer the owner gave.

## Answered

### Q41: Cut scope: the data for the pill?

**Answer:** Declined. "b": keep the data for the pill in this job, as Q2 decided. (user)

**Blocking:** yes — it changes scope: which criteria this job builds.

This is the spec review's third cycle with a gap, so it asks once whether part of the job can go to an issue of its own. The pack has 66 criteria. Its parts depend on each other, so it can't split into child jobs, but one part stands apart: the data for the pill, which the pill doesn't draw yet.

- (a) Cut it. AC44, AC45, AC46, AC47, AC48 and AC65 go, with the lines-event half of AC38, the `id` on `Listening` and the lines event in *What changes*, the exception in *Must never happen* 5, the lines in *Must never happen* 2, the IPC risk row, and design steps 5.3, 6.7 and the `Pill` payload paragraph of step 5. A new issue holds them, for #517 to build with the pill. No open question goes with them: none is open.
- (b) Keep it, as Q2 decided.

Recommendation: (b). You kept this data in slice 1 in Q2, and Q1's goal names it. Cycles 2 and 3 found answers not yet carried into the pack, not trouble in this part, and the cut saves 6 of 66 criteria.

### Q40: A crash in the reader fails the dictation loudly, as Q35 answered

**Answer:** *What changes*, *Must never happen* 1 and A19 now carry Q35: a crash in the reader, in the speech check or the cut, fails the dictation at the release with "Couldn’t add your words" and the crash's message, nothing pasted, no fallback and no new `reason`; in the shipped app the crash closes Myna (#544), named in *Out of scope*. AC66 checks it under each stop. Design steps 6.8 and 8.4 keep the crash's message and fail the dictation before the plan, and *One source* names where it is read. (enrich)

### Q35: A reader panic in the shipped app ends Myna, not only the reader

**Answer:** Neither option as asked. A crash in the reader fails the dictation loudly: the pill shows the error message, nothing is pasted, and there is no fallback and no `reader_failed` reason. A crash ending the whole app is a bug of its own, filed as #544. Today the shipped app still closes on that crash; once #544 is fixed, look at this answer again and change it if needed. (user)

**Blocking:** yes — Q34's answer was given on the reading that a panic ends only the reader's thread; it decides a stored `reason` value and what *Must never happen* 1 promises.

Q34 chose a fallback to today's path with `reason: "reader_failed"` when a panic in the reader ends its thread. But the release build sets `panic = "abort"` (`src-tauri/Cargo.toml:62`), so in the app users run, a panic anywhere ends Myna at once, and the dictation is lost as on a quit (Q4). A panic ends only the thread in `pnpm tauri dev` and in `cargo test`. `catch_unwind` can't catch it under `abort`. So the fallback Q34 asked for could run only in dev builds and tests, and its criterion would prove nothing about the shipped app.

- (a) Keep Q34: build the `reader_failed` fallback, with its criterion in AC35, and say in *Must never happen* 1 that in the shipped app a reader panic ends Myna and loses the dictation, as a quit does (Q4).
- (b) Drop `reader_failed`: a reader panic is a bug like a panic anywhere else in Myna, which ends the app in the shipped build. *Must never happen* 1 names it beside the quit, with no criterion, and no new `reason` value is stored.
- (c) Build the shipped app with `panic = "unwind"`, so Q34's fallback works there too. That changes every thread of the app, so it is a job of its own.

Recommendation: (b). The fallback could never run for a user, no other thread of Myna guards against its own panics, and it keeps a `reason` value out of the stored trace that no shipped build would write.

### Q39: The switch with no active model, as Q33 answered

**Answer:** *What changes* says the switch is greyed out with "Not available for this model" also with no active voice typing model, or when the model list fails to load. AC5 checks both cases. Design step 3's `can={!!sttPick?.live}` already gives it. (enrich)

### Q38: A silent last chunk is never transcribed, as Q32 answered

**Answer:** *What changes* and design step 8.4 skip a last chunk with no speech in it, whatever its length. AC24 adds a 3 s silent last chunk. (enrich)

### Q37: No lines event after a failure, as Q31 answered

**Answer:** *What changes* and design step 6.7: once `off` is set, the reader sends no lines event for that dictation. AC65 checks it after a failed chunk, an empty chunk with speech in it, and a failed speech check. (enrich)

### Q36: A pinned model that can't load fails loudly, as Q30 answered

**Answer:** *What changes* and *Must never happen* 1 and 3 name the pinned model deleted before it loaded, or after a failed run freed it, as a state that fails loudly with the load error. AC64 checks the delete before the load; AC41 already checks the load failing after a failed run. AC40's delete is now the one after the model has loaded, so the two don't read as each other. Design steps 8.5.2 and 8.5.5 fail the dictation with the load error, as today's release does (`src-tauri/src/session.rs:522`). (enrich)

### Q34: The reader thread ends partway [superseded by Q35]

**Answer:** (a) Fall back to today's path on the whole clip, with a new `reason: "reader_failed"`. Recommendation taken. (user)

**Blocking:** yes — it decides what happens to a dictation's words, and adds or reuses a stored `reason` value.

A panic in the reader (in the speech check or the cut) ends its thread and poisons `Live.cut`. The pack doesn't say what the dictation does at the release. *Summary* says any failure sends the dictation to today's path, but no `reason` names this one.

- (a) Fall back to today's path on the whole clip, with a new `reason: "reader_failed"`, and add the state to *Must never happen* 1 and AC35.
- (b) As (a), with `reason: "check_failed"`.
- (c) Fail the dictation loudly.

Recommendation: (a). It keeps the words, and the trace says what really failed.

### Q33: The switch with no active voice typing model

**Answer:** (a) As the design: disabled, with "Not available for this model". Recommendation taken. (user)

**Blocking:** no — a small UI detail in a rare state, and a later change is one condition.

The design shows the switch disabled with "Not available for this model" when no voice typing model is active, or when the model list fails to load. No criterion covers it.

- (a) As the design: disabled, with "Not available for this model".
- (b) Hide the row until a voice typing model is active.

Recommendation: (a). The row stays where the user expects it, and the text is true for no model too.

### Q32: A last chunk of 2 s or more with no speech in it

**Answer:** (a) Skip a last chunk with no speech in it, whatever its length. Recommendation taken. (user)

**Blocking:** yes — it changes what is pasted: a model can hear a word in room noise.

*What changes* skips a last chunk under 2 s with no speech. After a cut 0.3 s into a pause, a user who waits 2 s or more before letting go has a last chunk of silence plus the tail, and it goes to the model. Today's code never sends a clip with no speech in it, because "a model hears a word in a short clip of room noise" (`src-tauri/src/session.rs:562`). AC24 tests only 1.5 s.

- (a) Skip a last chunk with no speech in it, whatever its length.
- (b) Keep the pack: transcribe a silent last chunk of 2 s or more, so a quiet word the speech check missed still reaches the model.

Recommendation: (a). It keeps today's guard against made-up words; words the speech check missed are not words it heard.

### Q31: Lines events after a failure while the dictation still records

**Answer:** (a) Send no more lines events for that dictation once `off` is set. Recommendation taken. (user)

**Blocking:** no — the pill draws nothing in this slice, so the user sees no difference, and the change is one condition in the reader.

Once a chunk fails, a chunk comes back empty, or the speech check fails, `off` is set and no more chunks are cut, but the reader keeps reading until the stop. The pack doesn't say what the lines event does then: `more` would stay true with no chunk coming, and the texts sent so far won't be pasted (the fallback pastes the whole clip's text).

- (a) Send no more lines events for that dictation once `off` is set.
- (b) Send one last lines event with the texts so far and `more: false`, then none.
- (c) Keep sending as now.

Recommendation: (a). The texts are no longer what will be pasted, and #517 can decide what the pill shows in that state.

### Q30: The pinned model deleted before it could load, or after a failed run freed it

**Answer:** (a) Fail loudly: "Couldn’t add your words" with the load error, nothing pasted. Recommendation taken. (user)

**Blocking:** yes — it decides whether a dictation's words are lost in a state this change creates, and *Must never happen* 1 and 3 pull opposite ways.

A chunks-path dictation pins its model. When the user deletes that model while it isn't loaded (the press's load waits behind an earlier dictation or a meeting chunk), or after a failed chunk run freed it, the model can't load: `model_delete` removes the files before it calls `deleted` (`src-tauri/src/lib.rs:252` to `:255`). The fallback can't load it either, so the dictation pastes nothing. Today's path would paste it with the model that takes over, because today's release reads the active model.

- (a) Fail loudly: "Couldn’t add your words" with the load error, nothing pasted, as AC41 does for a load that fails. Add this state to *Must never happen* 1 as one that fails loudly, with a criterion.
- (b) Fall back to the model that takes over, for the fallback only. *Must never happen* 3 then allows a dictation on two models in this one state.
- (c) Refuse to delete a model while a dictation pins it, with a message in Settings.

Recommendation: (a). It needs a delete during a dictation of a model that isn't loaded, which is rare, and it fails loudly rather than mixing models.

### Q29: Words: the chunk's definition, the two slots and the pill strings

**Answer:** *Summary*, *What changes* and the *Dictation chunk* definition say "while the dictation records" (the key held, or a locked or menu dictation running), as AC10 already does, and the definition names the hard cut 30 s after the first speech. The glossary defines *Dictation slot* and *Meeting notes' own slot*. The pill strings use the curly apostrophe the code and `04-dictation.md` use: "Didn’t hear anything", "Couldn’t add your words". (enrich)

### Q28: Two dictations never share an id

**Answer:** A dictation's `started`, which is its id, is at least one more than the previous dictation's, so a discard followed at once by a press can't give two dictations the same id. AC44 checks it. (enrich)

### Q27: The speech thread gone, or the mic slow to stop, on the chunks path

**Answer:** *Must never happen* 1 says both fail loudly as today. AC63 checks them on the chunks path, whose release job changes. (enrich)

### Q26: A second press on another model, and the switch changed during a dictation

**Answer:** By A8, the path and the model are decided at each press. AC61 checks a second dictation on another model while the first still pins its own: each runs on its own model, and the second's load waits for the first's release job. AC62 checks that turning the switch off, or picking another model, during a chunks-path dictation leaves it on the chunks path. (enrich)

### Q25: Links in *Must never happen*

**Answer:** Each *Must never happen* item links to the questions and the issue behind it, as `formats/spec.md` asks. (enrich)

### Q24: An ADR for chunks while recording

**Answer:** `context.md` *New ADR* names the decision: chunks cut while the dictation records, run on the one speech thread with the model pinned per dictation, and today's path as the fallback. It changes several features (dictation, model downloads and deletes, the unload timer, meeting notes' slot), the trace keys are stored for good and #543, #517, #516 and #515 build on it, and Q2, Q3 and Q6 weighed the alternatives. (enrich)

### Q23: The switch's description when it applies

**Answer:** AC5 checks the description "Transcribes while you talk." (Q8) when the active model is live. (enrich)

### Q22: The read sizes of AC13

**Answer:** AC13 names its reads: in 0.1 s reads the cut is made at 3.6 s, before the pause ends; in 0.5 s reads it is made at 4.0 s. Both cut at 3.3 s. (enrich)

### Q21: A measurable wait in AC59, for long dictations too

**Answer:** AC59 checks a dictation of about 60 s and one of about 3 minutes (the length of trace 163 in *Problem*): in each, `load_ms` plus the speech-to-text step's `ms` is at most 1.0 s, so the wait after the tail doesn't grow with the length, as Q1 asks. 1.0 s is Q3's estimate of the wait after the release (0.35 to 0.95 s, the tail included). (enrich)

### Q20: Risk rows

**Answer:** *Risk* adds the audio lifecycle work in `dictation.rs` (the `stream` and `mic` locks, and `new_audio` reading the mic thread's channel) to the Concurrency row, and `src/lib/models.ts` to the Shared frontend state row. The tier stays high. (enrich)

### Q19: The pin holds against a queued preload, and the release reads the pinned id

**Answer:** The job `preload` queues checks the pins when it runs, not only when it is queued, so a preload queued before the press can't load or free the dictation slot during the dictation. The chunks-path release never reads the active model: it uses the pinned id, so a pinned model deleted during the dictation, with no other model to take over, doesn't fail it. AC40 checks both. (enrich)

### Q18: The wait start when the model is loaded and idle

**Answer:** The wait start is the end of the tail whenever the pinned model is loaded then, running a chunk or not, else the moment its load ends. So a warm model gives `load_ms` 0, as today's path does (`src-tauri/src/session.rs:568`), and Stats for nerds, which counts `load_ms >= 1` as a cold start (`src/lib/stats.ts:39`), doesn't count every chunks-path dictation as cold. AC30 checks it. (enrich)

### Q17: `live` stays out of a saved custom model

**Answer:** The JSON saved for a model added under Advanced leaves `live` out, since such a model is never live (AC3). So `a_custom_model_is_saved_with_the_fields_an_older_myna_knows` (`src-tauri/src/models.rs:1118`, job 490) passes unchanged, and the model list still sends `live` to the app. AC56 and A14 say so. (enrich)

### Q16: The lock order

**Answer:** *Locks* in `design.md` lists every nesting, today's (`transcriber` before `db` and the speech check's lock, `db` before `deleted`, `recording` through the press) and the new ones (`Live.cut` before the speech check and `runs`, `transcriber` before `runs`, `recording` before `pins` and the recording's own locks), in one order with no cycle, so AC58 can be checked against it. (enrich)

### Q15: The cut never goes past 30 s after the first speech

**Answer:** Rules 1 and 3 of the cut give a cut only at or before `first + HARD`, and leave a later pause to rule 4. The 0.5 s reads don't line up with the first speech, so without this a pause seen after 30 s could end a chunk up to 0.3 s past it, against AC15. (enrich)

### Q14: Assumptions the design relies on

**Answer:** *Assumptions* adds A15 (the speech check is safe to call from several threads, `vad.rs:19`), A16 (a message on the mic's channel before `finish` is the mic's error, `dictation.rs:28` to `:54`), A17 (the speech thread runs jobs in order, `session.rs:186` to `:190`), and A18, a probe: a loaded Parakeet TDT v3 GGUF model keeps working after its files are deleted. (enrich)

### Q13: The id is the one change with the switch off

**Answer:** *What changes* and *Must never happen* 5 say that with the switch off, or with another model, the only change is the dictation's id on `Listening`, which the pill doesn't draw (AC44). (enrich)

### Q12: A fallback stops the chunk work, and the pin lasts until the end

**Answer:** A fallback doesn't end the token. It stops the chunk work at once (no more cuts, queued chunks do nothing), and the token and its pin last until the dictation ends, so the whole-clip run still uses the pinned model. *What changes* and the glossary's *Token* say so, as the design already does. (enrich)

### Q11: One source for the fallback and the model

**Answer:** `design.md` *One source* names the single point where each takes effect, and the order of the writes: the release job's read of the chunk results decides the fallback, and `Live.model`, written once at the press, is the dictation's model. (enrich)

### Q10: A chunk that fails while still queued at the release

**Answer:** The release job reads the chunk results again when it runs, after every chunk job queued before the stop, so a chunk that fails or comes back empty after the plan was made still sends the dictation to today's path. AC31 and AC35 add the case. (enrich)

### Q9: A chunk with speech that comes back empty

**Answer:** Any chunk with speech in it that comes back empty sends the dictation to today's path, with `reason: "empty"`, not only when every chunk is empty. This is the slice the owner chose in Q2 ("any chunk that fails, comes back empty with speech heard, or a failed speech check sends the dictation to today's path"), and slice 2 (#543) brings the rerun of only the empty chunks. Every chunk but the last holds speech (AC15), so an empty one is speech the model dropped. AC32 and AC35 cover it; AC26 tests the join alone, and AC45 uses texts with none empty. (enrich)

### Q8: The switch's help text, while the pill shows no words yet

**Answer:** Keep it simple, in the words of the switch's name: the description is "Transcribes while you talk." It makes no promise about the pill, so #517 needn't change it. (user)

**Blocking:** no — wording only, and a later change is one string.

The issue's help text is "Shows your words in the pill as you talk, and adds them faster when you let go." This slice sends the words to the pill but doesn't draw them; #517 does. Until #517 ships, the first half isn't true.

- (a) "Adds your words faster when you let go." #517 changes it to the issue's text when the pill draws the words.
- (b) The issue's text now.

Recommendation: (a). The help text says what the switch does in this build.

### Q7: Do the 20 s and 30 s limits count from a chunk's start or from its first speech?

**Answer:** (a) The 20 s and the 30 s count from the chunk's first speech. Recommendation taken. (user)

**Blocking:** no — it changes only where a cut falls after a long silence, and the change is one line in the cut.

A stretch with no speech joins the next chunk, so a chunk can start with a long silence. Say you hold the key, think for 25 s, then talk for 12 s with no pause:

- (a) The limits count from the chunk's first speech. The chunk is the 25 s of silence plus the 12 s of speech, and it ends at the first pause after the speech. A chunk over 30 s still reaches the model in pieces of at most 30 s, because the loaded model sits behind today's cut (`runtime.rs:148`).
- (b) The limits count from the chunk's start. The chunk is past 20 s when the speech starts, so it looks for the first pause up to 30 s, and cuts hard inside the speech at 30 s, 5 s after the speech began.

Recommendation: (a). With (b), a silence before you talk leads to the cut inside speech that Q6 asked to avoid.

### Q5: Today's path already cuts long audio at 30 s

**Answer:** (c) Rewrite #519 as the Q6 change to today's cut: past 30 s with no pause, look on for the first pause, up to 40 s. The spec calls the fallback "today's path: the cut at pauses of at most 30 s" and drops the issue's claim that it loses sentences. (user)

Since #490 (2026-12-08), Myna cuts audio over 30 s at pauses into pieces of at most 30 s before Parakeet GGUF reads it (`runtime::with_cut`). The measurement's "one go" fed the whole 5:40 to the model in one call. That isn't what the app does, so "today's path drops a sentence" may not be true for the app. #519 ("cut long dictations at pauses at release") may already be done.

- (a) Keep the design. The spec calls the fallback "today's path (cut at 30 s pauses)", not "one go", and drops the claim that it loses sentences. The real-model test measures both paths as the app runs them. I comment on #519 that #490 may already cover it.
- (b) Keep the issue's wording.

Recommendation: (a). The pack must describe the code as it is. The real-model test settles the accuracy question with numbers.

**Probe, 2026-12-13** ([research/todays-cut-on-the-long-recording.md](research/todays-cut-on-the-long-recording.md)): on the 5:40 recording, the app's path (14 pieces cut at pauses, 15.8 to 29.1 s) keeps the 2:00 sentence and waits 5.4 s; one call drops it and waits 6.1 s. So today's path loses no sentence here, and the gain of this job is the wait. The options after the probe:

- (a) The spec calls the fallback "today's path: the cut at pauses of at most 30 s", and says it keeps the sentence on this recording. The issue's "one go drops a sentence" goes from the spec. I close #519 as done by #490, with a comment that links the probe.
- (b) As (a), but #519 stays open.

Recommendation: (a). #519 asks for exactly what #490 built, and the probe shows it working on the recording #519 was filed for.

After Q6 (the owner asked to never cut mid-word), a third option:

- (c) Rewrite #519 as the change to today's cut that Q6 settles: never cut inside speech at 30 s, look on for the next pause. The spec still calls the fallback "today's path: the cut at pauses of at most 30 s".

Recommendation now: (c), when Q6 is (a). #519's old premise is gone, and its number already sits in the plan for long dictations with the switch off.

### Q6: Never cut in the middle of speech

**Answer:** (a) At the cap with no pause, look on for the first pause, up to a hard limit, and cut hard only there. Chunks: past 20 s, up to 30 s, in slice 1. Today's cut: past 30 s, up to 40 s, in #519. Recommendation taken. (user)

The owner asked: cut only at a pause, never mid-word, even past the cap. Both cuts already look for a pause first. A pause is any gap of 140 ms or more between the speech check's ranges (`vad.rs:16`). A cut lands inside speech only when there is no such gap at all:

- Today's cut (#490, `runtime::pieces`): the longest pause 15 to 30 s into the piece, else 5 to 30 s, else a hard cut at 30 s. On the 5:40 recording, all 13 cuts fell in pauses, and the longest piece was 29.1 s.
- This job's chunk cut (the issue): the first 0.6 s pause after 2 s, else at 20 s the longest pause in the last 10 s, else a hard cut at 20 s.

So a hard cut needs 25 s (today) or 10 s (chunks) with no 140 ms gap. People breathe, so this happens with steady noise the speech check hears as speech (TV, music, a café), not with someone talking fast.

Not unlimited: #490's research (`research/long-clip-drops.md`) saw GGUF Parakeet drop 29 words from a 48 s clip in one call. The longer the piece, the higher the risk.

- (a) At the cap with no pause, look on for the first pause, up to a hard limit, and cut hard only there. Chunks: past 20 s, up to 30 s. Today's cut: past 30 s, up to 40 s. The chunk rule goes in slice 1. Today's cut changes in #519 (Q5 (c)).
- (b) Keep the caps as they are: a hard cut is rare, and only in steady noise.

Recommendation: (a). It costs no model time (the same audio is read either way, and the pauses are already found). The only cost: in a long run with no pause, a chunk's text reaches the pill up to 10 s later, and a last chunk of up to 30 s takes about 0.45 s at release, not 0.3 s.

### Q1: The goal, in my words

**Answer:** Corrected by the owner: with Parakeet TDT v3 GGUF active and the new switch on (on by default), a dictation of any length pastes about as soon after the release as a short one, and it never loses words it heard. While the key is held, Myna sends out the text of each finished chunk as data, so the pill rework (#517) can show it; drawing it in the pill is not this job. (user)


- **Goal:** with Parakeet TDT v3 GGUF active and a new switch on (on by default), a dictation of any length pastes about as soon after the release as a short one, and it never loses words it heard. The pill shows the finished text while the key is held.
- **Problem:** today Myna transcribes only after the release, so the wait grows with the length of the recording: about 3 s after a 3-minute dictation. Until the end, the pill shows only Listening, so the user can't see if Myna hears them.
- **Not asked:** meetings (#515), true streaming (#267), the switch on other models (#516), live text in the app, LLM cleanup during the hold, and long dictations with the switch off (#519).
- **Unsure:** "wait about the same for any length" now includes the release tail (#541, merged today): see Q3.

### Q2: Slice into tickets?

**Answer:** (b) Two slices. Slice 1 (this job) and slice 2 as proposed; slice 3, the lines in the pill, moves into #517. Slice 1 keeps the logic slice 3 needs: the dictation id on `Listening` and the lines event (id, the last three chunk texts, `more`), sent but not drawn. (user) The owner asked why the issue has 40+ stories: most are edge cases of one small change (Esc, a second press, a model change, a cold model, a meeting, each way of starting); the owner sees the change as risky but small to medium.


Every size signal is true. The issue has 40+ stories, so far more than 10 criteria. It changes several features: dictation, the pill, Voice settings, the trace and Stats for nerds. The pill lines need #517, which is still open. The cut and fallback are high risk, and the stats are low risk.

1. **Chunks while you hold the key.** The switch and its model check, the model pinned at the press, one token per dictation, the cut during the hold, the last chunk at release and the joined text. Any chunk that fails, comes back empty with speech heard, or a failed speech check sends the dictation to today's path on the whole recording. Myna waits for queued chunks with no deadline. The trace gets `path`, `reason` and `model_ms`, and Stats for nerds reads `model_ms`. High risk. Blocked by nothing.
2. **A faster fallback, and the real-model test.** The 1.5 s deadline, the fallback at the front of the speech queue, and a rerun of only the chunks with no text, so chunks with text keep it. Also the `#[ignore]` real-model test with the 5:40 fixture. High risk. Blocked by 1.
3. **Lines in the pill.** The lines event, the dictation id on `Listening`, and the card with three lines and the dots. Medium risk. Blocked by 1 and #517.

- (a) These three slices; this job builds slice 1.
- (b) A change to them (merge, split, reorder).
- (c) One job after all.

Recommendation: (a). Slice 1 ships on its own: faster pastes, and today's path catches every failure, so no words are lost. Slice 2 makes the fallback cheaper, and slice 3 waits for the pill rework.

### Q3: The release tail now exists

**Answer:** (a) Keep the tail with the switch on. The tail's audio is part of the last chunk, queued when the tail ends; a press during the tail works as today; `load_ms` and the deadline count from the end of the tail. Recommendation taken. (user)


The issue says "No release tail, that is #483". #483 merged today (#541): after the release, the mic records 250 ms more, up to 650 ms while it still hears speech. A press during the tail ends it, and the old dictation still pastes its own words first.

- (a) Keep the tail with the switch on. The tail's audio is part of the last chunk, which is queued when the tail ends. The wait after release is the tail plus the last chunk, so about 0.35 to 0.95 s on Parakeet. A press during the tail works as today: the old dictation queues its last chunk and pastes first. The trace's `load_ms` and the deadline count from the end of the tail.
- (b) No tail with the switch on: the last chunk is queued at the key-up.

Recommendation: (a). The tail exists to catch the last word, and chunks don't change that risk. Its wait is one every dictation already has.

### Q4: Quit during a chunked dictation

**Answer:** (a) As a quit today: the dictation is lost, nothing pastes, no trace is saved. Recommendation taken. (user)


A quit while the key is held, or while chunks are queued after the release.

- (a) As a quit today: the dictation is lost, nothing pastes, and no trace is saved. Chunk texts live only in memory.
- (b) Save the chunk texts so far to history on quit.

Recommendation: (a). Nothing new is stored, so nothing can be left half-written.
