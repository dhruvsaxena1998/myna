---
proved: 35/36
failing: []
---

35/36 proved. No row fails. AC34 waits for the owner: it needs a real keyboard and Accessibility (checklist below).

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
