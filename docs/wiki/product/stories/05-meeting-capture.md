# 05: Meeting recording

Tracked in GitHub: [milestone “05 · Meetings”](https://github.com/dhruvsaxena1998/myna/milestone/9) and [#145](https://github.com/dhruvsaxena1998/myna/issues/145); related: [milestone “Meeting playback”](https://github.com/dhruvsaxena1998/myna/milestone/23), [milestone “Save meetings as Markdown”](https://github.com/dhruvsaxena1998/myna/milestone/22), [milestone “Echo bleed”](https://github.com/dhruvsaxena1998/myna/milestone/20), [milestone “Meeting notes settings overview”](https://github.com/dhruvsaxena1998/myna/milestone/24) and [milestone “Quality of life”](https://github.com/dhruvsaxena1998/myna/milestone/27).
**GitHub:** milestone "05 · Meetings"
**Spec stories:** 16–18, 29
**Depends on:** 01, 03

Start and stop a meeting from the menubar; mic and system audio recorded as separate tracks, then transcribed after stop.

## How it works today

- With meeting notes on in Settings › Meeting notes, a [shortcut](../../../../GLOSSARY.md#shortcuts) (⌃⌥M until the user picks another) or Start meeting notes in the menu bar starts and stops a recording. ([PR #151](https://github.com/dhruvsaxena1998/myna/pull/151), [commit](https://github.com/dhruvsaxena1998/myna/commit/3826d72cfae5e328f7730a3386a7cd083b47fcc2))
- Myna records the mic and the other side of the call as two tracks, and takes the other side from the apps that use the mic. ([PR #152](https://github.com/dhruvsaxena1998/myna/pull/152))
- When Myna can't hear the other people on the call, the pill says so, and the mic keeps recording. ([PR #152](https://github.com/dhruvsaxena1998/myna/pull/152))
- When Slack, Teams, Gather or a browser holds the mic for a call, the pill offers to start notes, and when the call's app lets go of the mic, Myna stops after a 30 second countdown. Two switches in Settings turn these off. ([PR #215](https://github.com/dhruvsaxena1998/myna/pull/215), [commit](https://github.com/dhruvsaxena1998/myna/commit/5b9f8eebd4f4d59dbb6ceb92464f1e4a83ba9f08))
- While a meeting records, the pill, the menu bar and the live card in the Meetings list show the time, with Pause, Resume and Stop. ([commit](https://github.com/dhruvsaxena1998/myna/commit/bf41f3858f0db0c7cb71e224cc6037f5c5977f2c), [commit](https://github.com/dhruvsaxena1998/myna/commit/795a3902b2c3b977d2c3d9a5cc0377b6d77137ed), [commit](https://github.com/dhruvsaxena1998/myna/commit/2eed6233c607835f36bb43c38fefac1fb9bf7de3))
- The switch Show the recording pill hides the pill while recording, and the menu bar still shows the recording. ([PR #233](https://github.com/dhruvsaxena1998/myna/pull/233))
- After Stop, Myna transcribes both tracks into one transcript, the mic as Me and the call as Them, on the local model or an [Endpoint](../../../../GLOSSARY.md#ai) picked under Transcribe with. ([PR #153](https://github.com/dhruvsaxena1998/myna/pull/153), [commit](https://github.com/dhruvsaxena1998/myna/commit/e8d3c0128cbb001b0cdd61cb817528d1b8c7e447))
- After Stop, Myna checks each track for speech window by window and transcribes only the speech, each piece as soon as its window is checked, on the local model and on an Endpoint alike. Each line keeps its time in the recording. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q1](../../../factory/463-send-only-speech-to-stt/questions.md), [Q10](../../../factory/463-send-only-speech-to-stt/questions.md))
- A piece of speech shorter than 0.9 s with its padding is not transcribed. A lone short word passes at normal loudness; a lone short word at about -25 dB and quieter is missed (in a sweep, "Thanks." passed from -20 dB to -24 dB and was missed at -25 dB), and Transcribe again with the local model gets it back. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q16](../../../factory/463-send-only-speech-to-stt/questions.md), [Q25](../../../factory/463-send-only-speech-to-stt/questions.md), [Q26](../../../factory/463-send-only-speech-to-stt/questions.md))
- When the speech check can't run, Myna transcribes that audio as before, and the meeting's note says `Silence wasn't skipped: <reason>`. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q3](../../../factory/463-send-only-speech-to-stt/questions.md))
- Transcribe again with the local model skips the speech check and transcribes all audio that isn't silent, as before, so speech the check missed can be got back. Retry, Transcribe locally and Transcribe again with an Endpoint keep the check. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q24](../../../factory/463-send-only-speech-to-stt/questions.md))
- When a recording stops and an [Endpoint](../../../../GLOSSARY.md#ai) is saved, the pill asks `Transcribe: [Local] [<provider>] · 10 s`, with the default highlighted and the Endpoint's "Sends audio off this Mac" label. A click starts that transcriber; with no click the default starts when the countdown ends. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q2](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q5](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q6](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- The question shows after every stop (the pill, the menu bar, the shortcut, the live card, the call-ended countdown, Stop now, meeting notes switched off), also with Show the recording pill off. With no saved Endpoint, or one whose provider was removed, the write-up starts at once. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q3](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q4](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- A meeting keeps its pick from the pill: Try again and a launch use it, and a meeting with no pick uses the default. Transcribe again clears the pick; Transcribe locally leaves it. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q9](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q12](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- A meeting that a launch finishes gets no question: its pick writes it up, else the default. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q3](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q7](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- While the pill asks, the Meetings list shows the meeting and its page says "Waiting for your pick on the pill · N s", both counting down, with no progress. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q20](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- A call detected while the pill asks ends the question at once: the default writes the meeting up, and the pill offers Start notes. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q21](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- A click on the pill decides that write-up even when Myna can't save the pick, and the meeting's page then says the pick wasn't saved. A pick Myna can't read fails Try again and a launch with the reason, and sends nothing. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q23](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- While Myna writes up a meeting, the pill and the Meetings list show "Writing up your notes…" with its progress, and a failed write-up shows the reason and Try again. ([PR #153](https://github.com/dhruvsaxena1998/myna/pull/153), [PR #154](https://github.com/dhruvsaxena1998/myna/pull/154))
- A meeting that a quit or a crash cut off keeps its audio, and Myna writes it up at the next launch. ([PR #153](https://github.com/dhruvsaxena1998/myna/pull/153))
- The Meetings list in the main window groups meetings by day, and Recent in the menu bar opens the last three. ([PR #154](https://github.com/dhruvsaxena1998/myna/pull/154))
- The Meetings list searches titles, what was said, speaker names and summaries. ([commit](https://github.com/dhruvsaxena1998/myna/commit/c3da4005682ceec9eca358f8a0d646cbd21134a5))
- The user can rename and delete a meeting from the list or from its page, and Clear all deletes every meeting with its audio. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f222162838e79010cb7a8dc9e59e12533e5f4b69), [commit](https://github.com/dhruvsaxena1998/myna/commit/686260932fe6e2a1cf5d200f2b8fe979014fd3e6), [commit](https://github.com/dhruvsaxena1998/myna/commit/ee6af91a1d9f95113cd183f4e1ca5107be686b47))
- A meeting's page shows the transcript in paragraphs, and plays the meeting's audio with the paragraph being said marked; a click on a paragraph's time plays from there, and Space plays and pauses. ([commit](https://github.com/dhruvsaxena1998/myna/commit/26ed85bc0face677a23ea1f2da08c284592f61de), [commit](https://github.com/dhruvsaxena1998/myna/commit/9564abcc585a5478e5141cb5b165d41ad1f071bd), [commit](https://github.com/dhruvsaxena1998/myna/commit/9897787c0c43cbad3f0127ecc53a94be11cca83f))
- When the call plays on the Mac's speakers, the lines the mic heard from the speakers are left out of Me and shown as one row with Include. Meetings recorded before this were checked once. ([PR #231](https://github.com/dhruvsaxena1998/myna/pull/231), [commit](https://github.com/dhruvsaxena1998/myna/commit/8ef13b3c8f7a6ad1a60f251e1a852c879a962250))
- Transcribe again writes a meeting's transcript again from its saved audio, on a model picked for that meeting only. ([commit](https://github.com/dhruvsaxena1998/myna/commit/b58508335a2f65c542570027e02543ec91c76944))
- Save each meeting as Markdown writes each finished meeting, with its summary and transcript, to a folder the user picks, and keeps the file up to date. ([PR #254](https://github.com/dhruvsaxena1998/myna/pull/254))

### Requirements

- A crash or a quit must keep the audio recorded until then: each track goes to disk while it records. ([PR #151](https://github.com/dhruvsaxena1998/myna/pull/151))
- Myna must never start a recording on its own when it sees a call: it only offers. ([PR #215](https://github.com/dhruvsaxena1998/myna/pull/215))
- Lines heard from the speakers, unless the user includes them, must stay out of Copy, the Summary, transcript cleanup and all text sent to an AI provider. ([PR #231](https://github.com/dhruvsaxena1998/myna/pull/231))
- A speech check that fails must never lose speech: that audio is transcribed as before. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q3](../../../factory/463-send-only-speech-to-stt/questions.md))
- Speech that the speech check missed must be possible to get back: Transcribe again with the local model transcribes all audio that isn't silent. ([spec](../../../factory/463-send-only-speech-to-stt/spec.md), [Q24](../../../factory/463-send-only-speech-to-stt/questions.md))
- Myna must never write over a Markdown file that the user changed. ([PR #254](https://github.com/dhruvsaxena1998/myna/pull/254))
- A meeting must never wait for a pick for ever: with nobody at the Mac or a hidden pill, the default starts when the countdown ends. The recording is saved before the question shows. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q2](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q6](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- A click on Local must never send audio to the Endpoint, then or on a later Try again or launch, and one stop must start one write-up. ([spec](../../../factory/478-pick-local-or-cloud-transcription/spec.md), [Q9](../../../factory/478-pick-local-or-cloud-transcription/questions.md))

### Decisions

- **The other side of the call comes from Core Audio process taps.** Why: macOS 14.2, the lowest version Myna runs on, has process taps. Why not a ScreenCaptureKit fallback or a virtual audio driver: with 14.2 as the lowest version, Myna needs neither. ([PR #152](https://github.com/dhruvsaxena1998/myna/pull/152), [plan](#plan-history))
- **The tap takes only the apps that use the mic, never the whole Mac.** Why: music in another app stays out of the call's track. ([PR #152](https://github.com/dhruvsaxena1998/myna/pull/152))
- **Stop on the pill asks once before it ends the meeting.** Why: one stray click must not end a meeting. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2eed6233c607835f36bb43c38fefac1fb9bf7de3))
- **Pause records silence on the mic and leaves out the call's audio and captions.** Why: the meeting's clock keeps its time. ([PR #229](https://github.com/dhruvsaxena1998/myna/pull/229))
- **Lines heard from the speakers are left out of the notes, as muted lines are.** Why: with the call on the speakers, each line of the call also showed as Me. ([PR #231](https://github.com/dhruvsaxena1998/myna/pull/231))
- **The same speech check runs before the local model and before an Endpoint.** Why: locally it saves time, and the model doesn't write words over silence. ([Q1](../../../factory/463-send-only-speech-to-stt/questions.md))
- **The speech check starts at threshold 0.4, minimum speech 250 ms, ranges closer than 2 s joined and 300 ms of padding each side.** Why: quiet speech passes, and a pause inside a sentence stays in. ([Q7](../../../factory/463-send-only-speech-to-stt/questions.md))
- **Each piece is transcribed as soon as its window is checked, with no time limit for the check.** Why: the length of the recording doesn't delay the first piece. Why not check a whole track first: a long meeting would wait before anything is transcribed. ([Q10](../../../factory/463-send-only-speech-to-stt/questions.md), [Q17](../../../factory/463-send-only-speech-to-stt/questions.md))
- **A piece under 0.9 s with its padding is not transcribed.** Why: a click or a cough is not words, and a lone "Thanks." at -20 dB makes a 0.98 s piece, so it passes. Why not 1 s: that word was dropped. Why not a lower threshold so the word also passes at -25 dB and quieter, where the AC49 test asserts it is missed: more noise would count as speech and more minutes would be sent, and that cost can't be measured without real recordings. ([Q16](../../../factory/463-send-only-speech-to-stt/questions.md), [Q25](../../../factory/463-send-only-speech-to-stt/questions.md), [Q26](../../../factory/463-send-only-speech-to-stt/questions.md))
- **Transcribe again with the local model skips the speech check.** Why: it costs nothing, and speech the check missed comes back. Why not a setting to turn the check off: a meeting on an Endpoint still sends only speech, with no new setting. ([Q24](../../../factory/463-send-only-speech-to-stt/questions.md))
- **After a stop the pill asks Local or the Endpoint, for 10 s.** Why: a user with an Endpoint picks per meeting, and nobody at the Mac still gets notes. Why not wait for a click: auto-stop and a hidden pill end meetings with nobody watching. ([Q2](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **Every stop asks, but a launch never does.** Why: the menu bar, the shortcut and the call-ended countdown are how many meetings end. Why not only a stop from the pill: those meetings would never ask. ([Q3](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q7](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **No question without a usable Endpoint.** Why: there is nothing to choose. Why not a disabled cloud button with a hint: it adds 10 s to every meeting for a user who never set one up. ([Q4](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **The question shows no cost estimate.** Why: Myna doesn't have every model's price. ([Q5](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **When nobody picks, the default starts.** Why: the default is what the user set for meetings they don't think about. Why not Local always: a user whose default is the Endpoint would lose it on every unattended meeting. ([Q6](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **A pick is stored with the meeting, in the nullable column `meeting.stt_pick`.** Why: a meeting picked as Local never leaves this Mac without a new action by the user. Why not the default for Try again and a launch: a meeting picked as Local could go to the Endpoint. Why not only in memory: a launch would use the default. ([Q9](../../../factory/478-pick-local-or-cloud-transcription/questions.md), [Q14](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **A pick that can't be saved still decides its write-up, and a pick that can't be read fails it.** Why: a click on Local must never send audio to the Endpoint. Why not fall back to the default: the default can be the Endpoint the user just turned down. ([Q23](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **While the pill asks, the main window says it's waiting, with the seconds left.** Why: the meeting is saved but nothing is written yet, and "Writing up your notes… 0%" said otherwise. Why not the two buttons on the page too: the pick stays in one place. ([Q20](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **A new call's Start notes wins over the question.** Why: recording the next call matters more than the seconds left to pick, and the default is what the user set for meetings they don't think about. Why not keep the question until it ends: the first seconds of the call would go unrecorded. ([Q21](../../../factory/478-pick-local-or-cloud-transcription/questions.md))
- **Playback mutes the mic on the lines that echo the call.** Why: with both tracks summed, each word of the call played twice, about 135 ms apart. ([commit](https://github.com/dhruvsaxena1998/myna/commit/b58508335a2f65c542570027e02543ec91c76944))

## Plan (history)

### Stories
- As a user, I want Start/Stop meeting in the popover whenever Meetings is on, with elapsed time while recording.
- As a user, I want mic and system audio as separate tracks, system audio per process with no virtual driver.
- As a user, I want transcription after stop with visible progress, Me and Them labelled.
- As a user, I want a Meetings window listing my meetings and showing a transcript as a document.

### Done when
- [ ] Start meeting visible in the popover when Meetings is enabled
- [ ] Real call recorded: both tracks on disk, transcript shows Me and Them
- [ ] Progress visible; failure shows a reason
- [ ] Checked against a real meeting on the user's Mac

### Decisions
- UI words follow the design: "Meeting notes" in menus and Settings, "Meetings" in the sidebar (DESIGN.md, open question 1).
- Menubar menu (native NSMenu): a "Meeting notes" section with "Start meeting notes" and its shortcut, the note "Records whichever app is using your microphone.", or disabled with "Meeting notes are off. Turn them on in Settings." While recording: "Stop recording" with the elapsed time, and the menubar icon shows the red dot and timer.
- Settings › Meeting notes: "Use meeting notes" switch; "Start or stop notes" shortcut, ⌃⌥M (default), ⌃⌥N or none. Onboarding (story 02) isn't built, so the System Audio permission row lives on this page, like Microphone and Accessibility on Voice typing.
- Them is the apps that are using the microphone, captured with Core Audio process taps. macOS 14.2 is already the floor, so no ScreenCaptureKit fallback and no virtual driver. Apps that start using the mic after Start are picked up while recording. Myna itself is never tapped.
- Each meeting gets a folder under the data folder with `mic.wav` and `them.wav`, written as they record so a crash or quit keeps the audio. A meeting that was cut off is finished and transcribed on next launch.
- Transcription runs after Stop, per track, in chunks under the Parakeet limit, then merges by time: mic is "Me", system audio is "Them". Splitting Them into people is story 09.
- Progress: the recording pill and the list's live card say "Writing up your notes…" with progress. A failure says why and offers Try again; the audio is kept.
- Recording pill: the design's HUD capsule (red dot, "Recording", timer, "Mic live"). Clicking it does nothing until live notes exist.
- Meeting page: "Untitled meeting", date · time · duration · source app. Until summaries (story 16) the transcript is the document body, with Copy; when 16 lands it moves to the Transcript side panel.
- Not in this story: Mute mic (06), live notes, folders and tags (11), search and chat (16, 17), titles, the summary, cloud speech-to-text (03.6).

- Amended 2026-11-17 by #214: Myna offers to record when a call app holds the mic (Meeting detected / Huddle detected on the pill, never starting on its own), and counts down to a stop when the recorded call's app leaves. Both from Core Audio, no extension; two switches under Meeting notes, on by default.

### Tickets
1. Meeting notes on/off and mic-only recording: Settings page, shortcut, menubar Start/Stop with timer, recording pill, `mic.wav` on disk, meeting saved in SQLite
2. Them track: Core Audio process tap of the apps using the mic, `them.wav`, System Audio permission row, clear error when denied
3. Transcribe after Stop: chunked per track, merged Me/Them, progress, failure reason and Try again, cut-off meetings resumed on launch
4. Meetings in the main window: sidebar entry, date-grouped list, live card, Start notes button, meeting page with the transcript as a document
5. Real meeting check on the user's Mac (human)

### Open questions for you
- Should it compare against Granola/Fathom on the same call as the acceptance test?
