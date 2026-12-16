# Design

The pill page listens to `dictation-lines`, keeps the lines of the dictation it shows, and hands them to `Pill.svelte`, which draws the card. The look gets one more field, `live_text`, stored under `pill_live_text`, and the pill's settings get its switch. Words are defined in [context.md](context.md#glossary).

Keep the change in the files below. The tier is high only because of the new settings key (`spec.md`, *Risk*): add the key and touch no other stored name. Change no line of `src-tauri/src/session.rs`, `chunks.rs`, `dictation.rs`, `voice.rs` or `storage.rs` (AC18).

## Outputs

| File | What |
|---|---|
| `src/lib/pillState.ts` | `Look` gets `live_text?: boolean`; the `listening` state of `Shown` gets `id?: number`. |
| `src/lib/Pill.svelte` | The props `lines`, `more` and `below`; the card; `.hud` becomes the pill's outer box with the row inside it. |
| `src/routes/pill/+page.svelte` | The `dictation-lines` listener, the held lines, and the three props passed to `Pill`. |
| `src/lib/PillLook.svelte` | The row "Show your words as you talk"; the prop that greys it out. |
| `src/routes/settings/+page.svelte` | Passes that prop to `PillLook`. |
| `src-tauri/src/pill.rs` | `Look.live_text`, read and written under `pill_live_text`; the test of AC17. |
| `src-tauri/src/lib.rs` | `pill_look_set` takes and sends the third value. |
| `tests/pill-card.spec.ts` (new), `tests/pill-settings.spec.ts`, `tests/pill-fixture.ts` | The tests of AC1 to AC16. The test writer writes them first; the builder doesn't change a frozen test. |
| Docs | `docs/wiki/product/stories/04-dictation.md` and `README.md` (*Docs* below). |

## Rules

**One place decides whether a card shows.** In the pill page:

- Hold `live: { id: number; lines: string[]; more: boolean } | null`.
- On `dictation-lines`: keep the payload when `cur?.state === "listening"` and `cur.id === payload.id`. Otherwise drop it. Compare the ids as numbers.
- On `dictation`: set `live = null` when the payload is not `listening`, or when its `id` differs from `live?.id`. Do this before the early return for `idle`.
- The card's lines are `live.lines` when all of these hold, else none: `look.live_text !== false`, `cur?.state === "listening"`, `live?.id === cur.id`, and `live.lines.length > 0`.
- The page keeps the lines also while the switch is off, so switching it on during a dictation shows them at once (AC12).
- A `listening` with no `id` (the fixture's older rows, the Settings preview) never matches a lines event. That is intended.

**A missing `live_text` is on.** Everywhere on the page side, read the switch as `look.live_text !== false`: a fake backend or an older payload without the field draws the card (AC12, AC13).

**No motion but the dots.** Give the card, the row's width and a line's colour no `transition` and no spring. Don't copy the prototype's `transition: color .4s ease`, its `in:lineIn` or its `Spring`s: they are #586's. The page's existing fade of `.spot` stays as it is.

**The page reports the same click rects.** Don't change `measure()`. `.hud` stays the element the `ResizeObserver` watches.

## `Pill.svelte`: the markup

`.hud` stays the pill's outer box, because the page's `measure()` and every pill spec read the pill's size from `.spot.on .hud`. The five slots move into a new `.row` inside it.

```svelte
<div class="hud {style}" class:still class:below class:carded={lines.length > 0}>
  {#if lines.length}
    <div class="card" aria-hidden="true">
      {#each lines as l, i}
        <p class:old={i < lines.length - 1}><span>{l}{#if more && i === lines.length - 1}<span class="dots"><i></i><i></i><i></i></span>{/if}</span></p>
      {/each}
    </div>
  {/if}
  <div class="row"> …the five slots, the trace's space and the end space, as today… </div>
</div>
```

- New props: `lines: string[] = []`, `more = false`, `below = false`. The page passes `below` as true for the Positions `top` and `top-right`. `PillLook.svelte` passes none of them, so the preview has no card (AC16).
- In Capsule the row has no flexible element today (the trace's `.grow` exists only in Waveform's voice states). When a card shows and there is no trace, put an empty flexible element before the time slot, so the time sits at the right end (AC1).
- Each line is keyed by its index. A line is plain text: never `{@html}`.

## `Pill.svelte`: the CSS

The numbers are the prototype's (`git show origin/prototype/pill-motion:src/routes/prototype-pill/+page.svelte`, the rules `.shell`, `.row`, `.card`, `.lines`, `.dots`).

- `.hud`: a column (`flex-direction: column`, `align-items: center`, `overflow: hidden`), with today's fill, edge, `max-width: 480px` and font. `.hud.below` is `column-reverse`. `.hud.carded` has `min-width: 400px`. The corner radius stays 20 px in Capsule and 14 px in Waveform, with or without a card.
- `.row`: today's row rules, moved from `.hud`: `display: flex`, `align-items: center`, `align-self: stretch`, `white-space: nowrap`, the height (40 px in Capsule, 44 px in Waveform) and the paddings (`0 6px 0 12px`, Waveform `0 7px 0 14px`).
- `.card`: `flex: none`, `width: 400px`, `box-sizing: border-box`, `padding: 12px 16px 0`, a column with `gap: 3px`, `white-space: normal`. Under `.below`: `padding: 0 16px 12px`.
- `.card p`: `margin: 0`, colour `#f5f5f7`, `max-height: 36px` (two rows of the 18 px line height), `overflow: hidden`, `display: flex`, `flex-direction: column`, `justify-content: flex-end`. Its one child `span` has `flex: none` and `overflow-wrap: anywhere`. The text overflows upward and the box cuts its start: this is the cut to the last two rows (A1). Don't use `-webkit-line-clamp`.
- `.card p.old`: colour `rgba(245, 245, 247, 0.42)`.
- `.dots`: `display: inline-flex`, `gap: 3px`, `margin-left: 5px`, `vertical-align: middle`. `.dots i`: 4 × 4 px, round, `rgba(245, 245, 247, 0.5)`, `animation: dot 1s ease-in-out infinite`, with delays of 0.15 s and 0.3 s on the second and third. `@keyframes dot { 50% { opacity: 0.25; } }`.
- `@media (prefers-reduced-motion: reduce) { .dots i { animation: none; } }`. This is the whole of the Reduce Motion work (A6).

If the probe of A1 shows that WebKit doesn't cut the start this way, stop and report it: don't fall back to the first two rows.

## Selectors the tests use

`.spot.on .hud` (the pill's box), `.hud .row`, `.hud .card`, `.card p` (a line), `.card p.old`, `.card .dots i`, and the existing `[data-slot]` and `[data-kind]`.

## The switch

**Rust.**

- `pill::Look` gets `pub live_text: bool`. `look()` reads it with `storage::read_switch(conn, "pill_live_text", true)`. `set_look` takes the value and writes it with `storage::write_switch` after the two choices it writes today. It still refuses a style or Position that isn't a listed choice, and then writes nothing.
- `pill_look_set` gets the argument `live_text: bool`, passes it to `set_look`, and sends it in the `pill-look` payload. The placement on a changed Position stays as it is.
- Tauri gives a command's arguments to the page in camelCase: the page sends `liveText`. The look that Rust returns and sends is serialised by serde, so its field is `live_text`. Check one existing command with a two-word argument before you write the call.
- Update the existing callers and tests of `set_look` and the `Look { … }` literals for the new field. Change what they pass, not what they assert.

**`PillLook.svelte`.**

- A third `<li class="row">` after Position, before the preview's stage: the label "Show your words as you talk", and `<input type="checkbox" role="switch" class="switch">`, built as the "Transcribe while you talk" row is (`src/routes/settings/+page.svelte:335`).
- The description, until Q15 is answered: "Shows the last lines in the pill while you hold the keys." when the switch can be used, and "Needs Transcribe while you talk" when it is greyed out.
- A new prop, `live: boolean`: true when "Transcribe while you talk" is on and the voice typing model can do it. The Settings page passes `(voice.live ?? true) && !!sttPick?.live` (Q16's recommended option). With `live` false the input is `disabled` and shows off, whatever is stored (Q15's recommended option).
- `save` sends the look's stored `live_text`, never what the greyed-out input shows: a change of Style while the row is greyed out must not store off (AC15).
- `save` calls `pill_look_set` with `{ style, place, liveText }`. A failed save puts the old look back and shows the error, as today (AC14).

## Order of steps

1. Rust: `Look.live_text`, `look`, `set_look`, `pill_look_set`. Done when: `cargo test pill::` passes with AC17's test green, and `cargo clippy` shows no new warning.
2. `Pill.svelte`: `.hud` as the outer box with `.row` inside, no card yet. Done when: `tests/pill-states.spec.ts`, `tests/pill-window.spec.ts`, `tests/pill-settings.spec.ts` and `tests/pill.spec.ts` pass as before (A15).
3. `pillState.ts` and the pill page: the listener, the held lines, the props. `Pill.svelte`: the card and its CSS. Done when: AC1 to AC12 pass.
4. `PillLook.svelte` and the Settings page: the row and its prop. Done when: AC13 to AC16 pass.
5. The docs. Done when: each line under *Docs* is in the diff.
6. The screenshots of AC19, into `exhibits/`, from a dev build (`pnpm tauri dev`) or from the Playwright page.
7. The checks below.

## Docs

- `docs/wiki/product/stories/04-dictation.md`, *How it works today*: replace "The pill doesn't draw them yet (#579)" in the line on the lines event with what the pill draws: the card, three lines, the last two rows, the dots, when it closes, and that only the dots move. Add one line for the switch: its name, where it is, on by default, greyed out while "Transcribe while you talk" is off, and that it changes only what the pill draws. Add `src/lib/PillLook.svelte`, `tests/pill-card.spec.ts` and `tests/pill-settings.spec.ts` to the **Code:** line when they are missing. Each line links this pack's `spec.md`.
- `README.md`: the pill's line under what works today (line 11) says that the pill shows your words while you talk and names the switch. The planned line "The pill showing your words while you talk (#517)" (line 36) loses that part and keeps "Transcribe while you talk on more models (#516)".
- `GLOSSARY.md`: no new entry. The pill's words are this pack's, as in #577 and #581.

## Checks before the builder reports

- `cargo test pill::` with a time limit of 10 minutes; a run that hits the limit is a hung test.
- `pnpm check`, and `cargo clippy` with no new warning.
- `pnpm test:ui` for the four pill specs and `tests/voice.spec.ts`, and `pnpm test:unit`.
- `git diff --stat main` lists no file of AC18.
- The report lists every process left running.
