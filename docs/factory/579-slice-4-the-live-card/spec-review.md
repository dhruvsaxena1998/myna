# Spec review

## Cycle 1 (full)

Four lens reviews (break, code, states, format), merged. 16 gaps: 14 fixed, 2 asked (Q17 blocking, Q18 non-blocking). Three gaps were found by more than one lens.

### Goal, in my words

- **Goal:** While a dictation records, the person who dictates can read in the pill the last three pieces of what Myna heard, before they stop. A switch in the pill's settings turns this off: Myna then still transcribes during the dictation, and the pill stays as it is today.
- **Problem:** Since #518 Myna transcribes while you talk and sends the last three chunk texts to the pill page, which draws none of them. And there is no way to keep the faster paste with a pill that keeps its size.
- **Not asked:** any motion but the three dots (#586), Liquid Glass (#587), the drag (#578), live text for meetings (#267), VoiceOver reading the lines, a card in the Settings preview, any change to what Myna transcribes or pastes.
- **Unsure:** what the greyed-out switch shows, its stored value or off (Q15, open, non-blocking); whether a model that can't transcribe while you talk greys the row out too (Q16, open, non-blocking).

Differences from `questions.md` Q1: none. Q1 says "while I hold the Shortcut"; the pack also covers a locked and a menu dictation, which its glossary puts under "the hold" and #518 sends lines for.

### Gaps

- Check 10 and check 3, *Must never happen* 2 breaks with no fault: the Settings page reads the look once (`src/routes/settings/+page.ts:33`) and builds `PillLook` again from that copy, so after switching the live text off, a visit to Understand and back shows it on, and the next change of Style stores on. No criterion and no design step. Fixed in Q19 (AC22, A19, `design.md` *One source*). [break] [code]
- Check 11 (one source): `pill_live_text` is in four places and `design.md` named no single point where a change takes effect and no order of the writes. Fixed in Q19 (`design.md`, *One source*). [break]
- Check 10, check 8 and check 2, *Must never happen* 2 after one fault: a failed `pill_look_get` at the pill page's start leaves the default look, card on, with the switch stored off; the item said "Accepted; no criterion" with no answer of the owner behind it. Asked in Q18 (non-blocking; the pack follows the recommended option, no card: AC23). [break] [format] [states]
- Assumption not listed: AC9 needs a change of the emulated Reduce Motion to reach an open page in Playwright's WebKit. Fixed in Q21 (A17, probe needed). [break]
- Check 3, an existing test: `tests/pill-settings.spec.ts:38` compares the arguments of `pill_look_set` with `toEqual` and fails with the new argument; AC13 didn't name the argument. Fixed in Q20. [code]
- Check 3, an existing test: `tests/commands.node-test.mjs:354` lists `PillLook.svelte`'s call in `UNREAD`, and line 386 fails when the call becomes readable; the file was not in `design.md` *Outputs*. Fixed in Q20. [code]
- Check 9 and check 2, the greyed-out row's description: "Needs Transcribe while you talk" is wrong when that switch is on and the row is greyed out because of the model, no picked model or a model list that didn't load. Fixed in Q21 (AC21 and `design.md` carry "Not available for this model"; Q16's option (a) now names the text, and Q16 stays open and non-blocking). [code] [states]
- Check 5 (sized): 19 criteria, now 24, in two groups, and no `Split into` entry. Asked in Q17 (blocking). [format]
- Check 1 (AC5): the one-word line can't have its first word outside the box and its last word inside. Fixed in Q21. [format]
- Check 1 (AC8): "a lines event that … follows a close" allowed two readings. Fixed in Q21: the three events are named. [format]
- Check 1 (AC15): three outcomes under one test name, two of them on open questions. Fixed in Q21: AC15 (Q13), AC20 (Q15), AC21 (Q16). [format]
- Check 1 (AC3): the promise of a 400-point block of lines in the centre of a wider pill was not checked, nor that the case is reached. Fixed in Q21 (AC3, and A18, probe needed). [format]
- Check 8 and words (`context.md`, *Glossary*): "badge", "trace", "Settings preview" and "stage" had no row. Fixed in Q22. [format] [states]
- Check 8 (`questions.md`, Q11): "Nothing new is stored" stood beside Q14's new key with no tag. Fixed in Q22: ` [superseded by Q14]`. [format]
- Words (`spec.md`, *When there is no card*): "a locked dictation's last 30 s" named the wrong dictation; only a menu dictation has a time limit. Fixed in Q22. [states]
- Check 2, two states *What changes* promises with no criterion: the card in the row of the last 30 s, and the card of a dictation that starts while a meeting's Recording pill shows, with `hits: []`. Fixed in Q22 (AC24). [states]

### Notes for the builder

- The helper `open` of `tests/pill-settings.spec.ts:5` fakes `models_list: () => []`, so `sttPick` is undefined and the new row is greyed out in every existing test of that file. AC13 to AC15, AC20 and AC22 need a fake with a voice typing model whose `live` is true, as `tests/voice.spec.ts:789` builds one.
- For AC23, `openPill` puts `o.more` after its own `pill_look_get` (`tests/pill-fixture.ts:28`), so a `pill_look_get` that throws can be passed there.
- A fake look with no `live_text` must still send a boolean `liveText` to `pill_look_set` on a change of Style (`look.live_text !== false`), or the call lacks a required argument.
- AC13 and AC14 read the arguments of `pill_look_set`. The page's argument is `liveText`; `PillLook.svelte` today passes the whole look object (`src/lib/PillLook.svelte:18`), whose field would be `live_text`.
- The page keeps `dict` as the last `listening` payload after `idle` (`src/routes/pill/+page.svelte:156`), and `draw` keeps the last state while the pill fades. Decide the card from `cur`, as `design.md` says, never from `dict` or `draw`: otherwise a late lines event draws a card on a pill that is going (AC6).
- AC7's "the pill has the height of the row" after `idle` can't be read from `.spot.on .hud`: the spot is no longer `.on`. Read `.hud`.
- The doc comment of `pill::lines` (`src-tauri/src/pill.rs:478`, "which doesn't draw them yet") and the header comment of `src/lib/Pill.svelte:1` ("one row of five slots") go stale with this job.
- The existing look tests in `src-tauri/src/pill.rs` (lines 569, 589, 628) compare with `Look { … }` literals: each gets `live_text: true`, the missing-row default, so what they assert stays the same.
- All line references of A3 to A16 match the code on this branch.
- Q8 to Q11 end their answers with `(from #576)`, as the packs of #577 and #581 do, where `formats/questions.md` names only `(user)` and `(enrich)`. Left as it is.
