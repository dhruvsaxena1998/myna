# Trial 2: job 422, retrial after build round 2

Target: the blocking charges from `trial-1.md` (C1–C8, C11, C18, C20, C22–C24) and the round-2 diff `7e71f4a..0c62ef3` (factory mode). Spec: `spec.md`, with Q6's changes to AC16 and AC27. Author testimony: `build.md` Round 2 oath.

## 1. Tier

**low**, unchanged: the round-2 diff touches only `factory/dashboard/` (tests, `pack.mjs`, Svelte components, `app.css`) and this pack. Panel for the retrial: evidence (re-proves the charges and the changed criteria), ui and ux (`.svelte` files touched). Precedent P3 still matches the paths; the round-2 diff does not touch `server.mjs`.

## 2. Testimony

Author witness: `build.md` Round 2, *Oath*. Fresh witness: round 1's, unchanged (retrial).

## 3. Leads

Retrial: the leads are the blocking charges of trial 1 and the round-2 diff.

## 4. Charges

Prosecutor ids renumbered: ui U1 → C26, ux X1–X2 → C27–C28, evidence E1–E2 → C29–C30.

### Retrial of trial 1's charges (Evidence)

Courtroom detached at `0c62ef3`: test 69/69, check 0/0, build ok; mutations restored, clean.

- C1: fixed. `slice(0,3)`→`(0,4)`, `n===m`→`n>=m`, dropped `$` in the `<n>/<m>` regex each give `fail 1`; restored 69/69.
- C2: fixed. `Behaviou?r`→`Behaviour` → red.
- C3: fixed. `startsWith("Answer:")`→`includes` → red.
- C4: fixed. Reversing non-round build sections → red.
- C5: fixed. `/230`→`/200` → red.
- C6: fixed. Dropping `withdrawn` from `RULING` → red; mutating `rulingChip` → red.
- C7: fixed. `after apply`→`apply` in `TAGS` → red.
- C8/C18: fixed. `spec.md` with `issue: [unclosed` renders 7 tabs, header issue link absent; removing the `try` turns the new test red.
- C11: fixed. Focused row: `solid 2px` outline, offset −2px, `oklch(0.708 0 0)` light / `oklch(0.556 0 0)` dark. Space opens the sheet in both themes.
- C20(a): fixed. Real mouse drag from an open Backlog onto *In progress*: `dragstart` → `drop`, one `POST /api/start?issue=999`, Backlog closes, no `pageerror`. Same in Chromium 156.
- C20(b): fixed against AC27 as changed by Q6. `writeText` rejecting → button reads `Couldn't copy` (light and dark), no `pageerror`.
- C22: fixed. `.filter(stage !== "abandoned")` → red.
- C23: fixed. `events[0]` → red.
- C24: fixed. `packView(job.pack)` → red.
- Non-blocking: C12 fixed (all four quiet-text elements 4.74 light / 6.94 dark). C13 fixed (`.chip-red` 5.37 / 5.62, `.chip-amber` 6.32 / 7.99). C14 partly fixed (`title=` present; Comfortable title 144px at 600px; Compact still 3px → C29). C17 fixed. C19 fixed (Spec 1214 → Build 0; Overview 300 → Full timeline 0; live append on Spec at 900 stays 900, AC26). C25 fixed (600/800px, both densities: `scrollWidth == innerWidth`; header wraps, controls in the window).

### Experiments requested by ui/ux

- C26 (U1): confirmed. At 640px and 560px, Comfortable and Relaxed, verify and age cells are `display:none` (`3/5` and the age gone). Title column 184px at 640, 144px at 600, 104px at 560. The list container is under 640px even at a 640px window.
- C27 (X1): nothing announced. After a Copy rejection the only live region is JobSheet's empty `P[role=status]`; `Couldn't copy` is only a button label. Start's toast (`App.svelte:183`) is a plain `div`, no role or `aria-live`.
- C28 (X2): Backlog already closed at `dragstart`, Escape doesn't reopen it; on reopen the query `o` and `needs-triage` filter are kept. Playwright can't show whether Escape cancels the native drag. Dragging over *In progress*: no drop-target styling (`built-list-drag-over-in-progress-light.png`). Chromium: the drag survives the source node being removed.
- Other round-2 behaviour: `rulingChip` and the `issue` `try` bite. The 640px column drop, tab-change scroll reset and Backlog-closes-on-drag have exhibit or script proof only (no component harness; AC16 is `[screenshot]`).

`verify.md` updated (AC1, AC8, AC9, AC16, AC25, AC27, AC31, AC38, AC39, AC41, AC43, AC45, AC50, AC61): 56 of 57 proved, 1 partial (AC8, C30), 0 failing, 0 manual beyond round 1's two supplementary checks. Exhibits added or refreshed under `exhibits/built-*` (copy-failed, drag-over, drag-escape, 560/600/640px list states, focus row, bad spec). Left running: none.

### New charges

#### C26: Below 640px list width the row drops the verify count and the age, which AC8 requires on every row
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte:21 (grid `@max-[640px]:grid-cols-...`), :65-66 (`@max-[640px]:hidden` on verify and age)
- evidence: AC8 lists the `verify` value when set and the age since `stage_since` on a row; no criterion allows dropping them at a narrow width. AC15 chips sit in the title column and are kept. At ≤640px the title column is still ≈274px, so the hide was not forced.
- experiment: screenshot the list at 640px and 560px windows, Comfortable and Relaxed, with a job that has `verify: 3/5` and `stage_since`; confirm the two cells are gone and how much the title truncates.
- spec-change: yes, if the narrow-width drop stays (AC8 would need to allow it), or the fix keeps the cells.

#### C27: A refused Copy is not announced to screen readers, and neither is Start's failure toast
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/Overview.svelte:27 (`{copied || "Copy"}`); factory/dashboard/src/App.svelte:183 (toast `<div>` with no `role` or `aria-live`)
- evidence: `Couldn't copy` swaps into the button label with no live region; Start's toast has none either. The on-button message meets AC27's wording and Q6 for sighted use (judged acceptable); the silent failure for screen readers is the hole.
- experiment: accessibility-tree snapshot (or live-region check) right after a `writeText` rejection: is anything announced?

#### C28: Dragging from the Backlog gives no cue once the Backlog closes, and a cancelled drag leaves the owner with nothing
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/Backlog.svelte:55-58; factory/dashboard/src/App.svelte:148-150 (`ondragover` only `preventDefault`)
- evidence: cancel-leaves-closed matches Q6 (not charged as a bug; disclosed in build.md Round 2). Q6 did not decide feedback: no drop-target highlight on *In progress*; after a cancel no message, the owner reopens the Backlog. Whether query and filter survive reopen is untested.
- experiment: drag an issue, Escape mid-drag, screenshot; is the Backlog closed, are query and filter kept on reopen? Drag over *In progress* and screenshot for drop-target styling. Confirm in Chromium the drag survives the source being removed (builder saw WebKit only).
- spec-change: yes, if a drop-target highlight is added (changes AC16's screenshot).


#### C29: In Compact at about 600px, a needs-you row's title shrinks to 1 to 3 characters
- prosecutor: evidence
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte (the compact title line beside the `shrink-0` phrase)
- evidence: at 600px Compact, `.truncate` measures 3px; `built-list-600px-compact-light.png` shows "I Answer open questions" and "Ne… Approve the merge". 67px at 800px. C14's `title=` and the column drop don't fix Compact.
- experiment: none

#### C30: Below a 640px list width the verify and age cells are dropped, but AC8 lists them for every row
- prosecutor: evidence
- class: quality
- where: factory/dashboard/src/lib/JobRow.svelte (`@max-[640px]:hidden`)
- evidence: C26's experiment above: any window up to about 672px loses `3/5` and the age. This is the round-2 C25 fix; the spec has no narrow-width carve-out, so AC8 is only partly proved.
- experiment: none
- spec-change: yes, AC8 needs a narrow-width exception, or the fix has to keep the cells.

Ui/ux on round-1 fixes: C11, C12, C13, C14, C17, C19 fix looks right; C20 concern → C27, C28; C25 concern → C26.

## 5. Rebuttal

Fresh witness, evidence only. Trial 1's retried charges C1–C8, C11, C18, C20, C22–C24 have Evidence's "fixed" results above; the witness rebuts only the new charges.

- C26: no rebuttal; the measurement shows verify and age hidden at 640px and 560px, `JobRow.svelte:65-66` has `@max-[640px]:hidden`. Mitigation only: `build.md` Round 2 added the drop to fix C25's 600px overflow; `title=` present, Comfortable title 144px at 600px.
- C27: partial; AC27 and Q6 (`questions.md:35`) put the message on the button, and the trial calls that acceptable for sighted use. No live region found and no `aria-live` in `App.svelte`, so the screen-reader hole has no rebuttal.
- C28: partial; Q6 (`questions.md:35`) says the Backlog closes as soon as a drag starts, so cancel-leaves-closed is as ruled; query and filter are kept on reopen; the drag survives in Chromium. The missing drop-target highlight has no rebuttal; AC16 does not require one.
- C29: no rebuttal; Compact title measured 3px at 600px; `build.md` Round 2 oath 7 admits the narrow layout was tested in Comfortable only.
- C30: no rebuttal; AC8 has no narrow-width carve-out; `build.md` Round 2 chose the column drop for C25 without a spec change.

## 6. Ruling

Judge agent (opus), on the charges, attached evidence and rebuttals only. Verbatim:

C1: acquitted
- why: Evidence's mutations (`slice(0,3)`→`(0,4)`, `n===m`→`n>=m`, dropping `$` in the `<n>/<m>` regex) each turn a test red, and restoring them gives 69/69.
- next: none

C2: acquitted
- why: The `Behaviou?r`→`Behaviour` mutation turns a test red.
- next: none

C3: acquitted
- why: The `startsWith("Answer:")`→`includes` mutation turns a test red.
- next: none

C4: acquitted
- why: Reversing the non-round build sections turns a test red.
- next: none

C5: acquitted
- why: The `/230`→`/200` mutation turns a test red.
- next: none

C6: acquitted
- why: Dropping `withdrawn` from `RULING`, or mutating `rulingChip`, turns a test red.
- next: none

C7: acquitted
- why: Changing `after apply`→`apply` in `TAGS` turns a test red.
- next: none

C8: acquitted
- why: A `spec.md` with `issue: [unclosed` renders 7 tabs with no header issue link, and removing the `try` turns the new test red.
- next: none

C11: acquitted
- why: The focused row has a `solid 2px` outline at offset -2px in both themes (`JobRow.svelte:21` focus-visible classes), and Space opens the sheet.
- next: none

C18: acquitted
- why: It is fixed with C8, by the same bad-frontmatter test (7 tabs, no header issue link; the test goes red without the `try`).
- next: none

C20: acquitted
- why: (a) A real mouse drag from the Backlog onto *In progress* sends one `POST /api/start?issue=999` with no `pageerror`, in WebKit and in Chromium 156. The Backlog closes on dragstart (`Backlog.svelte:55-58`), as Q6 ruled. (b) When `writeText` rejects, the button reads `Couldn't copy` with no `pageerror`, which meets AC27 as changed by Q6.
- next: none

C22: acquitted
- why: Mutating `.filter(stage !== "abandoned")` turns a test red.
- next: none

C23: acquitted
- why: Mutating `events[0]` turns a test red.
- next: none

C24: acquitted
- why: Mutating `packView(job.pack)` turns a test red.
- next: none

C26: guilty
- why: `JobRow.svelte:65-66` puts `@max-[640px]:hidden` on the verify and age cells. Evidence measured both gone at 640px and 560px in Comfortable, yet `spec.md:68` (AC8) lists both for a Comfortable row with no narrow-width exception. Class quality, so it does not block.
- next: Either keep the verify and age cells at narrow widths (shrink the stage-bar column instead), or the owner adds a narrow-width exception to AC8.
- spec-change: yes

C27: guilty
- why: `Overview.svelte:27` swaps `Couldn't copy` into the button label with no live region, and the toast at `App.svelte:183` is a plain `div` with no `role` or `aria-live`. Evidence found nothing announced after a rejection. Class quality, so it does not block.
- next: Add `role="status"` (or `aria-live="polite"`) to the toast, and announce the Copy result through a live region.

C28: guilty
- why: `App.svelte:148` only calls `preventDefault` on dragover, and Evidence's screenshot `built-list-drag-over-in-progress-light.png` shows no drop-target styling. The Backlog staying closed after a cancel matches Q6, and the query and filter are kept on reopen, so that part is acquitted. Class quality, so it does not block.
- next: Highlight *In progress* while a factory-issue drag is over it.
- spec-change: yes

C29: guilty
- why: In Compact at 600px the `.truncate` title measures 3px, and `built-list-600px-compact-light.png` shows "Ne… Approve the merge". The builder's oath in build.md admits the narrow layout was tested in Comfortable only. Class quality, so it does not block.
- next: In Compact at narrow widths, let the phrase shrink or wrap, or give the title a minimum width.

C30: guilty
- why: It is the same defect as C26: `JobRow.svelte:65-66` `@max-[640px]:hidden` against `spec.md:68` (AC8), which has no narrow-width exception. Evidence measured the cells lost up to about a 672px window. Class quality, so it does not block.
- next: Fix it with C26: keep the cells, or the owner amends AC8.
- spec-change: yes

Remarks
- No blocking charges remain: all 14 retried charges are acquitted, and C26–C30 are quality-class at tier low.
- C26 and C30 are duplicates and should go to the owner as one AC8 question.
- AC27 says Copy shows `Couldn't copy` "the way *Start* shows its failure", but Start uses a toast and Copy uses its button label. Evidence accepted the button label, so the owner may want AC27's wording tightened.
- AC16 and the column drop at 640px are proved only by exhibits or scripts; there is no component test.

Precedents: none proposed. No architecture debt filed this round.

## 7. Verdict

Tier **low**. **Blocking: none.** All 14 retried charges acquitted. Non-blocking guilty (quality): C26 (= C30), C27, C28, C29. **To the owner (spec-change):** C26/C30 (AC8 at narrow widths), C28 (drop-target highlight). Manual checks: none.
