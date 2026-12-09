---
proved: 88/91
failing: []
---

88/91 proved.

- No criterion fails.
- AC84, AC85 and AC86 wait on the owner's keyboard recheck (*Round 6* checklist, plus step 8 under *Round 7*). Add: with VoiceOver on, the pill reads "Release Right Option to paste" in one sentence.

## Round 8

Builder's check, no trial. Round 8 changes `Keys.svelte`, `StagePath.svelte`, `ShortcutButton.svelte`, a Pill comment and DESIGN.md; no key handling. Round 7's rows all carry forward (pass), with these changes:

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 to AC90 | the round 7 rows below | unchanged; green in the round 8 gate (Rust 691, UI 493) | pass, except AC84 to AC86 waiting |
| AC91 | `tests/voice.spec.ts`, `tests/onboarding.spec.ts`, `tests/pill.spec.ts` "AC91" | now also assert the key's name reads inline in the aria snapshot ("Release Right Option to paste", "hold Right Option and talk", "Hold Right Option", no `img`); red before the C610 change with `- img "Right Option"` | pass |
| AC92 | `tests/stage-path.spec.ts` "AC92" | 640px, Hyper: `.sv` scrollWidth ≤ clientWidth, the last kbd inside `.sv`, the nav inside the header; red before the fix (146 against 131), green after; exhibit `settings-voice-hyper-key-{light,dark}` shows the wrap | pass |

## Round 7

Run in the trial worktree `myna.trial-505`, reset to the job branch at `40dd411`. The round 7 code diff is `e67d7e0..40dd411`: the new `Keys.svelte`, its use in `ShortcutButton.svelte`, `StagePath.svelte`, `Pill.svelte` and the onboarding page, three AC91 UI tests, and test-only changes in `hotkey.rs`, `fnkey.rs` and `shortcuts.rs`. AC91 is new, so the job has 90 criteria (AC40 stays removed).

Done-checks: Rust 691 passed, 0 failed, 12 ignored, in 12.5 s. Playwright 492 passed (the full suite, port 1461). `pnpm check` 0 errors, 0 warnings. Clippy: the same 13 warnings as round 6, none in this diff (`agent.rs`, `ai.rs`, `echo.rs`, `folders.rs`, `markdown.rs`, `rules.rs`, `download.rs`, `lib.rs:1201`).

Mutations, Rust:
- Q5 (a click during the second press resets clean, not dirty) → 1 red, `hotkey::…a_key_a_modifier_or_a_click_during_the_second_press_discards` at the new `p.dirty` assertion (round 6: 0 red).
- E2 (`held_key` ignores `Second`) → `fnkey::…a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` red at `fnkey.rs:403` (round 6: 0 red). `meeting_session::…a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed in the same run; it is a load-sensitive clock test this round doesn't touch and passed in the full run.
- W0 (no `Tapped` arm in `wait`) → 2 red: the property test ("run 6: a tick took something while the loop would block") and `the_streams_loop_wakes_only_for_a_press_held_or_a_quick_taps_window`.
- W0 with the property test's generator put back as in round 6 → only the loop test red: the property test needs the widened generator to bite, as `build.md` says.

Mutations, frontend (voice, meeting, onboarding, pill, stage-path and dictation specs, 154 tests):
- K1 (`Keys.svelte` draws no mark) → 10 red: the three AC91 tests, AC50 ×4, AC51, AC55, AC60.
- K2 (the mark is always L) → 7 red: the three AC91 tests, AC50 ×4.
- K3 (no `aria-label` on `Keys`) → 3 red: AC91 onboarding, AC91 header, stage-path "Listen's value follows the shortcut". No pill test goes red (C602).
- P1 (the pill draws bare keycaps again, as in round 6) → 1 red, "AC91: right ⌥ shows its R on the pill".
- SP1 (the Listen header draws bare keycaps again) → 1 red, "AC91: the Listen header shows right ⌥ with its R".
- OB1 (onboarding's last step draws bare keycaps again) → 1 red, "AC91: the last step shows right ⌥ with its R".

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 to AC28 | the round 6 proofs | key handling unchanged; green at `40dd411` | pass |
| AC29 to AC32 | the round 6 proofs | unchanged; green | pass |
| AC33 to AC39 | the round 5 proofs | unchanged; green | pass |
| AC40 | removed (Q45) | | n/a |
| AC41 | the round 6 proof | unchanged; green | pass |
| AC90 | `hotkey::tests::a_key_a_modifier_or_a_click_during_the_second_press_discards`; `shortcuts::tests::a_key_during_the_second_press_of_a_double_tap_discards_it_and_starts_that_shortcut` | Q5 → the hotkey test red now (C502) | pass |
| AC42 to AC49 | the round 6 proofs | unchanged; green | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 | K1, K2 → all four red | pass |
| AC91 | `tests/voice.spec.ts`, `tests/onboarding.spec.ts`, `tests/pill.spec.ts` "AC91" | K1, K2 → all three red; SP1, OB1, P1 → each its own test red; the header test compares the header's and the button's `kbd` markup | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | K1 → red | pass |
| AC52 to AC54 | `tests/voice.spec.ts` | unchanged; green | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | K1 → red | pass |
| AC56 to AC59 | the round 6 proofs | green | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | K1 → red | pass |
| AC61 to AC68 | the round 6 proofs | unchanged; green | pass |
| AC69 | reading: `git diff e67d7e0..40dd411 -- src-tauri` | test code only; no migration, no setting key | pass |
| AC70, AC71 | the round 6 proofs | AC71's property test now also lets go of everything at once and asserts no tick work while `wait` is none; green | pass |
| AC72 | reading: the added lines of `git diff e67d7e0..40dd411 -- src-tauri/src` | all in `mod tests`; no `log::`, `println`, `eprintln` or `emit(` | pass |
| AC73 to AC81 | the round 6 proofs | unchanged; AC74's test extended (C503); green | pass |
| AC88, AC89 | the round 6 proofs | unchanged; green | pass |
| AC82 | `exhibits/settings-voice-modifier-key-{light,dark}.png` | made by `tests/voice.spec.ts` "AC82" in the full run at `40dd411`; byte-identical to the committed files; ⌃ with a small L and ⌥ with a small R in the shortcut button and in the Listen header, the three settings, no Activation, no side choices, the Input Monitoring row | pass |
| AC83 | `exhibits/pill-needs-input-{light,dark}.png` | made by `tests/pill.spec.ts` "AC83" in the full run; byte-identical | pass |
| AC84 | manual: needs a real keyboard, Accessibility, sound and the paste | round 6 checklist, plus step 8 below | waiting |
| AC85 | manual: needs a real keyboard and another app | round 6 checklist | waiting |
| AC86 | manual: needs Input Monitoring switched off and a password field | round 2's checklist; recheck it | waiting |
| AC87 | reading: `git diff e67d7e0..40dd411 -- README.md docs/wiki` | README line 9 says the L or R shows "wherever the key shows"; `04-dictation.md` line 21 names the shortcut button, the Listen header, onboarding's last step and the pill, links Q51, and keeps the hover name on the button only | pass |

Trial 6's charges, rerun against `40dd411`:

- C502: fixed. Q5 now fails `a_key_a_modifier_or_a_click_during_the_second_press_discards`: "⌥ is still held after the click, so it must be let go before it starts anything (trial 6 C502)", 690 passed, 1 failed (round 6: 691 passed).
- C503: fixed. E2 now fails `a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` at `fnkey.rs:403`, the 4.5 s catch-up (round 6: 0 red).
- C521: fixed. With no `Tapped` arm in `wait`, the property test fails: "run 6: a tick took something while the loop would block". With the round 6 generator it doesn't, so the generator change is what makes it bite.
- C520: fixed. `git grep -n "keycaps(" -- src` finds `Keys.svelte:9` and `shortcut.ts:26` (inside `spoken`) only. The other `<kbd>` in `src` are fixed text (`/`, `fn`, `⌘,`), not a stored key.
- C530: fixed where the ruling looked. In Settings (header and button) and onboarding, measured in WebKit: the mark is 11px (`--fs-caption`) beside a 12px symbol, and its bottom sits 2.0px above the keycap's bottom. On the pill it doesn't hold (C601).
- C500: fixed by reading. design.md:75 names `Shortcuts::wait(now)`, the window end while `Tapped`, 50 ms while a press is held, and none otherwise; design.md:103 says `step` ticks at the end of every turn. This matches `shortcuts.rs:380-402`.

Exhibits checked against the code (Keys.svelte, Pill.svelte, StagePath.svelte):
- `onboarding-done-right-option-{light,dark}`: "hold ⌥R and talk", the R smaller and low in the keycap; meeting notes' ⌃⌥M with no mark. Matches.
- `pill-listening-right-option-{light,dark}`: "Release ⌥R to paste". The mark is in the words' colour: measured `rgba(245,245,247,.72)` for the mark, the `kbd` and the words, so `.hud :global(kbd .side)` wins. The mark sits on the text baseline, not 2px up (C601).
- `settings-voice-*` and `settings-listen-no-ax`: the Listen header and the button show the same marks. The header's mark is `rgb(179,179,185)` in dark against words at `rgb(148,148,153)`: `--text-2`, as DESIGN.md says.
- `settings-voice-hyper-key-{light,dark}` (640px wide): the header's fourth keycap, ⇧, is cut in half and its L doesn't show (C600). Round 6's shot of the same state showed all four whole.
- `onboarding-key-modifier-only-{light,dark}`: ⌃L ⌥R in the button. Matches.

Enlarged crops (4×) are in the trial worktree, `.scratch/t7/ex/`.

Keyboard checklist for the owner, round 7: the round 6 checklist above, and:

8. With Dictate on right ⌥: Settings › Listen's header reads "Hold ⌥R", onboarding's last step "hold ⌥R and talk", and holding right ⌥ shows the pill with "Release ⌥R to paste". The R is smaller than the ⌥ in each.

## Round 6

Run in the trial worktree `myna.trial-505`, reset to the job branch at `e67d7e0`. The round 6 code diff is `47ad5a1..e67d7e0`: `hotkey.rs`, `shortcuts.rs`, `fnkey.rs`, `lib.rs`, `voice.rs`, `session.rs` (tests only), `ShortcutButton.svelte`, `VoiceShortcut.svelte`, `recorder.svelte.ts`, the onboarding page and their tests. AC90 is new, so the job has 89 criteria (AC40 stays removed).

Done-checks: Rust 691 passed, 0 failed, 12 ignored, in 7.7 s. Playwright 489 passed (the full suite, port 1451). `pnpm check` 0 errors, 0 warnings. Clippy: the same 13 warnings as round 5, none on a line this diff changed (`agent.rs`, `ai.rs`, `echo.rs`, `folders.rs`, `markdown.rs`, `rules.rs`, `download.rs`, `lib.rs:1201`).

Mutations, Rust:
- Q1 (the second press locks at once, as in round 5) → 10 red.
- Q2 (a key during the second press answers nothing) → 2 red, the two AC90 tests.
- Q3 (the second release answers Lock but stays `Second`) → 11 red, `session::…a_locked_dictation_keeps_the_hold_pill…` among them.
- Q4 (a click during the second press is ignored) → 1 red.
- Q5 (a click during the second press resets clean, not dirty) → 0 red (C502).
- Q6 (a key during the second press resets clean) → 2 red.
- Q7 (only a full release locks) → 4 red.
- E1 (`end` ignores `Second`) → 1 red, the AC46 test.
- E2 (`held_key` ignores `Second`) → 0 red (C503).
- W1 to W4 (`wait`: block while `Tapped`, block while held, 50 ms while `Tapped`, 50 ms while idle) → each 1 red, `the_streams_loop_wakes_only_for_a_press_held_or_a_quick_taps_window`.
- W5 (`wait` ignores pause) → 0 red. It is an equivalent mutant: `end` discards a quick tap when the module pauses, so no slot is `Tapped` while paused.
- S6 (`step` doesn't tick) → 1 red, and the suite finished in 26 s with no hang (C400).
- S8 (`Out::Drop` out of the discard check) → 1 red (C401).
- V1 (no clamp on read), V2 (save accepts 0 to 2000), V3 (the range starts at 0), V4 (an out-of-range stored value reads as 200) → each 1 red, `voice::…the_three_hold_settings…`.

Mutations, frontend:
- U5 (turning the lock off keeps double-tap only) → "AC62" red (C402).
- U6 (no L/R mark) → 7 red: AC50 ×4, AC51, AC55, AC60.
- U7 (no title) → 5 red: AC50 ×4, AC58.
- U8 (the mark is always L) → AC50 ×4 red.
- U9 (the description ignores the lock), U10 (0.0 s offered), U11 (0.6 s offered), U12 (the old label) → each "AC62" red.
- U13, U14 (onboarding's Tap-mode wording back) → "Trial 5 C411" red.
- U15 (the title shows while recording) → 0 red. No criterion covers it.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 to AC28 | the round 5 proofs | code for these rules unchanged this round; green at `e67d7e0` | pass |
| AC29 | `hotkey::tests::a_quick_tap_and_a_second_press_lock_the_same_dictation_at_its_release_with_no_second_start`; `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` | Q1 → the hotkey test red; Q3 → both red | pass |
| AC30 | `hotkey::tests::two_quick_taps_of_a_keyed_shortcut_or_a_set_lock_at_the_second_release` | Q1, Q7 → red | pass |
| AC31 | `hotkey::tests::a_slow_second_press_drops_the_first_and_starts_anew_and_a_long_second_press_locks_at_its_release`; `shortcuts::tests::the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then` | Q1, Q3 → the hotkey test red; S8 → the shortcuts test red | pass |
| AC32 | `hotkey::tests::a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | Q1, Q3, Q7 → red | pass |
| AC33 to AC39 | the round 5 proofs | unchanged; green | pass |
| AC40 | removed (Q45) | | n/a |
| AC41 | `shortcuts::tests::the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording` | unchanged; green | pass |
| AC90 | `hotkey::tests::a_key_a_modifier_or_a_click_during_the_second_press_discards`; `shortcuts::tests::a_key_during_the_second_press_of_a_double_tap_discards_it_and_starts_that_shortcut` | Q2, Q6 → both red; Q4 → the hotkey test red; Q5 (a click resets clean) → 0 red, see C502 | pass |
| AC42 to AC45 | the round 5 proofs | unchanged; green | pass |
| AC46 | `shortcuts::tests::a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_setting_changes` (now with a held second press) | E1 → red | pass |
| AC47 | `shortcuts::tests::a_voice_stored_in_tap_mode_works_as_the_one_mode`; `voice::tests::a_stored_tap_mode_gets_the_lock_and_is_written_back_unchanged` | Q1 → the shortcuts test red; the voice test unchanged, green | pass |
| AC48, AC49 | the round 5 proofs | unchanged; green | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 (the mark and the `title`) | U6, U7, U8 → all four red | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | U6 → red | pass |
| AC52 to AC54 | `tests/voice.spec.ts` | unchanged; green | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | U6 → red | pass |
| AC56, AC57 | `tests/voice.spec.ts`, `tests/meeting.spec.ts` | unchanged; green | pass |
| AC58 | `tests/voice.spec.ts` "AC58" (no mark and the title for a key with no side) | U7 → red | pass |
| AC59 | `tests/voice.spec.ts` "AC59" | unchanged; green | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | U6 → red | pass |
| AC61 | reading: `src/routes/onboarding/+page.svelte` | the recorder unchanged; only the Hold wording changed (C411) | pass |
| AC62 | `tests/voice.spec.ts` "AC62" | U5, U9, U10, U11, U12 → red | pass |
| AC63 to AC67 | the round 5 proofs | unchanged; green | pass |
| AC68 | `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` | V1 to V4 → red | pass |
| AC69 | reading: `git diff 47ad5a1..e67d7e0 -- src-tauri` | `storage.rs` untouched; no migration; no `deny_unknown_fields`; no key renamed; reading `voice_min_key_ms` never writes it | pass |
| AC70, AC71 | the round 5 proofs | unchanged; AC71's property test treats `Second` as busy; green | pass |
| AC72 | reading: the added lines of `git diff 47ad5a1..e67d7e0 -- src-tauri/src` | no `log::`, `println`, `eprintln` or `emit(`; `wait` returns a `Duration` only | pass |
| AC73 to AC80 | the round 5 proofs | unchanged; `fnkey::stream`/`answer` only split the thread start (C423); green | pass |
| AC81 | `tests/voice.spec.ts`, `tests/meeting.spec.ts`, `tests/onboarding.spec.ts` "AC81" | unchanged; green | pass |
| AC82 | `exhibits/settings-voice-modifier-key-{light,dark}.png` | made by `tests/voice.spec.ts` "AC82" in the full run at `e67d7e0`; byte-identical to the committed files; ⌃ with a small L and ⌥ with a small R, the three settings, no Activation, no side choices, the Input Monitoring row | pass |
| AC83 | `exhibits/pill-needs-input-{light,dark}.png` | made by `tests/pill.spec.ts` "AC83" in the full run; byte-identical | pass |
| AC84 | manual: needs a real keyboard, Accessibility, sound and the paste | checklist below | waiting |
| AC85 | manual: needs a real keyboard and another app | checklist below | waiting |
| AC86 | manual: needs Input Monitoring switched off and a password field | round 2's checklist; recheck it | waiting |
| AC87 | reading: `git diff 47ad5a1..e67d7e0 -- README.md docs/wiki` | README line 9 has the L or R mark; `04-dictation.md` lines 21, 23 and 25 have the mark and its hover name, the lock at the second release with a key starting its own shortcut, and "Count as a tap under" from 0.1 to 0.5 s with both descriptions; decisions at lines 63 (Q47) and 64 (Q48); line 24 says a discard "ends the dictation silently and hides the pill" (C434) | pass |
| AC88, AC89 | the round 5 proofs | unchanged; green | pass |

Trial 5's charges, rerun against `e67d7e0`:

- C400: fixed. S6 (no `self.tick(now())` in `step`) now fails `the_streams_loop_runs_each_answer_reports_it_and_ticks`, and the suite finishes in 26 s (round 5: hung at 150 s).
- C401: fixed. S8 now fails `the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then`: 690 passed, 1 failed (round 5: 688 passed).
- C402: fixed. U5 now fails "AC62" (round 5: 0 red).
- C403: fixed. `voice::set` refuses 0, 99, 501 and 2000, and a stored "0" reads as 100 (V1 to V4 red). At 0.1 s, ⌥ at 0.0, 0.05, 0.1 and 0.15 answers `[Start], [], [], [Lock]`, and a 0.15 s press answers `[Start], [Stop]`.
- C410: fixed. ⌥ at 0.0, none at 0.1, ⌥ at 0.2, ⌥D at 0.25 answers `a=([Start],false) b=([],false) c=([],false) d=([Discard, Start{clean:true}], true)` (round 5: `c=([Lock])`, `d=([])`).
- C450: fixed. The same with ⌥M answers `d=([Discard, ToggleMeeting], true)`. Then the release, a tick at 2.0 and the next ⌥ answer `[]`, `[]`, `[]` and `[Start]`: nothing is locked.
- C411: fixed. "Trial 5 C411" passes, and putting back either Tap-mode ternary (U13, U14) turns it red.
- C424: fixed. The round 5 harness, rebuilt (the module's loop on a thread with a real clock, 2 s): idle 0 turns (round 5: 38), a press held 37 turns (the 50 ms poll, only while held), locked 0 turns.
- C430: fixed. Listen with `RAlt` and with `Alt` now gives different screenshots (`cmp`: differ, both themes). RAlt shows ⌥ with a small R. The header's summary keycap shows no mark (C501).
- C432: fixed. "AC62" checks "A shorter press adds nothing." with the lock off, and U9 turns it red.
- C420: fixed by reading. `session()` and `session_timed` take no mode, and the loops say `menu`.
- C421: fixed by reading. `modsOnly` is used at `recorder.svelte.ts:110`.
- C422: partly fixed. design.md now lists `Tapped`, `Second`, `Drop` and `Lock`, the tick in `hotkey.rs`, one mode and the new range. Lines 75 and 103 describe a `Shortcuts::due()` that doesn't exist and leave out the 50 ms poll while held (C500).
- C423: fixed by reading. `fnkey::stream()` returns `(send, rx)`, `lib.rs:1715-1717` manages the module and then calls `fnkey::answer`, and the 10 ms sleep is gone.
- C434: fixed by reading. `04-dictation.md:24` says "ends the dictation silently and hides the pill".

Exhibits: the builder's throwaway spec (`.scratch/ex/exhibits.spec.ts` in the job worktree) was run again in the trial worktree on port 1452, 18 passed, writing over the committed exhibits. `git status` shows no change, so every retaken exhibit is byte-identical:
- `settings-listen-input-warning`, `settings-listen-input-warning-640` and `settings-listen-no-ax`;
- `settings-voice-hyper-key`, `-right-option`, `-lock-off`, `-recorder-before` and `-recorder-open`;
- `onboarding-key-modifier-only`.

Each is in light and dark. The marks in them match `ShortcutButton.svelte`.

Keyboard checklist for the owner, round 6 (AC84, AC85; from `build.md` *Round 6*), with `pnpm tauri dev`:

1. Settings › Listen shows no Activation setting and no side choices.
2. Record Dictate by pressing right ⌥ alone. It saves, the keycap shows ⌥ with a small R, and hovering it shows "Right Option". Left ⌥ then starts nothing.
3. Tap ⌥ twice quickly: one start sound, it keeps recording after you let go, and a third press stops and pastes.
4. Tap ⌥ once quickly: no second sound, nothing pastes, and the pill says "Didn’t hear anything".
5. With cleanup on ⌥D: tap ⌥, then press ⌥D at once. Cleanup starts, no ∂ is typed, and nothing stays locked. The same with meeting notes on ⌥M starts meeting notes.
6. "Count as a tap under" offers 0.1 s to 0.5 s only, and its description changes when Double-tap to lock is turned off.
7. Hold ⌥ a second while talking and let go: the words paste. Esc while ⌥ is held cancels with the stop sound.

## Round 5

Run in the trial worktree `myna.trial-505`, reset to the job branch at `dff348e`. The round 5 code diff is `ac9c999..dff348e`: `hotkey.rs`, `shortcuts.rs`, `fnkey.rs`, `session.rs`, `voice.rs`, `recorder.svelte.ts`, `VoiceShortcut.svelte`, `StagePath.svelte`, the settings page and their tests. AC40 is removed with Tap mode, so the spec has 88 criteria. "Bite" means a one-line mutation, applied by a script, turned the named test red, and restoring the file turned it green; `git status` was clean after each. Playwright ran on port 1451 through a throwaway config, because port 1430 was busy.

Done-checks: Rust 688 passed, 0 failed, 12 ignored. Playwright 488 passed (the full suite). `pnpm check` 0 errors, 0 warnings. Clippy: no warning in a file this diff touches (the 13 are in `markdown.rs`, `echo.rs`, `ai.rs`, `rules.rs`, `folders.rs`, `download.rs`, `agent.rs` and `lib.rs:1201`). The flakes `meeting::…them_wav_lines_up_with_mic_wav…` and `meeting_session::…a_stopped_meetings_clock…` failed in some mutation runs and are not counted.

Mutations, Rust: H1 (`process` doesn't tick first) → 1 red. H2 (the second press answers Start and Lock) → 11 red. H3 (a quick release never waits) → 21 red. H4 (a release stops only after `least()`) → 2 red. H5 (the double-tap window ×10) → `shortcuts::…the_streams_loop_runs_each_answer_reports_it_and_ticks` hangs (C400). H6 (another key after a quick tap ignored) → 3 red. H7 (a click after a quick tap ignored) → 1 red. H8 (another modifier after a quick tap ignored) → 1 red. H9 (a quick release with the lock off is a Discard) → 3 red. S1 (`end` ignores a quick tap) → 2 red. S2 (`tick` sends nothing) → the loop test hangs (C400). S3 (`tick` leaves the other keys as they were) → 1 red. S4 (`tick` runs while paused) → 0 red, an equivalent mutant: `pause` ends the press first, so nothing is active. S5 (`step` doesn't call `ran`) → 1 red (C300). S6 (`step` doesn't tick) → the loop test hangs (C400). S7 (Drop answered as Discard) → 3 red. S8 (a Drop doesn't count as an end in `decide`) → 0 red (C401). S9 (Drop not sorted first) → 0 red, equivalent: a Drop is always pushed before the Start it makes way for. S10 (a stored `tap` turns the lock off) → 1 red. S11 (Esc cancels only while the session records) → 1 red. Se1 (a Drop plays the stop sound) → 1 red. Se2 (a Drop hides the pill) → 1 red. Se3 (a Discard plays the stop sound) → 1 red. V1 (`voice::set` writes `voice_mode` as `hold`) → 3 red. V2 (the lock row defaults to off) → 7 red, besides the flakes.

Mutations, frontend: U1 (no side from `KeyboardEvent.code`) → 9 red. U2 (the last side pressed wins) → "AC52" red. U3 (the pick is the kinds, with no sides) → 9 red. U4 (meeting notes' "alone" check ignores sides) → both "AC57" red. U5 (turning the lock off keeps double-tap only as it was) → 0 red (C402).

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `shortcuts::tests::a_modifier_only_key_starts_dictate_or_cleanup` | code for the start unchanged; round 3's proof stands; green at `dff348e` | pass |
| AC2 | `hotkey::tests::a_modifier_only_release_stops_after_the_minimum_key_time_and_a_quick_tap_waits_then_drops`; `shortcuts::tests::the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then` | H3, H4, H9 → the hotkey test red; S1, S3, S7 → the shortcuts test red | pass |
| AC3 | `hotkey::tests::the_minimum_key_time_is_the_quick_tap_and_the_0_3_s_floor_stays_for_interruptions` | H4 → red (2 failed with the AC2 test) | pass |
| AC4 | `hotkey::tests::a_key_in_the_first_moments_discards_and_stays_dirty` | unchanged rule; round 3's proof stands; green | pass |
| AC5 | `hotkey::tests::dirty_blocks_everything_until_a_full_release` | unchanged; green | pass |
| AC6 | `hotkey::tests::a_click_discards_only_in_the_first_moments` | unchanged; green | pass |
| AC7 | `hotkey::tests::after_the_minimum_other_modifiers_and_keys_are_ignored_and_the_full_release_stops`; AC71's property test | unchanged; green | pass |
| AC8 | `hotkey::tests::letting_go_of_one_modifier_of_the_key_lets_go_of_the_key` | unchanged; green | pass |
| AC9 | `hotkey::tests::an_extra_modifier_discards_early_and_is_ignored_late` | unchanged; green | pass |
| AC10 | `hotkey::tests::no_backslide_into_a_modifier_only_key` | unchanged; green | pass |
| AC11 | same test | unchanged; green | pass |
| AC12 | `hotkey::tests::fn_with_a_key_waits_for_a_full_release` | unchanged; green | pass |
| AC13 | same test | unchanged; green | pass |
| AC14 | `hotkey::tests::a_side_matches_only_that_side_and_either_matches_both` | `Mods`/`sides_match` unchanged; round 3's proof stands; green | pass |
| AC15 | `hotkey::tests::the_other_side_held_too_makes_the_press_dirty` | unchanged; green | pass |
| AC16 | `hotkey::tests::a_keyed_press_starts_and_its_release_stops_after_the_minimum_key_time_or_waits_for_a_second_tap`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | H3 → both red | pass |
| AC17 | `hotkey::tests::a_keyed_press_starts_and_its_release_stops_after_the_minimum_key_time_or_waits_for_a_second_tap` | H3, H9 → red | pass |
| AC18 | `hotkey::tests::letting_go_of_the_modifier_before_the_key_still_stops` | unchanged; green | pass |
| AC19 | `hotkey::tests::another_key_or_modifier_in_the_first_second_ends_a_keyed_press`; AC71 | unchanged; green | pass |
| AC20 | same test | unchanged; green | pass |
| AC21 | `hotkey::tests::after_a_second_other_keys_are_ignored_and_the_full_release_stops` | unchanged; green | pass |
| AC22 | `hotkey::tests::no_backslide_into_a_keyed_shortcut_and_clicks_are_ignored`; `shortcuts::tests::a_backslide_key_press_answers_nothing_and_is_consumed` | unchanged; green | pass |
| AC23 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing`; `hotkey::tests::esc_cancels_a_press_or_a_lock_and_leaves_it_dirty` | S11 (Esc only while the session records) → the shortcuts test red; H2, H3 → the hotkey test red | pass |
| AC24 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing` | S11 → red | pass |
| AC25 | `shortcuts::tests::esc_cancels_a_locked_dictation` | H2, H3 → red | pass |
| AC26 | `session::tests::esc_with_the_set_held_cancels_and_letting_go_starts_nothing` | rewritten for one mode; green; the Esc path is S11's | pass |
| AC27 | `shortcuts::tests::esc_with_nothing_recording_and_nothing_held_is_left_alone`; `shortcuts::tests::a_lock_the_session_isnt_recording_is_dropped` | H2, H3 → the stale-lock test red; round 4's R9 stands on the unchanged `busy \|\| recording` line | pass |
| AC28 | reading: `grep -rn "global_shortcut()\|esc_keys\|catch_esc" src-tauri/src` | no match | pass |
| AC29 | `hotkey::tests::a_quick_tap_and_a_second_press_lock_the_same_dictation_with_no_second_start`; `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` (one start sound, one recording) | H2 (Start and Lock at the second press) → the hotkey test and 10 others red; H3 → the session test red | pass |
| AC30 | `hotkey::tests::two_quick_taps_of_a_keyed_shortcut_or_a_set_lock_at_the_second_press` | H2, H3 → red | pass |
| AC31 | `hotkey::tests::a_slow_second_press_drops_the_first_and_starts_anew_and_a_long_second_press_stays_locked`; `shortcuts::tests::the_tick_drops_a_quick_tap_after_the_double_tap_window_and_only_then` | H1 (no tick before an event) → the hotkey test red; H2, H3 → red | pass |
| AC32 | `hotkey::tests::a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | H2, H3 → red | pass |
| AC33 | `shortcuts::tests::a_locked_dictation_ignores_the_other_keys` | H3 → red | pass |
| AC34 | `hotkey::tests::with_the_lock_off_two_taps_are_two_dropped_presses` | H9 → red | pass |
| AC35 | `hotkey::tests::double_tap_only_starts_locked_at_a_quick_second_press`; `shortcuts::tests::double_tap_only_consumes_the_first_press` | unchanged branch; round 3's proof stands; green | pass |
| AC36 | `hotkey::tests::double_tap_only_needs_the_lock_and_a_key` | unchanged; green | pass |
| AC37 | `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` | H3, V2 → red | pass |
| AC38 | `shortcuts::tests::a_key_in_the_first_moments_of_a_set_hands_over_to_the_keyed_cleanup_shortcut`; `session::tests::a_key_in_the_first_moments_of_the_set_runs_one_dictation_with_cleanup` | unchanged; green | pass |
| AC39 | `shortcuts::tests::after_the_first_moments_the_key_is_ignored_and_dictate_stops_at_the_full_release` | unchanged; green | pass |
| AC40 | removed (Q45) | | n/a |
| AC41 | `shortcuts::tests::the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording` | unchanged; green | pass |
| AC42 | `shortcuts::tests::another_voice_key_during_a_late_hold_does_nothing_until_everything_is_let_go` | unchanged; green | pass |
| AC43 | `shortcuts::tests::off_features_answer_nothing_and_consume_nothing` | unchanged; green | pass |
| AC44 | `shortcuts::tests::while_paused_nothing_fires_fn_tells_settings_and_after_it_held_keys_wait_for_a_full_release` | unchanged; green | pass |
| AC45 | same test | unchanged; green | pass |
| AC46 | `shortcuts::tests::a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_setting_changes`; `session::tests::a_commands_stop_never_overtakes_the_taps_start` | S1 (`end` ignores a quick tap) → the shortcuts test red; V2 → the session test red | pass |
| AC47 | `shortcuts::tests::a_voice_stored_in_tap_mode_works_as_the_one_mode`; `voice::tests::a_stored_tap_mode_gets_the_lock_and_is_written_back_unchanged`; reading: `grep -rn "\.mode\b" src-tauri/src` | S10 (stored `tap` turns the lock off) → the shortcuts test red; V1 (`voice_mode` written as `hold`) → the voice test and 2 more red; V2 → the voice test red. The only `.mode` reads outside `voice.rs` are a trace's mode, `update.rs`'s own `mode`, and `session.rs:702`, inside `mod tests` | pass |
| AC48 | `session::tests::a_drop_says_nothing_was_heard_and_a_discard_hides_the_pill_both_silent`; `session::tests::esc_while_recording_cancels_with_the_stop_sound_and_pastes_nothing` | Se1, Se2, Se3 → red | pass |
| AC49 | `shortcuts::tests::the_meeting_key_toggles_once_per_press_and_only_exactly`; `meeting::tests::settings_default_off_and_save_only_real_shortcuts` | unchanged; green | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 | U1, U3 → all four red | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | U1, U3 → red | pass |
| AC52 | `tests/voice.spec.ts` "AC52" | U1, U2, U3 → red | pass |
| AC53 | `tests/voice.spec.ts` "AC53" | the keyed branch unchanged; green | pass |
| AC54 | `tests/voice.spec.ts` "AC54" | unchanged; green | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | U1, U3 → red | pass |
| AC56 | `tests/voice.spec.ts` "AC56" | U1, U3 → red | pass |
| AC57 | `tests/meeting.spec.ts` "AC57" ×2 | U4 → both red | pass |
| AC58 | `tests/voice.spec.ts` "AC58" | the side rows are deleted, not hidden; green | pass |
| AC59 | `tests/voice.spec.ts` "AC59" | unchanged; green | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | U1, U3 → red | pass |
| AC61 | reading: `src/routes/onboarding/+page.svelte` | unchanged this round | pass |
| AC62 | `tests/voice.spec.ts` "AC62" | shows the three settings and no Activation; but U5 (turning the lock off keeps double-tap only on) → 0 red: the test starts with double-tap only off, so the clause "calls `voice_set` with … double-tap only off" is never checked (C402) | fail |
| AC63 | `voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots` | unchanged; green | pass |
| AC64 | `voice::tests::every_key_an_older_build_could_store_still_saves_and_loads` | unchanged; green | pass |
| AC65 | `voice::tests::each_new_form_fails_the_older_builds_check` | unchanged; green | pass |
| AC66 | the two tests of round 2 | unchanged; green | pass |
| AC67 | `voice::tests::a_readable_cleanup_key_is_stored_first` | unchanged; green | pass |
| AC68 | `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` | unchanged; green | pass |
| AC69 | reading: `git diff 52a6a7a..dff348e -- src-tauri/src/storage.rs`; `git diff ac9c999..dff348e -- src-tauri` | `storage.rs` untouched; no `deny_unknown_fields`, no migration; `voice_mode` still `hold` or `tap` (`MODES`) | pass |
| AC70 | `shortcuts::tests::one_press_that_matches_two_keys_is_a_clash`; `a_save_is_refused_only_for_a_clash_it_brings_in` | unchanged; green | pass |
| AC71 | `shortcuts::tests::over_random_events_only_a_shortcuts_own_key_press_or_a_cancelling_esc_is_consumed` (now with ticks and the lock off in place of Tap mode) | green over 400 runs; round 4's R4, R5 stand on the unchanged `put`/`ran` lines | pass |
| AC72 | reading: the added lines of `git diff ac9c999..dff348e -- src-tauri/src` | no `log::`, `println`, `eprintln` or `emit(`; `tick` and `step` pass `Do` values only | pass |
| AC73 | `fnkey::tests::myna_s_own_events_give_nothing_and_pass_on`; `fnkey::tests::an_arrow_or_function_key_without_fn_has_no_fn_and_caps_lock_is_never_a_modifier` | unchanged; green | pass |
| AC74 | `fnkey::tests::a_missed_release_is_caught_up_when_the_tap_comes_back`; `fnkey::tests::a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` | H3, S7 → the first red | pass |
| AC75 | reading: `fnkey.rs` `check`, `run`, `observe_wake` | unchanged this round | pass |
| AC76 | reading: `grep -n "CGEventTap::new" src-tauri/src/fnkey.rs` | one tap, at line 207, with the six event kinds at line 202 | pass |
| AC77 | `lib::tests::small_choices` | unchanged; green | pass |
| AC78 | `shortcuts::tests::fn_and_a_set_work_without_input_monitoring` | green | pass |
| AC79 | `permissions::tests::input_monitoring_is_allowed_when_macos_says_so_or_a_key_press_reached_the_tap`; `fnkey::tests::after_a_key_press_reached_the_tap_no_input_monitoring_hint_shows` | unchanged; green | pass |
| AC80 | `shortcuts::tests::a_keyed_shortcuts_modifiers_let_go_with_no_key_seen_ask_for_input_monitoring_once`; `session::tests::needs_input_shows_the_pill_error` | unchanged; green | pass |
| AC81 | `tests/voice.spec.ts` "AC81" ×2, `tests/meeting.spec.ts` "AC81", `tests/onboarding.spec.ts` "AC81" | unchanged; green | pass |
| AC82 | `exhibits/settings-voice-modifier-key-{light,dark}.png` | made by `tests/voice.spec.ts` "AC82" in the full run at `dff348e` (`LCtrl+RAlt`); byte-identical to the committed files; shows ⌃⌥, the three settings, no Activation, no side choice, the Input Monitoring row and warning | pass |
| AC83 | `exhibits/pill-needs-input-{light,dark}.png` | made by `tests/pill.spec.ts` "AC83" in the full run; byte-identical | pass |
| AC84 | manual: needs a real keyboard, Accessibility, sound and the paste | checklist below | waiting |
| AC85 | manual: needs a real keyboard and another app | checklist below | waiting |
| AC86 | manual: needs Input Monitoring switched off and a password field | round 2's checklist; the start rules changed, so recheck it | waiting |
| AC87 | reading: `git diff ac9c999..dff348e -- README.md docs/wiki` | `README.md` and `04-dictation.md` say: no Tap mode, sides from the key pressed, a press starts at once, a quick tap waits 0.3 s, then locks or drops silently with "Didn’t hear anything"; three new decisions (Q43, Q44, Q45); relative links to `questions.md` resolve. `05-meeting-capture.md`, `02-onboarding.md` and `GLOSSARY.md` say nothing about Tap mode or sides | pass |
| AC88 | `tests/voice.spec.ts` "AC88"; `tests/meeting.spec.ts` "AC81" | unchanged; green | pass |
| AC89 | `tests/voice.spec.ts` "AC89"; `tests/meeting.spec.ts` "AC89"; `tests/dictation.spec.ts` "Listen shows Accessibility" | unchanged; green | pass |

Trial 4's charges, rerun against `dff348e`:

- C300: fixed. Its experiment, deleting the `ran` call (now in `Shortcuts::step`, which `fnkey::stream` runs), turns `shortcuts::tests::the_streams_loop_runs_each_answer_reports_it_and_ticks` red: 687 passed, 1 failed (round 4: 685 passed, 0 failed).
- C320: fixed. `session::tests::a_commands_stop_never_overtakes_the_taps_start` builds its module with `crate::shortcuts::tests::with` and reads it with `took`, and passes. No test outside `shortcuts.rs` hand-rolls a `Shortcuts::new` queue any more.

Exhibits: the builder's retaken exhibits were taken again from a throwaway spec (the `open` helper of `tests/voice.spec.ts`), and compared byte for byte. Byte-identical: `settings-listen-input-warning-{light,dark}`, `settings-listen-input-warning-640-{light,dark}`, `settings-listen-no-ax-{light,dark}`, `settings-voice-hyper-key-{light,dark}`, `settings-voice-recorder-before-{light,dark}`, `settings-voice-recorder-open-{light,dark}`. Not byte-identical, but only because the builder's state differs from the one guessed here: `settings-voice-lock-off-*` (Dictate `Alt+Space`, guessed `Ctrl+Alt`) and `settings-voice-right-option-*` (scrolled 2 px after the recorder closed). Both show what the code shows: no Activation, no side rows, Double-tap only greyed with the lock off, ⌥ saved. None was replaced. The deleted files (`settings-voice-tap-mode-*`, `settings-voice-sides-hyper-*`, `settings-voice-left-option-*`) are no longer named as exhibits in the earlier rounds below.

Keyboard checklist for the owner, round 5 (AC84, AC85; from `build.md` *Round 5*), with `pnpm tauri dev`:

1. Settings › Listen shows no Activation setting and no side choices.
2. Record Dictate by pressing right ⌥ alone. The key saves. Left ⌥ then starts nothing, and right ⌥ does.
3. Record left ⌃ with right ⌥. Only that pair starts a dictation: left ⌃ with left ⌥ does nothing.
4. Press the key: the start sound plays at once. Hold it a second and let go: the words paste.
5. Tap it once quickly: no second sound, nothing pastes, and the pill says "Didn’t hear anything" about 0.3 s later.
6. Tap it twice quickly: one start sound, it keeps recording with nothing held, and a third press stops and pastes.
7. With Dictate on ⌥, type ⌥E in another app: ´ appears. The start sound plays, nothing else, and nothing pastes.
8. Turn Double-tap to lock off: a quick tap is dropped at once, and two taps never lock.
9. Set "Ignore presses shorter than" to 0.0 s, and tap twice quickly: note whether it locks (it can't; see C403).
10. Esc while ⌥ is held cancels, with the stop sound; letting go starts nothing.
11. A key saved before this build with no side (for example ⌃⌥ from round 4) still works with either side's keys.

## Round 4

Run in the trial worktree `myna.trial-505`, reset to the job branch at `3374462`. The round 4 code diff is `8366527..3374462`: `shortcuts.rs`, `fnkey.rs`, `session.rs` (tests), `Permissions.svelte`, `VoiceShortcut.svelte`. "Bite" means a one-line mutation turned the named test red, and restoring the file turned it green again; each mutation was applied by a script, the suite run, and the file restored, and `git status` was clean afterwards. Playwright ran on port 1441 and 1442 through throwaway configs, because job 506's vite server holds 1430.

Done-checks: Rust 685 passed, 0 failed, 12 ignored. Playwright 491 passed (the full suite). `pnpm check` 0 errors, 0 warnings. Clippy: no warning in `shortcuts.rs`, `fnkey.rs` or `session.rs` (the warnings are in files this diff doesn't touch, and `lib.rs:1201`, which predates it).

Code unchanged in `8366527..3374462`: `hotkey.rs`, `voice.rs`, `meeting.rs`, `storage.rs`, `lib.rs`, `shortcut.ts`, `recorder.svelte.ts`, the onboarding page. `decide`'s body changed only by taking `recording` and `input` as values instead of `env`. For rows proved only by that code, round 3's bites stand and their tests pass at `3374462`.

Mutations this round: Rust R1 to R11 on `shortcuts.rs`, F1, F2 and M2 on `fnkey.rs`; frontend U21, U30 to U34. F1 (the stream's `sh.ran(d)` call removed) turned no test red: 685 passed (charge C300). M2's run also failed `meeting_session::…a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, the flake named in round 3; it is not counted.


| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `shortcuts::tests::a_modifier_only_key_starts_dictate_or_cleanup` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC2 | `hotkey::tests::a_modifier_only_press_starts_and_its_release_discards_under_the_minimum_and_stops_after` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC3 | `hotkey::tests::the_modifier_only_minimum_is_the_larger_of_0_3_s_and_the_minimum_key_time` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC4 | `hotkey::tests::a_key_in_the_first_moments_discards_and_stays_dirty` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC5 | `hotkey::tests::dirty_blocks_everything_until_a_full_release` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC6 | `hotkey::tests::a_click_discards_only_in_the_first_moments` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC7 | `hotkey::tests::after_the_minimum_other_modifiers_and_keys_are_ignored_and_the_full_release_stops`; not consumed: AC71's property test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC8 | `hotkey::tests::letting_go_of_one_modifier_of_the_key_lets_go_of_the_key` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC9 | `hotkey::tests::an_extra_modifier_discards_early_and_is_ignored_late` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC10 | `hotkey::tests::no_backslide_into_a_modifier_only_key` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC11 | same test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC12 | `hotkey::tests::fn_with_a_key_waits_for_a_full_release` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC13 | same test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC14 | `hotkey::tests::a_side_matches_only_that_side_and_either_matches_both` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC15 | `hotkey::tests::the_other_side_held_too_makes_the_press_dirty` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC16 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC17 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC18 | `hotkey::tests::letting_go_of_the_modifier_before_the_key_still_stops` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC19 | `hotkey::tests::another_key_or_modifier_in_the_first_second_ends_a_keyed_press`; not consumed: AC71's property test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC20 | same test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC21 | `hotkey::tests::after_a_second_other_keys_are_ignored_and_the_full_release_stops` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC22 | `hotkey::tests::no_backslide_into_a_keyed_shortcut_and_clicks_are_ignored`; `shortcuts::tests::a_backslide_key_press_answers_nothing_and_is_consumed` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC23 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing`; `hotkey::tests::esc_cancels_a_press_or_a_lock_and_leaves_it_dirty` | `decide`'s Esc block only renames `env.recording` to `recording`; round 3's S2, S4 stand; green | pass |
| AC24 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing` | as AC23; round 3's S4 stands; green | pass |
| AC25 | `shortcuts::tests::esc_cancels_a_locked_dictation` (now with the session recording) | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC26 | `session::tests::in_tap_mode_esc_with_the_set_held_cancels_and_letting_go_starts_nothing` | R10 (`recording \|\| !s.tap` → `!s.tap`) → red | pass |
| AC27 | `shortcuts::tests::esc_with_nothing_recording_and_nothing_held_is_left_alone`; `shortcuts::tests::a_lock_the_session_isnt_recording_is_dropped`; `shortcuts::tests::a_lock_whose_start_runs_while_the_module_reads_stays`; `shortcuts::tests::a_dictation_counts_as_recording_while_the_session_records_or_a_start_is_on_its_way` | R9 (`busy \|\| recording` → `busy`) → `esc_with_nothing…` red; R10 → red; R8 (stale-lock block never fires) → `a_lock_the_session_isnt_recording_is_dropped` and `session::…after_the_session_ends_a_locked_dictation…` red; R1 (C200: `live` read before `starting`) → `a_lock_whose_start_runs_while_the_module_reads_stays` red; R2 (`live \|\| starting > 0` → `live`) → that test and `a_dictation_counts_as_recording…` red; R4 (`put` doesn't count) → 4 red; R5 (`ran` doesn't count down) → 3 red | pass |
| AC28 | reading: `grep -rn "global_shortcut\|esc_keys\|catch_esc" src-tauri/src` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC29 | `hotkey::tests::two_quick_taps_lock_at_the_second_release`; `shortcuts::tests::esc_cancels_a_locked_dictation` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC30 | `hotkey::tests::two_quick_taps_of_a_keyed_shortcut_or_a_set_lock` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC31 | `hotkey::tests::a_slow_second_tap_or_a_long_second_hold_does_not_lock` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC32 | `hotkey::tests::a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC33 | `shortcuts::tests::a_locked_dictation_ignores_the_other_keys` (now with the session recording) | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC34 | `hotkey::tests::with_the_lock_off_two_taps_are_two_presses` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC35 | `hotkey::tests::double_tap_only_starts_locked_at_a_quick_second_press`; `shortcuts::tests::double_tap_only_consumes_the_first_press` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC36 | `hotkey::tests::double_tap_only_needs_the_lock_and_a_key` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC37 | `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC38 | `shortcuts::tests::a_key_in_the_first_moments_of_a_set_hands_over_to_the_keyed_cleanup_shortcut`; `session::tests::a_key_in_the_first_moments_of_the_set_runs_one_dictation_with_cleanup` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC39 | `shortcuts::tests::after_the_first_moments_the_key_is_ignored_and_dictate_stops_at_the_full_release` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC40 | `session::tests::in_tap_mode_a_key_in_the_first_moments_of_the_set_toggles_cleanup_on` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC41 | `shortcuts::tests::the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC42 | `shortcuts::tests::another_voice_key_during_a_late_hold_does_nothing_until_everything_is_let_go`; `shortcuts::tests::a_press_ended_by_another_voice_key_leaves_that_key_dirty_until_everything_is_let_go` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC43 | `shortcuts::tests::off_features_answer_nothing_and_consume_nothing` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC44 | `shortcuts::tests::while_paused_nothing_fires_fn_tells_settings_and_after_it_held_keys_wait_for_a_full_release` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC45 | same test | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC46 | `shortcuts::tests::a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_mode_changes`; `session::tests::a_commands_stop_never_overtakes_the_taps_start` | R3 (no `put` in `sync_voice`) → both red; R6 (no `put` in `pause`) → both red; R7 (no `put` in `event`) → 30 red, the session test among them | pass |
| AC47 | `shortcuts::tests::tap_mode_toggles_at_the_release_of_a_long_enough_press` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC48 | `shortcuts::tests::tap_mode_with_a_modifier_only_key_needs_0_3_s` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC49 | `shortcuts::tests::the_meeting_key_toggles_once_per_press_and_only_exactly`; `meeting::tests::settings_default_off_and_save_only_real_shortcuts` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC52 | `tests/voice.spec.ts` "AC52" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC53 | `tests/voice.spec.ts` "AC53" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC54 | `tests/voice.spec.ts` "AC54" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC56 | `tests/voice.spec.ts` "AC56" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC57 | `tests/meeting.spec.ts` "AC57" ×2 | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC58 | `tests/voice.spec.ts` "AC58" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC59 | `tests/voice.spec.ts` "AC59" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC61 | reading: `src/routes/onboarding/+page.svelte` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC62 | `tests/voice.spec.ts` "AC62" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC63 | `voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC64 | `voice::tests::every_key_an_older_build_could_store_still_saves_and_loads` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC65 | `voice::tests::each_new_form_fails_the_older_builds_check` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC66 | the two tests of round 2 | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC67 | `voice::tests::a_readable_cleanup_key_is_stored_first` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC68 | `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC69 | reading: `git diff 0a8ba64..bb27d44 -- src-tauri/src/storage.rs src-tauri/src/voice.rs` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC70 | `shortcuts::tests::one_press_that_matches_two_keys_is_a_clash`; `a_save_is_refused_only_for_a_clash_it_brings_in` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC71 | `shortcuts::tests::over_random_events_only_a_shortcuts_own_key_press_or_a_cancelling_esc_is_consumed` | R4 → red; R5 → red; round 3's S16, S3, S8, S10 stand | pass |
| AC72 | reading: `fnkey.rs`, `shortcuts.rs` at `3374462` | no `log::`, `println`, `eprintln` or `emit` among the added lines of `git diff 8366527..3374462 -- src-tauri`; `put` passes `Do` values only | pass |
| AC73 | `fnkey::tests::myna_s_own_events_give_nothing_and_pass_on`; `fnkey::tests::an_arrow_or_function_key_without_fn_has_no_fn_and_caps_lock_is_never_a_modifier` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC74 | `fnkey::tests::a_missed_release_is_caught_up_when_the_tap_comes_back`; `fnkey::tests::a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` | F2 (`catch_up` sends no event) → both red | pass |
| AC75 | reading: `fnkey.rs` `check` (from line 243), `run` (from line 203), `observe_wake` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC76 | reading: `grep -n "CGEventTap::new" src-tauri/src/fnkey.rs` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC77 | `lib::tests::small_choices` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC78 | `shortcuts::tests::fn_and_a_set_work_without_input_monitoring` | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |
| AC79 | `permissions::tests::input_monitoring_is_allowed_when_macos_says_so_or_a_key_press_reached_the_tap`; `fnkey::tests::after_a_key_press_reached_the_tap_no_input_monitoring_hint_shows` | M2 (`callback` decides with `env.input` alone) → the fnkey test red | pass |
| AC80 | `shortcuts::tests::a_keyed_shortcuts_modifiers_let_go_with_no_key_seen_ask_for_input_monitoring_once`; `session::tests::needs_input_shows_the_pill_error` | R11 (`if !input` → `if false`) → both the shortcuts AC80 test and the fnkey test red; round 3's S17 stands | pass |
| AC81 | `tests/voice.spec.ts` "AC81" ×2, `tests/meeting.spec.ts` "AC81", `tests/onboarding.spec.ts` "AC81" | U31 (the Input Monitoring row keeps its button while the warning shows) → voice "AC81" and meeting "AC81" red (`Expected: 0 Received: 1`); U32 (no button on any Input Monitoring row) → onboarding "AC81" red; round 3's U24, U28, U29 stand | pass |
| AC82 | `exhibits/settings-voice-modifier-key-{light,dark}.png` | made by `tests/voice.spec.ts` "AC82" in the full run at `3374462`; byte-identical to the committed file | pass |
| AC83 | `exhibits/pill-needs-input-{light,dark}.png` | made by `tests/pill.spec.ts` "AC83" in the full run; byte-identical | pass |
| AC84 | manual: needs a real keyboard, Accessibility and the paste | round 2's checklist, plus step 10 below | pass (owner, 2026-12-09, on a real keyboard with `pnpm tauri dev`) |
| AC85 | manual: needs a real keyboard and another app | round 2's checklist | pass (owner, 2026-12-09, on a real keyboard with `pnpm tauri dev`) |
| AC86 | manual: needs Input Monitoring switched off and a password field | round 2's checklist, plus steps 8 and 9 below | pass (owner, 2026-12-09, on a real keyboard with `pnpm tauri dev`) |
| AC87 | reading: `git diff 8366527..3374462 -- docs/wiki` | `git diff 8366527..3374462 -- docs/wiki`: `04-dictation.md` adds that the Input Monitoring row has no button while the warning shows; the rest as round 3 | pass |
| AC88 | `tests/voice.spec.ts` "AC88"; `tests/meeting.spec.ts` "AC81" (the Q38 line); `tests/voice.spec.ts` "AC81" (no warning with `input: true`) | U21 (no warning row) → voice "AC88", both "AC81" and the C231 test red | pass |
| AC89 | `tests/voice.spec.ts` "AC89"; `tests/meeting.spec.ts` "AC89"; `tests/dictation.spec.ts` "Listen shows Accessibility" | code unchanged this round, or changed only by the `Env`/`Rec` plumbing; round 3's proof stands; green at `3374462` | pass |

Trial 3's charges, rerun against `3374462`:

- C200: fixed. R1 (the module reads `live` before `starting`) → `a_lock_whose_start_runs_while_the_module_reads_stays` red: `the lock held, left: ([Start { clean: false }], false), right: ([Stop], false)`. `catch_up_app` now goes through `event` too, which reads both under the lock.
- C201: fixed. U30 (`disabled` removed from the side groups) → the C151 test red: `Expected: disabled Received: enabled`.
- C220: fixed. R3 (no `put` in `sync_voice`) → 2 red, the shortcuts AC46 test among them (round 3: only the session test).
- C221: fixed in part. R2 (`live || starting > 0` → `live`) → 2 red (round 3: 0). F1 (the stream's `ran` call removed) → 0 red, so the decrement that production depends on is still untested (C300).
- C230: fixed. ⌃⌥⌘⇧ with a second key ⌃⌥ at 880 px: the sentence shows 2 times (round 3: 6). U34 → the C230 test red, `Expected: 2 Received: 6`.
- C231: fixed. At 640 px the warning text is 352 px wide on 2 lines (round 3: 122 px on 5), the row is 98 px tall, and the button sits under the text (button top 376, text bottom 368), its right edge at 465 inside the list's 616. Meeting notes at 640 px is the same (button top 2630, text bottom 2622). U33 (`wide` removed) → the C231 test red.
- Q41: done. With `input: false`, the Input Monitoring row on Listen and Meeting notes has 0 buttons and the page has 1 button naming Input Monitoring, at 880 and 640 px. Onboarding's row keeps "Open System Settings for Input Monitoring" (U32 → red). With `input: true` the row says "So Myna can hear a shortcut that has a key in it." and Allowed, and no warning shows.

Exhibits: the builder's round 4 exhibits were retaken from a throwaway spec with the same states (the builder's `.scratch/ex/exhibits.spec.ts`), and every file came out byte-identical to the committed one, so none was replaced: `settings-listen-input-warning-{light,dark}`, `settings-listen-input-warning-640-{light,dark}`, `settings-meeting-ax-row-{light,dark}`, `settings-meeting-input-warning-640-{light,dark}`, `settings-voice-sides-hyper-{880,640}-{light,dark}`, `settings-voice-sides-hyper-second-key-880-{light,dark}` (the sides-hyper files were deleted in round 5, Q43). `settings-voice-modifier-key-*` (AC82) came out byte-identical from the full run too.

No manual checklist was added this round. Round 2's and round 3's checklists still apply.


## Round 3

Run in the trial worktree `myna.trial-505`, reset to the job branch at `bb27d44`. "Bite" means a one-line mutation of the change's own code turned the named test red, and restoring the file turned it green again. Each mutation was applied by a script, the suite run, and the file restored; `git status` showed a clean tree afterwards. Playwright ran on port 1441 through a throwaway config, because job 506's vite server holds 1430.

Done-checks: Rust 683 passed, 0 failed, 12 ignored. Playwright 489 passed (the full suite). `pnpm check` 0 errors, 0 warnings. Clippy: no warning on a line of this diff (the one warning in a file it touches, `lib.rs:1201`, predates it).

Code unchanged in `0a8ba64..bb27d44`: `hotkey.rs`, `meeting.rs`, `recorder.svelte.ts`, `shortcut.ts`, `menu_key`, `permissions::input_from`'s body, `voice.rs` but the removed `is_clean`. For rows proved only by mutations of that code, round 2's bites stand, and their tests pass at `bb27d44`. `shortcuts.rs` was restructured (`decide`), so every S mutation was run again.

Mutations this round: S1 to S20 as in round 2, plus S21 (the stale-lock block never fires: `&& !env.recording` → `&& false`), S22 to S24 (`pause`, `sync_voice`, `event` no longer send under the lock), M2 (`callback` decides with `env.input` alone), U21 to U30 (frontend). Two Rust tests known to flake under load went red once each during mutation runs and passed in every other run: `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (S15), `a_meeting_takes_the_tab_as_its_source_and_them_lasts_the_whole_meeting` (S21). They are not counted.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `shortcuts::tests::a_modifier_only_key_starts_dictate_or_cleanup` | S1 → red (with two AC38 tests) | pass |
| AC2 | `hotkey::tests::a_modifier_only_press_starts_and_its_release_discards_under_the_minimum_and_stops_after` | `hotkey.rs` unchanged; round 2's H1, H13 stand; green at `bb27d44` | pass |
| AC3 | `hotkey::tests::the_modifier_only_minimum_is_the_larger_of_0_3_s_and_the_minimum_key_time` | as AC2 | pass |
| AC4 | `hotkey::tests::a_key_in_the_first_moments_discards_and_stays_dirty` | round 2's H17 stands; green | pass |
| AC5 | `hotkey::tests::dirty_blocks_everything_until_a_full_release` | round 2's H17 stands; green | pass |
| AC6 | `hotkey::tests::a_click_discards_only_in_the_first_moments` | round 2's H11, H1 stand; green | pass |
| AC7 | `hotkey::tests::after_the_minimum_other_modifiers_and_keys_are_ignored_and_the_full_release_stops`; not consumed: AC71's property test | round 2's H14 stands; S16 → the property test red | pass |
| AC8 | `hotkey::tests::letting_go_of_one_modifier_of_the_key_lets_go_of_the_key` | round 2's H7 stands; green | pass |
| AC9 | `hotkey::tests::an_extra_modifier_discards_early_and_is_ignored_late` | round 2's H1, H14 stand; green | pass |
| AC10 | `hotkey::tests::no_backslide_into_a_modifier_only_key` | round 2's H3 stands; green | pass |
| AC11 | same test | round 2's H3 stands; green | pass |
| AC12 | `hotkey::tests::fn_with_a_key_waits_for_a_full_release` | round 2's H3 stands; green | pass |
| AC13 | same test | round 2's H3 stands; green | pass |
| AC14 | `hotkey::tests::a_side_matches_only_that_side_and_either_matches_both` | round 2's H12 stands; green | pass |
| AC15 | `hotkey::tests::the_other_side_held_too_makes_the_press_dirty` | round 2's H3, H14 stand; green | pass |
| AC16 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | S5 → red | pass |
| AC17 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time` | round 2's H6, H13 stand; green | pass |
| AC18 | `hotkey::tests::letting_go_of_the_modifier_before_the_key_still_stops` | round 2's H4, H5, H6 stand; green | pass |
| AC19 | `hotkey::tests::another_key_or_modifier_in_the_first_second_ends_a_keyed_press`; not consumed: AC71's property test | round 2's H4 stands; S16 → red | pass |
| AC20 | same test | round 2's H4 stands; green | pass |
| AC21 | `hotkey::tests::after_a_second_other_keys_are_ignored_and_the_full_release_stops` | round 2's H3, H5 stand; green | pass |
| AC22 | `hotkey::tests::no_backslide_into_a_keyed_shortcut_and_clicks_are_ignored`; `shortcuts::tests::a_backslide_key_press_answers_nothing_and_is_consumed` | processor half: round 2's H3 stands. Consumed half: S20 → red (trial 2 C101 closed); S16 → red | pass |
| AC23 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing`; `hotkey::tests::esc_cancels_a_press_or_a_lock_and_leaves_it_dirty` | S2 → red; S4 → red | pass |
| AC24 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing` | S4 → red | pass |
| AC25 | `shortcuts::tests::esc_cancels_a_locked_dictation` (now with the session recording) | round 2's H8 stands; S3 → red elsewhere; green | pass |
| AC26 | `session::tests::in_tap_mode_esc_with_the_set_held_cancels_and_letting_go_starts_nothing` | round 2's S4b stands (Esc block moved unchanged into `decide`); green | pass |
| AC27 | `shortcuts::tests::esc_with_nothing_recording_and_nothing_held_is_left_alone`; `shortcuts::tests::a_lock_the_session_isnt_recording_is_dropped` | S3 → red; S21 → red | pass |
| AC28 | reading: `grep -rn "global_shortcut\|esc_keys\|catch_esc" src-tauri/src` | no `esc_keys`, no `catch_esc`, no `global_shortcut()`; the plugin is used only for its `Shortcut` parser (`voice.rs:6`, a test in `meeting.rs`) | pass |
| AC29 | `hotkey::tests::two_quick_taps_lock_at_the_second_release`; `shortcuts::tests::esc_cancels_a_locked_dictation` | round 2's H8, H13 stand; green | pass |
| AC30 | `hotkey::tests::two_quick_taps_of_a_keyed_shortcut_or_a_set_lock` | round 2's H8, H7 stand; green | pass |
| AC31 | `hotkey::tests::a_slow_second_tap_or_a_long_second_hold_does_not_lock` | round 2's H13, H6 stand; green | pass |
| AC32 | `hotkey::tests::a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | S5 → red; round 2's H9 stands | pass |
| AC33 | `shortcuts::tests::a_locked_dictation_ignores_the_other_keys` (now with the session recording) | round 2's H16 stands; green | pass |
| AC34 | `hotkey::tests::with_the_lock_off_two_taps_are_two_presses` | round 2's H18 stands; green | pass |
| AC35 | `hotkey::tests::double_tap_only_starts_locked_at_a_quick_second_press`; `shortcuts::tests::double_tap_only_consumes_the_first_press` | round 2's H10, H9 stand; green | pass |
| AC36 | `hotkey::tests::double_tap_only_needs_the_lock_and_a_key` | round 2's H10b stands; green | pass |
| AC37 | `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` | `session.rs` code unchanged; round 2's SE1 stands; green | pass |
| AC38 | `shortcuts::tests::a_key_in_the_first_moments_of_a_set_hands_over_to_the_keyed_cleanup_shortcut`; `session::tests::a_key_in_the_first_moments_of_the_set_runs_one_dictation_with_cleanup` | S6 → both red; S1 → both red | pass |
| AC39 | `shortcuts::tests::after_the_first_moments_the_key_is_ignored_and_dictate_stops_at_the_full_release` | round 2's H14, H3 stand; green | pass |
| AC40 | `session::tests::in_tap_mode_a_key_in_the_first_moments_of_the_set_toggles_cleanup_on` | S6 → red; S14 → red | pass |
| AC41 | `shortcuts::tests::the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording` | S7 → red | pass |
| AC42 | `shortcuts::tests::another_voice_key_during_a_late_hold_does_nothing_until_everything_is_let_go`; `shortcuts::tests::a_press_ended_by_another_voice_key_leaves_that_key_dirty_until_everything_is_let_go` | S15 → the second test red (trial 2 C102 closed); round 2's H3, H5 stand for the first | pass |
| AC43 | `shortcuts::tests::off_features_answer_nothing_and_consume_nothing` | S9 → red | pass |
| AC44 | `shortcuts::tests::while_paused_nothing_fires_fn_tells_settings_and_after_it_held_keys_wait_for_a_full_release` | S10 → red | pass |
| AC45 | same test | S11 → red | pass |
| AC46 | `shortcuts::tests::a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_mode_changes`; `session::tests::a_commands_stop_never_overtakes_the_taps_start` | S12 → both red; S9 → both red; S22, S23, S24 → the session test red (trial 2 C111, C130 closed) | pass |
| AC47 | `shortcuts::tests::tap_mode_toggles_at_the_release_of_a_long_enough_press` | S13 → red | pass |
| AC48 | `shortcuts::tests::tap_mode_with_a_modifier_only_key_needs_0_3_s` | S13 → red | pass |
| AC49 | `shortcuts::tests::the_meeting_key_toggles_once_per_press_and_only_exactly`; `meeting::tests::settings_default_off_and_save_only_real_shortcuts` | S7 → red; S8 → red; round 2's M1 stands (`meeting.rs` unchanged) | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 | recorder unchanged; round 2's U3 stands; green | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | round 2's U2 stands; green | pass |
| AC52 | `tests/voice.spec.ts` "AC52" | round 2's U1 stands; green | pass |
| AC53 | `tests/voice.spec.ts` "AC53" | green; pins behaviour that predates the diff | pass |
| AC54 | `tests/voice.spec.ts` "AC54" | round 2's U5 stands; green | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | round 2's U6, U7 stand; green | pass |
| AC56 | `tests/voice.spec.ts` "AC56" | round 2's U3 stands; green | pass |
| AC57 | `tests/meeting.spec.ts` "AC57" ×2 | round 2's U9 stands; green | pass |
| AC58 | `tests/voice.spec.ts` "AC58" | U12 (a side pick saves nothing, on the new one-row-per-side snippet) → red | pass |
| AC59 | `tests/voice.spec.ts` "AC59" | round 2's U13 stands (`shortcut.ts` unchanged); green | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | round 2's U8, U18, U19 stand; green | pass |
| AC61 | reading: `src/routes/onboarding/+page.svelte` | unchanged but the lead text; the recorder is still built with `fn: true, mods: true` and key-up is passed | pass |
| AC62 | `tests/voice.spec.ts` "AC62" | U27 (the minimum key time hidden in Tap mode again) → red; `VoiceShortcut.svelte` at `0a8ba64` → red | pass |
| AC63 | `voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots` | `voice.rs` parse unchanged; round 2's V1b, V7 stand; green | pass |
| AC64 | `voice::tests::every_key_an_older_build_could_store_still_saves_and_loads` | round 2's V2 stands; green (its `is_clean` line rewritten to the same check through `keys()`) | pass |
| AC65 | `voice::tests::each_new_form_fails_the_older_builds_check` | green; checks the older parser, nothing of the diff to mutate | pass |
| AC66 | the two tests of round 2 | round 2's V3 stands; green | pass |
| AC67 | `voice::tests::a_readable_cleanup_key_is_stored_first` | round 2's V4 stands; green | pass |
| AC68 | `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` | round 2's V5, V5b, V6 stand; green | pass |
| AC69 | reading: `git diff 0a8ba64..bb27d44 -- src-tauri/src/storage.rs src-tauri/src/voice.rs` | `storage.rs` unchanged; `voice.rs` only loses the unused `is_clean`; no setting key added or renamed; no `deny_unknown_fields` | pass |
| AC70 | `shortcuts::tests::one_press_that_matches_two_keys_is_a_clash`; `a_save_is_refused_only_for_a_clash_it_brings_in` | S19 → red | pass |
| AC71 | `shortcuts::tests::over_random_events_only_a_shortcuts_own_key_press_or_a_cancelling_esc_is_consumed` | S16 → red; S3 → red; S8 → red; S10 → red | pass |
| AC72 | reading: `fnkey.rs`, `shortcuts.rs`, `lib.rs` `act` at `bb27d44` | no `log::`, `println`, `eprintln` or `emit` added; `Do` carries no key code; `send` queues `Do` values only | pass |
| AC73 | `fnkey::tests::myna_s_own_events_give_nothing_and_pass_on`; `fnkey::tests::an_arrow_or_function_key_without_fn_has_no_fn_and_caps_lock_is_never_a_modifier` | `adapt` unchanged; round 2's F1, F2, F2b stand; green | pass |
| AC74 | `fnkey::tests::a_missed_release_is_caught_up_when_the_tap_comes_back`; `fnkey::tests::a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` | `catch_up` unchanged; round 2's F3, F4 stand; green | pass |
| AC75 | reading: `fnkey.rs` `check` (from line 243), `run` (from line 203), `observe_wake` | `check` runs every second and, holding `PORT`, switches a disabled tap on, then catches up; wake and session-active stop the run loop, `run` clears `PORT` under the lock and makes the tap again, then `catch_up_app` | pass |
| AC76 | reading: `grep -n "CGEventTap::new" src-tauri/src/fnkey.rs` | one call, with KeyDown, KeyUp, FlagsChanged and the three mouse-down events; no `global_shortcut()` | pass |
| AC77 | `lib::tests::small_choices` | `menu_key` unchanged; round 2's L1 stands; green | pass |
| AC78 | `shortcuts::tests::fn_and_a_set_work_without_input_monitoring` | S18 → red; `env.input` is read only by the hint block in `decide` | pass |
| AC79 | `permissions::tests::input_monitoring_is_allowed_when_macos_says_so_or_a_key_press_reached_the_tap`; `fnkey::tests::after_a_key_press_reached_the_tap_no_input_monitoring_hint_shows` | M2 → the fnkey test red (trial 2 C131 closed); round 2's P1 stands | pass |
| AC80 | `shortcuts::tests::a_keyed_shortcuts_modifiers_let_go_with_no_key_seen_ask_for_input_monitoring_once`; `session::tests::needs_input_shows_the_pill_error` | S17 → red; S18 → red; round 2's SE2 stands | pass |
| AC81 | `tests/voice.spec.ts` "AC81" ×2, `tests/meeting.spec.ts` "AC81", `tests/onboarding.spec.ts` "AC81" | U24 (the row keeps its reason when not allowed) → voice "AC81" red; U21 → meeting "AC81" red; U29 (Meeting notes without `shortcut`) → red; U28 (setup's lead names only Accessibility) → onboarding "AC81" red | pass |
| AC82 | `exhibits/settings-voice-modifier-key-{light,dark}.png` | made by `tests/voice.spec.ts` "AC82" in the full run at `bb27d44` | pass |
| AC83 | `exhibits/pill-needs-input-{light,dark}.png` | made by `tests/pill.spec.ts` "AC83" in the full run | pass |
| AC84 | manual: needs a real keyboard, Accessibility and the paste | round 2's checklist, plus step 10 below | waiting |
| AC85 | manual: needs a real keyboard and another app | round 2's checklist | waiting |
| AC86 | manual: needs Input Monitoring switched off and a password field | round 2's checklist, plus steps 8 and 9 below | waiting |
| AC87 | reading: `git diff 0a8ba64..bb27d44 -- README.md docs/wiki` | `README.md` says Settings warns while Input Monitoring is missing; `04-dictation.md` adds the warning, Accessibility on Listen, the minimum key time in both modes, the stale lock, and the one ordered stream in the event tap decision; `05-meeting-capture.md` the reason and the warning; `02-onboarding.md` the lead | pass |
| AC88 | `tests/voice.spec.ts` "AC88"; `tests/meeting.spec.ts` "AC81" (the Q38 line); `tests/voice.spec.ts` "AC81" (no warning with `input: true`) | U21 (no warning row) → both red | pass |
| AC89 | `tests/voice.spec.ts` "AC89"; `tests/meeting.spec.ts` "AC89"; `tests/dictation.spec.ts` "Listen shows Accessibility" | U22 (Listen without `ax`) → voice and dictation red; U23 (the paste reason everywhere) → all three red; U29 → meeting red | pass |

Trial 2's layout charges, by test: C150's test fails on `VoiceShortcut.svelte` at `0a8ba64` and passes at `bb27d44`; measured at 880 px each side group ends at x=832 against the list's 848, at 640 px at 448 against 616, and each description keeps 364 or 352 px. C151's test fails with U25 (sides removed while recording); measured, the Activation row stays at y=594 when the recorder opens. U30 (the side groups not disabled while the recorder listens) turned no test red (C201).

Exhibits retaken this round from a throwaway `tests/exhibits.spec.ts` with `fakeTauri`, deleted after the run, at 880 px unless named:

- `exhibits/settings-listen-input-warning-{light,dark}.png`: Listen, Dictate `F5`, `input: false`: the Input Monitoring row says "Switch Myna on in System Settings, then come back." and the warning row "Input Monitoring is required so Myna can hear your shortcut." with "Open Input Monitoring Settings" (Q38).
- `exhibits/settings-listen-no-ax-{light,dark}.png`: Listen, Dictate `Ctrl+Alt`, `ax: false`: Accessibility between Microphone and Input Monitoring, "Switch Myna on…" with Open System Settings (Q40).
- `settings-voice-tap-mode-{light,dark}.png` (deleted in round 5, Q45): Dictate `Alt` in Tap mode: the lock switches gone, "Ignore presses shorter than" shown (Q39).
- `settings-voice-sides-hyper-{880,640}-{light,dark}.png` (deleted in round 5, Q43): Dictate `Ctrl+Alt+Super+Shift`: one row per side, all inside the list (C150).
- `exhibits/settings-voice-recorder-{before,open}-{light,dark}.png`: Dictate `Ctrl+Alt` before and after clicking the key: the side rows stay, greyed, and no row moves (C151).
- `exhibits/settings-meeting-ax-row-{light,dark}.png`: Meeting notes on with `Ctrl+Alt+KeyM`: Accessibility "So Myna can hear your shortcut." (Q40).

### Manual checklist: additions for round 3

Set up as in round 2's checklist. Round 2's steps for AC84 to AC86 still apply.

**AC84, step 10: a lock stopped from the menu (trial 2 C110)**

1. Dictate ⌥ alone, Hold mode. In TextEdit tap ⌥ twice quickly: the pill keeps recording.
2. Stop it from the menu bar item (Myna › Dictate). The words are pasted.
3. Press Esc in TextEdit with something selected or in a dialog: Esc works in that app.
4. Hold ⌥, talk and let go: a new dictation records and pastes at the first press.

**AC86, steps 8 and 9: the warning (Q38)**

8. With Input Monitoring switched off for the terminal, open Settings › Listen: the warning row "Input Monitoring is required so Myna can hear your shortcut." shows. Click "Open Input Monitoring Settings": System Settings opens at Input Monitoring.
9. Switch the terminal on there and come back to the Myna Dev window: the warning is gone without reopening Settings.

Write pass or fail for each step.

## Round 2

Run in the trial worktree `myna.trial-505`, reset to the job branch at `0a8ba64`. "Bite" means a one-line mutation of the change's own code turned the named test red, and restoring the file turned it green again. Each mutation was applied, the suite run, and the file restored from a copy; `git status` showed no change to `src`, `src-tauri` or `tests` afterwards. Playwright ran on port 1439 through a throwaway config, because another job's vite server holds 1430.

Done-checks: Rust 677 passed, 0 failed, 12 ignored. Playwright 484 passed (the full suite). `pnpm check` 0 errors, 0 warnings. Clippy no warning on a line of this diff (the `is_clean` dead-code warning in `voice.rs` and the rest predate it).

Three unrelated Rust tests went red once each under CPU load from the parallel runs and passed in every other run: `them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source`, `a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, `a_meeting_takes_the_tab_as_its_source_and_them_lasts_the_whole_meeting`. They are not counted below.

Mutation names: `hotkey.rs` H, `shortcuts.rs` S, `fnkey.rs` F, `voice.rs` V, `session.rs` SE, `lib.rs` L, `permissions.rs` P, `meeting.rs` M, the frontend U.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `shortcuts::tests::a_modifier_only_key_starts_dictate_or_cleanup` | S1 (`Start` always without cleanup) → red, restored → green | pass |
| AC2 | `hotkey::tests::a_modifier_only_press_starts_and_its_release_discards_under_the_minimum_and_stops_after` | H1 (`MODIFIER_ONLY_MIN` 0.0) → red; H13 (every release counts as long enough) → red | pass |
| AC3 | `hotkey::tests::the_modifier_only_minimum_is_the_larger_of_0_3_s_and_the_minimum_key_time` | H1 → red; H13 → red | pass |
| AC4 | `hotkey::tests::a_key_in_the_first_moments_discards_and_stays_dirty` | H17 (the early discard leaves the press clean) → red | pass |
| AC5 | `hotkey::tests::dirty_blocks_everything_until_a_full_release` | H17 → red | pass |
| AC6 | `hotkey::tests::a_click_discards_only_in_the_first_moments` | H11 (a click never discards) → red; H1 → red | pass |
| AC7 | `hotkey::tests::after_the_minimum_other_modifiers_and_keys_are_ignored_and_the_full_release_stops`; not consumed: AC71's property test | H14 (another key or modifier always discards) → red | pass |
| AC8 | `hotkey::tests::letting_go_of_one_modifier_of_the_key_lets_go_of_the_key` | H7 (a modifier-only key is let go only when nothing is held) → red | pass |
| AC9 | `hotkey::tests::an_extra_modifier_discards_early_and_is_ignored_late` | H1 → red; H14 → red | pass |
| AC10 | `hotkey::tests::no_backslide_into_a_modifier_only_key` | H3 (no chord ever goes dirty) → red | pass |
| AC11 | same test | H3 → red | pass |
| AC12 | `hotkey::tests::fn_with_a_key_waits_for_a_full_release` | H3 → red | pass |
| AC13 | same test | H3 → red | pass |
| AC14 | `hotkey::tests::a_side_matches_only_that_side_and_either_matches_both` | H12 (sides always match) → red | pass |
| AC15 | `hotkey::tests::the_other_side_held_too_makes_the_press_dirty` | H3 → red; H14 → red | pass |
| AC16 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | S5 (an auto-repeat is never the shortcut's own) → red | pass |
| AC17 | `hotkey::tests::a_keyed_press_starts_and_its_release_discards_under_the_minimum_key_time` | H6 (a keyed release only when nothing is held) → red; H13 → red | pass |
| AC18 | `hotkey::tests::letting_go_of_the_modifier_before_the_key_still_stops` | H4 (no cancel window) → red; H5 (window 10 s) → red; H6 → red | pass |
| AC19 | `hotkey::tests::another_key_or_modifier_in_the_first_second_ends_a_keyed_press`; not consumed: AC71's property test | H4 → red | pass |
| AC20 | same test | H4 → red | pass |
| AC21 | `hotkey::tests::after_a_second_other_keys_are_ignored_and_the_full_release_stops` | H3 → red; H5 → red | pass |
| AC22 | `hotkey::tests::no_backslide_into_a_keyed_shortcut_and_clicks_are_ignored` | H3 → red, so the processor half bites. The last clause, "the `0.1: A, ⌘` press is consumed", has no test: S20 (a dirty shortcut's key press is not consumed) left every test green. C101 | fail |
| AC23 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing`; `hotkey::tests::esc_cancels_a_press_or_a_lock_and_leaves_it_dirty` | S2 (Esc cancels only once the session records) → red; H2 (the processor ignores Esc) → red | pass |
| AC24 | `shortcuts::tests::esc_cancels_a_hold_press_before_the_session_records_and_the_held_keys_start_nothing` (Esc at 0.5 and 0.1) | S4 (Esc leaves the keys clean) → red | pass |
| AC25 | `shortcuts::tests::esc_cancels_a_locked_dictation`; the hotkey test above | S2 → red; H8 (no lock) → red | pass |
| AC26 | `session::tests::in_tap_mode_esc_with_the_set_held_cancels_and_letting_go_starts_nothing` | S4b (Esc doesn't reset the keys, the trial 1 C11 code) → red | pass |
| AC27 | `shortcuts::tests::esc_with_nothing_recording_and_nothing_held_is_left_alone` | S3 (Esc always cancels) → red; S4b → red | pass |
| AC28 | reading: `grep -rn "global_shortcut\|esc_keys\|catch_esc" src-tauri/src` | no `esc_keys`, no `catch_esc`, no `global_shortcut()`; the plugin's only use left is its `Shortcut` parser (`voice.rs` line 6, a test in `meeting.rs`) | pass |
| AC29 | `hotkey::tests::two_quick_taps_lock_at_the_second_release`; `shortcuts::tests::esc_cancels_a_locked_dictation` (Start, Discard, Start, Lock) | H8 → red; H13 → red | pass |
| AC30 | `hotkey::tests::two_quick_taps_of_a_keyed_shortcut_or_a_set_lock` | H8 → red; H7 → red | pass |
| AC31 | `hotkey::tests::a_slow_second_tap_or_a_long_second_hold_does_not_lock` | H13 → red; H6 → red | pass |
| AC32 | `hotkey::tests::a_locked_dictation_stops_at_the_next_press_and_ignores_the_rest`; `shortcuts::tests::a_keyed_shortcuts_repeats_and_its_lock_stopping_press_are_consumed` | H9 (the next press doesn't stop a lock) → red; S5 → red | pass |
| AC33 | `shortcuts::tests::a_locked_dictation_ignores_the_other_keys`; the hotkey test above | H16 (any other event stops a lock) → red | pass |
| AC34 | `hotkey::tests::with_the_lock_off_two_taps_are_two_presses` | H18 (the lock switch ignored) → red. H15 alone was an equivalent mutation (no change in behaviour) | pass |
| AC35 | `hotkey::tests::double_tap_only_starts_locked_at_a_quick_second_press`; `shortcuts::tests::double_tap_only_consumes_the_first_press` | H10 (double-tap only never on) → red; H9 → red | pass |
| AC36 | `hotkey::tests::double_tap_only_needs_the_lock_and_a_key` | H10b (double-tap only without the lock) → red | pass |
| AC37 | `session::tests::a_locked_dictation_keeps_the_hold_pill_and_no_time_limit` | SE1 (a Lock stops the dictation) → red; H8 → red | pass |
| AC38 | `shortcuts::tests::a_key_in_the_first_moments_of_a_set_hands_over_to_the_keyed_cleanup_shortcut`; `session::tests::a_key_in_the_first_moments_of_the_set_runs_one_dictation_with_cleanup` | S6 (no hand-over after a discard) → both red; S1 → both red | pass |
| AC39 | `shortcuts::tests::after_the_first_moments_the_key_is_ignored_and_dictate_stops_at_the_full_release` | H14 → red; H3 → red | pass |
| AC40 | `session::tests::in_tap_mode_a_key_in_the_first_moments_of_the_set_toggles_cleanup_on` | S6 → red; S14 (Toggle without cleanup) → red | pass |
| AC41 | `shortcuts::tests::the_meeting_key_inside_a_set_discards_early_and_leaves_a_late_dictation_recording` | S7 (meeting key never toggles) → red; H14 → red | pass |
| AC42 | `shortcuts::tests::another_voice_key_during_a_late_hold_does_nothing_until_everything_is_let_go` | H3 → red; H5 → red | pass |
| AC43 | `shortcuts::tests::off_features_answer_nothing_and_consume_nothing` | S9 (voice keys kept while voice typing is off) → red | pass |
| AC44 | `shortcuts::tests::while_paused_nothing_fires_fn_tells_settings_and_after_it_held_keys_wait_for_a_full_release` | S10 (pause ignored) → red | pass |
| AC45 | same test | S11 (keys held at pause end stay clean) → red | pass |
| AC46 | `shortcuts::tests::a_hold_or_a_lock_stops_once_when_the_recorder_opens_voice_goes_off_or_a_key_or_mode_changes` | S12 (ending a press answers nothing) → red; S9 → red | pass |
| AC47 | `shortcuts::tests::tap_mode_toggles_at_the_release_of_a_long_enough_press` | S13 (a short press toggles too) → red; H4 → red | pass |
| AC48 | `shortcuts::tests::tap_mode_with_a_modifier_only_key_needs_0_3_s` | H1 → red; S13 → red | pass |
| AC49 | `shortcuts::tests::the_meeting_key_toggles_once_per_press_and_only_exactly`; `meeting::tests::settings_default_off_and_save_only_real_shortcuts` | S7 → red; S8 (meeting key matches a superset) → red; M1 (`meeting::set` accepts any key `parse` reads) → red | pass |
| AC50 | `tests/voice.spec.ts` "AC50" ×4 | U3 (one modifier alone never picks) → 4 red | pass |
| AC51 | `tests/voice.spec.ts` "AC51" | U2 (modifiers saved in press order) → red | pass |
| AC52 | `tests/voice.spec.ts` "AC52" | U1 (pick before every modifier is up) → red | pass |
| AC53 | `tests/voice.spec.ts` "AC53" | passes; it pins the keyed pick at the key press, which predates this diff, so there is no line of the diff to mutate | pass |
| AC54 | `tests/voice.spec.ts` "AC54" | U5 (Esc check removed) → red | pass |
| AC55 | `tests/voice.spec.ts` "AC55" | U6 (fn from the backend not kept) → red; U7 (no `Fn+` before a key) → red; U1 → red | pass |
| AC56 | `tests/voice.spec.ts` "AC56" | U3 → red | pass |
| AC57 | `tests/meeting.spec.ts` "AC57" ×2 | U9 (meeting notes takes modifiers alone) → both red; U6, U7 → the fn test red | pass |
| AC58 | `tests/voice.spec.ts` "AC58" | U11 (no side row for Dictate) → red; U12 (a side pick saves no side) → red | pass |
| AC59 | `tests/voice.spec.ts` "AC59" | U13 (sides not spoken) → red | pass |
| AC60 | `tests/onboarding.spec.ts` "AC60" | U8 (a saving pick keeps the old error) → red; U18 (onboarding `mods: false`) → red; U19 (no key-up passed) → red | pass |
| AC61 | reading: `src/routes/onboarding/+page.svelte` lines 72-74 and 111 | the recorder is built with `fn: true, mods: true`, and `<svelte:window>` passes `onkeyup={rec.onkeyup}`, as `VoiceShortcut.svelte` line 71 does | pass |
| AC62 | `tests/voice.spec.ts` "AC62" | U14 (Double-tap only never disabled) → red; U14b (lock off keeps double-tap only on) → red; U15 (the three show in Tap mode) → red | pass |
| AC63 | `voice::tests::every_set_of_modifiers_and_each_new_form_saves_in_each_of_the_four_slots` | V1b (`LSuper` unknown) → red; V7 (`Fn+` before a key not read) → red | pass |
| AC64 | `voice::tests::every_key_an_older_build_could_store_still_saves_and_loads` | V2 (`PageDown` has no key code) → red | pass |
| AC65 | `voice::tests::each_new_form_fails_the_older_builds_check` | passes; it checks the older build's parser against the new forms, so there is no line of the diff to mutate | pass |
| AC66 | `voice::tests::a_kind_named_twice_or_an_unknown_name_is_refused_and_writes_nothing`; `voice::tests::parse_reads_a_modifier_only_key_in_any_order_and_nothing_named_twice` | V3 (the check for a kind named twice removed) → both red (trial 1 C1 closed) | pass |
| AC67 | `voice::tests::a_readable_cleanup_key_is_stored_first` | V4 (no swap) → red | pass |
| AC68 | `voice::tests::the_three_hold_settings_default_and_are_stored_under_their_own_keys` | V5 (double-tap only stored without the lock) → red; V5b (no 2000 ms limit) → red; V6 (lock off by default) → red | pass |
| AC69 | reading: `git diff 52a6a7a..HEAD -- src-tauri/src/storage.rs` and `voice.rs` | `storage.rs` unchanged; the only setting keys added are `voice_min_key_ms`, `voice_double_tap_lock`, `voice_double_tap_only`, and every old key is still written; `voice_mode` reads `MODES` (`hold`, `tap`); no `deny_unknown_fields` in the diff | pass |
| AC70 | `shortcuts::tests::one_press_that_matches_two_keys_is_a_clash`; `a_save_is_refused_only_for_a_clash_it_brings_in` | S19 (keys compared as text) → red; H12 → red | pass |
| AC71 | `shortcuts::tests::over_random_events_only_a_shortcuts_own_key_press_or_a_cancelling_esc_is_consumed` | S16 (a superset of the modifiers consumes) → red; S3 → red; S8 → red | pass |
| AC72 | reading: `fnkey.rs`, `shortcuts.rs`, `hotkey.rs`, `lib.rs` `act` | no `log::`, `println`, `eprintln` or `emit` in the three files; `Do` carries no key code (`shortcuts.rs` lines 13-31); `act` emits only fn's up or down (`voice-fn`); the state kept is each processor's state and the modifiers held, never a key code but the shortcuts' own | pass |
| AC73 | `fnkey::tests::myna_s_own_events_give_nothing_and_pass_on`; `fnkey::tests::an_arrow_or_function_key_without_fn_has_no_fn_and_caps_lock_is_never_a_modifier` | F1 (own events not skipped) → red; F2 (Caps Lock read as modifiers) → red; F2b (fn read from the event's flag) → red | pass |
| AC74 | `fnkey::tests::a_missed_release_is_caught_up_when_the_tap_comes_back`; `fnkey::tests::a_keyed_shortcut_still_held_keeps_recording_and_one_let_go_stops` | F3 (no catch-up after the tap is switched off) → both red; F4 (macOS never says the key is down) → red; H13 → red | pass |
| AC75 | reading: `fnkey.rs` `check` (lines 225-236), `observe_wake` (240-253), `run` (186-221) | `check` runs every second, switches a disabled tap on and catches up; wake and session-active stop the run loop, so `run` makes the tap again and calls `catch_up_app` | pass |
| AC76 | reading: `grep -rn "CGEventTap::new\|global_shortcut" src-tauri/src`; `fnkey.rs` line 189 | one `CGEventTap::new`, listing KeyDown, KeyUp, FlagsChanged and the left, right and other mouse-down events; no `global_shortcut()` call, and `lib.rs` registers no global-shortcut plugin | pass |
| AC77 | `lib::tests::small_choices` (the `menu_key` rows) | L1 (`menu_key` hides only `Fn`) → red | pass |
| AC78 | `shortcuts::tests::fn_and_a_set_work_without_input_monitoring` | S18 (no event handled without Input Monitoring) → red. Reading: `env.input` is read only by the hint block (`shortcuts.rs` lines 298-312) | pass |
| AC79 | `permissions::tests::input_monitoring_is_allowed_when_macos_says_so_or_a_key_press_reached_the_tap` | P1 (only macOS's answer counts) → red | pass |
| AC80 | `shortcuts::tests::a_keyed_shortcuts_modifiers_let_go_with_no_key_seen_ask_for_input_monitoring_once`; `session::tests::needs_input_shows_the_pill_error` | S17 (the hint never marked shown) → red; S18 → red; SE2 (other pill text) → red | pass |
| AC81 | `tests/voice.spec.ts` "AC81" ×2, `tests/meeting.spec.ts` "AC81", `tests/onboarding.spec.ts` "AC81" | U16 (no row under voice typing) → 2 red; U20 (no rows under meeting notes) → red; U17 (no Input Monitoring in onboarding) → red | pass |
| AC82 | `exhibits/settings-voice-modifier-key-light.png`, `exhibits/settings-voice-modifier-key-dark.png` | made by `tests/voice.spec.ts` "AC82" in this run: ⌃ ⌥ keycaps, the side choices, the three Hold settings and the Input Monitoring row with Open System Settings, both themes | pass |
| AC83 | `exhibits/pill-needs-input-light.png`, `exhibits/pill-needs-input-dark.png` | made by `tests/pill.spec.ts` "AC83" in this run: "Needs Input Monitoring" and "Allow it in Settings › Voice typing", both themes | pass |
| AC84 | manual: needs a real keyboard, Accessibility and the paste | checklist below | waiting |
| AC85 | manual: needs a real keyboard and another app | checklist below | waiting |
| AC86 | manual: needs Input Monitoring switched off and a password field | checklist below | waiting |
| AC87 | reading: `git diff 52a6a7a..HEAD -- README.md GLOSSARY.md docs/wiki` | `README.md` names the new forms, the lock and Input Monitoring; `GLOSSARY.md` *Shortcut* says one event tap hears every press; `04-dictation.md` adds the rules and rewrites the event tap decision for one tap, with why not round 1's two systems and its costs; `05-meeting-capture.md` and `02-onboarding.md` add the tap and Input Monitoring. Relative links on `04-dictation.md` resolve | pass |

Exhibits taken this round, besides AC82 and AC83, from a throwaway `tests/exhibits.spec.ts` with `fakeTauri`, deleted after the run:

- `exhibits/settings-voice-hyper-key-{light,dark}.png`: Listen with Dictate `Ctrl+Alt+Super+Shift`, the four keycaps and their side choices (replaces round 1's).
- `settings-voice-left-option-{light,dark}.png` (deleted in round 5, Q43): Listen with Dictate `Ctrl+LAlt`, Left picked for ⌥.
- `exhibits/settings-voice-lock-off-{light,dark}.png`: Double-tap to lock off, Double-tap only greyed out.
- `settings-voice-tap-mode-{light,dark}.png` (deleted in round 5, Q45): Dictate `Alt` in Tap mode, the three Hold settings gone.
- `exhibits/settings-meeting-modifiers-refused-{light,dark}.png`: Meeting notes after ⌃⌥ held and let go, the "Modifiers alone" error, Accessibility and Input Monitoring rows.
- `exhibits/onboarding-perms-input-{light,dark}.png`: setup's Allow access step with the Input Monitoring row.
- `exhibits/onboarding-key-modifier-only-{light,dark}.png`: setup's key step after ⌃⌥ was picked.

Round 1's `settings-voice-one-modifier-error-*.png` show an error this round removed (one modifier alone is now a key). They are kept as round 1's record.

### Manual checklist: AC84 to AC86, on a real keyboard

Before you start:

1. Quit the installed Myna, and any other `pnpm tauri dev`, so only one app hears the keys. The dev app uses port 1420: `lsof -iTCP:1420 -sTCP:LISTEN` should print nothing.
2. In a terminal, `cd` to the job worktree `myna.factory-505-modifier-only-shortcuts-for-voice` and run `pnpm tauri dev`. Wait for the Myna Dev window.
3. In `tauri dev`, macOS asks on behalf of the terminal app you ran it from. In System Settings › Privacy & Security, switch that terminal on under Accessibility and under Input Monitoring. If you change either, quit `pnpm tauri dev` (Ctrl+C) and start it again.
4. Open TextEdit with a new document. You type into it for each check.

**AC84: ⌥ alone, Hold mode**

1. In Myna Dev, open Settings › Listen. Click the Dictate key, press ⌥ and let go. The key shows ⌥. Activation is Hold. Double-tap to lock is on.
2. Click into TextEdit. Tap ⌥ quickly (well under half a second). Nothing is pasted, and no start sound plays.
3. Hold ⌥ and click in the TextEdit text. The cursor moves there, and nothing is pasted.
4. Hold ⌥ and press E, then let go. TextEdit gets ⌥E (the accent key, ´), and nothing is pasted.
5. Hold ⌥, say "one two three" for about a second, and let go. The words are pasted.
6. Do step 5 three times in a row. Each dictation starts on the first press and pastes.
7. In Settings › Write, set the paste to typing (not the clipboard). Do step 5 three more times. Each one types the words. Set it back.
8. Tap ⌥ twice quickly. The pill keeps recording with nothing held. Say a few words, then press ⌥ once. The words are pasted.
9. Hold ⌥, start talking, press Esc while still holding ⌥, then let go of ⌥. The dictation is cancelled, nothing is pasted, and no new dictation starts.

Write pass or fail for each step.

**AC85: keyed shortcuts, meeting notes, Esc, Tap mode and sides**

1. Set Dictate to ⌥Space (click the key, hold ⌥, press Space). In Settings › Meeting notes, turn meeting notes on and set its key to ⌃⌥M.
2. Click into TextEdit. Hold ⌥Space, talk, let go. The words are pasted, and no space or non-breaking space appears from the Space press. Type a normal sentence: it types normally.
3. Press ⌃⌥M. Meeting notes start, and no "µ" or other character appears in TextEdit. Press ⌃⌥M again to stop them.
4. Set Dictate to ⌥⌘ (hold both, let go). Hold ⌥⌘ to start a dictation. While it records, press ⌥⌘⎋ (Option Command Esc). The dictation is cancelled. Write down whether the Force Quit window opened at that press. Press ⌥⌘⎋ again: Force Quit opens. Close it.
5. Set Activation to Tap and Dictate to ⌥Space. Press ⌥Space for about half a second and let go: recording starts. Talk, then press it for half a second again: it stops and pastes. A quick tap (well under 0.2 s) does nothing.
6. Set Activation back to Hold. Set Dictate to ⌥ (alone), then under Sides pick Right for ⌥. Hold left ⌥ for a second: nothing starts. Hold right ⌥ for a second and let go: it records and pastes.

Write pass or fail for each step, and the Force Quit note from step 4.

**AC86: no Input Monitoring, and a password field**

1. Quit `pnpm tauri dev`. In System Settings › Privacy & Security › Input Monitoring, switch the terminal off (Accessibility stays on). Start `pnpm tauri dev` again.
2. In Settings › Listen, set Dictate to ⌥Space, and click + beside it to set its second key to ⌃⌥ (hold both, let go).
3. In TextEdit, hold ⌥Space and talk. Write down whether it dictates on this macOS.
4. Hold ⌃⌥, talk, let go: it dictates. Then change the second key to fn (click it, press fn and let go). Hold fn, talk, let go: it dictates.
5. If step 3 didn't dictate: hold ⌥ alone for a moment and let go. The pill shows "Needs Input Monitoring" with "Allow it in Settings › Voice typing". Do it again: the pill doesn't show it a second time.
6. If step 3 didn't dictate: switch the terminal on again under Input Monitoring, without restarting `pnpm tauri dev`. Hold ⌥Space and talk: it dictates.
7. Set the second key back to ⌃⌥. Click into a password field (any website's login form in Safari). Hold ⌃⌥ and talk: it dictates. Hold ⌥Space: nothing starts.

Write pass or fail for each step, and the answer from step 3.

## Round 1

Run in the trial worktree `myna.trial-505`, at `9cd02d1`. "Bite" means a mutation of the change's own lines turned the named test red, and restoring the file turned it green again. Playwright ran on port 1437 through a throwaway config, because another job's dev server held 1430.

Done-checks: Rust 607 passed, 0 failed, 11 ignored. Playwright 446 passed. `pnpm check` 0 errors, 0 warnings. `pnpm test:unit` 66 passed. Clippy: no warning on a line of this diff (the 14 warnings it prints all predate it).

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `tests/voice.spec.ts` "AC1, AC10" | `onkeyup` never picks → red (with AC2, AC3, AC7), restored → green | pass |
| AC2 | `tests/voice.spec.ts` "AC2" | same mutation → red, restored → green | pass |
| AC3 | `tests/voice.spec.ts` "AC3" | `onkeyup` picks while a modifier is still down → red; `onkeyup` never picks → red; restored → green | pass |
| AC4 | `tests/voice.spec.ts` "AC4" ×4 (⌃ ⌥ ⇧ ⌘) | error line removed → 4 red, restored → green | pass |
| AC5 | `tests/voice.spec.ts` "AC5" | the `#most` reset on a keyed pick and the `recording` guard in `onkeyup` both removed → red (either alone is covered by the other), restored → green | pass |
| AC6 | `tests/voice.spec.ts` "AC6" | the `#most` reset in `record` and the `recording` guard both removed → red, restored → green | pass |
| AC7 | `tests/voice.spec.ts` "AC7" | `onkeyup` never picks → red, restored → green | pass |
| AC8 | reading: `src/routes/onboarding/+page.svelte` lines 76-78 and 111 | the recorder is built with `fn: true, mods: true`, and `<svelte:window>` passes `onkeyup={rec.onkeyup}`, as `VoiceShortcut.svelte` does | pass |
| AC9 | `tests/voice.spec.ts` "AC9"; `shortcuts::tests::a_modifier_only_key_is_spoken_by_its_names` | `Super` spoken as "Cmd" in `src/lib/shortcut.ts` → red; in `shortcuts.rs` → red; restored → green | pass |
| AC10 | `tests/voice.spec.ts` "AC1, AC10" | the `voice_pause` call in `record` removed → red, restored → green | pass |
| AC11 | `exhibits/settings-voice-hyper-key-dark.png`, `exhibits/settings-voice-hyper-key-light.png` | screenshot of Listen with `Ctrl+Alt+Super+Shift` as Dictate: the row shows ⌃ ⌥ ⌘ ⇧, in both themes | pass |
| AC12 | `tests/meeting.spec.ts` "AC12" | `MeetingNotes.svelte` with `mods: true` → red; the "Modifiers alone" refusal removed → red; `onkeyup` not passed → red; restored → green | pass |
| AC13 | `meeting::tests::settings_default_off_and_save_only_real_shortcuts` | `meeting::set` made to accept a modifier-only key → red, restored → green | pass |
| AC14 | `voice::tests::two_or_more_modifiers_held_alone_are_a_key_in_each_of_the_four_slots` | `valid` reverted to before the diff → red, restored → green | pass |
| AC15 | `voice::tests::one_modifier_a_repeated_one_or_fn_with_one_is_refused_and_writes_nothing` | `mods` accepting one modifier → red, restored → green. The duplicate check in `mods` removed → still green (see C1) | pass |
| AC16 | `voice::tests::a_stored_single_modifier_falls_back_to_the_default` | `mods` accepting one modifier → red, restored → green | pass |
| AC17 | reading: `git diff 9352b70..HEAD` | no change to `storage.rs`, no new setting key or migration; the `Voice` struct (`voice.rs` lines 46-60) has no changed field; the only new `voice_key` string is a test's INSERT | pass |
| AC18 | reading: `src-tauri/src/voice.rs` `valid` | `key == FN \|\| mods(key).is_some() \|\| key.parse::<Shortcut>().is_ok()`: the old two terms are kept, one is added, so it accepts a superset | pass |
| AC19 | `shortcuts::tests::two_spellings_of_one_modifier_set_clash_and_two_different_sets_dont` | `clash` back to string equality → red, restored → green | pass |
| AC20 | `shortcuts::tests::the_exact_set_presses_and_letting_go_of_either_modifier_releases` | release push removed → red, restored → green | pass |
| AC21 | same test (cleanup case) | press sent with `clean: false` → red, restored → green | pass |
| AC22 | `shortcuts::tests::a_part_or_a_larger_set_answers_nothing_and_one_more_modifier_releases` | press on any superset of the key's set → red, restored → green | pass |
| AC23 | same test | same mutation → red; the release filter removed → red (in AC24's test); restored → green | pass |
| AC24 | `shortcuts::tests::over_every_sequence_presses_and_releases_alternate_and_match_the_held_set` (65,536 sequences) | release filter removed → red; `held == was` check removed → red; superset press → red; restored → green | pass |
| AC25 | `shortcuts::tests::a_press_gets_its_release_after_pause_off_or_a_new_key` | release skipped while paused → red, restored → green | pass |
| AC26 | `shortcuts::tests::while_paused_a_set_answers_nothing_and_after_it_waits_for_the_set_again` | the `paused` check in `dispatch_mods` and the empty group while paused both removed → red (either alone is covered by the other), restored → green | pass |
| AC27 | same test | green. Unpausing sends no tap event, so nothing can answer until the held set changes; the `held == was` guard bites in AC24's test | pass |
| AC28 | `shortcuts::tests::fn_and_a_set_both_dictate_and_nothing_fires_while_off` | release push removed → red; keys registered while voice typing is off → red; restored → green | pass |
| AC29 | `shortcuts::tests::a_set_answers_the_same_in_hold_and_tap_mode`; reading | release push removed → red, restored → green. `State` and `dispatch_mods` have no mode; the diff of `session.rs` touches only `esc_keys`, so `Session::key` is unchanged | pass |
| AC30 | `shortcuts::tests::a_modifier_only_key_is_never_registered_and_starts_the_tap` | `tapped` back to fn only → red; the tap started for fn only → red; restored → green | pass |
| AC31 | reading: `src-tauri/src/fnkey.rs` lines 60-80; `git diff --name-only` | one `CGEventTap::new` in the crate, its list is `vec![CGEventType::FlagsChanged]`, and the callback returns `CallbackResult::Keep` on every path. No changed path matches `Info.plist`, `Entitlements`, `capabilities/` or `permissions.rs` | pass |
| AC32 | `fnkey::tests::the_held_set_leaves_out_caps_lock_and_fn` | Caps Lock added to the set → red, restored → green. `only_fn_changing_counts` is outside the diff's hunks and passes | pass |
| AC33 | `tests::` in `lib.rs` (the `menu_key` asserts) | `menu_key` reverted → red, restored → green | pass |
| AC34 | manual: needs a real keyboard and Accessibility | checklist below | waiting |
| AC35 | reading: `git show --stat 5d21e28` | the code commit changes `README.md` ("two or more of ⌃ ⌥ ⇧ ⌘ held alone (Hyper included)") and `docs/wiki/product/stories/04-dictation.md` (a new *How it works today* line and the tap decision) | pass |
| AC36 | `session::tests::esc_is_caught_bare_and_with_each_shortcuts_modifiers_but_never_as_a_shortcut` | `esc_keys` reverted → red, restored → green; the rows from before the diff are unchanged | pass |

Exhibits beyond AC11: `exhibits/settings-voice-one-modifier-error-dark.png` and `-light.png`, the recorder listening after ⌃ alone, with the AC4 error line.

### Manual checklist: AC34, on a real keyboard

Run a build of this branch (`pnpm tauri dev` uses the `Myna Dev` data folder). Voice typing on, Microphone and Accessibility allowed, a text field focused in another app (Notes).

1. Settings › Listen › Dictate: click the key, hold ⌃ ⌥ ⌘ ⇧, let go of all four. The row shows ⌃ ⌥ ⌘ ⇧. — `waiting`
2. Activation: Hold. In Notes, hold ⌃ ⌥ ⌘ ⇧: the pill shows Listening. Say a sentence, let go of any one of the four: the words are pasted. — `waiting`
3. Hold ⌃ ⌥ ⌘ ⇧, then press Esc while still holding: the dictation is dropped and nothing is pasted. — `waiting`
4. Activation: Tap. Hold ⌃ ⌥ ⌘ ⇧ and let go: the pill shows Listening. Speak, then hold and let go of the four again: the words are pasted. — `waiting`
5. Open the Dictate recorder in Settings (Press keys…), then hold ⌃ ⌥ ⌘ ⇧ over the Settings window: no pill shows and no dictation starts; letting go saves the key. — `waiting`
6. Hold ⌃ alone, then ⌃ ⌥ ⌘ (three of the four): no pill shows. — `waiting`
7. If you have a Hyper key from Karabiner or the like: press it alone in Hold mode and in Tap mode, and repeat steps 2 and 4. It behaves the same. Skip if you have none. — `waiting`
8. The menu bar's Dictate item shows no shortcut beside it. — `waiting`
