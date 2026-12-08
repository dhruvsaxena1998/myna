# Design

Two CSS rules in the pill page get a new fill formula, one new rule whitens the dictation key under Liquid Glass, and the committed loop test gets a seventh state, per-word bars and a fill check. Nothing in Rust, in `src/lib/` or in what Myna stores changes.

[Q5](questions.md) and [Q6](questions.md) are open and not blocking. Take their recommended option (a), which this design and the spec already describe, and record it as `format.md` says (*`questions.md`*, *Rounds*).

## Outputs

| File | Change | Criteria |
|---|---|---|
| `src/routes/pill/+page.svelte` | The two `html[data-liquid]` fill rules (`.ask`, `.spot .hud`) get the new formula. One new rule sets the dictation key's letters to `--hud-fg` under Liquid Glass. The comment above the `.spot .hud` rule says what the floor is for. | AC1 to AC3, AC8, AC9 |
| `tests/pill-glass-contrast.spec.ts` | The transcribe question state, the per-word bars, the fill check and the key check. The header comment says what the test now holds. | AC1 to AC9 |
| `docs/wiki/product/stories/01-app-shell.md` | As [`context.md`, *Wiki pages*](context.md#wiki-pages) says. | AC13 |
| `docs/factory/506-liquid-glass-pill-unreadable-over/exhibits/` | The screenshots of AC10. | AC10 |

Not changed: `src/lib/Pill.svelte`, `src/lib/look.ts`, `src/lib/Experimental.svelte`, `design/tokens.css`, `src-tauri/` (the native glass keeps style Clear), `tests/look.spec.ts`, `README.md` (its Liquid Glass line stays true), `DESIGN.md`, `GLOSSARY.md`, the ADRs.

## Rules for the builder

### The fill

- Both rules use the same value: `rgba(28,28,30, calc(.63 + var(--frost, .5) * .27))`. `--frost` runs 0 to 1 (`look.ts` sets it from the 0 to 100 setting), so the alpha is 0.63 at 0, 0.765 at 0.5 and 0.9 at 1. The `max(0, …)` of the old formula goes.
- Keep the rest of both rules as they are: `backdrop-filter: none`, `box-shadow: none`.
- Don't use `--hud-bg` for the Liquid Glass fill: it is a fixed 0.74, and where the browser lacks `backdrop-filter` it becomes the solid `--hud-bg-solid` (`@supports not` in `tokens.css`). The slider must still change the fill ([Q10](questions.md)).
- Don't touch the rules for the pill without Liquid Glass. AC4 checks its fill stays `rgba(28, 28, 30, 0.74)`.

### The dictation key

- Add, in the pill page's `<style>`, a rule of the form `:global(html[data-liquid]) .spot :global(kbd) { color: var(--hud-fg); }`.
- Put it in the pill page, not in `Pill.svelte`. The Settings window also sets `data-liquid`, and its pill previews use `Pill.svelte`; they must not change.
- Why it is needed: at 0.63 the key's grey letters on its own `--hud-fill` are 2.56:1 over white, under the 3:1 the loop holds ([Q6](questions.md)). White letters give 3.43:1.

### The loop test

Change `tests/pill-glass-contrast.spec.ts` only as follows. Keep its four runs (control, frost 0, 50, 100), its compositing over white and its `[506]` log lines.

1. **The transcribe question.** Add a seventh entry to `STATES`, after "notes written": `["transcribe question", (p, now) => emit(p, "meeting-stt-ask", { id: 1, at: now + 10_000, default: "local", name: "OpenAI", off: true })]`. The payload is `SttAsk` in `src/lib/meetings.ts`. The listener count in `open` stays 13: the page already listens to `meeting-stt-ask`. Check that the case shows `Local`, `OpenAI` and "Sends audio off this Mac" (AC6).
2. **The bars** (AC5, [Q5](questions.md)). An element's `need` is:
   - 0 for a dot (`.live`, `.recdot`), as now: logged, not held.
   - 4.5 for words whose computed colour is `--hud-fg` (`rgb(245, 245, 247)`, opaque) and where no element from the word's own element up to the pill (`box`), the pill itself not counted, has a background of its own (alpha above 0). So the words of a button with a fill, such as `.act` or `kbd`, get 3 ([Q9](questions.md)).
   - 3 for every other word and every icon. That covers words in `.act`, `.fix` and `kbd`, which sit on `--hud-fill`, and the dark words of `.act.primary`.
3. **The fill** (AC4, AC8). In each case, read the computed `backgroundColor` of every shown `.spot.on .hud` and `.ask` (the ask bar case shows both) and expect: `rgba(28, 28, 30, 0.74)` for the control; `0.63`, `0.765` and `0.9` alpha at frost 0, 50 and 100. Compare the alpha with a tolerance of 0.005: the browser may print `0.765` with more digits.
4. **The key** (AC9). In the dictation case, expect the `kbd` in `.spot.on .hud` to have colour `rgb(245, 245, 247)` with Liquid Glass on and `rgba(245, 245, 247, 0.72)` with it off.

Don't loosen a bar, drop a state or skip a case to get the file green. If a case still fails after the fix, report the element and its ratio from the `[506]` line.

### The screenshots (AC10)

Take them with Playwright from the same page set-up as the loop: the meeting-detected state, Liquid Glass on, frost 0 and frost 100, page background white. Save them as `exhibits/pill-meeting-detected-frost0-light.png` and `exhibits/pill-meeting-detected-frost100-light.png` in the pack. Don't commit the screenshot script.

## Order of steps

1. Run the loop on the branch before any change and keep the tail of its output for `build.md`: 18 failed, 6 passed (AC7, red before).
2. Change the test as in *The loop test*. Run it: the control stays green (7 cases), every Liquid Glass case is red.
3. Change the two fill rules and add the key rule.
4. Run the loop: all 28 cases green (AC1 to AC4, AC6 to AC9).
5. Run `tests/look.spec.ts` unchanged (AC12), then the gate (`.claude/factory/config.md`, *Gate*). The UI tests row runs, since the diff touches `src/` and `tests/`.
6. Take the screenshots (AC10).
7. Update the wiki page (AC13).

## Hand check (not a criterion)

On macOS 26 or later, with Liquid Glass on, open a white web page and bring up the meeting-detected pill over it at Glass opacity 0, 50 and 100. The probe `research/glass-probe.swift` measures only the glass, not the page's fill, so it stays red after the fix; don't use it as a check of the fix. Note in `build.md` whether the hand check was done.
