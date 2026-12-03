# Trial 3: job 401, retrial of round 3

Target: `f0a74c8^..f0a74c8` (round 3's code commit), on trial 2's blocking charge X3 and the optional fixes U5 and X4.

## 1. Tier: low

Unchanged: the diff stays in `factory/dashboard/`. Panel: security, ui, ux and architecture (one combined agent for a ~30-line diff), and evidence.

## 2. Testimony

Author witness: `build.md` → `## Round 3` → *Oath*. Retrial: steps 4 to 7 only.

## 4. Charges

### security

No charges. `md` is `html: false` (server.mjs:12), so pack text cannot put a raw `<details ` into `html`. `foldable` is a boolean computed from server output only, and the error text is a Svelte text node (escaped).

### ui

No charges. The live region is always rendered, empty when there is no error (zero height, the `mb-2` is dropped), so the layout does not shift. `role="status"` already implies polite, so `aria-live` is redundant but harmless.

### ux

#### U6: the refresh-error line promises a retry that may be a long time away, and gives no action
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:79
- evidence: none yet. The effect reruns only when `version` bumps, and `version` bumps only on a successful `load()` from an SSE `change` event (App.svelte:37). An idle job produces no change, so a transient 500 leaves the "last copy" banner on screen until a file changes. Closing and reopening the sheet refetches (job id reset), but the message does not say so.
- experiment: none
- spec-change: no

AC14 itself (buttons only on tabs with a fold, acting on the current tab only) is followed through correctly: `foldable` and `setAll` both select on `details[data-fold]`, the same markup. The test covers the prose-mention case, Spec and Build. Not charged: `foldable` is false on a tab whose only folds are inside `<pre>` or `<code>`. Those are escaped, so it is correct.

### architecture

No charges. `html.includes("<details ")` is a string sniff of the server's own output. It is documented and safe while `html: false` holds (AC20 tests it), and A5 asked for it. The field is additive and optional, so an old client ignores it.

### Evidence (results and checks)

# Evidence, round 3 (401), head b35854b, new diff f0a74c8

Verify: 24/24 pass (full matrix in docs/factory/401-.../verify.md `## Round 3`). Test 21/21, check 0 errors. Bite: foldable mutated to `includes("data-fold")` -> `foldable flag per tab` red, restored green.

### Charges from trial 2
- X3: fixed. Tab `x3` (prose, inline code, `<details data-fold>` in code span): 0 folds, 0 buttons. Build, Trials, Questions, Evidence, Design: buttons. #258 Context/Timeline/migration: none.
- U5: fixed. `p[role=status][aria-live=polite]` exists before, during and after the error (empty text when no error).
- X4: fixed. Refresh error: "Couldn't refresh the pack (boom). Showing the last copy; it retries on the next file change." (14 tabs, Build kept). First load in browser: "Couldn't load the pack: boom", 0 tabs, no loading line. Both themes.

### New charges
none. Notes (not charges): the AC22 script label mismatch is the script's, not the app's; the always-rendered empty status `<p>` has no visible gap in screenshots.

## 5. Rebuttal

#### U6

No rebuttal (quality charge; the author witness was not asked to rebut).

## 6. Ruling (judge agent, opus; verbatim)

U6: unproven
- why: cited code reads as charged (JobSheet.svelte:79 message; App.svelte:37-38 `version++` only after a successful `load()`), but that is exactly what AC8 specifies ("the error shows as a line above it until the next successful refresh"), and the message states it truthfully. "May be a long time away" has no evidence (evidence: none yet). Class quality, so non-blocking at any verdict.
- next: optional copy tweak, no behavior change: append "Close and reopen to retry now." to the refresh-error line. A retry button or timed retry would go beyond AC8 and need the user (spec change); not required.

Trial 2 charges, per Evidence round 3 (head b35854b, verify 24/24, test 21/21, check 0 errors, bite on `foldable` red then green):
- X3 (blocking): closed. Tab `x3` with a prose mention and a `<details data-fold>` inside a code span shows 0 folds and 0 buttons; tabs with real folds (Build, Trials, Questions, Evidence, Design) show buttons; #258 Context/Timeline/migration show none. Matches AC14; the ux prosecutor confirms `foldable` and `setAll` both select on `details[data-fold]`.
- U5 (optional): closed. `p[role=status][aria-live=polite]` present before, during and after the error (JobSheet.svelte:78).
- X4 (optional): closed. Refresh error keeps the 14 tabs with the "last copy" line; first-load error shows "Couldn't load the pack: boom", no tabs, no loading line (JobSheet.svelte:79-81), both themes.

Remarks: `aria-live="polite"` is redundant with `role="status"` (ui prosecutor); harmless, no action.

## 7. Verdict

Tier low. No blocking charges: X3 closed, no new correctness, compatibility or security charge. U6 unproven and quality (non-blocking). Nothing escalated (no `spec-change: yes`). Clear to proceed.

Architecture debt filed: none new. Precedents: none proposed.

Exhibits: superseded round 1 and 2 screenshots removed by the user's choice; round 3, the charge proofs and every screenshot the record links to are kept.
