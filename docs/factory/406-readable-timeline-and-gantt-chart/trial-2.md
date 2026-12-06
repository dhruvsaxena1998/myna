---
tier: low
blocking: []
charges:
  C1: acquitted
  C3: acquitted
  C4: acquitted
---

## Verdict

Tier low. No blocking charges. The retrial of C1, C3 and C4 after build round 2 acquits all three: each fix is proved in Chromium, light and dark. No new charges. 45/46 criteria proved; AC46 waits for the merge.

## Scope

Retrial of trial 1's guilty charges C1, C3 and C4 (all class quality; the owner chose to fix them, `questions.md` Q19) and the round 2 diff (`d2f65ae..136a51c`, one file: `factory/dashboard/src/lib/Timeline.svelte`). Panel: evidence, ui and ux.

## Charges

The prosecutors' round 2 checks:

- **ui and ux:** no new charges. C1, C3 and C4 fixes look complete (hit line limited to `TOP-4..TOP`, Timeline.svelte:183, dashed line `pointer-events="none"`; chevron on expandable rows, `group-open:rotate-45`; focused marker turns foreground and semibold).
- **Evidence:** `pnpm --dir factory/dashboard test` 114/114; `pnpm --dir factory/dashboard check` 0 errors, 0 warnings.
  - C1: `elementFromPoint` at each marker's x on a crossed bar's centre line returns the bar's `rect` in all 3 crossings, light and dark. The marker word and stub still take hover and focus (AC27, AC28).
  - C3: `[data-chevron]` on the 6 rows with agent lines, not on PR/Merge; rotate -45deg closed, 45deg open. Exhibits `trial-2-table-closed-<theme>.png`, `trial-2-table-open-<theme>.png`.
  - C4: on `:focus-visible` the line's stroke and the word's fill turn from red to the foreground colour and the weight goes 400 to 600; opacity stays 1. Exhibit `trial-2-marker-focus-<theme>.png`.
  - New charges: none.

## Rebuttal

None filed: the round 2 checks find each fix complete.

## Rulings

By the judge agent (opus), verbatim.

- **C1: acquitted.** In round 2, elementFromPoint returns the bar's rect at all 3 crossings, light and dark. The code agrees: in the factory-406 worktree's Timeline.svelte, the hit line now runs only from TOP-4 to TOP, and the dashed line has pointer-events="none". Hover still works on the marker word and the stub, and Tab focus still opens the panel (AC27, AC28).
- **C3: acquitted.** `[data-chevron]` is on the 6 expandable rows and missing from PR/Merge, which has nothing to expand. It turns from -45deg closed to 45deg open (group-open:rotate-45 on the span), light and dark, as in the exhibits.
- **C4: acquitted.** On :focus-visible, the stroke and fill turn from red to the foreground colour and the word goes from weight 400 to 600, in light and dark. The group-focus-visible:stroke-foreground and fill-foreground/font-semibold classes on the marker match the measured values.

No precedent proposals. Architecture debt: none.

## Retro

None. No guilty charges.
