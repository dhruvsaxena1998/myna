## Cycle 13 (focused, then full)

No gaps. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4. Q1 names no numbers; the 250 and 650 ms come from Q37.

### Gaps

No gaps.

The focused part checked cycle 12's changes: Q41, the `[superseded by …]` headings of Q13, Q20 and Q32, and A9's line, which is Q37's answer at `questions.md:23`. The full check then ran every check on the whole pack and worked the timings of AC1, AC2, AC3 and AC8 through `design.md` step 2, the `mic_lag` rule included, against the A2 probe's ranges.

### Notes for the builder

- Some reasoning paragraphs in `questions.md` keep the numbers of their time, such as Q23's "at most 600 ms" and Q28's "112 ms edge". The answers, `spec.md` and `design.md` hold: 250 ms growing to 650 ms, and a 250 ms stop-sound window.
- With the real speech check and sounds off, a stop right as the speech ends waits about 280 to 290 ms, not 250 ms, because Silero keeps a range open up to 160 ms past the speech (`proof.md`, A2). That is within the tail's rules; only the fake check's tests pin 250 to 330 ms.

## Cycle 12

1 gap, 1 fixed by enrich, 0 open.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4. Q1 names no numbers; the 250 and 650 ms come from Q37.

### Gaps

- Consistent, `questions.md` against the pack: Q13, Q20 and Q32 kept answers that Q39 and Q33 replaced with no `[superseded by …]`, and Q10, Q16, Q18, Q19, Q26 and Q36 kept parts (the list of tails, 112 ms, `questions.md:59`, 400 to 520 ms) that later answers replaced. Fixed in Q41.

## Cycle 11

2 gaps, 2 fixed by enrich, 0 open.

### Goal, in my words

- **Goal:** when a dictation stops to become text (letting go of the key, the press that ends a locked dictation, the menu bar's stop or its time limit), Myna keeps the mic open a short tail, 200 ms and up to 600 ms while speech goes on, so a last word still sounding at the stop reaches the pasted text. The stop sound and Writing still come at the stop, and a new press during the tail ends it, so each dictation pastes only its own words.
- **Problem:** today the mic closes the instant a dictation stops, so a word spoken as the key goes up is cut.
- **Not asked:** Tap mode, a setting for the tail, meeting notes, audio from before the press, Esc during the tail cancelling, moving `paste_ms`, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. Q1 names no numbers; the restatement's 200 and 600 ms came from the pack, which Q37 had replaced with 250 and 650 ms (the first gap below).

### Gaps

- Consistent: the pack still gave the tail as 200 ms growing to 600 ms, and Q9's longest tail as 600 ms, after the owner's Q37 answer made them 250 and 650 ms. Fixed in Q39.
- *What changes* and Q37's "the window never drops speech that is still going on", a mic whose audio lags the clock: the first reading came at 250 ms on the clock, when the audio may end short of the stop-sound window's end, so a word still sounding was dropped as the stop sound and the tail ended at 250 ms. The fake mic had no lag, so no criterion caught it. Fixed in Q40.

## Cycle 10

2 gaps, 1 fixed by enrich, 1 open and blocking.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- Consistent, the pack against the owner's Q35: AC8, A10, `STOP_SOUND` and the glossary still said 112 ms after the owner chose 250 ms. Fixed in Q36.
- Consistent, the 250 ms window against Q8 and AC2, AC3: the window now runs past the 200 ms tail, and step 2 drops every range that ends inside it, so speech still going on at the 200 and 240 ms readings is dropped and the tail never grows with sounds on. Asked in Q37, with the cut in Q38.

## Cycle 9

No gaps. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

No gaps.

## Cycle 8

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

1 gap, fixed by enrich. Nothing open.

### Gaps

- Consistent, `design.md` and AC30 against the owner's Q33: the design still kept a list of tails (`Mutex<Vec<…>>`, push, drain, call each), and AC30 and *Must never happen* 2 still said "list", after the owner chose one tail slot. Fixed in Q34, which also says what `stop` does should the tail slot not be empty.

## Cycle 7

1 gap, fixed by enrich. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- Consistent, design step 2 against step 3: step 2 lists each `TailCut` with its dictation's token, step 3 declared the list as `Vec<TailCut>`, so how a tail removes its own entry had no answer. Fixed in Q32.

## Cycle 6

3 gaps, all fixed by enrich. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation whose words get pasted while the last word still sounds, that word is in the text. The stop still feels instant: the stop sound and Writing come at the stop, and a dictation started right after it never puts its start sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation, its time limit included.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc after the stop cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- Testable, AC14 against `design.md` step 3: AC14 said the old clip holds no sample from after the press, but `start` cuts the tail only after its checks and `front`, so the old clip keeps a few milliseconds after the press and no test could pass it. Fixed in Q29.
- One source, which recording takes new audio: step 2 said `stop` takes the slot, then clears `live`, the reverse of the *One source* note and of today's code. Fixed in Q30.
- One source, the clip's end after a tail cut: kept in the limit and in the buffer's length, so a buffer appended while the cut is made could pass AC16's length. Fixed in Q31.

## Cycle 5

1 gap, fixed by enrich. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation that becomes text while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come when the dictation stops, and a dictation started right after it never mixes its sound or words into the old one.
- **Problem:** today the mic closes the moment a dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc during the extra listening cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. The menu dictation's time limit, which Q1 doesn't name, comes from Q4 ("every stop that turns the clip into text"). Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- One source, the stop-sound window: `latest` gave no end position, so the tail would place a window's ranges against the stop with a second call of `heard`, which may count a later mic buffer, and a range near the 112 ms edge could fall on the wrong side. Fixed in Q28.

## Cycle 4

3 gaps, all fixed by enrich. Nothing open.

### Goal, in my words

- **Goal:** when a person ends a dictation while the last word still sounds, that word is in the pasted text. The stop still feels instant: the stop sound and Writing come when the key goes up, and a new dictation can start right away without mixing into the old one.
- **Problem:** today the mic closes the instant the dictation stops, so a word still being spoken is cut. This hits every dictation that stops to become text: Hold, a locked dictation and the menu bar's dictation.
- **Not asked:** Tap mode's stop, a setting for the tail's length, meeting notes, audio from before the press, cancelling a dictation with Esc during the tail, live speech-to-text.
- **Unsure:** none found in spec, design and context alone.

Compared with Q1: no difference. Q1's stops, the stop sound and Writing at the stop, no tail for Esc while recording or a quick tap, the press during the tail and `audio_ms` all match. Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- Consistent, one source: "when sounds are on" in `design.md` step 2 allowed two readings, the dictation's `sounds` from its start or the setting at the stop; the second lets a stop sound that played grow the tail. Fixed in Q25.
- One source: the *One source* note said a start always finds the old dictation or its `TailCut`, but a quick tap's stop lists none. Fixed in Q26.
- Assumptions: running each speech-check reading on a helper thread relied on `SpeechCheck` being `Send`, which *Assumptions* didn't list. Fixed in Q27.

## Cycle 3

5 gaps, all fixed by enrich. Nothing open.

### Goal, in my words

**Goal:** When someone ends a dictation whose words get pasted (letting go of the shortcut, the press that ends a locked dictation, the menu bar's stop or its time limit), the word they were still finishing is in the text. The stop sound and Writing still come the moment they stop. Esc while recording, a quick tap, a drop and a discard behave as today.

**Problem:** Myna closes the mic the instant a dictation stops, so a word still sounding as the key goes up is cut. It hits everyone who dictates with Hold, a locked dictation or the menu bar.

**Not asked:** Tap mode's stop (#538), a setting for how long Myna keeps listening, meeting notes, audio from before the press, Esc during the extra listening cancelling the dictation, moving where `paste_ms` starts, keeping a dictation across a quit.

**Unsure:** none that spec.md, design.md and context.md leave open on their own.

Compared with Q1: no difference. Q1 doesn't name the menu dictation's time limit as a stop; Q4's answer ("every stop that turns the clip into text") covers it. Q1's "nothing is recorded before the press" is in *Not asked*.

### Gaps

- Consistent, how the code behaves: `design.md` said existing tests keep their values but for one pill change, yet `audio_ms` at `session.rs:974`, seven exact `heard` lengths and a 20 ms wait at `session.rs:1850` all change with the tail. Fixed in Q20.
- Consistent, the wiki: "quick tap" on `04-dictation.md` means the shortcut's tap (a drop or a lock), and AC29 would have written the spec's quick tap there under the same words. Fixed in Q21.
- Format, *Must never happen* 5: the state "a quick tap whose mic never opened" and its AC31 were not listed. Fixed in Q22.
- Complete, a second press: the meeting notes key during the tail was neither covered nor out of scope. Fixed in Q23.
- Complete, partial failure: a mic whose `finish` never returns now leaves Writing on the pill, where today it leaves Listening; neither covered nor out of scope. Fixed in Q24.

## Cycle 2

3 gaps, all fixed by enrich. Nothing open.

### Goal, in my words

**Goal:** When someone ends a dictation that becomes text (letting go of the shortcut, the press that ends a locked dictation, the menu bar's stop or its time limit), the last word they were still saying is in the pasted text. The stop sound and Writing still come the moment they stop, and Esc while recording, a quick tap, a drop and a discard behave as today.

**Problem:** Myna closes the mic the instant the dictation stops, so a word still sounding when the key goes up is cut. It hits everyone who dictates with Hold, a locked dictation or the menu bar.

**Not asked:** Tap mode's stop (#538), a setting for the tail, meeting notes, audio from before the press or an always-open mic, Esc during the tail cancelling, moving where `paste_ms` starts, keeping a dictation across a quit.

**Unsure:**
- How long the mic keeps listening: the issue's title says a fixed 600 ms; the spec says 200 ms, growing to at most 600 ms while speech goes on. The spec's reading is the one the pack carries (Q8).
- What the pill shows when a new press comes during the tail: the new dictation's Listening, or the old dictation's later states over it. The spec puts the second in *Out of scope* (Q15).

Compared with Q1: no difference. Q1 doesn't name the menu dictation's time limit as a stop; Q4's answer ("every stop that turns the clip into text") covers it.

### Gaps

- Consistent, how the code behaves: the quick-tap path read `heard`, which is 0 for a mic that never opened, and showed Idle whatever `finish` returned; today `stop` shows that error (`session.rs:475`). Fixed in Q17 (AC31).
- Try to break it, *Must never happen* 2, a start as the tail ends: the tail left the list before the mic closed, so a start in between found nothing to cut and its start sound could reach the old clip. Fixed in Q18 (the tail cuts itself first; AC30, design step 5).
- Assumptions: `latest` resampling only the newest frames was not listed (A12, settled), and A9 pointed at the wrong line of `questions.md`. Fixed in Q19.

## Cycle 1

7 gaps, all fixed by enrich. Nothing open.

### Goal, in my words

- **Goal:** When a dictation stops so its words can be pasted, the word the user is still finishing as the key goes up ends up in the text. The stop sound and Writing still come the moment the key goes up, and cancelling or a quick tap stay instant.
- **Problem:** Myna closes the mic the instant a dictation stops, so the end of the last word is lost. This hits everyone who dictates with Hold, a locked dictation or the menu bar.
- **Not asked:** Tap mode's stop, a setting for how long Myna keeps listening, meeting notes, listening before the press, Esc during the extra listening cancelling the dictation, moving where `paste_ms` counts from.
- **Unsure:** none found that the pack leaves open on reading spec.md, design.md and context.md alone.

Compared with Q1: no difference. The pack adds the menu dictation's time limit as a stop, which Q4's answer ("every stop whose clip becomes text") covers.

### Gaps

- Try to break it, *Must never happen* 2, a start that takes the slot after `stop` releases it but before the tail is listed: the old tail is never cut, so the start sound and new words go into the old clip. Fixed in Q10 (design order, *One source* note, AC30).
- One source: the recording that takes new audio lives in the slot, `live` and the list of tails, with no note on the point of change or the order of writes. Fixed in Q10.
- Consistent: the term "Cut" and the type `Cut` clash with #490's `runtime::Cut` and "the cut" in `session.rs`. Fixed in Q11 (Tail cut, `TailCut`).
- Consistent: `design.md` said existing pill tests keep their values, but the mic-failure case at `session.rs:1155` gains a Writing. Fixed in Q12 (AC25 and design name it).
- Assumptions: A9 said Q9 was open; the owner answered it. Fixed in Q13.
- Complete: quitting during the tail, and the old dictation's pill showing over the new one's Listening after a press during the tail, were neither covered nor out of scope; AC24's "its pill ends on Added" was unclear in the press states. Fixed in Q14 and Q15.
- Assumptions: the stop sound's recorded end inside the 112 ms window, and the shared speech-check lock (`vad.rs:19`), were not listed. Fixed in Q16 (A10 probe needed, A11 settled).
