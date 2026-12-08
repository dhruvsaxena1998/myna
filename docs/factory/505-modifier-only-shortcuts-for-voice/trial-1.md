## Tier

High.

- Stored data: `src-tauri/src/voice.rs` changes what `valid()` accepts for the `voice_key`, `voice_key_clean`, `voice_key_2` and `voice_key_clean_2` settings, and `Voice` is saved.
- Concurrency: `src-tauri/src/fnkey.rs` changes the event tap thread and its channel, and `src-tauri/src/session.rs` (`esc_keys`) is in the dictation session lifecycle.
- Shared frontend state (medium): `src/lib/recorder.svelte.ts`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux (`.svelte` files change), standards (`CODE_STANDARDS.md` has rules R1 to R10). Security: neither *Agent sandbox* nor *Permissions & signing* matched.

## Testimony

### Author witness

The oath in `build.md`, *Round 1*, *Oath*.

### Fresh witness

1. **Architecture.** The fn tap (`fnkey.rs`, `watch` → `run`, FlagsChanged only) now sends `fnkey::Change::{Fn(bool), Held(u8)}`. `held()` turns the Control, Option, Command and Shift flags into a bitset and leaves out Caps Lock and fn. A `Held` message is sent only when the static `HELD: AtomicU8` changes. `Mac::watch_fn` routes `Held` to `lib.rs::on_mods` → `Shortcuts::dispatch_mods(held)` → `act` for each returned `Do`, release first. State lives in `shortcuts::State` under the `Shortcuts` mutex: `held: u8` and `down: Option<(u8, bool)>`. `voice::mods(key)` parses two or more distinct modifiers, in any order, into a set, and `voice::valid` accepts it. `swap` never registers a modifier-only key, `sync_voice` starts the tap for one, and `clash` compares keys through `same()`. `session.rs::esc_keys` registers `<set>+Escape`, and `menu_key` hides modifier-only keys. In the frontend, `recorder.svelte.ts` tracks `#most`, and a new `onkeyup` picks it once every modifier is up if it has two or more. One modifier alone gives an error when `mods: true`. `#pick` refuses a modifier set when `mods: false` (meeting notes). The key is stored as accelerator text in the same `setting` rows.
2. **Why this approach.** Global shortcuts need a non-modifier key. Reusing the fn tap keeps Accessibility as the only permission, while a listen-only tap would need Input Monitoring. Watching FlagsChanged only is the cheapest choice, and it is why another app's ⌃⌥⌘← starts dictation (accepted in Q2). Q14 cut the other options. Saving on the last key-up lets a set grow. Other designs weighed: don't know.
3. **Assumptions.** (a) Every modifier change reaches the tap. A lost release (tap timeout, Secure Event Input, sleep) leaves `down` set, so Hold mode keeps dictating until the next modifier change. (b) `HELD` starts at 0, which is harmless. (c) Myna's own synthetic Cmd+V (`dictation.rs:265`, `set_flags`) produces no FlagsChanged the tap sees. Don't know: if it does, a paste could fire or release a set that has ⌘. (d) A keyed voice shortcut on the same modifiers (Dictate `Ctrl+Alt`, cleanup `Ctrl+Alt+KeyC`): ⌃⌥C starts plain dictation first, then `Session::start` returns early, so cleanup is silently skipped. (e) WebKit reports modifier flags correctly on keyup. (f) Older builds reject `Ctrl+Alt` and fall back to `Alt+Space`, which could clash with another key in that build.
4. **Races & failure.** Tap messages run in order on one consumer thread. Keyed shortcuts come on the plugin's thread, and both meet in `Session::key`'s mutex. A press answered before a pause, an off or a key change still gets its release (AC25). A key change while the set is held fires nothing until the set changes. After Esc, the later release calls `stop(None)` with no recording, presumably a no-op (not verified). A crash leaves nothing behind. Recorder blur resets `#most`. An older build falls back and never rewrites the data.
5. **Proof.** `cargo test`: the new `voice`, `shortcuts` (including the exhaustive 65,536-sequence test), `fnkey`, `menu_key`, `esc_keys` and meeting refusal tests. `pnpm test:ui`: voice.spec AC1–AC7 and AC9, meeting.spec AC12. Also `pnpm check` and `pnpm gate`. Manual: `pnpm tauri dev`, record ⌃⌥, hold it in another app, and the pill shows and the words paste on release. Ran none.
6. **Blast radius.** Every fn user's tap now also sends `Held` on every modifier change and takes the `Shortcuts` lock. `voice::valid`, `clash` (voice and meeting saves), `swap` (both groups), `esc_keys` (takes `<set>+Escape` from other apps while recording), `menu_key`, and the shared Recorder (voice, meeting notes, onboarding). Meeting notes now refuses two modifiers with a message where nothing happened before.
7. **Not tested.** The real tap end to end (`Mac::watch_fn`, `on_mods`). Lost events leaving `down` stuck. Synthetic Cmd+V producing FlagsChanged. The keyed/modifier-set overlap (3d). Onboarding's recorder (reading only, Q17). Real WebKit keyup flags. The older-build fallback (only indirectly).

## Leads

1. Architecture: agree.
2. Why this approach: agree.
3. Assumptions:
   - L1: Myna's own synthetic Cmd+V (`dictation.rs`, `set_flags`) may reach the tap as a FlagsChanged and press or release a set that has ⌘. Raised by the fresh witness only.
   - L2: a modifier-only key and a keyed voice key on the same modifiers (Dictate `Ctrl+Alt`, cleanup `Ctrl+Alt+KeyC`). Pressing ⌃⌥C starts plain Dictate, and cleanup is silently skipped. Raised by the fresh witness only.
   - L3: a lost release (tap disabled by timeout, Secure Event Input, sleep) leaves a Hold dictation running. The author says the next change sends the release, and the fresh witness says it is stuck until then. Is `HELD` resynced when the tap is re-enabled?
   - L4: an older build's fallback to `Alt+Space` may clash with another key in that build.
4. Races & failure:
   - L5: after Esc cancels, the release calls `stop(None)` with no recording. Not verified to be a no-op.
5. Proof: agree. The author ran the tests and the fresh witness ran none.
6. Blast radius:
   - L6: every fn user's tap now takes the `Shortcuts` lock on every modifier change. And `esc_keys` takes `<set>+Escape` from other apps while recording.
7. Not tested (both witnesses):
   - L7: the real tap end to end (`Mac::watch_fn`, `on_mods`), real WKWebView keyup flags, Hyper from remapping software (AC34, by hand), and onboarding's recorder (AC8, by reading).
