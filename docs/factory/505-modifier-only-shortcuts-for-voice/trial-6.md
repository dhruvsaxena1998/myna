---
tier: high
blocking: [C502]
charges:
  C500: guilty
  C501: escalated
  C502: guilty
  C503: guilty
  C520: guilty
  C521: unproven
  C530: guilty
---

## Verdict

High tier. Blocking: C502. C501 is escalated to the owner (spec change). Every charge of trial 5 is fixed, and the code matches the owner's Q47, Q48 and Q49.

- C502: nothing tests that a click during the second press of a double tap leaves the press dirty.

Not blocking: C500, C503, C520 and C530 (quality, guilty), and C521 (quality, unproven).

## Tier

High: the diff changes the shortcut processor (`hotkey.rs`, `shortcuts.rs`), how a stored setting (`voice_min_key_ms`) is read, and the stream's thread. This round reviews trial 5's blocking charges C401, C402 and C411, the owner's Q47, Q48 and Q49, and the quality fixes, on the round 6 diff `47ad5a1..e67d7e0`.

## Testimony

Author: the Oath in `build.md` *Round 6*. The fresh witness from trial 2 stands for the code this round doesn't change.

## Charges

Phase one: architecture and ui filed charges. Correctness, ux, security, compatibility and standards filed none. Security's lead (a stale `Second` after a menu stop) went to correctness, which found nothing a user can see: the next event clears it.

### C500: design.md describes a `Shortcuts::due()` that doesn't exist and a loop that never polls
- prosecutor: evidence
- class: quality
- where: docs/factory/505-modifier-only-shortcuts-for-voice/design.md:75 and :103
- evidence: design.md:75 names `Shortcuts::due()`, but `git grep -n "fn due" src-tauri` finds only update.rs:95. The code is `Shortcuts::wait` (shortcuts.rs:380), which polls every 50 ms while a press is held. design.md:103 says the loop "ticks when a quick tap's window is due", but `step` ticks on every turn.
- experiment: none (by reading).
- fix: name `wait`, describe the 50 ms poll while held, and say that `step` ticks every turn.
- phase two: by reading, in phase zero (`git grep -n "fn due" src-tauri` finds only update.rs:95).
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C501: The Listen header's keycaps don't show the L/R mark that Q49 asks for
- prosecutor: evidence
- class: quality
- spec-change: yes (AC50 and AC82 name only the shortcut row)
- where: the StagePath header summary; onboarding's "You're set" keycaps
- evidence: with Dictate `RAlt`, the header reads "Hold ⌥" with no mark, while the row shows ⌥ with a small R. With `LCtrl+RAlt` the header reads "Hold ⌃⌥" (settings-voice-modifier-key-dark.png).
- experiment: screenshot `.scratch/t6/c430-RAlt-light.png` in the trial worktree.
- fix: show the mark in StagePath and on onboarding's last step, or ask the owner whether the row is enough.
- phase two: the phase zero screenshot shows "Hold ⌥" with no mark for `RAlt`.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C502: Nothing tests that a click during the second press leaves the press dirty
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/hotkey.rs `click`, the `State::Second => self.reset(true)` arm
- evidence: mutation Q5 (`reset(true)` → `reset(false)`) passes all 691 tests. Oath item 1 says a click "resets dirty". The AC90 hotkey test follows the click with a full release, so it can't tell dirty from clean.
- experiment: Q5, 691 passed.
- fix: in `a_key_a_modifier_or_a_click_during_the_second_press_discards`, assert `p.dirty` after the click.
- phase two: run in phase zero: mutation Q5 passes all 691 tests.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C503: `held_key`'s new `Second` arm has no test
- prosecutor: evidence
- class: quality
- where: src-tauri/src/shortcuts.rs:409 (`matches!(x.p.state, Press::Hold(_) | Press::Second)`)
- evidence: mutation E2 (drop `| Press::Second`) passes all 691 tests. With it dropped, a keyed second press (⌘A) still held when the tap times out has no key to check during catch-up, so the catch-up reads ⌘ alone as the release and locks while A is down.
- experiment: E2, 691 passed.
- fix: extend the AC74 catch-up test with a keyed shortcut in its second press.
- phase two: run in phase zero: mutation E2 passes all 691 tests.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C520: The L/R mark is markup inside ShortcutButton, so the other places that show keys can't use it without copying it
- prosecutor: architecture
- class: quality
- where: src/lib/ShortcutButton.svelte:13; the other keycap renderers are src/lib/StagePath.svelte:40, src/routes/onboarding/+page.svelte:167 and :170, and src/lib/Pill.svelte:47/61
- evidence: shortcut.ts owns the accelerator format (`keycaps`, `sided`), but ShortcutButton splits the accelerator again, takes the mark from the raw token (`k[0]`), and keeps the mark's CSS to itself. Four other renderers draw keycaps with no side, so C501 could only be fixed by copying this markup.
- experiment: `git grep -n "keycaps(" -- src` finds five call sites, and only one draws a side.
- fix: shortcut.ts returns the side with each keycap, or one small `Keys.svelte` draws a run of keycaps, used at all five sites.
- phase two: not run. It is a quality charge, and its grep is a reading claim.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C521: `wait` returning `None` depends on a hotkey invariant that no test checks, and the tap deadline is computed in two modules
- prosecutor: architecture
- class: quality
- where: src-tauri/src/shortcuts.rs:380-386 (`wait`) against src-tauri/src/hotkey.rs:178 (`tick`) and :253-255 (the silent `Hold` → `Tapped`)
- evidence: `wait` blocks forever unless the active slot is `Hold` or `Tapped`. That is correct only while `Hold` → `Tapped` is the one silent transition (Oath item 3), a rule of hotkey.rs relied on in shortcuts.rs. The property test never checks `wait`. The deadline is written twice (`at + DOUBLE_TAP - now` and `now - at >= DOUBLE_TAP`).
- experiment: by reading. Make a hotkey path enter `Tapped` with no answer and no `Hold` before it, then run `cargo test --lib`. Expect every test to pass.
- fix: in the property test, assert that `s.wait(t).is_none()` implies `s.tick(t + 1.0)` takes nothing. Optionally, add `Processor::due()` and use it in both places.
- phase two: not run. It is a quality charge, by reading.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.

### C530: The L/R mark is 9px, smaller than any size in DESIGN.md, and it sits on the keycap's bottom border
- prosecutor: ui
- class: quality
- where: src/lib/ShortcutButton.svelte:22 (`.side { align-self: end; font-size: 9px; … }`); design/tokens.css:331 (the keycap has no vertical padding)
- evidence: DESIGN.md *Type* sets caption (11px) as the smallest size. Enlarged 8x, exhibits settings-voice-modifier-key-*, onboarding-key-modifier-only-light and settings-voice-hyper-key-dark show the L and R about 0.5px above the bottom border. Contrast passes in both themes.
- experiment: none (by reading and enlarging the exhibits).
- fix: use `--fs-caption` (11px), or name the mark and its size in DESIGN.md, and add 1–2px of space below it.
- phase two: not run. Enlarged exhibits, by reading.
- rebuttal: no rebuttal. The author testimony (`build.md` *Round 6* *Oath*) gives no test, output or code reference against it.


## Rulings

The judge's rulings, verbatim.

- C500: guilty. The cited grep finds only `update.rs:95` for `fn due`, and the code is `Shortcuts::wait` (shortcuts.rs:380), which polls every 50 ms while a press is held. There is no rebuttal. Next step: rewrite design.md:75 and :103 to name `wait`, describe the 50 ms poll and say that `step` ticks every turn. This is quality, so it doesn't block.
- C501: escalated. The screenshot shows "Hold ⌥" with no L/R mark for `RAlt` while the shortcut row shows one. It carries `spec-change: yes` because AC50 and AC82 name only the shortcut row. Next step: the owner decides whether the StagePath header and onboarding's last step must show the mark, or whether the row is enough.
- C502: guilty. Mutation Q5 (`reset(true)` → `reset(false)` in hotkey.rs `click`, `State::Second`) passes all 691 tests. Nothing checks Oath item 1's claim that a click "resets dirty", because the AC90 test ends with a full release. Next step: in `a_key_a_modifier_or_a_click_during_the_second_press_discards`, assert `p.dirty` right after the click, and show that Q5 now fails.
- C503: guilty. Mutation E2 (drop `| Press::Second` at shortcuts.rs:409) passes all 691 tests. Next step: extend the AC74 catch-up test with a keyed shortcut (⌘A) still in its second press when the tap times out, and show that E2 now fails. This is quality, so it doesn't block.
- C520: guilty. `git grep -n "keycaps(" -- src` finds five call sites, and only ShortcutButton.svelte:13 draws a side. Next step: have shortcut.ts return the side with each keycap, or add one `Keys.svelte` used at all five sites. Do this together with the C501 ruling. This is quality, so it doesn't block.
- C521: unproven. The charge rests on reading. Next step: run its experiment, and in the property test assert that `s.wait(t).is_none()` implies `s.tick(t + 1.0)` takes nothing. Optionally add one `Processor::due()`. This is quality, so it doesn't block.
- C530: guilty. ShortcutButton.svelte:22 sets `font-size: 9px`, below the 11px caption size. The enlarged exhibits show the mark about 0.5px above the bottom border. Next step: use `--fs-caption`, or name the mark and its size in DESIGN.md, and add 1–2px of space below it. This is quality, so it doesn't block.

Architecture debt: none filed.

Precedents: none applied by a guilty charge; none proposed.

## Retro

None.

- C500, C503, C520, C530: skipped. Doc drift, a test gap, and a design-token size that DESIGN.md already sets.
