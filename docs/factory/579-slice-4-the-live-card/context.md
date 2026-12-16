# Context

## Decisions and ADRs

- [Q1](questions.md): the goal the owner confirmed: the card with the last three lines during the hold, and the pill unchanged with the pill's switch off.
- [Q2](questions.md): no motion in this slice but the dots; the card's spring and the line's fade-in are #586's. AC8 and AC9 follow it.
- [Q3](questions.md): a long line shows its last two rows, with no "…". The prototype's code differs, and the spec records it. AC5 follows it.
- [Q4](questions.md), [Q5](questions.md): the card closes when the pill leaves Listening, and there is no card while `lines` is empty. AC6 and AC7 follow them.
- [Q6](questions.md): the card is hidden from VoiceOver. AC10 follows it.
- [Q7](questions.md): the Settings preview's stage keeps its height and draws no card. AC16 follows it.
- [Q8](questions.md) to [Q11](questions.md): #576's shared decisions: the prototype is the design, the fill is flat, the window is 480 × 170 and never resizes, and the two existing keys keep their names and values. Q12 to Q14 replace the "nothing new is stored" of Q11 for one key.
- [Q12](questions.md) to [Q14](questions.md): the switch "Show your words as you talk": in the pill's settings, stored as `pill_live_text`, and it changes only what the pill draws. AC12 to AC14 and AC17 follow them. Q13's "can't be switched on" is replaced by Q23.
- [Q23](questions.md): the pill's switch is hidden, never greyed out: it shows only while "Transcribe while you talk" is on and the model can do it, it is on by default, and a hidden row keeps its stored value. It replaces Q13's second half, Q15 and Q16. AC15, AC20 and AC21 follow it.
- [Q24](questions.md): "Transcribe while you talk" is hidden for a model that can't do it, where #518 (Q33) greys it out. AC25 follows it.
- [Q25](questions.md): a dictation starts with the usual pill, and the card shows at the first text. It confirms Q5.
- [Q17](questions.md): the job stays one PR: the card ships with its switch.
- [Q18](questions.md): the pill draws no card until it has read a look. AC23 follows it.
- [Q19](questions.md): Settings keeps the look it shows in step with each save; `design.md`, *One source* names the order of the writes. AC22 follows it.
- [Q20](questions.md): the two existing tests that the new argument of `pill_look_set` changes.
- [Q28](questions.md): the row's element inside `.hud` has the class `strip`, not `row`, which the Settings page styles. `spec.md` A15 and A22, and `design.md` follow it.
- [Q29](questions.md): AC3's Capsule case is the row of a menu dictation with the longest Shortcut, the one that is wider than 400 points. AC3 and A18 follow it.
- [`proof.md`](proof.md): the first proof run. A1, A2 and A17 hold; A15 and A18 were wrong as written.
- [Q21](questions.md), [Q22](questions.md): criteria made testable (AC3, AC5, AC8, AC15 split into AC15, AC20 and AC21), the card in the last 30 s and during a meeting (AC24), and the words added below.
- [#579](https://github.com/dhruvsaxena1998/myna/issues/579): the issue. Its criterion "Reduce Motion: the card changes size with no motion" holds in every mode here (Q2).
- [#576](https://github.com/dhruvsaxena1998/myna/issues/576), *Shared decisions*: the source of Q8 to Q11.
- [#517](https://github.com/dhruvsaxena1998/myna/issues/517), *The live card*, *Motion*, *The window*, *Accessibility*, *Testing Decisions*: the full design. This job builds *The live card* without its springs.
- [`docs/factory/518-transcribe-while-you-talk-cut/spec.md`](../518-transcribe-while-you-talk-cut/spec.md), AC45 to AC47 and AC65: what the lines event carries, when `more` is true, and that no lines go out after a failure or after the stop. Its AC5 and Q33 grey the "Transcribe while you talk" switch out for a model that can't do it; Q24 of this job replaces that part with a hidden row.
- [ADR 0006](../../adr/0006-dictation-transcribes-in-chunks-while-it-records.md): a dictation is transcribed in chunks while it records. The lines are the chunks' texts. This job relies on it and doesn't change it.
- [ADR 0008](../../adr/0008-pill-reports-its-rects-in-one-message-per-frame.md): the page reports its click rects in one `pill_frame` per frame. The card adds no rect (AC11).
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: settings keys are added, never renamed or reused, and data written before a new key still loads. `pill_live_text` is added, and a missing row reads as on (AC17, AC18).
- [`AGENTS.md`](../../../AGENTS.md), *Shipping*: a user-visible feature updates `README.md` and its wiki page in the same commit.
- [`.claude/skills/factory-review/risk.md`](../../../.claude/skills/factory-review/risk.md): the Stored data row (high), and the IPC and Shared frontend state rows (medium) match.
- [`04-dictation.md`](../../wiki/product/stories/04-dictation.md), *How it works today*: the lines on the pill's row, its window, the status element, Transcribe while you talk and the lines event "the pill doesn't draw yet".

## GLOSSARY.md terms

- [Dictation chunk](../../../GLOSSARY.md#ai): a line of the card is one chunk's text.
- [Dictation session](../../../GLOSSARY.md#ai): it sends the `listening` state and the lines event. This job doesn't change it.
- [Tail](../../../GLOSSARY.md#ai): the pill shows Writing during it, so the card is already closed.
- [Shortcut](../../../GLOSSARY.md#shortcuts): holding it is the hold; the Listening row shows its keycaps.
- [Style](../../../GLOSSARY.md#ai): in `GLOSSARY.md` this is a cleanup Style. The pill's Capsule and Waveform are the *pill's style* in this pack, and the Settings row is named Style.

`GLOSSARY.md` has no entry for the pill, its row, its Position or its card. The words below are this job's.

## Code

- `src/routes/pill/+page.svelte`: the listeners (line 152 on); `dict`, `on` and `cur`, the state the pill shows (lines 16 to 48); the look read at the start (line 144) and on `pill-look` (line 187); `measure()`, the click rects (line 207); the `Pill` element and the status element (lines 226 to 229); the `.spot` rules per Position (lines 235 to 244). It doesn't listen to `dictation-lines` yet.
- `src/lib/Pill.svelte`: the row. `.hud` (line 116, CSS line 132) is the flex row and the pill's box today; the row heights are at lines 134 and 135; the trace's space `.grow` exists only in Waveform's voice states (line 121).
- `src/lib/pillState.ts`: `Look` (line 6), `Shown` and its `listening` state without `id` (line 10), `shown()` (line 55), `slots()` (line 125), `words()` for the status element (line 136). Used by the pill route and the Settings route.
- `src/lib/PillLook.svelte`: the pill's settings: Style, Position and the preview; `save` calls `pill_look_set` with the whole look (line 18); the stage is 128 px high (line 51).
- `src/routes/settings/+page.svelte`: `voice` (line 67), `saveLive` (line 119), `sttPick` (line 153), `PillLook` on the Listen page (line 302), the "Transcribe while you talk" row on the Understand page (lines 331 to 338), greyed out today when `can` is false (line 337).
- `tests/voice.spec.ts`: the test of that row (line 787), with its three greyed-out cases (lines 818 to 833) and `models(live, active)` (line 789), which builds the model list with a picked model that can or can't.
- `src-tauri/src/pill.rs`: `Look`, `look` and `set_look` (lines 21 to 40); `listening_payload` with `id` (line 474); `lines` and `lines_payload` (lines 479 to 487); the look's tests (line 566 on).
- `src-tauri/src/lib.rs`: `pill_look_get` (line 518) and `pill_look_set` (line 523), which sends `pill-look` (line 530).
- `src-tauri/src/storage.rs`: `read_switch` (line 136) and `write_switch` (line 151): a switch is stored as `1` or `0`, and a missing row reads as the default. Unchanged.
- `src-tauri/src/session.rs`: Listening shown with the dictation's id (line 672); Writing shown at the stop (line 745); the read loop that sends the lines, and stops after a failure and after the stop (lines 1040 to 1049). Unchanged.
- `src-tauri/src/voice.rs`: `voice_live` read with a default of on (line 155). Unchanged.
- `tests/commands.node-test.mjs`: `UNREAD` (line 344 on), the calls whose arguments the test can't read; it lists `PillLook.svelte`'s `pill_look_set` (line 354).
- `src/routes/settings/+page.ts`: the look read once in the page's load (line 33).
- `design/tokens.css`: the app's one global stylesheet, loaded in `src/routes/+layout.svelte` (line 2). Its rule `.prefs .row` (line 301) styles every `.row` inside Settings, the preview's pill included.
- `tests/pill-fixture.ts`: `openPill`, `fresh`, `emit`, `settle`, `box`, `lastFrame`, `rows` (the rows "Listening, hold" and "Listening, menu", and the worst-case Shortcut; line 131 on). Its `listen` helper sends no `id` (line 117), so a test of the card sends its own `listening` payload. `tests/pill-window.spec.ts`: the window's numbers (`W`, `H`, `M`). `tests/pill-settings.spec.ts`: how a spec opens Settings › Listen with a faked look.
- `playwright.config.ts` (line 15): WebKit, with Reduce Motion on by default.
- The prototype: `git show origin/prototype/pill-motion:src/routes/prototype-pill/+page.svelte`: the states `lines1` to `lines3` (lines 22 to 24), the card's markup (lines 390 to 394), and the rules `.shell`, `.card`, `.lines` and `.dots` (lines 446 to 472).
- `README.md`: the pill's line (line 11) and the planned line (line 36).

## New ADR

None.

## Wiki pages

- `docs/wiki/product/stories/04-dictation.md`: the pill draws the lines in a card (what it shows, when it closes, that only the dots move); the switch "Show your words as you talk" and when it shows; "Transcribe while you talk" is not shown for a model that can't do it (line 57); the **Code:** line gets `src/lib/PillLook.svelte`, `tests/pill-card.spec.ts` and `tests/pill-settings.spec.ts`

## Glossary

| Word | Meaning |
|---|---|
| Pill | The small floating window part that shows what a dictation or a meeting is doing. Drawn by `src/lib/Pill.svelte` on the pill page. |
| Row | The pill's one line of five slots: indicator, label, detail, time, buttons. 40 points high in Capsule, 44 in Waveform. From this job its element is `.strip` inside `.hud`; the class `row` is a row of Settings. |
| Card | The area of the pill that holds the lines: above the row at a bottom Position, below it at a top Position. 400 points wide. Also "the live card". |
| Line | One dictation chunk's text as the card shows it. At most three show, oldest first. A line is at most two rows high. |
| Row (of a line) | One row of text inside a line, 18 points high. Not the pill's row. |
| Lines event | The event `dictation-lines { id, lines, more }` that Rust sends to the pill page: the dictation's id, its last three chunk texts, and whether speech still waits for its text (#518). |
| Badge | Waveform's round mark at the row's left end, 24 points wide. It holds a microphone while the pill shows Listening. |
| Trace | Waveform's level bars, in the row's flexible space between the badge and the time, newest on the right. Capsule has none. |
| Dots | Three 4-point dots after the last line while `more` is true. The only thing in the card that moves. |
| Listening | The pill's state while a dictation records. Its `dictation` payload carries the dictation's id. |
| The hold | The time the Shortcut is held, or a locked or menu dictation runs: while the pill shows Listening. |
| Position | Where the pill sits on the screen: Bottom centre, Top centre, Bottom right or Top right. Stored as `pill_place`. |
| Pill's style | Capsule or Waveform. Stored as `pill_style`. Not a cleanup Style. |
| Look | The pill's settings as one object: style, Position and, from this job, the live text switch. |
| Settings preview | The pill that Settings › Listen › Pill draws to show the chosen style and Position. Drawn by `src/lib/PillLook.svelte`; it never moves and never has a card. |
| Stage | The box the Settings preview sits in, 128 px high. |
| Transcribe while you talk | The switch in Settings › Understand that turns the chunks path on. Stored as `voice_live`, on by default. From this job, shown only when the voice typing model can do it. |
| Show your words as you talk | The new switch in Settings › Listen › Pill. Off: the pill draws no card. Stored as `pill_live_text`, on by default. Shown only while "Transcribe while you talk" is on and the voice typing model can do it. Also "the live text switch", "the pill's switch". |
| Hidden (of a switch) | The switch's row is not in the page: no label, no description, no disabled input. Its stored value stays as it is. |
| Can transcribe while you talk | Said of a voice typing model whose `live` is true in the model list: today Parakeet TDT v3 (GGUF) only. |
| Status element | The visually hidden `role="status"` element of the pill page. It holds the state's words for VoiceOver. |
| Click rect | A rect of the window that takes clicks, reported by the page in `pill_frame`. A dictation pill reports none while it shows Listening. |
| Inner area | The 480 × 170 points of the pill's window inside its 8-point margin. |
| Reduce Motion | The macOS setting, read by the page as `prefers-reduced-motion: reduce`. |
| Prototype | The approved design: branch `prototype/pill-motion`, route `/prototype-pill`. |
