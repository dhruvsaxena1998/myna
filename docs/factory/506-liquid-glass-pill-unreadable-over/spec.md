---
id: 506
title: Liquid Glass pill is unreadable over light windows
issue: https://github.com/dhruvsaxena1998/myna/issues/506
created: 2026-12-08
---

## Summary

- With [Liquid Glass](context.md#glossary) on, the pill keeps a dark [tint floor](context.md#glossary) behind its words at every [Glass opacity](context.md#glossary) position, so every pill state and the [ask bar](context.md#glossary) read over a white window.
- Out: the native glass (its style stays Clear), the pill without Liquid Glass, the slider's labels, the Settings window.
- Risk tier: low.
- 13 criteria: 9 by test, 3 by reading, 1 by screenshot. The committed [loop](context.md#glossary) `tests/pill-glass-contrast.spec.ts` is the main proof. Two questions are open and not blocking ([Q5](questions.md), [Q6](questions.md)).

## Problem

With Liquid Glass on, the pill's words are white, and over a light window, such as a light-themed web page, nothing dark sits behind them. Anyone who turned Liquid Glass on can't read the meeting-detected pill there, nor any other pill state ([diagnosis](research/diagnosis.md)).

**Loop:** `pnpm exec playwright test tests/pill-glass-contrast.spec.ts`. On the job branch today: 18 failed, 6 passed. The 6 passes are the control with Liquid Glass off.

**Confirmed cause:** two layers sit behind the words, and over white neither is dark.

1. The page's own fill is clear. Under `html[data-liquid]`, `.spot .hud` and `.ask` get `rgba(28,28,30, calc(max(0, var(--frost) - .5) * .9))`: alpha 0 at Glass opacity 50 (the default) and below, and only 0.45 at 100 (`src/routes/pill/+page.svelte`). The pill without Liquid Glass uses `--hud-bg`, alpha 0.74.
2. The native glass stays light. macOS's Clear glass over white comes out `rgb(216,216,216)`: 1.31:1 against the white words. Regular glass gives 2.06:1, so switching the style does not fix it.

Giving `.hud` and `.ask` a dark fill under Liquid Glass turned all six states of the loop green in the diagnosis.

## What changes

How the builder does it: [`design.md`](design.md).

**Over a light window.** With Liquid Glass on, the pill has a dark fill behind its words at every Glass opacity position ([Q1](questions.md)). At the clear end (Glass opacity 0) the fill is 0.63 dark; it grows evenly with the slider to 0.9 at Tinted (100) ([Q4](questions.md)). The default of 50 gives 0.765. Over a white page, the main words read at 4.5:1 or more, and the grey words, button words and icons at 3:1 or more ([Q5](questions.md)).

**Every state.** This holds for dictation, recording, meeting detected, the ending countdown, the written-up notes, the transcribe question and the ask bar ([Q2](questions.md)).

**What looks different.** The pill with Liquid Glass on is darker than before at every slider position. The glass now shows mostly at the pill's edge and in how it bends what is behind it, less as a see-through middle. With Liquid Glass on, the key in the dictation pill ("Release ⌥Space to paste") has white letters ([Q6](questions.md)).

**What stays.** The pill without Liquid Glass looks as it does today. The slider keeps its "Clear" and "Tinted" ends and its description ([Q3](questions.md)). A saved Glass opacity keeps its value and loads as before. The native glass keeps its Clear style. The Settings window and its pill previews don't change.

## Must never happen

- **The pill's words are unreadable over a white window with Liquid Glass on, at any Glass opacity.** Criteria: [AC1, AC2, AC3](#readable-over-a-white-window), [AC8](#the-tint-floor). Questions: [Q1](questions.md), [Q2](questions.md), [Q4](questions.md).
- **The pill without Liquid Glass changes.** Criteria: [AC4](#readable-over-a-white-window). Question: [Q1](questions.md).
- **A saved Glass opacity changes, or stops loading in an older or newer build.** Criteria: [AC11](#what-stays). The job changes nothing Myna stores.

None of these is of class security or data loss, so no fault matrix is needed.

## Acceptance criteria

### Readable over a white window

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | In `tests/pill-glass-contrast.spec.ts`, with Liquid Glass on at Glass opacity 0, each of the 7 states (dictation, recording, meeting detected, ending countdown, notes written, transcribe question, ask bar) passes: composited over a white desktop, every word and icon meets its bar from AC5. |
| AC2 | [test] | The same 7 states pass the same check with Liquid Glass on at Glass opacity 50. |
| AC3 | [test] | The same 7 states pass the same check with Liquid Glass on at Glass opacity 100. |
| AC4 | [test] | The control in `tests/pill-glass-contrast.spec.ts`, Liquid Glass off, passes in all 7 states, and its pill fill is `rgba(28, 28, 30, 0.74)` in each, as on `main`. |
| AC5 | [reading] | `tests/pill-glass-contrast.spec.ts` holds main words (`--hud-fg`) straight on the pill's fill to 4.5:1, and every other word and icon to 3:1, button words included ([Q5](questions.md)). It logs dots and does not hold them. |
| AC6 | [test] | The transcribe question is one of the loop's states: the meeting pill shows `Local`, the provider's name and the off-device badge, and the check covers each of them. |
| AC7 | [test] | Before the fix, the loop fails on the job branch: every case with Liquid Glass on is red (the 18 failures of the diagnosis). After the fix, every case in the file is green. The minimised repro of the diagnosis is this test. |

### The tint floor

| AC | Check | Criterion |
|---|---|---|
| AC8 | [test] | With Liquid Glass on, the computed background of the shown `.spot .hud` and of `.ask` is `rgb(28, 28, 30)` at alpha 0.63 at Glass opacity 0, 0.765 at 50 and 0.9 at 100, each alpha within 0.005 ([Q7](questions.md)). |
| AC9 | [test] | With Liquid Glass on, the key in the dictation pill ("Release ⌥Space to paste") has white letters (`--hud-fg`). With Liquid Glass off it keeps its grey letters (`--hud-2`) ([Q6](questions.md)). |
| AC10 | [screenshot] | The meeting-detected pill with Liquid Glass on over a white page, at Glass opacity 0 and at 100: its title, its label, its dot and "Start notes" all show. |

### What stays

| AC | Check | Criterion |
|---|---|---|
| AC11 | [reading] | The diff changes nothing Myna stores or reads at launch: `src/lib/look.ts` (the `frost` field, its default of 50, how `--frost` is set) and `src-tauri/` are not in the diff. `src/lib/Experimental.svelte` is not in the diff either, so the slider keeps its "Clear" and "Tinted" ends and its description ([Q3](questions.md), [Q8](questions.md)). |
| AC12 | [test] | The existing test of the Glass opacity slider in `tests/look.spec.ts` passes unchanged: the slider previews live by setting `--frost`, saves the new `frost`, and is disabled while Liquid Glass is off ([Q8](questions.md)). |
| AC13 | [reading] | `docs/wiki/product/stories/01-app-shell.md` says the clear end of Glass opacity keeps a dark tint behind the pill's words, and records that decision with its reason, as [`context.md`, *Wiki pages*](context.md#wiki-pages) says. |

## Out of scope

- Switching the pill's native glass to Regular style ([Q1](questions.md) (b)): the diagnosis measured it at 2.06:1 over white, unreadable on its own.
- Dark words when the window behind is light ([Q1](questions.md) (c)): it needs Screen Recording permission.
- Raising only the default Glass opacity ([Q1](questions.md) (d)).
- Renaming the slider's clear end ([Q3](questions.md) (b)).
- A fill dark enough for grey words or button words at 4.5:1 ([Q4](questions.md) (b), [Q5](questions.md) (b)).
- Measuring the real pill's glass in its own window (H5 of the diagnosis). The fill is sized for the worst case, a glass that lets white through unchanged.
- Each dictation style (orb, wave, card) and each sub-state (writing, paused, failed) as its own test case: they share the one fill rule that the capsule cases test.
- The Settings window under Liquid Glass.

## Risk

The diff is CSS in one component (`src/routes/pill/+page.svelte`), one test file and docs. No *High* or *Medium* row of `.claude/skills/trial/risk.md` matches: nothing stored, no IPC, no change to a shared `src/lib/*.ts`. **Tier: low.** The diff touches `src/routes/`, so the panel adds the ui and ux prosecutors.
