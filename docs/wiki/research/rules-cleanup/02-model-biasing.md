# Steering speech-to-text toward the user's words

Ticket: 02-model-biasing (the issue “Steering speech-to-text toward the user's words” (milestone Rules cleanup)). Checked 2026-11-02 against parakeet-rs 0.4.4, whisper-rs 0.16.0, whisper-rs-sys 0.15.0 (bundled whisper.cpp), read from `~/.cargo/registry/src`.

## Short answer

| Option | Exposed by Myna's crates today? | Verdict |
|---|---|---|
| Whisper `initial_prompt` | Yes: `FullParams::set_initial_prompt(&str)` | Usable as is |
| Whisper pre-tokenized prompt | Yes: `FullParams::set_tokens(&[c_int])` | Usable, needs a tokenizer call |
| Whisper `carry_initial_prompt` | No, absent from whisper-rs 0.16.0 | Not needed for short dictation clips |
| Parakeet hotwords / boost weights / context biasing | No. Nothing in parakeet-rs 0.4.4 | Not usable without forking or vendoring the decoder |
| NeMo GPU-PB (TurboBias) on Parakeet | Not reachable from the ONNX export | Needs NeMo + PyTorch/CUDA; wrong runtime |

## Parakeet TDT 0.6B v3 via parakeet-rs 0.4.4

**Crate API.** `ParakeetTDT` has `from_pretrained`, `from_pretrained_with_joint_config`, `model_dir`, `preprocessor_config`, `set_speaker_targets`, plus the `Transcriber` trait (`src/parakeet_tdt.rs`). Grepping `src/` and `README.md` for hotword, boost, bias, fusion, keyword, trie, beam finds nothing relevant. The only "prompt" hits are Nemotron's language `prompt_index`, which is a language selector, not a vocabulary hint. Myna's call is `transcribe_samples(audio, RATE, 1, Some(TimestampMode::Sentences))` (`src-tauri/src/runtime.rs:87`); it takes no biasing argument.

**Decoder is private and plain greedy.** `ModelTdt::greedy_decode` and `joint_step` (`src/model_tdt.rs:270-400`) are private. Each step runs the ONNX `decoder_joint` session, then `pick()` takes the argmax of the token logits and the argmax of the duration logits (`pick`, line 404). No score hook, no beam, no external LM. The model struct is not reachable from `ParakeetTDT`'s public surface, so a caller cannot inject logit bias.

**What the ONNX graph does expose.** The `decoder_joint` session returns the raw joint output `outputs` (token logits followed by duration logits) and the LSTM states `output_states_1/2`. That is enough to do shallow fusion outside the graph: add a bonus to the logits of tokens that continue a phrase in a trie of the user's words, before the argmax. This is an inference of mine from the code, not a feature anyone ships. It means patching or vendoring `model_tdt.rs` (or writing our own decode loop on `ort`), plus SentencePiece tokenization of the word list (vocab 8192 per the model card; parakeet-rs holds the vocab in `vocab.rs`). Note the greedy loop emits up to 10 tokens per frame and skips frames by predicted duration, so a bonus must be applied to both the token pick and not disturb the duration pick.

**NeMo GPU-PB.** NeMo's word boosting page says GPU-PB is "supported for CTC, RNN-T/TDT, and AED (Canary) models", for greedy and beam search, applied "only at decoding in shallow-fusion mode" so no retraining. Knobs: `boosting_tree_alpha` (fusion weight, "tune it according to your data"), `context_score` (1.0 recommended), `depth_scaling` (2.0 recommended for CTC/RNN-T/TDT). Phrases come from `boosting_tree.key_phrases_list`, `key_phrases_file` (one per line), or a prebuilt tree. Models that capitalize need capitalized phrases. Per-stream (per-utterance) lists work for greedy label-looping with RNN-T/TDT.
Source: <https://docs.nvidia.com/nemo/speech/latest/asr/asr_customization/word_boosting.html>

It lives in NeMo's PyTorch decoding code (a GPU tree queried over the whole vocabulary, CUDA graphs, Triton build option). It is not part of the exported ONNX encoder/decoder_joint graphs, which only contain the network. So it is not reachable from the ONNX model; using it means running NeMo in Python/PyTorch, which is a non-starter on a Mac app shipping ONNX Runtime. The idea (Aho-Corasick-style trie, log depth bonus added to token scores) is portable to a hand-written Rust decoder, as above.

**Cost and limits (from the paper, not Parakeet-specific).** TurboBias (arXiv 2508.07014) reports 2-5% RTFx slowdown on GPU, about 5% at 20,000 phrases; F-score on key phrases up 8-10 points greedy, 17-23 beam. Caveats from the same paper: it evaluated a CTC model, a FastConformer RNN-T and Canary, not Parakeet TDT v3 as far as the text shows; greedy mode can hurt words not on the list; large lists raise false accepts and needed a lower weight (1 to 0.7 at 20K); weights need tuning on a dev set. A hand-rolled CPU trie lookup per emitted token would be cheap next to the ONNX call, but nobody has measured it here.
Source: <https://arxiv.org/html/2508.07014v2>

**Model card.** The Parakeet TDT 0.6B v3 card mentions no hotwords, boosting or custom vocabulary.
Source: <https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3>

## Whisper large-v3-turbo via whisper-rs 0.16.0

**Crate API (read from source).**
- `FullParams::set_initial_prompt(&mut self, &str)` (`src/whisper_params.rs:812`). Panics if the string has a null byte. Calling again overwrites.
- `FullParams::set_tokens(&mut self, &[c_int])` (line 273): pre-tokenized prompt, borrowed for the lifetime of the params. whisper.cpp ignores `initial_prompt` when tokens are set.
- `set_no_context` and `set_n_max_text_ctx` exist. `carry_initial_prompt` exists in whisper.cpp's C struct (`whisper.h`: "always prepend initial_prompt to every decode window") but whisper-rs 0.16.0 has no setter for it (grep finds none).
- Myna builds `FullParams` at `runtime.rs:96` with greedy `best_of: 1` and language auto, and sets no prompt today. A prompt would be one added line.

**How whisper.cpp uses it** (`whisper-rs-sys-0.15.0/whisper.cpp/src/whisper.cpp`, around 6900-6945 and 7085-7110):
- The text is tokenized and pushed into the "previous text" context, wrapped in the `<|startofprev|>` marker, ahead of the start-of-transcript tokens.
- Budget: `min(n_max_text_ctx, n_text_ctx/2)`. `n_text_ctx` is 448, so 224 tokens, minus one for the marker. The header says "maximum of whisper_n_text_ctx()/2 tokens are used (typically 224)". The 1024-token tokenizer buffer grows on demand. Without `carry_initial_prompt` the prompt joins the rolling context and only the most recent tokens fit; OpenAI's cookbook says only the final 224 tokens count, so put the most important words last.
- The prompt is only used while the decode temperature is below 0.5 (`WHISPER_HISTORY_CONDITIONING_TEMP_CUTOFF`, line 7090). If the temperature fallback kicks in after a failed decode, retries run without the prompt.
- Without `carry_initial_prompt` the prompt seeds only the first 30 s window; later windows get rolling context from decoded text. Dictation clips are mostly one window, so this rarely matters. Long Meetings audio would need the flag or a re-set per chunk.

**Word-count limit.** About 224 tokens. Proper nouns and jargon tokenize into several BPE pieces, so a rough budget is 60-100 words, fewer for odd names. Myna should count tokens (or cap the list) and put the highest-value words last. Excess is silently trimmed from the front (a warn log only with `carry_initial_prompt`).

**Latency.** The prompt tokens are part of the decoder prefill, not the encoder. Encoder time dominates on large-v3-turbo, and a 224-token prefill is small beside it. whisper.cpp also has a TODO "do not recompute the prompt if it is the same as previous time", so the prefill repeats per call. I found no published number; measure it on Myna's own clips before claiming a figure.

**Behaviour and failure modes (OpenAI cookbook, primary).**
- A prompt acts as fake preceding transcript. It steers spelling, casing and style; it is not an instruction. "Prompting Whisper is not the same as prompting GPT." Instructions in the prompt are ignored.
- OpenAI calls the techniques "not especially reliable, but ... useful in some situations". Glossary lists of names and product terms can fix spellings; a sentence that uses the terms in context also works, and longer prompts set style better than short ones.
- A prompt cannot change what was said; it nudges between acoustically close spellings.
- Source: <https://developers.openai.com/cookbook/examples/whisper_prompting_guide>

**Hallucination and leakage (secondary, community reports; not verified on whisper.cpp).** OpenAI forum threads report prompts causing repetitive or invented text, sometimes looping on a listed name ([thread](https://community.openai.com/t/whisper-prompt-leads-to-hallucinations/174896)). Prompt text appearing on silence or noise is reported for gpt-4o-mini-transcribe, not for Whisper ([thread](https://community.openai.com/t/transcription-model-gpt-4o-mini-transcribe-prompt-leakage/1371126)). I found no whisper.cpp issue confirming prompt leakage on silence. Whisper is known to hallucinate on silence even without a prompt, and a prompt gives it more material to hallucinate with. Mitigation for Myna: skip near-silent clips before calling `full` (check whether the existing pipeline already does), keep the list short, and after decoding drop a result that is just the listed words.

## What this means for Myna

1. Whisper: usable now with `set_initial_prompt`. Build the prompt from the word list (comma-separated, most important last, token-capped). Test on silence, short clips and clips that never mention the words. Needs a real-audio evaluation; none was run here.
2. Parakeet: no supported path. The options are (a) do nothing and rely on post-correction (a replacement rule list on the text), (b) fork or vendor `model_tdt.rs` and implement trie-based logit bias, which is real work and unmeasured, or (c) ask upstream for a hook. NeMo GPU-PB is out because it needs PyTorch.
3. The product consequence: a "Words to remember" list would bias only the Whisper model; on Parakeet it must either be text post-processing or be labelled as unsupported.

## Not checked

- Upstream parakeet-rs issues or roadmap for hotwords (not searched on GitHub).
- Real latency and hallucination rates on Myna's audio; none run.
- Whether whisper-rs 0.16.0's `set_initial_prompt` + `set_no_context(false)` interplay differs from defaults; whisper.cpp applies the prompt after the `no_context` clear, so default settings should work.
