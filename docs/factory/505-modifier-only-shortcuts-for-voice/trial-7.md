---
tier: high
blocking: []
charges:
  C600: escalated
  C601: guilty
  C602: guilty
  C610: unproven
  C611: guilty
  C612: guilty
---

## Verdict

High tier. No blocking charges. C600 is escalated to the owner (spec change): at the Settings window's minimum width, the Listen header clips a Hyper shortcut's last keycap. Every charge of trial 6 is fixed (C500, C502, C503, C520, C521, C530), each shown by a mutation.

Not blocking: C601, C602 and C611 (quality, guilty), C610 (quality, unproven), and C612 (standards, R8 should, guilty).

## Tier

High: the diff changes the shortcut processor's tests (`hotkey.rs`, `shortcuts.rs`, `fnkey.rs`) and adds a shared keycap component used by the pill, the Listen header, onboarding and the shortcut button. This round reviews trial 6's blocking charge C502, the owner's Q51 (which covers C520), and the quality fixes C500, C503, C521 and C530, on the round 7 diff `e67d7e0..40dd411`.

## Testimony

Author: the Oath in `build.md` *Round 7*. The fresh witness from trial 2 stands for the code this round doesn't change.

## Charges

Phase zero: Evidence filed C600 to C602. Phase one (all seven prosecutors in one agent): ui filed C610, architecture C611 and standards C612; correctness, ux, security and compatibility filed none. Phase two: C610's experiment was not run, since a quality charge cannot block.

### C600: With Hyper at the Settings window's minimum width, the Listen header cuts the ⇧ keycap in half and hides its L
- prosecutor: evidence
- class: quality
- spec-change: yes (the fix changes what the header shows at narrow widths, and Q51 says the mark shows there)
- where: src/lib/StagePath.svelte:62 (`.sv … white-space: nowrap; overflow: hidden`), with src/lib/Keys.svelte:9
- evidence: The committed `exhibits/settings-voice-hyper-key-light.png` (640px) shows "Hold ⌃L ⌥L ⌘L ⇧", with the ⇧ cap cut off; round 6's shot of the same state shows all four caps whole. Measured at 640px with `LCtrl+LAlt+LSuper+LShift`: `{"svRight":433,"scrollW":146,"clientW":131,"kbdRights":[358,388,418,448]}`, so the last cap overflows by 15px. It isn't clipped at 700px or wider. tauri.conf.json:45 sets `"minWidth": 640`.
- experiment: run (the measurement above).
- fix: a stage-path test at 640px with Hyper asserting `.sv` scrollWidth ≤ clientWidth; then fit the header (for example drop the marks in the header when it overflows, or let it wrap).
- phase two: run in phase zero (measured overflow above).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.

### C601: On the pill the mark sits on the text baseline, not 2px up as DESIGN.md says
- prosecutor: evidence
- class: quality
- where: src/lib/Pill.svelte:163 (`.hud :global(kbd)` stays inline); src/lib/Keys.svelte:12; DESIGN.md *Keycap*
- evidence: tokens.css:331 sets `inline-grid` for `.prefs` and `.stage-path` keycaps only, so `align-self: end` and `margin-bottom: 2px` do nothing on the pill. Measured gap from the mark's bottom to the keycap's bottom: capsule 0.42px, card 0.21px, against 2.0px in Settings.
- experiment: run (the measurement above).
- fix: lay out the pill's kbd the same way, or say in DESIGN.md that the pill's mark sits on the baseline.
- phase two: run in phase zero (measured gaps above).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.

### C602: Nothing checks the builder's claim that the pill now reads the key's name to a screen reader
- prosecutor: evidence
- class: quality
- where: src/lib/Keys.svelte:9 (`aria-label={spoken(accel)}`); tests/pill.spec.ts:34
- evidence: Mutation K3 (removing `aria-label` from Keys) turns 3 tests red, and no pill test.
- experiment: run (K3).
- fix: in the AC91 pill test, assert `getByRole("img", { name: "Right Option" })` inside the status.
- phase two: run in phase zero (K3: no pill test red).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.

### C610: The pill and onboarding's last step now read the key as an image in the middle of a sentence, inside the pill's live status region
- prosecutor: ui
- class: quality
- where: src/lib/Keys.svelte:9 (`<span class="keys" role="img" aria-label={spoken(accel)}>`), used in src/lib/Pill.svelte:60 inside `div.spot[role=status]` (src/routes/pill/+page.svelte:212), and in src/routes/onboarding/+page.svelte:167 and :170
- evidence: Under `role="img"` the children are presentational, so "⌥R" is replaced by "Right Option". An img inside prose and inside a live region is usually announced as a separate image item ("Release, Right Option, image, to paste"). Before this round the pill and onboarding exposed plain text. By reading; no screen reader run.
- experiment: `toMatchAriaSnapshot` on the pill's status; VoiceOver by the owner.
- fix: in Keys, `aria-hidden="true"` on the kbds plus `<span class="sr-only">{spoken(accel)}</span>` (tokens.css:275), so the name reads inline as text.
- phase two: not run. The charge is quality class, which can't block at any ruling, so the experiment was not scheduled; the owner's VoiceOver check is added to the PR's manual notes.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.

### C611: DESIGN.md's Keycap entry doesn't match the code in three places
- prosecutor: architecture
- class: quality
- where: DESIGN.md:92; src/lib/Pill.svelte:164 (its comment)
- evidence: (1) "every place that shows a shortcut", but main/+page.svelte:248 draws `<kbd>⌘,</kbd>` and onboarding:133/141 and VoiceShortcut:95 draw `<kbd>fn</kbd>` bare. (2) "its symbol in the surrounding text size", but tokens.css:332 sets `.prefs` kbd to 12px inside a 13px button. (3) "`--text-2` (the words' colour on the pill)", but under Liquid Glass the pill's kbd is `--hud-fg` and the mark inherits it, while the words are `--hud-2`.
- experiment: none for (1) and (2); for (3), compare computed colours with `html[data-liquid]`.
- fix: wording only: "a user's shortcut"; footnote size in Settings; on the pill the mark takes the keycap's colour. Fix the Pill comment too.
- phase two: not run; (1) and (2) are by reading of cited lines.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.

### C612: Keys.svelte's header comment names the questions but not the issue
- prosecutor: standards
- class: standards
- rule: R8 (should)
- where: src/lib/Keys.svelte:1-2
- evidence: The comment names Q49 and Q51 but not #505. R8 asks a new component's opening comment to name "the issue that asked for it".
- experiment: none
- phase two: none needed.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 7* *Oath*) gives no test, output or code reference against it.


## Rulings

The judge's rulings, verbatim.

- C600: escalated — The 640px measurement (`kbdRights` 448 against `svRight` 433, 15px overflow; tauri.conf.json:45 `minWidth: 640`) shows the ⇧ cap clipped, and nobody rebutted it. The charge carries `spec-change: yes` because any fix changes what the header shows at narrow widths, against Q51. Next: the user picks between dropping the header marks when they overflow and letting the header wrap. Then add a 640px Hyper stage-path test asserting `.sv` scrollWidth ≤ clientWidth.
- C601: guilty — The measured mark-to-keycap gaps on the pill are 0.42px (capsule) and 0.21px (card), against 2.0px in Settings. That matches tokens.css:331 giving `inline-grid` only to `.prefs` and `.stage-path`. No rebuttal. Next: either give the pill's kbd the same layout, or change DESIGN.md *Keycap* to say the pill's mark sits on the baseline.
- C602: guilty — Mutation K3 (removing `aria-label` in Keys.svelte:9) turns 3 tests red and no pill test, so nothing checks the builder's claim about the pill. No rebuttal. Next: in the AC91 pill test, assert `getByRole("img", { name: "Right Option" })` inside the status.
- C610: unproven — The concern is plausible, but it rests on reading the code only: no aria snapshot and no screen reader run. Next: run `toMatchAriaSnapshot` on the pill's `role=status` and on onboarding:167/170, and have the owner check with VoiceOver. If the key reads as a separate image, switch to `aria-hidden` kbds plus a `.sr-only` name.
- C611: guilty — Points (1) and (2) are mismatches you can see in the cited lines (main:248 and onboarding:133/141 bare kbds, tokens.css:332 at 12px inside a 13px button). Point (3) was not measured and stays unproven. Next: fix the DESIGN.md:92 wording and the Pill.svelte:164 comment, and compare computed colours under `html[data-liquid]` for (3).
- C612: guilty — Keys.svelte:1-2 names Q49 and Q51 but not #505, which R8 (should) asks a new component's opening comment to name. Next: add #505 to the header comment.

Architecture debt: none filed.

Precedents: none applied by a guilty charge; none proposed.

Lead not charged (older than this job's diff): `session.rs:273` always sends the main Dictate key to the pill, even when the second key or the cleanup key started the dictation.

## Retro

None.

- C601, C602, C611: skipped. Layout, a missing test assertion and doc drift, not a pattern of how code is written.
