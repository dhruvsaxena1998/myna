---
tier: low
blocking: []
charges: { C4: acquitted, C50: acquitted, C51: acquitted, C52: acquitted }
---
# Trial 2: job #423, retrial

## Verdict

Tier low. No blocking charges. C4, C50, C51 and C52 fixed and acquitted. 36/36 criteria proved.

## Tier

Low, as trial 1. Retrial of C4, C50, C51 and C52 on the round 2 diff (bfa0845), with AC3, AC8 and AC9 as changed by Q12. Evidence re-tests; a judge rules.

## Evidence

Round 2 fix bfa0845. `pnpm --dir factory/dashboard test`: 80 pass, 0 fail; `check`: 0 errors; `build`: ok. Experiments on the worktree's dashboard (spare port, temp root, Playwright):

- **C4:** `isVerdict` is one predicate, `title === "Verdict"`, for the fold rule and `trialStatus`. `## Verdict (round 2)` is now neither a verdict nor an open fold; `## Verdict` is both. A unit test with both headings goes red if the predicate goes back to `/verdict/i`.
- **C50:** `context.md#glossary` and `design.md#order-of-steps`, from the Overview and the Spec tab, open the matching tab with the anchor in view; the URL stays on the dashboard and the sheet stays open. An external `https://` link opens a new page with `window.opener === null`. `packLink` is unit-tested (red when broken); `follow()` and the Svelte wiring only by this browser run.
- **C51:** (a) `## Verdict` first, no frontmatter: Latest trial `—` / `Verdict not recorded`; the card shows a neutral `not recorded` chip and the verdict line. (b) `verify.md` with a table and no `proved`: `—` / `Count not recorded`. (c) no `verify.md`: `—` / `No matrix yet`. Mutations turn the AC3, AC8 and AC12 tests red.
- **C52:** only unstaged lines: the Timeline and *Latest* show `2 event lines in an older format aren't shown`. Mixed file: the staged event shows, the note counts 1, the junk line isn't counted. Mutations turn the AC9 and AC10 tests red.

`verify.md`: 36/36, `## Round 2` above `## Round 1`. New exhibit: `exhibits/job-sheet-fixture-round2-dark.png` (a temp copy of the fixture with an extra external and a `design.md` link). No new charges. Nits, not charged: "1 event lines" (the spec fixes `<k> event lines`); a `verify.md` with only frontmatter reads `No matrix yet`.

## Rebuttal

Not needed: the charges are the author's own fixes, re-tested.

## Rulings

- **C4: acquitted (quality).** One predicate, `isVerdict = (s) => s?.title === "Verdict"` (pack.mjs:103), used by the fold rule (:112) and `trialStatus` (:202); a red-on-revert test.
- **C50: acquitted (quality).** `follow()` (JobSheet.svelte:105-114) sends `<file>.md#frag` links through `packLink` (list.ts:77) to the tab and anchor; other links open with `window.open(…, "_blank", "noopener")`. The browser run kept the sheet open.
- **C51: acquitted (quality).** pack.mjs:352 and :359 give AC3(d)/(e) and AC8's wording after Q12; mutations turn the AC3, AC8 and AC12 tests red.
- **C52: acquitted (quality).** pack.mjs:269-271 counts older-format lines; JobSheet.svelte:242 and Overview.svelte:44-46 show the note, as AC9 requires.

Remarks, not charged: "1 event lines" is the spec's fixed wording; a `verify.md` with only frontmatter reads `No matrix yet`, within AC3(d).
