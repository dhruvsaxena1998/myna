---
tier: high
blocking: [F6, F7]
findings:
  F6: blocking
  F7: blocking
---

## Verdict

Tier: **high**, as in round 1. Round 2 changed docs and screenshots only: `git diff 989a3c16..eb3b58bd -- src src-tauri tests` is empty.

Blocking: F6 and F7. Both are in code from round 1, found in round 2 while taking the screenshots. Round 2 is `max_rounds`, so the owner decides how to go on.

- F6: a Stop? button turns grey while the pointer is over it.
- F7: in the Transcribe question, the words of the button next to the Off Mac chip sit higher than the words of the other buttons.

Round 1's F1 and F2 are fixed: `04-dictation.md` describes the status element, and `05-meeting-capture.md` names the Meetings list's own words.

Follow-ups: none new; #588 still holds round 1's.

## Frozen tests

No test file changed in round 2. The script's two `removed` lines are round 1's false alarms (`review-1.md`, *Frozen tests*).

## Spec

F1 and F2 of round 1 are fixed, as the diff of the two wiki pages shows. No new finding.

## Standards

No changed code.

## Correctness

The foreman ruled these two; neither came from a reviewer agent.

### F6: A Stop? button turns grey while the pointer is over it
- axis: correctness
- where: src/lib/Pill.svelte:189
- failure: `.b:hover:not(:disabled)` (specificity 0,3,0) outweighs `.b.danger` (0,2,0), so on hover the red Stop?, the second press that stops the recording, takes the plain button's grey. The builder of round 2 found it. The prototype has no hover state.
- impact: the button that ends a recording loses its warning red just before the click — the user — normal use
- source: none
- ruling: blocking

### F7: The words of the button beside the Off Mac chip sit high
- axis: correctness
- where: src/lib/Pill.svelte, the `.prov` and chip rules; exhibits/pill-capsule-meeting-dark.png, rows Transcribe, Local first and Transcribe, provider first
- failure: In both Transcribe rows the button that holds the chip ("Whisper" with Off Mac), and "Local" beside it, draw their words a few points higher than "Skip" and than the prototype's buttons. The foreman saw it in the screenshot.
- impact: the Transcribe question's buttons look misaligned — the user — each time a meeting with an off-device Endpoint ends
- source: AC19
- ruling: blocking

## Manual checks

- AC19 (Capsule beside the prototype): the dictation sheet signed off by the owner. The meeting sheet waits for round 3's icon (Q29), which the owner asked for after checking it.
- AC20 (Waveform beside the prototype): the dictation sheet signed off by the owner; the meeting sheet waits for round 3. The flat Listening trace is the fixture's: it sends no mic level, and `tests/pill.spec.ts:150` shows the trace follows `dictation-level`.
- AC53 (Settings preview, both styles, light and dark): signed off by the owner.
