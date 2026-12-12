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
