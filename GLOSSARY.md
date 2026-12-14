# Myna

A macOS app with two modules, Dictation and Meetings, that turns speech into text and meetings into transcripts, summaries and chat, on the Mac by default.

## AI

**AI provider**:
Where Myna sends text for an LLM to answer: summaries, chat, cleanup, and classification prompts. It is an Endpoint, an Agent or a Decision API; Myna runs no LLM itself.
_Avoid_: cloud provider, LLM provider, backend

**Endpoint**:
Any OpenAI-compatible URL the user points Myna at, whether it is a cloud service (OpenAI, Anthropic, OpenRouter) or a server the user runs themselves (Ollama, LM Studio, oMLX). Myna does not run or manage what is behind it.
_Avoid_: cloud provider, local server, custom provider, built-in model

**Agent**:
A coding-agent CLI the user has installed and signed in to (Claude Code, Codex, OpenCode, Pi), which Myna runs headless under a macOS sandbox with its own tools off, so the work uses the user's own plan.
_Avoid_: ACP, subscription, harness, CLI provider

**Decision API**:
A typed classification service with its own wire format (Jev, OpenAI Decisions, or OpenRouter's decision models), used only for Decision tasks.

**Decision task**:
A short classification Myna asks while processing: folder suggestion, muted-segment triage, screenshot relevance.

**Preset**:
A named Endpoint with its base URL filled in.

**Main model**:
The AI provider and model that Summary and Chat use unless a feature overrides it.

**Fast model**:
The AI provider and model for quick text jobs (cleanup), and for Decision tasks when no Decision provider is set.
_Avoid_: cheap model, small model

**Decision provider**:
Where Myna sends short classification questions (keep this screenshot? include this segment? which folder?). It is a Decision API, an Endpoint, or an Agent, and falls back to the Fast model when unset. Has its own page in Settings.
_Avoid_: classifier, router

**Transcript tools**:
The read-only lookups Chat's model uses to see a meeting (search the transcript, read a time range, get screenshots near a time), bound to one meeting. Chat never receives the whole transcript.
_Avoid_: RAG, retrieval, MCP tools

**Summary template**:
The named instructions that shape a meeting's Summary (Recap, Action items, Decisions, or the user's own). A folder can set its own.
_Avoid_: prompt, format, preset

**Chunk notes**:
The template-free notes Myna takes from each part of a transcript (points, decisions, action items, with times), which a Summary template turns into the Summary and Chat reads too.
_Avoid_: partial summary

**Chat digest**:
A short summary of earlier Chat exchanges, sent to the model in their place so the conversation stays small. The exchanges themselves stay visible.
_Avoid_: summary, compaction, memory

**Dictation session**:
The part of Myna that runs one dictation, from the shortcut to the paste: the checks before recording, the recording, transcription, rules cleanup, the paste and what the pill shows. It also keeps the speech model loaded between dictations and frees it after the idle time. It reaches the Mac only through one port, so tests run it with a fake.
_Avoid_: dictation flow, dictation handler

**Dictation chunk**:
A part of one dictation's audio, cut while the dictation records (the key held, or a locked or menu dictation running), at a pause or, with no pause, 30 s after its first speech, and transcribed on its own while you talk. The last chunk runs from the last cut to the end of the tail and is transcribed at the release. Only Parakeet TDT v3 (GGUF), with Transcribe while you talk on (#518).
_Avoid_: chunk notes (a meeting's), piece (today's cut of audio over 30 s), segment

**Tail**:
The audio the mic records after a dictation stops to become text: 250 ms, or longer while the speech check hears speech, until 160 ms of quiet and at most 650 ms after the stop. Esc while recording and a stop with under 0.25 s of audio have none. A press during the tail ends it.
_Avoid_: hangover, post-roll

**Meeting session**:
The part of Myna that runs one meeting recording, from the shortcut to the write-up: the checks before recording, the clock and the "can't hear the others" warning while it runs, stopping and keeping it, writing the notes up, trying again, finishing meetings cut off by a quit, and what the browser add-on reports during the call. It owns the app's recorder and reaches the Mac only through one port, so tests run it with a fake.
_Avoid_: meeting flow, meeting handler

**Follow-up**:
The steps after a meeting is transcribed, in order: LLM cleanup of the transcript, the title, then the Summary; and Regenerate, the Summary again on a template and model picked for one run. Each step reports how it goes to the windows. It reaches the app only through one port, so tests run it with a fake.
_Avoid_: post-processing, pipeline, after-steps

**Rules cleanup**:
The deterministic pass that removes filler words, collapses repeated words, writes spoken numbers as digits and applies the user's words to remember. It only deletes listed words, writes a number in digits, respells words the user listed, and repairs the gap left behind; it never adds, reorders or rephrases. It is on by default and the user can switch it off for dictation; words to remember always apply. It needs no AI provider.

**Filler word**:
A hesitation sound with no meaning (um, uh, er, hmm) that rules cleanup removes from dictation. Words like "like", "you know" or "so" are not filler words; rules cleanup leaves them.
_Avoid_: filler for discourse words, disfluency

**Dictation language**:
The one language the user says they dictate in. It decides which filler words and repeats rules cleanup removes; a language without lists gets none removed.
_Avoid_: locale, detected language

**Word to remember**:
A name or special word the user lists so dictation spells it their way, optionally with the wrong form the model tends to write instead (heard as).
_Avoid_: dictionary, personal dictionary, vocabulary, custom words

**LLM cleanup**:
The optional pass after rules cleanup that has a model fix punctuation, capitals and slips in dictation or in a meeting transcript, without changing what was said. In dictation it runs only from the Dictate with cleanup shortcut, never the plain Dictate one.
_Avoid_: polish, rewrite, AI cleanup

**Style**:
A named dictation cleanup prompt tied to a set of apps, used when one of those apps is in front at the moment dictation starts.
_Avoid_: mode, tone, preset

**Off-device**:
True when a request goes to a host other than this Mac's loopback address, including another machine on the LAN. Off-device features carry the "sends text off this Mac" pill.
_Avoid_: cloud, remote

## Shortcuts

**Shortcut**:
A key or key combination, set in Settings, that runs one action from any app: Dictate, Dictate with cleanup, or starting and stopping meeting notes. One key runs one action. Myna's one event tap hears every press, and the Shortcuts module decides which action a press runs. Voice typing's shortcuts can be modifiers held alone, such as ⌥ or ⌃⌥.
_Avoid_: hotkey, keybinding

## Updates

**Channel**:
Which releases a Myna install is offered: stable gets stable releases only, beta gets betas and any newer stable release. A new install starts on the channel of the build it came from.
_Avoid_: track, ring, pre-release mode

**Update mode**:
How much Myna does by itself about a new release: check only, check and download, or off (only the "Check for updates" button checks).
_Avoid_: auto-update setting

## Stats

**Stats for nerds**:
An Experimental page that shows, for each dictation, the text after every step of the dictation pipeline and how long each step took, plus per-model and per-rule numbers, so the user can judge which speech model and which cleanup rules serve them.
_Avoid_: stats dashboard, analytics, debug page

**Step**:
One stage a dictation's text passes through on its way to being pasted: speech-to-text, rules cleanup, LLM cleanup or a Style. More steps can be added. Not a factory stage, the `stage` of a factory job.
_Avoid_: stage, pass, phase

**Trace**:
The record of one dictation that reached speech-to-text, whether or not it was pasted: the speech model, the app in front, the audio length, how it ended, and the text after each step with the time that step took. It keeps no audio. Voice typing history and Stats for nerds both read it; deleting a history entry deletes its trace.
_Avoid_: log, event, debug info

**AI log**:
Experimental: the record, kept on this Mac, of every call Myna made to an AI provider, with the prompt as sent and the reply as it came back. Not a Trace.
_Avoid_: request log, debug log

## Factory

**Job log**:
A factory job's local record of events, `factory/state/<id>/log.jsonl` in the main checkout: one JSON line per event, with numbers, times and names, never the text of a message, a reply or a tool. Hooks write it once a Claude Code session claims the job. Not a **Trace** or an **AI log**, which are records of the app.
_Avoid_: trace, AI log, usage records

**Claim**:
The foreman's statement that its Claude Code session works on a factory job, made with `pnpm factory:claim <id>`. Until a session claims a job, the hooks write nothing to its job log. One Claude Code session holds a job at a time: a claim takes the job from every other session, and a claim of another job moves the session to it. Not a **Dictation session** or a **Meeting session**.
_Avoid_: lock, checkout

**Owner wait**:
The time a factory job waits on the owner: the foreman's turn has ended and no subagent of the job runs, until a message the owner typed, a claim, or the `stop` of an owner's `!` command. Such a wait that ends with any other message, such as a subagent's report, is **Machine time**. It is broken down by the job's `waiting` reason at each factory stage. The ledger computes it from the job log.
_Avoid_: idle time, blocked time

**Machine time**:
The time of a factory job that the job log shows as the factory's own work: the foreman's turns, the subagent runs with a start and a stop, and the waits that end with a message the owner didn't type or a subagent start. Time the log can't place in owner wait or machine time is `unknown` in the ledger.
_Avoid_: working time, busy time

**Step commit**:
A commit the foreman makes on a factory job's branch after a factory step, with the pack and a `Factory-Stage: <stage>` trailer. Builder, test-writer and diagnosis commits are not step commits. Not a **Step** of a dictation.
_Avoid_: stage commit, pack commit

**Ledger**:
A factory job's numbers, `ledger.md` in its pack: minutes per stage, owner wait, machine time, tokens and cost, the pack counts and the size of the change. `pnpm factory:ledger <id>` computes it in step 7, and the foreman commits it before the merge. It holds numbers only, with the head commit it was computed from, and is stale when the branch moved past that commit. Not the **Job log**, which it reads.
_Avoid_: report, metrics, stats

**Partial**:
A mark on a ledger number whose events may not all be recorded. The number is then the sum of what was recorded, a lower bound, never a guess.
_Avoid_: incomplete, estimated

**Event**:
One line of the job log: a `claim`, a `stop` (the foreman's turn ended, with its token counts from the Claude Code transcript, not a meeting's transcript), a `prompt`, or an `agent-start` or `agent-stop` (a run of a subagent the foreman started, not an **Agent**). Not a **Trace** or an **AI log** entry, and not an **Add-on event**.
_Avoid_: trace, log entry

## Learning

**Correction**:
A change the user makes to text Myna pasted, after the paste, inside the pasted part. Text typed before or after the pasted part is not a correction.
_Avoid_: edit (a rule's change), feedback (a 👎)

**Correction rate**:
The share of a dictation's pasted text the user changed through corrections: 0% untouched, 100% rewritten.
_Avoid_: accuracy, error rate

## Browser add-on

**Add-on protocol**:
The messages and audio frames on the browser add-on's socket, in both directions. `tests/extension/protocol.json` defines them, and Myna's tests and the add-on's tests both check their code against that file.
_Avoid_: API, wire format

**Add-on event**:
What the add-on module reports to the app, as one enum: connected, selectors changed, disconnected, mute, caption, captions unavailable and the tab's start, audio and stop. The app handles every event in one match.
_Avoid_: add-on message, callback
