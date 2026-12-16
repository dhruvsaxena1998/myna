# Design

The pill page listens to `dictation-lines`, keeps the lines of the dictation it shows, and hands them to `Pill.svelte`, which draws the card. The look gets one more field, `live_text`, stored under `pill_live_text`, and the pill's settings get its switch. Each of the two switches, the new one and "Transcribe while you talk", is in the page only when it can do something (Q23, Q24). Words are defined in [context.md](context.md#glossary).

Keep the change in the files below. The tier is high only because of the new settings key (`spec.md`, *Risk*): add the key and touch no other stored name. Change no line of `src-tauri/src/session.rs`, `chunks.rs`, `dictation.rs`, `voice.rs` or `storage.rs` (AC18).

## Outputs

| File | What |
|---|---|
| `src/lib/pillState.ts` | `Look` gets `live_text?: boolean`; the `listening` state of `Shown` gets `id?: number`. |
| `src/lib/Pill.svelte` | The props `lines`, `more` and `below`; the card; `.hud` becomes the pill's outer box with the row inside it, in an element with the class `strip` (Q28). |
| `src/routes/pill/+page.svelte` | The `dictation-lines` listener, the held lines, and the three props passed to `Pill`. |
| `src/lib/PillLook.svelte` | The row "Show your words as you talk"; the prop that shows or hides it. |
| `src/routes/settings/+page.svelte` | Passes that prop to `PillLook`, and keeps the look it loaded in step with each save (*One source* below). The "Transcribe while you talk" row is drawn only for a model that can do it (*"Transcribe while you talk"* below). |
| `src-tauri/src/pill.rs` | `Look.live_text`, read and written under `pill_live_text`; the test of AC17. |
| `src-tauri/src/lib.rs` | `pill_look_set` takes and sends the third value. |
| `tests/pill-card.spec.ts` (new), `tests/pill-settings.spec.ts`, `tests/pill-fixture.ts`, `tests/voice.spec.ts` | The tests of AC1 to AC16 and AC20 to AC25. The test writer writes them first; the builder doesn't change a frozen test. |
| `tests/pill-settings.spec.ts`, `tests/commands.node-test.mjs`, `tests/voice.spec.ts` | Three existing tests that this job changes (*Existing tests that change* below). |
| Docs | `docs/wiki/product/stories/04-dictation.md` and `README.md` (*Docs* below). |

## Rules

**One place decides whether a card shows.** In the pill page:

- Hold `live: { id: number; lines: string[]; more: boolean } | null`.
- On `dictation-lines`: keep the payload when `cur?.state === "listening"` and `cur.id === payload.id`. Otherwise drop it. Compare the ids as numbers.
- On `dictation`: set `live = null` when the payload is not `listening`, or when its `id` differs from `live?.id`. Do this before the early return for `idle`.
- The card's lines are `live.lines` when all of these hold, else none: a look has arrived from Rust, `look.live_text !== false`, `cur?.state === "listening"`, `live?.id === cur.id`, and `live.lines.length > 0`.
- "A look has arrived" is false at the page's start and becomes true when `pill_look_get` answers or a `pill-look` event comes. A failed `pill_look_get` leaves it false, so the pill draws the default style and Position and no card (AC23, Q18). The page still keeps the lines meanwhile.
- The page keeps the lines also while the switch is off, so switching it on during a dictation shows them at once (AC12).
- A `listening` with no `id` (the fixture's older rows, the Settings preview) never matches a lines event. That is intended.

**A missing `live_text` is on.** Everywhere on the page side, read the switch as `look.live_text !== false`: a fake backend or an older payload without the field draws the card (AC12, AC13). This is about a look that arrived without the field, not about a look that never arrived (the rule above).

**No motion but the dots.** Give the card, the row's width and a line's colour no `transition` and no spring. Don't copy the prototype's `transition: color .4s ease`, its `in:lineIn` or its `Spring`s: they are #586's. The page's existing fade of `.spot` stays as it is.

**The page reports the same click rects.** Don't change `measure()`. `.hud` stays the element the `ResizeObserver` watches.

## One source

The switch's value is in four places: the `setting` table (`pill_live_text`), the pill page's `look`, the Settings page's copy of the look, and `PillLook`'s `look`. The `setting` table is the source. A change takes effect at one point: when `set_look` has written `pill_live_text`, its last write.

The order of a save:

1. `PillLook` shows the new value at once, and calls `pill_look_set`.
2. `set_look` writes `pill_style`, `pill_place`, then `pill_live_text`.
3. `pill_look_set` sends `pill-look` with the saved look, and the pill page takes it.
4. The call answers. `PillLook` tells the Settings page the saved look, and the page keeps it as it keeps `voice` (`src/routes/settings/+page.svelte:67`), so the next `PillLook` it builds starts from the saved look (AC22).

What each place holds when a step fails:

- `set_look` refuses the style or Position, or a write fails: `pill_live_text` is not written (it is the last write), no event goes out, and the call fails. `PillLook` puts the old look back and tells the Settings page nothing. Every place holds the old value (AC14, AC22).
- The `pill-look` event doesn't reach the pill page: the table and Settings hold the new value, and the pill page holds the old one until the next `pill-look` or its next start. This needs a failed send to a page that is up, which is rare: no criterion.
- The pill page starts and can't read the look: it holds no value and draws no card (AC23).

`PillLook` never tells the Settings page a look that wasn't saved, and the Settings page never changes the look on its own.

## Existing tests that change

- `tests/pill-settings.spec.ts:38` compares the arguments of `pill_look_set` with `toEqual`. Each of its two objects gets `liveText: true`: the fake look has no `live_text`, which reads as on. The test writer makes this change with AC13's test. The comment on line 33, "#579 grows it", loses that half (Q7).
- `tests/commands.node-test.mjs:354` lists `src/lib/PillLook.svelte: invoke("pill_look_set")` in `UNREAD`, the calls whose arguments it can't read. With the arguments written out as `{ style, place, liveText }` the test can read them and line 386 fails on the extra entry: remove the entry. The test then checks the three names against the Rust command.
- `tests/voice.spec.ts:787`, `transcribe while you talk is on Understand and greyed out for a model that can't use it`, asserts the greyed-out switch in its three cases of lines 818 to 833. It becomes AC25's test, `transcribe while you talk is on Understand and hidden for a model that can't use it`: in those three cases the page has no such switch and no "Not available for this model", the section's last row is "Unload model when idle", and `voice_set` was not called. Its other parts stay: a model that can, voice typing off, a model list that fails, and Listen. The test writer makes this change (A21).

## `Pill.svelte`: the markup

`.hud` stays the pill's outer box, because the page's `measure()` and every pill spec read the pill's size from `.spot.on .hud`. The five slots move into a new `.strip` inside it. Don't name it `row`: the Settings page's global rule `.prefs .row` (`design/tokens.css:301`) would style it in the preview, which then draws 60 px wider than the pill and fails `tests/pill-settings.spec.ts:57` (`proof.md`, A15; Q28). The glossary's word for the element stays "row".

```svelte
<div class="hud {style}" class:still class:below class:carded={lines.length > 0}>
  {#if lines.length}
    <div class="card" aria-hidden="true">
      {#each lines as l, i}
        <p class:old={i < lines.length - 1}><span>{l}{#if more && i === lines.length - 1}<span class="dots"><i></i><i></i><i></i></span>{/if}</span></p>
      {/each}
    </div>
  {/if}
  <div class="strip"> …the five slots, the trace's space and the end space, as today… </div>
</div>
```

- New props: `lines: string[] = []`, `more = false`, `below = false`. The page passes `below` as true for the Positions `top` and `top-right`. `PillLook.svelte` passes none of them, so the preview has no card (AC16).
- In Capsule the row has no flexible element today (the trace's `.grow` exists only in Waveform's voice states). When a card shows and there is no trace, put an empty flexible element before the time slot, so the time sits at the right end (AC1).
- Each line is keyed by its index. A line is plain text: never `{@html}`.

## `Pill.svelte`: the CSS

The numbers are the prototype's (`git show origin/prototype/pill-motion:src/routes/prototype-pill/+page.svelte`, the rules `.shell`, `.row`, `.card`, `.lines`, `.dots`). The prototype's `.row` is this job's `.strip`.

- `.hud`: a column (`flex-direction: column`, `align-items: center`, `overflow: hidden`), with today's fill, edge, `max-width: 480px` and font. `.hud.below` is `column-reverse`. `.hud.carded` has `min-width: 400px`. The corner radius stays 20 px in Capsule and 14 px in Waveform, with or without a card.
- `.strip`: today's row rules, moved from `.hud`: `display: flex`, `align-items: center`, `align-self: stretch`, `white-space: nowrap`, the height (40 px in Capsule, 44 px in Waveform) and the paddings (`0 6px 0 12px`, Waveform `0 7px 0 14px`).
- `.card`: `flex: none`, `width: 400px`, `box-sizing: border-box`, `padding: 12px 16px 0`, a column with `gap: 3px`, `white-space: normal`. Under `.below`: `padding: 0 16px 12px`.
- `.card p`: `margin: 0`, colour `#f5f5f7`, `max-height: 36px` (two rows of the 18 px line height), `overflow: hidden`, `display: flex`, `flex-direction: column`, `justify-content: flex-end`. Its one child `span` has `flex: none` and `overflow-wrap: anywhere`. The text overflows upward and the box cuts its start: this is the cut to the last two rows (A1). Don't use `-webkit-line-clamp`.
- `.card p.old`: colour `rgba(245, 245, 247, 0.42)`.
- `.dots`: `display: inline-flex`, `gap: 3px`, `margin-left: 5px`, `vertical-align: middle`. `.dots i`: 4 × 4 px, round, `rgba(245, 245, 247, 0.5)`, `animation: dot 1s ease-in-out infinite`, with delays of 0.15 s and 0.3 s on the second and third. `@keyframes dot { 50% { opacity: 0.25; } }`.
- `@media (prefers-reduced-motion: reduce) { .dots i { animation: none; } }`. This is the whole of the Reduce Motion work (A6).

If the probe of A1 shows that WebKit doesn't cut the start this way, stop and report it: don't fall back to the first two rows.

## Selectors the tests use

`.spot.on .hud` (the pill's box), `.hud .strip` (the row), `.hud .card`, `.card p` (a line), `.card p.old`, `.card .dots i`, and the existing `[data-slot]` and `[data-kind]`.

## The switch

**Rust.**

- `pill::Look` gets `pub live_text: bool`. `look()` reads it with `storage::read_switch(conn, "pill_live_text", true)`. `set_look` takes the value and writes it with `storage::write_switch` after the two choices it writes today. It still refuses a style or Position that isn't a listed choice, and then writes nothing.
- `pill_look_set` gets the argument `live_text: bool`, passes it to `set_look`, and sends it in the `pill-look` payload. The placement on a changed Position stays as it is.
- Tauri gives a command's arguments to the page in camelCase: the page sends `liveText`. The look that Rust returns and sends is serialised by serde, so its field is `live_text`. Check one existing command with a two-word argument before you write the call.
- Update the existing callers and tests of `set_look` and the `Look { … }` literals for the new field. Change what they pass, not what they assert.

**`PillLook.svelte`.**

- A third `<li class="row">` after Position, before the preview's stage: the label "Show your words as you talk", and `<input type="checkbox" role="switch" class="switch">`, built as the "Transcribe while you talk" row is (`src/routes/settings/+page.svelte:335`).
- The row has one description: "Shows the last lines in the pill while you hold the keys." There is no "Needs Transcribe while you talk" and no "Not available for this model" text (Q23).
- The Settings page tells `PillLook` one thing: whether the row shows. It is `(voice.live ?? true) && !!sttPick?.live`: "Transcribe while you talk" is on, and the picked voice typing model can do it. It is false with no picked model and when the model list didn't load (AC15, AC21). When it is false, `PillLook` doesn't render the `<li>` at all: no `disabled`, no hidden input. When it is true, the input is never `disabled` and shows `look.live_text !== false`.
- `save` always sends the look's `live_text` as it holds it, whether the row shows or not: a change of Style or Position while the row is hidden must not store the default (AC20, AC21).
- `save` calls `pill_look_set` with `{ style, place, liveText }`, where `liveText` is always a boolean: `look.live_text !== false` for a look that came without the field (AC13). A failed save puts the old look back and shows the error, as today (AC14).
- After a save that succeeded, `PillLook` gives the saved look to the Settings page (*One source*, step 4).

**"Transcribe while you talk" (Q24).** In `src/routes/settings/+page.svelte`, the row at line 331:

- Draw the `<li>` only when `voice?.on` and the picked model's `live` is true (`can`, as the code names it today). Otherwise draw nothing in its place.
- The input loses `disabled`, and the description is always "Transcribes while you talk.". Remove the text "Not available for this model" and bring the comment above the row up to date.
- `saveLive`, `voice.live ?? true` and `liveError` stay as they are. Hiding the row calls nothing, so `voice_live` keeps its value (AC25).
- Change no other greyed-out row of Settings.

## Order of steps

1. Rust: `Look.live_text`, `look`, `set_look`, `pill_look_set`. Done when: `cargo test pill::` passes with AC17's test green, and `cargo clippy` shows no new warning.
2. `Pill.svelte`: `.hud` as the outer box with `.strip` inside, no card yet. Done when: every existing pill spec passes as before: `tests/pill.spec.ts`, `tests/pill-states.spec.ts`, `tests/pill-window.spec.ts`, `tests/pill-settings.spec.ts`, `tests/pill-buttons.spec.ts` and `tests/pill-glass-contrast.spec.ts` (A15).
3. `pillState.ts` and the pill page: the listener, the held lines, the props. `Pill.svelte`: the card and its CSS. Done when: AC1 to AC12, AC23 and AC24 pass.
4. `PillLook.svelte` and the Settings page: the row and its prop, and the "Transcribe while you talk" row. Done when: AC13 to AC16, AC20 to AC22 and AC25 pass, and `pnpm test:unit` passes with the `UNREAD` entry removed.
5. The docs. Done when: each line under *Docs* is in the diff.
6. The screenshots of AC19, into `exhibits/`, from a dev build (`pnpm tauri dev`) or from the Playwright page.
7. The checks below.

## Docs

- `docs/wiki/product/stories/04-dictation.md`, *How it works today*: replace "The pill doesn't draw them yet (#579)" in the line on the lines event with what the pill draws: the card, three lines, the last two rows, the dots, when it closes, and that only the dots move. Add one line for the switch: its name, where it is, on by default, shown only while "Transcribe while you talk" is on and the model can do it, that a hidden row keeps its stored value, that it changes only what the pill draws, and that the pill draws no card until it has read the look. In the line on "Transcribe while you talk" (line 57), replace "the switch is greyed out with "Not available for this model" and keeps its saved value" with: the switch is not shown, and its saved value is kept; add this pack's `spec.md` and Q24 to that line's links. Add `src/lib/PillLook.svelte`, `tests/pill-card.spec.ts` and `tests/pill-settings.spec.ts` to the **Code:** line when they are missing. Each line links this pack's `spec.md`.
- `README.md`: the pill's line under what works today (line 11) says that the pill shows your words while you talk and names the switch. The line on Transcribe while you talk (line 10) says that its switch shows only with Parakeet TDT v3 (GGUF) picked. The planned line "The pill showing your words while you talk (#517)" (line 36) loses that part and keeps "Transcribe while you talk on more models (#516)".
- `GLOSSARY.md`: no new entry. The pill's words are this pack's, as in #577 and #581.

## Checks before the builder reports

- `cargo test pill::` with a time limit of 10 minutes; a run that hits the limit is a hung test.
- `pnpm check`, and `cargo clippy` with no new warning.
- `pnpm test:ui` for every pill spec (`tests/pill*.spec.ts`, the new `tests/pill-card.spec.ts` included) and `tests/voice.spec.ts`, and `pnpm test:unit`.
- `git diff --stat main` lists no file of AC18.
- The report lists every process left running.
