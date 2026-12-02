# Hex vs Myna: accuracy and post-processing

Read-only survey of `/tmp/hex-research/hex` (Rust, current) and `/tmp/hex-research/Hex-legacy` (Swift, archived), 2026-11-06. Paths below are relative to those roots unless they start with `src-tauri/`, which is Myna. Nothing was built or run. Where a claim is my reading rather than something the code or docs state, it is marked *inferred*.

## How Hex does it

### 1. The model and the decoder

- Default model is Parakeet Unified English (RNN-T) on Hex's `transcribe.cpp` fork, 0.4.1 pinned to a git rev (`Cargo.lock:6327-6329`). Hex quotes 5.91% WER on its 8-set benchmark and ~188x realtime on Metal (`docs/plans/transcription-quality.md:212`).
- Decoding is plain greedy. `RunOptions` is built with `..Default::default()` and only `timestamps` and `language` set (`src/parakeet.rs:1196-1227`; Linux/Windows `src/transcription/local_transcriber.rs:358-366`). No beam size, temperature, or sampling knobs anywhere in `src/` (grep for `beam`/`temperature` finds only docs about a UI animation). Accuracy does not come from decoder tuning.
- On macOS the dictation streams through the RNN-T while the key is held and falls back to a whole-clip run if the stream fails or is late (`src/parakeet.rs:1139` `with_stream`; `docs/features/dictation.md:278-280`).
- Language: the user picks one in Settings; "Auto" is allowed only when the model advertises language detection (`src/transcription/gguf_session.rs:71-78`), and a model that does not list the chosen language is refused at load (`src/parakeet.rs:1213-1225`). Per-language model recommendations are curated from FLEURS measurements, e.g. Greek routed off Parakeet v3 (35% WER) to Cohere/Whisper (`docs/plans/language-recommendations.md:394-402`). 40 languages listed (`src/transcription/languages.rs:5-47`).

### 2. Audio hygiene before the model (a large share of "accuracy")

- **Pre-roll:** 450 ms of audio from before the key press is kept (`src/dictation.rs:40`), unless Hex mutes other audio on press (`:43-52`).
- **Release tail:** 200 ms after release, growing to 600 ms while the mic is still loud, cut after 8 quiet frames (`src/dictation.rs:56-64`, `:253-262`).
- **Minimum length:** clips are zero-padded to 1.5 s for Parakeet (`src/dictation.rs:79`, `pad_for_parakeet` `:512-518`). The legacy Swift app did the same (`Hex/Clients/ParakeetClipPreparer.swift:37`).
- **Trailing silence:** 400 ms of silence is appended before finalizing so Unified English emits the closing full stop or question mark (`docs/features/dictation.md:1064-1068`, issue 657).

### 3. Hallucination and silence suppression

- **Level gate:** if the loudest 30 ms window (DC removed) is under -50 dBFS the capture is discarded with no inference, no paste, no history (`src/dictation.rs:83-87`, `:440-451`). Rationale in the comment: models write "thank you" on silence (issue 108).
- **Silero VAD gate:** louder captures with no detected speech of at least 160 ms are also discarded; speech threshold 0.4 instead of Silero's 0.5 so a -43 dBFS whisper passes (`src/transcription/speech_detector.rs:18-26`; call site `src/dictation.rs:455-477`). The 1.2 MB VAD model downloads in the background; while absent, captures above the level gate go to the model as before (`docs/features/dictation.md:1149-1168`).
- **Per-chunk VAD on long clips:** each chunk of a clip longer than the model window is skipped if it holds no speech, because Cohere invented long repeating text for a silent chunk (`src/transcription/gguf_session.rs:381-387`, issue 1194).
- **Repetition loop:** transcribe-cpp 0.4 stops a decoder that starts looping; Hex keeps the text before the loop (`src/transcription/gguf_session.rs:389-404`).
- **Prompt echo:** Whisper and Qwen3-ASR return the vocabulary prompt verbatim on silence or noise; output or a segment that equals the prompt (two or more terms, normalized) is dropped (`src/transcription/gguf_session.rs:434-470`, applied at `:318-323`).
- The docs are explicit that "other hallucinations after real speech are not addressed" (`docs/features/dictation.md:1168-1169`).

### 4. Vocabulary (the deliberate accuracy lever)

One shared list of `{term, sounds_like[]}` in settings.json, max 500 terms, 64 chars, 16 spellings each (`src/dictation/vocabulary.rs:19-26`). It is fed to three places:

- **Parakeet decoder rescoring** (Labs › Vocabulary biasing, off by default: `docs/features/labs.md:31`). The first 64 terms and their spellings go to transcribe-cpp as `RunOptions::vocabulary` + `ParakeetVocabularyOptions { boost, sounds_like }` (`vocabulary.rs:203-245`; `gguf_session.rs:168-190`). Boost is in nats per SentencePiece piece: Light 2.0, Normal 2.5 (default), Strong 4.0 (`vocabulary.rs:100-107`). The method, from `docs/research/vocabulary-boost-results.md:24-60`: greedy decode unchanged; find spans of 1–4 words that look or sound like a term (or match a sounds-like spelling); rescore the term on the same audio frames from the same predictor state; replace only when `log P(term) + boost × pieces ≥ log P(heard)`. Skips case-only differences, inflections, terms under 5 letters without a spelling, and anything with `. / @ : \ _`. Measured on Kit's real clips: "Cappuccino" right 12/19 (was 4/19), recall 146/157 (was 136), WER no worse, zero false insertions, +0.05–0.15 s per clip with a candidate. The doc also records that logit boosting during decoding (the usual "hotword" approach) was tried and rejected: either the margin gate never let a term start or it raised streaming WER 0.9 points (`:46-56`).
- **Whisper / Qwen3-ASR context prompt** (always on): first terms in list order, comma-joined, up to 500 chars for Whisper (its 223-token slot trims from the front, which would drop the most important terms) or 1,000 for Qwen (`vocabulary.rs:249-300`). Sounds-like spellings are not sent (`docs/features/vocabulary.md:77`).
- **LLM rewrite prompt**: "Vocabulary (spell these exactly when the speaker means them): Hex (may be transcribed as Hanks); …" (`src/dictation/processor.rs:879-897`).

Per-mode vocabulary: a mode's own terms go first, then the shared list, deduped case-insensitively, so the 64 cap keeps them (`vocabulary.rs:152-185`). On macOS the focused app/page's mode is captured ≤0.5 s before the run starts and its terms are used for that dictation only (`vocabulary.rs:129-150`; `docs/features/vocabulary.md:94-104`).

Old per-model "recognition hints" were folded into this list by migration (`vocabulary.rs:305-312`).

### 5. Context

`ContextSnapshot` is `{application, browser_url, window_title, input_revision}` (`src/dictation/context.rs:24-29`), polled every 500 ms on a thread (`:64-66`). It does three things: selects the mode (browser host beats app beats default, `processor.rs:293-307`), selects which mode's vocabulary biases the decoder (above), and is written into the rewrite prompt as "Foreground application: X / Browser host: Y" (`processor.rs:862-877`). It does **not** read selected text, screen content, or the surrounding document. The only Accessibility read of the target field is the single character before the caret, for smart spacing (`src/paste.rs:727-736`).

### 6. Deterministic text passes (`processor.rs:318-410`, in this order)

1. Spoken formatting (Labs, off): "new line", "new paragraph", "open quote"/"close quote", "quote … unquote", plus Spanish; whole words, case- and accent-insensitive (`src/dictation/spoken_formatting.rs:16-29`).
2. Spoken symbols (Labs, off): "hashtag"→`#` joined to the next word, "underscore"/"hyphen"/"slash" joined both sides, "comma"/"colon"/"semicolon" attached to the previous word (`src/dictation/spoken_symbols.rs:23-38`).
3. Filler words (Labs, off): `um umm uh uhh erm er ah` as whole words, lowercase or Capitalised only, taking their comma or ellipsis, closing the gap, handing a sentence-initial capital to the next word (`src/dictation/filler_words.rs:1-66`). The legacy Swift app used user-entered regex "word removals" with a cleanup pass (`HexCore/.../WordRemoval.swift:20-50`).
4. Global replacements, then the mode's replacements: case-insensitive, escaped-literal regex, word-boundary on both sides except next to CJK/Thai/etc. scripts, overlapping matches rescanned (`src/dictation/text_replacements.rs:30-49`, `:196-240`).
5. Numbers-only skip: a transcript of only digits/number words never goes to the LLM, which would just reformat it (`processor.rs:376-383`, `:415-471`).
6. LLM rewrite (below), falling back to the corrected text on any failure (`:399-409`).
7. Transformations: built-ins `lowercase`, `spongebob-case`, `no-trailing-punctuation` (`src/personal_commands.rs:78-97`) or user scripts in a sandboxed host.

Numbers are **not** converted to digits deterministically anywhere in Hex; that is left to the LLM.

### 7. LLM post-pass

- Off by default (`src/app_settings/dictation_processing.rs:60`). Called "OpenCode rewriting": the prompt goes to the user's running OpenCode server at `/api/experimental/generate` (fallback `/api/generate`) (`processor.rs:17`), so the model is whatever provider OpenCode is signed into, i.e. remote unless the user points OpenCode at a local model. Hex runs no LLM itself.
- Model ranking when none is chosen (`processor.rs:183-245`): `gemini-3.1-flash-lite`, `claude-haiku-4-5`, `gpt-5.4-nano`, `gpt-4.1-mini`, `gpt-4.1-nano`, `gpt-5.4-mini`, `gemini-3-flash`, `gpt-4o-mini`, …, each with reasoning variant `none`/`minimal`/`low`. Small, fast, non-reasoning models first.
- Fixed protocol prompt (`processor.rs:14`): return only the paste text, no explanation or fence; keep every number exactly, never add separators to digits; write enumerations as a numbered list. Then the mode's editable instruction, default "Rewrite the transcript into clear, natural text while preserving the speaker's intended meaning." (`dictation_processing.rs:61`), then the vocabulary line, foreground app, browser host, and the transcript inside `<transcript>` tags (`processor.rs:862-877`).
- 30 s deadline per mode (`dictation_processing.rs:64`), retried only on model-unavailable errors, cancellable; the observation (latency, fallback reason) is stored on the history entry.

### 8. Paste-time normalization

- **Smart spacing** (Labs, off, macOS): reads the character before the caret through Accessibility and prepends one space after a letter, digit, sentence punctuation, or closing bracket/quote; never after whitespace, opening punctuation, `@`, `$`, and never before text starting with whitespace or closing punctuation (`src/paste.rs:727-757`).
- **Continuations** (live-text / second paste into the same field): `join` adds the space and sets the initial case of the new chunk from whether the previous text ended a sentence, lowercasing only sentence-initial function words like "a", "and", "as" (`src/paste.rs:710-725`, `:760-795`).
- Punctuation and casing inside the text come from the model; Hex adds none.

### 9. Legacy Swift app

WhisperKit with `DecodingOptions(language:, detectLanguage: language == nil, chunkingStrategy: .vad)` and otherwise defaults (`Hex/Features/Transcription/TranscriptionFeature.swift:407-411`); 1.5 s Parakeet padding; regex word removals. Nothing beyond that. *Inferred:* the accuracy reputation comes from the Rust rewrite's audio hygiene and vocabulary work, not the Swift era.

## How Myna does it

Pipeline: `session.rs` `run` closure (`src-tauri/src/session.rs:224-266`): record → `dictation::text` → `rules::edits` → paste, each a `Step` in the trace.

- **Models** (`src-tauri/src/runtime.rs`): Parakeet TDT v3 via `parakeet_rs` (ONNX), `transcribe_samples(..., TimestampMode::Sentences)`, no vocabulary input (`:97-104`); Whisper via `whisper_rs`, `SamplingStrategy::Greedy { best_of: 1 }`, `set_language(Some("auto"))`, initial prompt from words to remember (`:109-134`); Apple Speech via the Swift bridge in the Mac's language, no vocabulary (`:138-143`, `src-tauri/src/apple.rs:1`).
- **Language:** `rules::Settings.language` (7 languages, `src-tauri/src/rules.rs:361-362`) gates the English-only filler/repeat/number rules (`:520-527`) but is never passed to Whisper, which always auto-detects (`runtime.rs:116`).
- **Vocabulary:** words to remember `{spelling, heard}`. Whisper gets a comma list, newest first, budgeted at ~224 tokens with 3 chars/token (`rules.rs:489-502`). All models get the deterministic respell: an alias matches its typed words exactly (case-sensitive), a plain spelling matches ignoring case, spaces and hyphens, possessive kept (`rules.rs:277-325`). No decoder biasing on Parakeet.
- **Rules cleanup** (`rules.rs`, on by default, English only): fillers `um uh uhm er erm hmm mm mhm ah oh` with stretched spellings, guarded next to numbers (`:155-179`); repeats of 26 listed function words, two-word repeats, `th- the` cut-offs (`:227-269`); spoken numbers → digits via `text2num` at threshold 10, guarded next to other numbers, "point", and "a hundred" (`:195-215`); seam repair for spacing and sentence-initial capital (`:134-153`). Idempotent on 33 real fixtures from all three models (`:560-570`).
- **Silence:** none. The only gate is `audio.len() < RATE/4` (under 250 ms is "a tap") (`session.rs:228-230`). An empty text after rules shows "Didn't hear anything" (`:255-260`). `dictation::loudness` exists but feeds only the pill (`src-tauri/src/dictation.rs:58-61`).
- **Audio window:** recording starts on press and stops on release; no pre-roll, no release tail, no minimum-length padding, no trailing silence (`dictation.rs:21-55`, `:66-72`). Resampling is a box filter (`:77-99`, marked as a shortcut).
- **Context:** frontmost app name and bundle id are captured at start for the trace only (`session.rs:183`, `src-tauri/src/trace.rs:12-14`). The handoff plans to use the app to pick a Style for LLM cleanup.
- **Paste:** text joined from segments with single spaces (`dictation.rs:103-107`), pasted or typed as-is; no leading-space or casing adjustment for the caret position (`:113-120`).
- **LLM cleanup:** not built. Planned per a working note (not kept): a second hotkey, Fast model Endpoint (OpenAI-compatible, local or remote), 3 s budget, falls back to rules output, guards against reply-shaped output and >40% length change, prompt line "Spell these exactly as written: …", Styles by app, data tags around the transcript, numbers/dates/times/versions to digits.

## Ranked opportunities for Myna

Ranked by expected accuracy gain per effort, given that Myna's rules pass is already stronger than Hex's deterministic passes (Hex has no number conversion or repeat collapse) and the LLM cleanup plan already matches most of Hex's prompt protections.

1. **Silence and VAD gate before STT.** What: discard a capture whose loudest 30 ms window is under -50 dBFS, then run Silero VAD (160 ms min speech, 0.4 threshold) and discard if no speech. Why: Hex traces "thank you"-style hallucinations to empty holds (issue 108) and silent chunks (issue 1194); Myna currently sends every hold over 250 ms to the model and relies on rules emptying "um um" afterwards. Effort: S for the level gate (`loudness` already exists), M for VAD (a 1.2 MB ONNX model; `parakeet_rs` already brings ONNX Runtime, so *inferred* no new runtime). Risk: low; keep the thresholds conservative as Hex does.
2. **Pre-roll, release tail, minimum padding, trailing silence.** What: keep ~450 ms before the press, 200–600 ms after release until quiet, pad to 1.5 s, append 400 ms of silence. Why: first-word clipping on hold-to-talk, last-word clipping on early release, and missing closing punctuation (Hex issue 657) are classic accuracy complaints that no post-pass can repair. Myna's recorder starts the cpal stream on press, so pre-roll needs a ring buffer kept running, or a stream opened on the first shortcut touch. Effort: S for tail/padding/trailing silence, M for pre-roll (a persistent input stream has a mic-indicator and privacy cost; Hex keeps none when it mutes other audio). Risk: low for tail and padding; medium for pre-roll (orange mic dot while idle, unless the stream only opens on press).
3. **Pass the Dictation language to Whisper.** What: `set_language(Some(code))` from `rules::Settings.language` instead of `"auto"`. Why: Myna already asks the user for one language; auto-detect on a short clip is a known mis-detect source and Hex only allows Auto when the model supports detection. Effort: S. Risk: low; keep "auto" only if a future UI offers it.
4. **Drop prompt echo on Whisper.** What: if the output (or a segment) normalizes to the words-to-remember prompt, drop it. Why: Hex sees Whisper return its prompt verbatim on silence or noise; Myna now sends that prompt, so the same failure is live. Effort: S (one function plus a test; `gguf_session.rs:438-470` is the reference). Risk: low; Hex requires two or more terms and keeps a single dictated name.
5. **Hex's extra LLM-cleanup protections in ticket 04.7.** What: (a) skip the LLM for numbers-only transcripts; (b) include "heard as" in the vocabulary line ("Dhruv (may be transcribed as Drove)") so the model resolves real-word collisions in context; (c) the numbers rule verbatim ("keep every number… never add separators to digits"); (d) record latency and fallback reason in the trace. Why: these are the cases Hex fixed after shipping (issues 949, 129). Effort: S, all prompt text and one guard. Risk: low.
6. **Confidence-gated respell for Parakeet (sounds-like at decode time).** What: Hex's primary lever is rescoring candidate spans on the audio; Myna cannot do that through `parakeet_rs`. The nearer path is Hex's own documented fallback (`docs/plans/transcription-quality.md:320`): when a heard span is phonetically close to a word to remember and the model's token probabilities for that span are low, respell; otherwise leave it. Why: Myna's alias match is exact-text ("Drove" → "Dhruv"), so every mis-hearing variant needs its own row. Effort: L (needs per-token probabilities from `parakeet_rs`, which *inferred* may not be exposed; otherwise a pure-text phonetic match with the FluidAudio-style guards Hex cites, ≥80% similarity for ≤4-char words, is M). Risk: medium; false replacements on common words. Hex's boost results show that the audio-scored version has zero false insertions, while a text-only snap cannot promise that.
7. **Spoken symbols and formatting.** What: "new line", "new paragraph", "comma", "hashtag", "underscore" as whole-word commands in the rules pass. Why: both ship in Hex (as Labs), both are things an LLM cleanup handles unreliably and a deterministic pass handles exactly; they fit the "never adds, reorders or rephrases" rule since the user said the word. Effort: M (the join rules in `spoken_symbols.rs:13-22` are the subtle part). Risk: low-medium; "comma" and "colon" collide with ordinary speech, which is why Hex keeps it off by default.
8. **Smart spacing on paste.** What: read the character before the caret through AX and prepend one space when it is a letter, digit, or sentence punctuation. Why: mid-sentence dictation into an existing field pastes "wordNext". Effort: S-M (`AXSelectedTextRange` + `AXStringForRange`). Risk: medium against the "same experience in every app" rule: Hex leaves text unchanged when AX exposes no caret, so it would be inconsistent across apps. Flag for a decision rather than build.
9. **Eval harness with term recall and false-replacement rate.** What: extend the 33-fixture corpus with `expected_terms` and a term-free guard set; report term recall, false replacements, and WER per model. Why: Hex gates every accuracy change on this (`transcription-quality.md:238-252`) and it is what let them reject logit boosting with numbers. Effort: M. Risk: none to users; the cost is maintaining audio fixtures.
10. **Per-language model guidance.** What: when the user picks a language, show which installed model Hex-style measurements favour. Why: Hex's data shows Parakeet v3 at 35% WER on Greek and Whisper beating it on Finnish and Swedish; Myna offers 7 languages and no guidance. Effort: S (text in Settings). Risk: low, but the numbers are Hex's on their artifacts, not measured on Myna's ONNX builds.

Not worth copying: Hex's filler list (Myna's is a superset with stretched spellings and number guards), its reliance on the LLM for numbers (Myna does it deterministically), and its 30 s rewrite deadline (Myna's 3 s budget fits dictation better).
