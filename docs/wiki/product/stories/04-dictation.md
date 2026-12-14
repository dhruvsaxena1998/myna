# 04: Dictation

Tracked in GitHub: [milestone “04 · Dictation”](https://github.com/dhruvsaxena1998/myna/milestone/3) and [#47](https://github.com/dhruvsaxena1998/myna/issues/47); related: [milestone “Rules cleanup”](https://github.com/dhruvsaxena1998/myna/milestone/28), [milestone “Stats for nerds”](https://github.com/dhruvsaxena1998/myna/milestone/6), [milestone “Learn from bad dictations”](https://github.com/dhruvsaxena1998/myna/milestone/21), [milestone “Paste last dictation”](https://github.com/dhruvsaxena1998/myna/milestone/26), [milestone “Quality of life”](https://github.com/dhruvsaxena1998/myna/milestone/27).
**GitHub:** milestone "04 · Dictation"
**Spec stories:** 6–12, 15
**Depends on:** 01, 03

Hold a hotkey, speak, release; text appears in the focused app.

> Amended by [Speech-to-text through an Endpoint](../../local-ai/issues/13-cloud-stt-endpoint.md) and [LLM cleanup for dictation and transcripts](../../local-ai/issues/28-llm-cleanup.md): Dictation is always local; two hotkeys, Dictate and Dictate with cleanup (LLM cleanup on an Endpoint, 3 s budget, guards, app-bound Styles), replacing a cleanup toggle. Dictation cleanup and Styles leave Experimental.

> Amended by the rules cleanup map (the issue “Rules cleanup for dictation” (milestone Rules cleanup)): ticket 5 is rules cleanup (filler words, repeats, spoken numbers, Words to remember) and ticket 10 is its settings and history UI.

**Code:** Rust `session.rs`, `chunks.rs`, `dictation.rs`, `shortcuts.rs`, `hotkey.rs`, `fnkey.rs`, `voice.rs`, `rules.rs`, `cleanup.rs`, `pill.rs`, `trace.rs`, `feedback.rs`; UI `src/routes/pill/`, `src/lib/Pill.svelte`, `src/lib/pillFrame.ts`, `src/lib/VoiceShortcut.svelte`, `src/lib/Words.svelte`, `src/lib/Write.svelte`, `src/lib/History.svelte`; tests `tests/dictation.spec.ts`, `tests/voice.spec.ts`, `tests/pill.spec.ts`, Rust tests in `session.rs`, `shortcuts.rs`, `hotkey.rs` and `rules.rs`.

## How it works today

- Hold Option+Space, the default [shortcut](../../../../GLOSSARY.md#shortcuts), speak and let go, and Myna turns the speech into text on this Mac and pastes it into the app in front. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9b9f642694ccb566b0690c75f4e682a2e54b5150))
- Every shortcut works one way: hold to talk, or tap twice to lock. Tap mode and the Activation setting are gone; a voice typing setting an older build saved as Tap works this way, with the lock on. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q45](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- The menu bar's Start dictation item starts and stops a dictation, which stops by itself after 5 minutes, and the pill counts down the last 30 s. ([commit](https://github.com/dhruvsaxena1998/myna/commit/70815a989a6759b7a3bf35fc0bd6dbf1495ef750))
- A new shortcut works as soon as you record it, and Dictate and Dictate with cleanup each take a second key. ([commit](https://github.com/dhruvsaxena1998/myna/commit/70815a989a6759b7a3bf35fc0bd6dbf1495ef750), [commit](https://github.com/dhruvsaxena1998/myna/commit/81072368732db1e0ba7db967217404d4f4d88fd0))
- fn alone can be the shortcut. When macOS's "Press 🌐 key to" setting is not Do Nothing, Settings shows the steps to change it. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e55013d05d67923abd0c187d9075870b0511c5a9))
- A voice typing shortcut can be a key with modifiers (⌥Space, ⌃⇧D, F5, fn+D), or modifiers held alone: one of fn ⌃ ⌥ ⇧ ⌘, a set of them, or Hyper (all four). In the recorder you hold them and let go, and it saves every modifier you held, each on the side you pressed: right ⌥ saves right ⌥ only. A key saved before with no side works with either side. A sided key shows a small L or R on its keycap wherever Myna shows the key: the shortcut button, the Listen header, onboarding's last step and the pill. The shortcut button also gives its full name, such as Right Option, on hover. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q43](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md), [Q49](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md), [Q51](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- A shortcut works only when exactly its keys are held, as in Hex. After a press with more keys, it does nothing until every key is let go. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505))
- A press starts the dictation and its start sound at once. Held past Count as a tap under (0.2 s at first), letting go stops and pastes. A quicker tap waits 0.3 s for a second press: with one, the same dictation goes on with no second sound, and letting go of that press locks it until the next press stops and pastes; with none, it's dropped with no sound, and the pill says "Didn’t hear anything". A key pressed while the second press is held, such as the D of ⌥D, ends the dictation silently and starts that key's own shortcut, cleanup or meeting notes. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q44](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md), [Q47](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- Modifiers alone: a click, another key or another modifier in the first 0.3 s ends the dictation silently and hides the pill, and the keys reach the app in front, so ⌥E still types ´. A key with modifiers: its key press doesn't reach the app in front, and another key in the first second ends the dictation. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q44](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- Settings has Double-tap to lock (on at first), Double-tap only (two taps start, holding does nothing) and Count as a tap under, from 0.1 s to 0.5 s. Its description says what a shorter press does: "A shorter press is a tap: tap twice to lock.", or with the lock off "A shorter press adds nothing." A time saved outside that range reads as the nearest end, and the stored value isn't changed ([Q48](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md)). A lock the menu stopped, or whose start failed, is over: Esc goes back to the app in front and the next press starts. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505))
- Esc with any modifiers cancels a dictation while it records, and that Esc doesn't reach the app in front. With no dictation, Myna leaves Esc alone. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505))
- A shortcut with a key in it needs Input Monitoring. Settings and setup have its row. While it isn't allowed, Listen and Meeting notes warn "Input Monitoring is required so Myna can hear your shortcut." with a button to System Settings, as Hex does; the Input Monitoring row has no button of its own then, so the page offers one, and the pill says "Needs Input Monitoring" once a run when a press with modifiers can't be heard. A key with no modifier (F5) sends Myna nothing without it, hence the warning. fn and modifiers alone work without it. Listen shows Accessibility beside it, "So Myna can hear your shortcut." ([issue](https://github.com/dhruvsaxena1998/myna/issues/505))
- A key that another action already uses is refused, with a message that names that action. ([commit](https://github.com/dhruvsaxena1998/myna/commit/df595bf5c83e67924b83572d0fa355b4e106bda0))
- The pill shows Listening with live level bars, then Writing and Added, in one of four styles at one of four places on the screen you type on. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d60a500c0a014c7efb79e92d109c50e4421dc800))
- Every button on the pill takes clicks at every size of the pill, also after the meeting clock gets a new digit or the Position changes, and the pill's window lets clicks through everywhere else. ([spec](../../../factory/517-rebuild-the-pill-two-styles/spec.md))
- A missing Microphone or Accessibility permission, or a missing speech model, shows on the pill when you press the key, before you talk. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d60a500c0a014c7efb79e92d109c50e4421dc800))
- After you let go, or end a dictation from a lock or the menu bar, the mic records a tail of 250 ms. While the speech check still hears speech, the tail grows until 160 ms of quiet, to at most 650 ms after the stop. The stop sound and Writing come at the stop, and the stop sound never grows the tail. Esc while recording and a stop with under 0.25 s of audio have no tail. A press during the tail ends it: the old dictation pastes its own words, and the new one's start sound and words go only into the new one. Esc during the tail goes to the app in front. ([spec](../../../factory/483-keep-recording-600-ms-after/spec.md), [Q1](../../../factory/483-keep-recording-600-ms-after/questions.md), [Q8](../../../factory/483-keep-recording-600-ms-after/questions.md), [Q37](../../../factory/483-keep-recording-600-ms-after/questions.md))
- Esc while recording drops the recording at once, with no tail, and pastes nothing. Start and stop sounds plays Myna's own sounds unless you turn it off. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e0c3b95959a44b1dbc354cdf3daf556ad2dbc7dd), [commit](https://github.com/dhruvsaxena1998/myna/commit/90a36dcc5808244ac8c9cb569f235deb8ae026a5))
- Insert method Paste puts the text in through the clipboard and then puts back what you had copied. Type types it key by key, for apps that block pasting. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9b9f642694ccb566b0690c75f4e682a2e54b5150), [commit](https://github.com/dhruvsaxena1998/myna/commit/dd131e1f30dfdfb5acaac9a87ae963f51bea3f70))
- [Rules cleanup](../../../../GLOSSARY.md#ai) removes [filler words](../../../../GLOSSARY.md#ai) and listed repeats and writes spoken numbers from 10 up as digits. It does this when the [Dictation language](../../../../GLOSSARY.md#ai) is English and Filler and repeat removal is on, as it is by default. ([commit](https://github.com/dhruvsaxena1998/myna/commit/de47a1bcf2c43f52833673aa2d8c0681fcc49bfc), [commit](https://github.com/dhruvsaxena1998/myna/commit/ba1a2909311890ca9be50630ce5d469962fcc3ff), [commit](https://github.com/dhruvsaxena1998/myna/commit/c2720447db812278ae78e93f2b4b9f1196421055))
- [Words to remember](../../../../GLOSSARY.md#ai), the Custom vocabulary list, respell the text in every language, with Filler and repeat removal on or off. An entry typed as `Drove -> Dhruv` also replaces the heard form. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ba1a2909311890ca9be50630ce5d469962fcc3ff), [commit](https://github.com/dhruvsaxena1998/myna/commit/c2720447db812278ae78e93f2b4b9f1196421055))
- Dictate with cleanup has no key until you set one. It runs [LLM cleanup](../../../../GLOSSARY.md#ai) on the [Fast model](../../../../GLOSSARY.md#ai) after rules cleanup, with the [Style](../../../../GLOSSARY.md#ai) of the app in front: Default, Code, Message, Email or one of your own. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d08f114a54700c809a3a2e12bdf7cfee16e088b2), [commit](https://github.com/dhruvsaxena1998/myna/commit/26141f88f87fc50452dcc0e23faf681c6f324a72))
- LLM cleanup waits up to 3 s on an [Endpoint](../../../../GLOSSARY.md#ai) and 15 s on an [Agent](../../../../GLOSSARY.md#ai). After that, or on an error, the rules text goes in and the pill says Added without cleanup. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d08f114a54700c809a3a2e12bdf7cfee16e088b2), [commit](https://github.com/dhruvsaxena1998/myna/commit/ce0c24aa053907427f1f4be56d5119a8d078cc97), [commit](https://github.com/dhruvsaxena1998/myna/commit/6f73366ad5dcf5d51a4cc8d163e6b1019c8ec93f))
- Voice typing history in the main window lists each dictation with Copy again, and with Copy what I said when the rules changed the text. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ec95775b9bd40bd4b039b289231ee3a6d0319d08), [commit](https://github.com/dhruvsaxena1998/myna/commit/c2720447db812278ae78e93f2b4b9f1196421055), [commit](https://github.com/dhruvsaxena1998/myna/commit/92365e88123641d9688eeaf299c1fba73a6fdfac))
- Keep history forgets a dictation's text after 1, 3, 7 or 30 days, or keeps it, which is the default. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ec8c0b3b32ea4b344368ac1ea3f8b7e2736abe01))
- The menu bar menu has Copy last dictation, greyed out while there is none. ([commit](https://github.com/dhruvsaxena1998/myna/commit/27ebb4f9933a4f2b38b07f5e11952304bb93595a))
- A 👎 on a dictation lets you type what you meant. A fix that comes up in two dictations is offered as a word to remember, a heard-as alias or a filler exception, and Myna adds it only when you click Add. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2d8325ecc482e6ff1abbf07f2ae58c19f83c9571), [commit](https://github.com/dhruvsaxena1998/myna/commit/9de672df8caeeb88579c165f2b4ce4f7e4243a23))
- With Rating prompt on, the pill shows 👍 and 👎 for a few seconds after each dictation. It is off by default. ([commit](https://github.com/dhruvsaxena1998/myna/commit/b2157ef726fb91e055f98e2cd0ab076eb3203cf0))
- Your dictation shows words, time saved, dictations, a streak and the top apps for the last 7 or 30 days. ([commit](https://github.com/dhruvsaxena1998/myna/commit/3ff1273bae8df0a44d0ec45e93e94e0174630b68))
- [Stats for nerds](../../../../GLOSSARY.md#stats), with Experimental features on, shows each dictation's [trace](../../../../GLOSSARY.md#stats) and numbers by model, by rule and by app. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d968dcebde62126825f4ddb80af04e0c144ea93d), [commit](https://github.com/dhruvsaxena1998/myna/commit/d7adbefd7e4f5031877fc97563224ad50c96e265))
- The speech model stays loaded between dictations. Myna frees it after it sits idle for the time you choose: right after use, 1, 5, 15 or 60 minutes, or never. Never is the default; a time you saved before is kept. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9b9f642694ccb566b0690c75f4e682a2e54b5150), [commit](https://github.com/dhruvsaxena1998/myna/commit/6b148843084e3cd064346afdbe3934efccdcf0f2), [spec](../../../factory/482-speech-to-text-on-its-own/spec.md))
- Myna loads the speech model 3 s after launch, once setup is done, with no key press and nothing shown, unless Unload model when idle is Right after each use. A launch load that fails is only logged, and the next dictation loads the model and shows its own error. A load or a warm-up never holds back Restart to update or a call offer; only a recording, or a dictation let go and not yet pasted, does. ([spec](../../../factory/482-speech-to-text-on-its-own/spec.md), [Q4](../../../factory/482-speech-to-text-on-its-own/questions.md), [Q13](../../../factory/482-speech-to-text-on-its-own/questions.md), [Q14](../../../factory/482-speech-to-text-on-its-own/questions.md))
- After each load, Myna runs the model once on 1.5 s of silence and drops the text (a warm-up). A key press more than 60 s after the model's last run warms it again while you talk. Letting go during a load or a warm-up shows Writing until it ends. ([spec](../../../factory/482-speech-to-text-on-its-own/spec.md), [Q5](../../../factory/482-speech-to-text-on-its-own/questions.md))
- Before speech-to-text, the bundled speech check (Silero VAD) looks for speech in the recording. With none, the model doesn't run and the pill says "Didn’t hear anything". If the check can't run, the recording is transcribed anyway. The check's model loads with the dictation model's warm-up, so the first dictation doesn't wait for it. ([PR #513](https://github.com/dhruvsaxena1998/myna/pull/513))
- Every load, warm-up and speech-to-text run of the dictation model happens on one thread at macOS's user-interactive priority, one at a time, in the order the key was let go. A mic that hasn't stopped 10 s after you let go fails its own dictation with "Speech-to-text stopped", so later dictations and meeting notes don't wait on it. ([spec](../../../factory/482-speech-to-text-on-its-own/spec.md), [Q1](../../../factory/482-speech-to-text-on-its-own/questions.md))
- Audio longer than 30 s is cut at a pause into pieces of at most 30 s before a local model transcribes it, and the texts come back joined in order. Whisper and Desert Ant Voz get the audio whole. ([spec](../../../factory/490-speech-to-text-on-transcribecpp/spec.md), [Q23](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- Understand has Transcribe while you talk, on by default, as the last row of Speech-to-text, after Unload model when idle, shown while voice typing is on. It works with Parakeet TDT v3 (GGUF) only. With another voice typing model, or with none, the switch is greyed out with "Not available for this model" and keeps its saved value. When the model list can't load, Understand shows its error and no switch. With it on, a held, locked or menu dictation on Parakeet TDT v3 (GGUF) takes the [chunks path](../../../factory/518-transcribe-while-you-talk-cut/context.md#glossary); the switch and the model at the press decide it, and a change during the dictation applies to the next one. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q2](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q33](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q45](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- On the chunks path, Myna reads the new audio every 0.5 s while the dictation records, runs the speech check on it with the 1 s before it, and cuts a [dictation chunk](../../../../GLOSSARY.md#ai) at the first pause of 0.6 s once the chunk holds speech and is at least 2 s long, 0.3 s into the pause. With no such pause by 20 s after the chunk's first speech, the cut falls in the middle of the longest pause of the last 10 s; with none there either, in the middle of the next pause, and at 30 s wherever it is. A stretch with no speech joins the next chunk. Each chunk is transcribed on the speech thread with the words to remember while you talk. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q6](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q7](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- At the release, the last chunk, from the last cut to the end of the tail, is transcribed once every queued chunk has run, with no deadline, unless it holds no speech. The chunk texts are trimmed and joined with one space, then rules cleanup, LLM cleanup and the paste run once on the joined text. A recording with no speech anywhere ends with "Didn’t hear anything", and the model doesn't run. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q3](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q32](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- A chunk that fails, a chunk with speech in it that comes back empty, and a speech check that fails send the dictation to today's path on the whole recording. From then on no chunk is cut, queued chunks do nothing and the pill gets no more lines. A mic that fails, a pinned model that can't load, a crash in the reader (dev builds only; the shipped app closes on a crash), today's path failing after the fallback, a speech thread that's gone and a mic that doesn't stop in 10 s fail the dictation with "Couldn’t add your words", and nothing is pasted. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q9](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q30](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q31](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q35](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- A chunks-path dictation pins its model at the press: every chunk and the fallback run on it. While it lives, a model pick, a download, a delete and the unload timer load and free nothing in the dictation slot, and the pick loads once it ends. A meeting chunk on another model uses meeting notes' own slot meanwhile. Esc, a discard, a drop, a paste and a failure end the dictation's token, so its queued chunks do nothing. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q12](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q19](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q26](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- The pill's `listening` state carries the dictation's id, and a `dictation-lines` event sends the id, the last three chunk texts and whether speech still waits for its text. The pill doesn't draw them yet (#517). ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q1](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- A chunks-path trace's speech-to-text step has `path` (`chunks`, or `whole` after a fallback), `reason` (`chunk_failed`, `empty` or `check_failed`) and `model_ms`, the model's own time. Its `load_ms` runs from the end of the tail to the moment the pinned model is ready, and the step's `ms` from there to the text. Stats for nerds' speed of a model uses `model_ms` when a trace has it. ([spec](../../../factory/518-transcribe-while-you-talk-cut/spec.md), [Q18](../../../factory/518-transcribe-while-you-talk-cut/questions.md))

### Requirements

- Rules cleanup never adds, reorders or rephrases words. When a word might have been meant, it stays, even if that leaves a filler in. ([issue](https://github.com/dhruvsaxena1998/myna/issues/372), [commit](https://github.com/dhruvsaxena1998/myna/commit/de47a1bcf2c43f52833673aa2d8c0681fcc49bfc))
- When rules cleanup leaves no text, Myna pastes nothing and the pill says it didn't hear anything. ([issue](https://github.com/dhruvsaxena1998/myna/issues/366), [commit](https://github.com/dhruvsaxena1998/myna/commit/ba1a2909311890ca9be50630ce5d469962fcc3ff))
- Dictation always turns speech into text on this Mac, never through an Endpoint. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9b9f642694ccb566b0690c75f4e682a2e54b5150), [note](../../local-ai/issues/13-cloud-stt-endpoint.md))
- The plain Dictate shortcut never runs LLM cleanup. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d08f114a54700c809a3a2e12bdf7cfee16e088b2), [note](../../local-ai/issues/28-llm-cleanup.md))
- Dictate with cleanup always pastes text. On a timeout, an error or an answer that reads as a reply, the rules text goes in. ([issue](https://github.com/dhruvsaxena1998/myna/issues/54), [commit](https://github.com/dhruvsaxena1998/myna/commit/d08f114a54700c809a3a2e12bdf7cfee16e088b2))
- Myna picks a Style by the app alone, and the app's name never goes to the model. ([commit](https://github.com/dhruvsaxena1998/myna/commit/26141f88f87fc50452dcc0e23faf681c6f324a72), [note](../../local-ai/issues/28-llm-cleanup.md))
- Without Accessibility, Myna pastes nothing and leaves the clipboard as it was. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9b9f642694ccb566b0690c75f4e682a2e54b5150))

### Decisions

- **The tail grows while you still talk, as in Hex.** Why: most stops wait only 250 ms, and a word cut off at the stop gets up to 650 ms. Why not the issue's fixed 600 ms: every dictation would wait 600 ms for a word that most don't have. ([Q8](../../../factory/483-keep-recording-600-ms-after/questions.md), [Q37](../../../factory/483-keep-recording-600-ms-after/questions.md), [Hex research](../../research/hex/03-audio.md))
- **A dictation with no speech in it never reaches the model.** Why: Parakeet wrote "Yeah." for 0.3 to 0.5 s of room noise and "Mm-hmm." for the start sound, and pasted it. Why not drop the word after the model: "yeah" is a real word, and the speech check still keeps a one-word "Yes" or "Hi". ([PR #513](https://github.com/dhruvsaxena1998/myna/pull/513))
- **Load at launch, warm up after each load and after 60 idle seconds, run on one top-priority thread, and keep the model loaded by default.** Why: Hex does these four, and they remove the wait for a load, the Metal shader compile and paged-out weights from the first words. Why not the fast priority on the threads Myna already started: the owner chose Hex's own long-lived thread. ([spec](../../../factory/482-speech-to-text-on-its-own/spec.md), [Q1](../../../factory/482-speech-to-text-on-its-own/questions.md), [Hex research](../../research/hex/01-engine-speed.md))

- **Two shortcuts, Dictate and Dictate with cleanup, in place of a cleanup switch.** Why: you can skip cleanup on any one dictation, even when cleanup is set up. Why not a cleanup switch: it would turn cleanup on or off for every dictation at once. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d08f114a54700c809a3a2e12bdf7cfee16e088b2), [issue](https://github.com/dhruvsaxena1998/myna/issues/54), [note](../../local-ai/issues/13-cloud-stt-endpoint.md))
- **A dictation from the menu stops by itself after 5 minutes.** Why: a dictation has a limit, so a forgotten one ends. Since #490 audio over 30 s is cut at pauses into pieces before Parakeet reads it, and since #518 the chunks path cuts it while you talk. ([commit](https://github.com/dhruvsaxena1998/myna/commit/70815a989a6759b7a3bf35fc0bd6dbf1495ef750), [plan](#plan-history))
- **No Tap mode: hold, or tap twice to lock.** Why: the double-tap lock covers hands-free dictation, and Hex has no Tap mode either. Why not keep Tap mode: it was a second way to do the same thing. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q45](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **A press starts at once, and a quick tap ends silently unless a second press locks it.** Why: the start sound plays when you press, and a double tap plays it once. Why not Hex's 0.3 s discard of a short press: a double tap then started two dictations and played two start sounds. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q44](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **The lock takes hold when the second press of a double tap is let go, as in Hex.** Why: a second press can be the start of another shortcut on the same modifiers, such as ⌥ then ⌥D for cleanup, and that key then starts its own shortcut. Why not lock at the second press, as round 5 did: ⌥D typed ∂ into the app and a locked dictation kept recording. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q47](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **Count as a tap under runs from 0.1 s to 0.5 s.** Why: at 0 s no tap exists, so the lock can never happen, and above 0.5 s a press where you talked is dropped as a tap. Why not keep 0 to 2 s with a note: the setting would still offer times that break the lock or lose speech. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q48](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **The recorder saves the side of each modifier you press, with no side choice in Settings.** Why: the key you press says which side you mean. Why not Hex's Left, Right or Either choice: it asks for what the key press already told. ([issue](https://github.com/dhruvsaxena1998/myna/issues/505), [Q43](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **The pill has no Done button: the shortcut or the menu stops a dictation.** Why: a click on the pill would make Myna the active app and take focus from the app you type into. ([commit](https://github.com/dhruvsaxena1998/myna/commit/70815a989a6759b7a3bf35fc0bd6dbf1495ef750))
- **The pill sits at a fixed place, not under the text cursor.** Why: Myna should behave the same in every app. Why not under the text cursor: of the apps tried, only Notes reported the cursor through Accessibility in a form Myna could use. ([commit](https://github.com/dhruvsaxena1998/myna/commit/7f3d36348b0297a5d19e7ebda9766d8909f90d5f))
- **The pill page reports its click rects and its glass rects in one message, `pill_frame`, in layout coordinates.** Why: two messages measured at different times, only when a hand-kept list changed, left buttons that took no click. Why not keep `pill_hit` and `glass_set`: the next value that changes a size would break the buttons again. ([ADR 0008](../../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md), [spec](../../../factory/517-rebuild-the-pill-two-styles/spec.md))
- **One event tap hears every shortcut, as Hex does.** It sees key presses, modifier changes and clicks, compares them with the shortcuts, and stops only a shortcut's key press and Esc during a dictation. Hex's rules for other keys and clicks decide each press, with Myna's own start (Q44). Why: modifiers held alone, sides and fn can't be macOS global shortcuts, which need a key that isn't a modifier. Why not round 1's two systems, the tap for modifiers beside macOS's global shortcuts for keyed ones: trial 1 showed they break where they meet, such as ⌃⌥ and ⌃⌥C saved together and cleanup then never working. Every answer the tap or a Settings change gives goes down one ordered stream to the dictation, so a stop can't overtake the start before it (trial 2 C111). What it costs: a keyed shortcut needs Input Monitoring; Settings can no longer say another app uses a key; and in a password field only fn and modifiers alone work. ([commit](https://github.com/dhruvsaxena1998/myna/commit/e55013d05d67923abd0c187d9075870b0511c5a9), [issue](https://github.com/dhruvsaxena1998/myna/issues/505), [trial 1](../../../factory/505-modifier-only-shortcuts-for-voice/trial-1.md), [Q22](../../../factory/505-modifier-only-shortcuts-for-voice/questions.md))
- **The Dictation language alone decides whether fillers, repeats and numbers run.** Why: the rules stay deterministic. Why not detect the language from the model or the text: the same words could then get different rules. ([issue](https://github.com/dhruvsaxena1998/myna/issues/369))
- **Repeats collapse only for words on a fixed list.** Why: those words are never meant twice. Why not collapse every repeat: words such as "had" and "that" are sometimes meant twice. ([issue](https://github.com/dhruvsaxena1998/myna/issues/367))
- **Numbers below 10, and numbers next to another number or "point", stay words.** Why: dates, times, phone numbers and versions are LLM cleanup's job, so plain dictation never pastes "20 27" or "4 30 pm". ([issue](https://github.com/dhruvsaxena1998/myna/issues/374))
- **Words to remember match whole words exactly, never by sound or near spelling.** Why: a heard-as alias fixes one known mishearing and touches nothing else. Why not fuzzy or sound-alike matching: a near match for Dhruv would also change "I drove home". ([issue](https://github.com/dhruvsaxena1998/myna/issues/368))
- **A second key is its own setting next to the first.** Why: older builds keep working, since they still find the first key and simply ignore the second. ([commit](https://github.com/dhruvsaxena1998/myna/commit/81072368732db1e0ba7db967217404d4f4d88fd0))
- **A save is refused only for a shortcut clash that it brings in.** Why: a user with a clash from an older build could otherwise change no voice typing setting. ([commit](https://github.com/dhruvsaxena1998/myna/commit/4ac79c049d73ee522654dc4059e94a48667191ce))
- **On Parakeet TDT v3 (GGUF), a dictation is cut at pauses while you talk, and each chunk is transcribed then.** Why: the wait after you let go no longer grows with the length of the dictation: only the last chunk is left. Why not a cut every few seconds: a cut inside speech splits a word, so the cut waits for a pause, up to 30 s after the chunk's first speech. ([ADR 0006](../../../adr/0006-dictation-transcribes-in-chunks-while-it-records.md), [Q6](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q7](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- **Any failure on the chunks path falls back to today's path on the whole recording.** Why: no word the mic heard may be lost, and today's path already reads long audio at pauses. Why not rerun only the failed chunk: that is #543's faster fallback. ([ADR 0006](../../../adr/0006-dictation-transcribes-in-chunks-while-it-records.md), [Q2](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q5](../../../factory/518-transcribe-while-you-talk-cut/questions.md), [Q9](../../../factory/518-transcribe-while-you-talk-cut/questions.md))
- **The cut of audio over 30 s goes in front of every local model except Whisper and Desert Ant Voz.** Why: Parakeet dropped stretches of text from long clips read in one call, and cut at pauses it lost nothing. Why not cut every local model: Whisper and Voz read short windows themselves, and Voz lost text when cut. ([Q23](../../../factory/490-speech-to-text-on-transcribecpp/questions.md), [research](../../../factory/490-speech-to-text-on-transcribecpp/research/long-clip-drops.md))
- **When the speech check fails, the cut falls every 30 s.** Why: the dictation still gets its text, with every sample sent. Why not send the audio whole: a long clip read in one call is what drops text. ([Q9](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- **A piece that fails is transcribed once more, and a second failure fails the whole dictation.** Why: one stray failure doesn't cost a long dictation. Why not keep the pieces that worked: the text would come back with a hole in it and no error. ([Q12](../../../factory/490-speech-to-text-on-transcribecpp/questions.md))
- **The mic is resampled to 16 kHz through a low-pass filter.** Why: the s, sh and f sounds stay clear. Why not average the samples, as before: that dulled those sounds and folded high frequencies back as hiss. ([commit](https://github.com/dhruvsaxena1998/myna/commit/c4156527b422d8ea1784be86e8d849e8832bd40d))

## Plan (history)

### Stories
- As a user, I want hold-to-talk on a global hotkey, and a toggle mode, so that short and long dictation both work.
- As a user, I want to change the hotkey in Settings and have it work immediately.
- As a user, I want a small floating pill showing level and state.
- As a user, I want text pasted with my clipboard restored, and a typing fallback for apps that reject paste.
- As a user, I want filler words, stutters and repeats removed and spoken numbers written as digits by rules, and my Words to remember spelled my way.

### Done when
- [x] Default hotkey works; changing it in Settings takes effect without restart
- [x] Pill states: idle, recording, processing, error
- [x] Paste into Notes, a browser field and Terminal; clipboard restored
- [x] Rules cleanup and Words to remember covered by table tests on the model fixtures
- [x] Checked on the real app from a fresh install

### Decisions
- Default hotkey is Option+Space, through tauri-plugin-global-shortcut. Onboarding (story 02) will ask which key to use, fn included.
- Tap to start and stop is capped at 5 minutes. The pill counts down the last 30 s, then stops and pastes. (When this was planned, 5 minutes fit one Parakeet call; since #490 audio over 30 s is cut at pauses into pieces, and since #518 a dictation on Parakeet TDT v3 (GGUF) is cut into chunks while you talk.)
- Tap mode has no Done button (04.3): a click on the pill would activate Myna and take focus from the app being typed into. Pressing the shortcut again stops it.
- The speech-to-text model unloads after 5 idle minutes by default, set under AI & privacy since meetings share it.
- Microphone and Accessibility permissions are rows on the Voice typing page (state, and Allow opens the System Settings pane). Onboarding reuses the same rows.

### Tickets
1. End to end: hold Option+Space → mic via cpal, resampled to 16 kHz mono → active speech-to-text model through `runtime::transcriber` → clipboard paste (arboard plus synthetic Cmd-V), clipboard restored. Voice typing page gets the Microphone and Accessibility rows. Command-layer test: a WAV plus the Fake transcriber gives the pasted text. The model unloads when idle (AI & privacy: right after use, 1, 5 (default), 15 or 60 minutes, or never)
2. Pill: a floating HUD that never takes focus, showing Listening with level bars, Writing…, Added, and errors (no model, no permission, nothing heard). Style (Capsule, Orb, Waveform, Card) and position (bottom centre, top centre, bottom right, top right) are picked on Voice typing
3. Shortcut and mode on Voice typing: the module's on/off switch, a shortcut recorder that re-registers without a restart, Hold to talk or Tap to start and stop, the 5-minute cap with its countdown
4. fn as a shortcut: event tap on modifier changes, plus a check of the 🌐-key setting with the steps to set it to Do Nothing
5. Rules cleanup: pure functions with table tests, between speech-to-text and paste (detail below)
6. Typing fallback: paste method setting (paste, or type it out) and paste delay; checked in Notes, a browser field and Terminal
7. Dictate with cleanup hotkey: starts unassigned and shows "Needs an Endpoint". Blocked by story 10
8. Fresh-install check (human)
9. ~~Pill under the text cursor~~: built, then removed (#104): most apps don't report the cursor, and Myna behaves the same in every app
10. Your words on Voice typing, blocked by 5: the "Your words" group (Language you speak, Tidy up as I talk), heard-as aliases on the Words to remember chips, raw text in Voice typing history with "Copy what I said" (detail below)
11. Voice typing history: store each dictation's trace (#81)
12. A second key for Dictate and Dictate with cleanup (#123): "Add another key" on each shortcut row, for a second keyboard; no key serves twice; stored as new optional settings, so older builds just lose it

### Open questions for you
- none

### Ticket 5: Rules cleanup

Decided in the rules cleanup map (the issue “Rules cleanup for dictation” (milestone Rules cleanup)); each point links the ticket that holds the why.

**Where it runs.** `dictation::text` today only joins the model's segments. After joining: `rules::clean(raw, &Settings) -> String`, where the settings are Dictation language, the Tidy up switch and Words to remember. Pure, no I/O, in its own `rules` module. The raw text and the cleaned text both go to Voice typing history. If the cleaned text is empty, it's "nothing heard": the pill shows the error, nothing is pasted, nothing is saved.

**Contract** (How the rules work (the issue “How the rules work” (milestone Rules cleanup))):
- Precision over recall: a missed filler is fine, a deleted meant word is not.
- Four operations only: delete a listed word, write a spoken number as digits, respell from Words to remember, repair the seam (spacing, commas, sentence-start capital). Never add, reorder or rephrase.
- Works on the joined text split into words with punctuation as separate tokens; patterns read about ±2 tokens; no tagger, no model.
- Order: fillers → repeats → numbers → Words to remember → tidy-up.
- Idempotent: `clean(clean(x)) == clean(x)`, checked over every fixture.
- Lists are compiled in.

**Language and switch** (Rules on non-English dictation (the issue “Rules on non-English dictation” (milestone Rules cleanup)), Rules cleanup switch (the issue “Rules cleanup switch” (milestone Rules cleanup))):
- Fillers, repeats and numbers run only when the Dictation language is English and Tidy up as I talk is on (the default).
- Words to remember always run, in every language, switch on or off.

**Filler words** (Filler list (the issue “Filler list” (milestone Rules cleanup))):
- English list: um, uh, uhm, er, erm, hmm, mm, mhm, ah, oh. Any case, any number of repeated letters ("Ummm", "errr").
- "oh" and "mm" stay when the word next to them is a number (word or digits): "four oh four", "5 mm".
- Never touched: uh-huh, mm-hmm, uh-uh; like, you know, I mean, so, well, basically, actually, right.
- Commas on either side of a removed word go with it; a full stop or question mark never does. A sentence of only filler words goes with its full stop. The next word is capitalised when a sentence-initial filler is removed.

**Repeats** (Repeats and stutters (the issue “Repeats and stutters” (milestone Rules cleanup))):
- Collapse-list: I, we, you, she, they, it, my, our, your, the, a, an, to, of, in, on, at, for, with, and, but, or, if, can, would, should. A run of a listed word collapses to its first copy, case-insensitive.
- Two-word repeats collapse when their first word is listed ("I think I think"). Longer repeats never.
- Commas between copies go; a full stop or question mark between them blocks the collapse.
- A token ending in a hyphen that starts the next word is deleted ("th- the" → "the"), for any word.

**Numbers** (Spoken numbers (the issue “Spoken numbers” (milestone Rules cleanup))):
- `text2num` 2.8.0 (MIT, no AI), English, threshold 10: zero to nine on their own stay words.
- Guard: skip a match that has another number or "point" next to it, and "a hundred"; those stay words (LLM cleanup handles dates, times, phones, versions and decades).

**Words to remember** (What a word to remember does (the issue “What a word to remember does” (milestone Rules cleanup))):
- Case-insensitive, whole words; multi-word entries match as a phrase; spaces and hyphens inside a match are ignored ("post gres" → "Postgres"); a trailing 's is kept. The entry's spelling always wins, sentence start included ("iPhone").
- Heard-as alias `Drove → Dhruv`: replaces the heard form, matched exactly as typed (case-sensitive).
- No fuzzy or sound-alike matching. No entry limit.
- Whisper also gets the entries as its initial prompt (`set_initial_prompt`), newest first, as many as fit in about 224 tokens. Parakeet and Apple Speech take none.

**Table tests.** One row per case; inputs are the fixtures in `.scratch/rules-cleanup/fixtures/{parakeet,whisper,apple}/` plus these:

| In | Out | Why |
|---|---|---|
| Uh so I think we should uh ship it on Friday. | So I think we should ship it on Friday. | fillers, capital |
| Um, so we ship. | So we ship. | comma goes |
| I think, uh, we should | I think we should | both commas go |
| It's very good, uh. | It's very good. | full stop stays |
| Hmm, um. | (nothing heard) | only filler words |
| Ummm, errr, ok | Ok | stretched spellings, capital |
| Error four oh four. | Error four oh four. | oh next to a number |
| It's 5 mm wide. | It's 5 mm wide. | mm next to a number |
| Uh-huh, that works. | Uh-huh, that works. | yes/no sound |
| It was like really fast, you know. | It was like really fast, you know. | discourse words stay |
| I I think the the build is broken | I think the build is broken | listed repeats |
| I, I, think the, the build | I think the build | Apple's commas |
| I think uh I think it works. | I think it works. | filler, then two-word repeat |
| We should, we should talk. | We should talk. | two-word repeat |
| He had had enough. I know that that is true. | He had had enough. I know that that is true. | unlisted repeats stay |
| I know that. That is true. | I know that. That is true. | full stop blocks |
| It's very very good. Bye bye. | It's very very good. Bye bye. | unlisted |
| one two one two | one two one two | first word unlisted |
| th- the build | the build | cut-off |
| e-mail me | e-mail me | not a cut-off |
| We need twenty five servers. | We need 25 servers. | number |
| about fifteen percent more | about 15 percent more | number |
| give me five minutes | give me five minutes | under threshold |
| March third twenty twenty seven at four thirty pm | March third twenty twenty seven at four thirty pm | guard: adjacent numbers |
| version two point four point one | version two point four point one | guard: point |
| a hundred things | a hundred things | guard |
| the one I want | the one I want | not a number |
| post gres and kubernetes's pods | Postgres and Kubernetes's pods | Words to remember |
| iphone is great | iPhone is great | entry spelling wins |
| Ask Drove to deploy. I drove home. | Ask Dhruv to deploy. I drove home. | alias, case-sensitive |
| Ich glaube, er, wir sollten das das machen. (German) | unchanged | not English |
| Uh I I think (switch off) | Uh I I think | switch off |
| kubernetes (switch off) | Kubernetes | Words to remember always |

**Not here:** the settings rows and history UI (ticket 10), LLM cleanup's prompt (story 16), multilingual lists (Phase 2), meeting transcripts.

### Ticket 10: Your words on Voice typing

Built to `docs/index.html` (Settings → Voice typing, Voice typing history).
- **"Your words" group**, above Words to remember:
  - **Language you speak**: a select, pre-filled from the Mac's language, listing the languages the active model understands. Help: "Myna tidies up English. In other languages it keeps your words as said." Apple Speech listens in this language (story 03).
  - **Tidy up as I talk**: a switch, on by default. Help when on: "Removes um and uh and repeated words, and writes numbers like 25 as digits." When off: "Pastes exactly what the model heard. Words to remember still apply."
- **Aliases**: typing `Drove -> Dhruv` in the Words to remember box makes a chip that reads **Drove → Dhruv**. Help adds: "If Myna keeps mishearing a word, type it like Drove -> Dhruv."
- **History**: each entry stores the raw text beside the cleaned text. "Copy what I said" (mic icon) sits next to "Copy again", only when the two differ.
