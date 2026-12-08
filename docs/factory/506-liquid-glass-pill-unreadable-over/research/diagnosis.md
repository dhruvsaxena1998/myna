# Diagnosis: Liquid Glass pill unreadable over light windows (#506)

## 2026-12-08: loops, repro, hypotheses

### Cause the loops confirmed

Two layers sit behind the pill's white words, and over a white window neither is dark:

1. **The page's fill is clear.** Under `html[data-liquid]`, `.hud` and `.ask` get `rgba(28,28,30, calc(max(0, var(--frost) - .5) * .9))` (`src/routes/pill/+page.svelte`, the last rules in `<style>`). That is alpha 0 at Glass opacity 50 (the default) and below, and only 0.45 at 100. The CSS HUD it replaces uses `--hud-bg`, alpha 0.74.
2. **The native glass stays light.** The pill's `NSGlassEffectView` (`src-tauri/src/look.rs` `glass()`, style Clear, appearance DarkAqua) over a white window comes out `rgb(216,216,216)`. `--hud-fg` on that is 1.31:1. The Regular style that Settings uses comes out `rgb(173,173,174)`: 2.06:1, still unreadable.

Restoring the dark fill under Liquid Glass turns the page loop green in every state (probe below). Switching the glass to Regular does not fix it on its own. This changes the picture for questions.md Q1: option (b) alone fails.

### Loop 1: page layer, every pill state (Playwright)

`pnpm exec playwright test tests/pill-glass-contrast.spec.ts`

It shows each pill state with Liquid Glass on at frost 0, 50 and 100, plus a control with Liquid Glass off. It composites every word, icon and dot over a white desktop and fails when a word or icon is under 3:1. 3:1 is the floor the CSS HUD clears today (its `--hud-2` is 4.35:1 over white, the `⌥Space` key 3.26:1). Dots are logged, not asserted: the HUD's own red dot is 2.12:1, and dots never stand alone. The run is deterministic: two runs gave the same verdicts, each about 18 s.

Last output (verdicts):

```
✓ control, Liquid Glass off: dictation, recording, meeting detected, ending countdown, notes written, ask bar (6 passed)
✘ Liquid Glass at frost 0:   the same 6 states (6 failed)
✘ Liquid Glass at frost 50:  the same 6 states (6 failed)
✘ Liquid Glass at frost 100: the same 6 states (6 failed)
18 failed, 6 passed
```

Contrast logged for the reported state (`[506]` lines):

```
off       meeting detected: .live dot=3.57, Meeting detected=6.62, Call in Chrome=4.35, Start notes=15.63, icon in Dismiss=4.35 (fill rgba(28, 28, 30, 0.74))
frost 50  meeting detected: .live dot=2.02, Meeting detected=1.09, Call in Chrome=1.06, Start notes=15.63, icon in Dismiss=1.06 (fill rgba(28, 28, 30, 0))
frost 100 meeting detected: .live dot=1.41, Meeting detected=2.62, Call in Chrome=2.07, Start notes=15.63, icon in Dismiss=2.07 (fill rgba(28, 28, 30, 0.45))
```

This is the user's symptom: the title, the label and the dot fail, and only "Start notes" reads, because it has its own solid fill.

**What this loop can't see:** the native glass. It models the glass as passing the desktop through unchanged, the worst case. Loop 2 measures the real glass.

### Loop 2: native layer, the real NSGlassEffectView (Swift)

`swift docs/factory/506-liquid-glass-pill-unreadable-over/research/glass-probe.swift [clear|regular]`

It opens a white borderless window with an `NSGlassEffectView` set up the way `look.rs` sets up the pill's (DarkAqua, corner radius 20), screenshots the glass with `screencapture`, and gives `--hud-fg` and `--hud-2` contrast against its centre pixel. It exits 1 under 4.5:1. It needs macOS 26 or later, a display and Screen Recording for the terminal, so it is not part of the gate. Three runs, each about 3 s:

```
clear glass over white: rgb(216,216,216); --hud-fg 1.31:1, --hud-2 1.22:1    exit 1
regular glass over white: rgb(173,173,174); --hud-fg 2.06:1, --hud-2 1.71:1  exit 1
clear glass over white: rgb(216,216,216); --hud-fg 1.31:1, --hud-2 1.22:1    exit 1
```

Limits: the probe's glass sits in an opaque white window. The real pill's glass sits in a transparent window over another app's window, with no tint (See-through panels: Clear). Both sample a white backdrop, but the two set-ups are not proven to render the same (H5).

### Minimised repro

Liquid Glass on, any pill state, white backdrop. Each piece is load-bearing:

- Liquid Glass off (the control): green.
- Liquid Glass on, any frost from 0 to 100: red.
- Liquid Glass on, frost 50, with one injected rule `html[data-liquid] .spot .hud, html[data-liquid] .ask { background: var(--hud-bg) !important }`: all 6 states green, the same numbers as the control. This was a throwaway probe, not committed.
- The state doesn't matter: all six fail the same way. They share one rule.

### Hypotheses, ranked

1. **H1: the page fill is clear at the default frost (confirmed).** If the clear fill is the cause, then giving `.hud` and `.ask` a dark fill under `data-liquid` turns loop 1 green. Result: green in all 6 states at frost 50.
2. **H2: Clear glass with DarkAqua barely darkens a light backdrop (confirmed, contributing).** If so, loop 2 reads a light grey, and Regular only helps a little. Result: 216 grey (1.31:1) for Clear, 173 (2.06:1) for Regular. The native glass can't carry the words alone, so the fix belongs in the page fill or a dark native tint.
3. **H3: the slider's top end is too light (confirmed).** If the formula caps the fill too low, then frost 100 still fails. Result: alpha 0.45, with words at 2.62:1 and 2.07:1 on the page model. Over the real glass (216) that is about 3.5:1 for `--hud-fg`, so Tinted doesn't fix it either.
4. **H4: the DarkAqua appearance isn't reaching the glass (untested).** If so, the same probe set to Aqua gives the same 216 grey. That would point at `setAppearance` having no effect on Clear glass, but either way H1 still holds.
5. **H5: the real pill window renders the glass lighter or darker than the probe (untested).** If so, a probe with a transparent glass window over a separate white window gives a different pixel. That would shift the fill alpha needed, but not the cause.

### What fill would be enough

The fill is `rgb(28,28,30)` at alpha a, over the backdrop:

| backdrop | `--hud-fg` 4.5:1 | `--hud-2` 4.5:1 | `--hud-2` 3:1 |
|---|---|---|---|
| white, page model (glass passes it through) | a ≥ 0.63 | a ≥ 0.76 | a ≥ 0.61 |
| real Clear glass over white (216 grey) | a ≥ 0.55 | a ≥ 0.71 | a ≥ 0.53 |

So the clear end of the slider needs a floor of about 0.55 to 0.63 for the main words. Secondary words (`--hud-2`) reach 4.5:1 only at about 0.71 to 0.76, the same as the CSS HUD's 0.74. This feeds Q1 (a).

### Blast radius: which states use the clear fill

All rows below get their fill from `:global(html[data-liquid]) .spot :global(.hud)`, which matches both spots, or from the `.ask` rule with the same formula.

| State | Element | Same clear fill | Red in loop 1 | What still reads |
|---|---|---|---|---|
| Dictation (listening, writing, cleaning, added, fallback, error; all four styles: capsule, orb, wave, card) | first `.spot .hud` | yes | yes (listening shown) | nothing |
| Recording (incl. paused, mini) | meeting `.spot .hud` | yes | yes | the red dot, 3.41:1 at frost ≤ 50 |
| Meeting detected | meeting `.spot .hud` | yes | yes | "Start notes" (`.act.primary`, solid fill) |
| Ending countdown | meeting `.spot .hud` | yes | yes | "Keep recording" (`.act.primary`) |
| Notes written (writing up, saved, failed) | meeting `.spot .hud` | yes | yes (saved shown) | nothing |
| Transcribe question (stt-ask, #478) | meeting `.spot .hud` | yes | not in the loop; same rule | the default choice (`.act.primary`). The badge's `--hud-caution-soft` is 0.12 alpha, so it fails too |
| Ask bar (thumbs, "Fix it") | `.ask` | yes, its own rule with the same formula | yes | nothing |

Settings isn't affected: it uses Regular glass and frosted panels (`look.rs`, `tokens.css`).
