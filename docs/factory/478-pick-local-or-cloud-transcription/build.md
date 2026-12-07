## Round 9

A redesign, not a patch (Q40 (a)): Transcribe again now saves its choice as the meeting's pick through one setter that a click on the pill and a write-up saving a refused pick share. The fault matrix is AC82's regression test: 7 of 36 cells uploaded to the Endpoint on round 8's code, 0 now. Gate pass on the first run. Rust tests 556 -> 559 passed (11 ignored before and after), UI tests 433 -> 434.

### What changed

- `src-tauri/src/meeting_session.rs`, `save_pick`: the one setter of *Setting a pick*. Under the database lock its caller holds: the pick file, then `stt::keep` as one statement, then the file goes and memory forgets it; when the column refuses, memory holds the pick and the AC69 note goes out. `or_stop` makes a file that can't be replaced the error with nothing changed (Transcribe again, AC73); otherwise it is logged and the column and memory still take the pick (AC85).
- `src-tauri/src/meeting_session.rs`, `again`: `settled`, `stt::resolve`, `meeting::started`, the setter, then the write-up. The transaction, `held`, the put-back and the clear are gone; `drop_unsaved` is deleted. A refused column now goes on (Q41 (a)). `choose` and `write_up` pass through the setter.
- `src-tauri/src/meeting_session.rs`, `notes_payload`: the `meeting-notes` payload gains `unread_pick`, true when the error starts with `meeting::UNREAD_PICK` (AC84). `Mac::notes` sends it.
- `src-tauri/src/meeting.rs`: `keep_pick_file` writes `stt_pick.json.tmp`, syncs it and renames it over `stt_pick.json`, removing the temporary file on a failure. `started` is `pub(crate)` for `again`.
- `src/routes/pill/+page.svelte`: a failure with `unread_pick` shows Open (`openNotes`, `meeting_open`) and no Try again (AC84).
- Tests, `meeting_session.rs`. New: `transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails` (AC82, the 36-cell matrix, was the uncommitted `fm478_fault_matrix`; watched red with 7 cells first), `a_click_on_local_over_a_pick_file_that_cant_be_replaced_still_keeps_the_pick` (AC85), `the_notes_say_when_a_failure_is_a_pick_that_cant_be_read` (AC84, backend). Changed, the eight that pinned the clear:
  - `transcribe_locally_keeps_the_pick_and_transcribe_again_clears_it` → `…_and_transcribe_again_keeps_its_choice`: the pick is Local after Transcribe again, and a named Local model is stored as `{"kind":"local","model":"base"}` (AC55).
  - `transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_removed` → `…_cant_be_replaced`: the error of AC73; the column and memory are as they were; afterwards the pick is Local and Try again and a launch upload nothing more.
  - `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick`: `again` returns `Ok` and its write-up shows the AC69 note (Q41 (a)); the pick stays in the file and memory; Try again still sends nothing.
  - `transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick`: as above, with the commit hook on the single statement.
  - `a_damaged_pick_file_does_not_block_transcribe_again`: the pick is Local after it, and the file is gone.
  - `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` → `…_cant_replace_…`: the error of AC73, and it now also asserts that the click on Local reached the column (AC85).
  - `transcribe_again_that_cant_remove_the_file_keeps_the_column_pick_when_the_database_refuses_a_second_write` → `transcribe_again_that_cant_replace_the_file_writes_nothing_to_the_database`: the error of AC73, and memory is as it was.
  - `a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` → `a_try_again_racing_transcribe_again_uses_transcribe_agains_choice`: calls the setter under the lock and expects Local and no new upload (AC81).
  No assertion on uploads to the Endpoint was weakened. Two assertions I first added on the meeting's `stt` record were dropped: that record keeps the earlier Endpoint write-up's provider after a Local write-up, so the upload count is the check.
- `tests/meeting.spec.ts`: "a failure because the pick can't be read offers Open, not Try again (AC84)".
- `docs/wiki/product/stories/05-meeting-capture.md`: Transcribe again saves its choice (line 25), what it does when the file or the database fails (line 29), the pill's Open (line 30), two decisions (Q39 added to the unread-pick one; a new one for Q40). `README.md` and `03-models.md` say nothing about the clear, so they are unchanged.
- `questions.md`: Q41 has its `**Taken for the build:**` line.

### Defaults taken

- Q41: Transcribe again while the database refuses the pick: (a) Transcribe again goes on, as a click on the pill does, and the page shows the note of AC69.

### Oath

1. **Architecture:** Entry points: the commands `meeting_stt_choose` (`MeetingSession::choose`), Transcribe again (`MeetingSession::again`), Try again (`retry`) and the launch (`resume`), both of which reach `write_up(id, With::Own, …)`. The pick lives in three places: `meeting.stt_pick` (column), `meetings/<id>/stt_pick.json` (file) and `MeetingSession::unsaved` (memory). Before: `choose` and `write_up` wrote the column then the file; `again` cleared the column in a transaction, removed the file and memory, and put them back after a refused commit. Now all three callers call `save_pick` under the `db` lock: `keep_pick_file` (tmp, `sync_all`, `rename`), `stt::keep(db, id, Some(pick))`, then `remove_file` and `unsaved.remove`, or on a refusal `unsaved.insert` and the note. `write_up` reads the pick as before: memory, then the file, then the column. `Mac::notes` emits `meeting-notes` with `unread_pick`; the pill page reads it.
2. **Why this approach:** The owner chose Q40 (a). Q40 (b) (keep the clear, make Try again ask or use Local) adds a state and still needs three stores to agree on "none". For the setter's signature, the design asked for one function that returns step 1's result; a plain return can't stop `again` before step 2, so the function takes `or_stop: bool`. Splitting it into a file step and a column step would give two functions, against AC83.
3. **Assumptions:** That `rename` over an immutable (`uchg`) file or over a folder fails on macOS without touching the target (enrich checked it; the AC73 and matrix "locked" and "dir" cells confirm it in the tests). That SQLite's commit hook turns an autocommit statement into an error, so a refused commit is the same case as a refused write (the matrix's refuse-commit cells: `again` returns `Ok`, memory and file keep the pick). That the meeting's folder exists when a pick is saved: if not, step 1 fails as `fs::write` did before. If `sync_all` were a no-op on some filesystem, a power cut could still leave a short `stt_pick.json`, which reads as damaged and fails safely (AC71).
4. **Races & failure:** All three callers hold the `db` lock across the setter, so two setters never share `stt_pick.json.tmp`, and a Try again's `write_up` reads the pick before or after the whole change (AC81's test). Crash after step 1: the file names the new pick and outranks the column. Crash after step 2 before step 3: file and column agree. A leftover `.tmp` is never read and is overwritten next time; Delete and AC72 remove it with the folder. A click whose file and column both fail keeps the pick in memory only, so a relaunch loses it (L3, accepted by trial 8). An older build reads neither the file nor the column; nothing it reads changed. `meeting-notes` only gains a field.
5. **Proof:** `cargo test --lib transcribe_again_on_local_then_try_again` on round 8's code: failed, "7 of 36 cells uploaded" (6 with no fault, plus file-only/damaged/refuse-commit). Now: passes. `cargo test --lib`: 559 passed, 0 failed, 11 ignored. `pnpm exec playwright test tests/meeting.spec.ts -g AC84`: failed at "Try again toHaveCount(0)" before the pill change, passes after. AC83 by reading: `grep -n "stt::keep\|keep_pick_file\|pick_file(" src-tauri/src` shows, outside the test modules, one call of `stt::keep` (meeting_session.rs:297), one of `keep_pick_file` (:293) and one `remove_file` of the pick file (:299), all in `save_pick`; nothing outside tests calls `stt::keep(.., None)`. `pnpm gate`: every check passes (below).
6. **Blast radius:** Every click on the pill, Transcribe again (page and list), Try again and launch resume, through `save_pick` and the pick file. The `meeting-notes` listeners: the pill (now reads `unread_pick`) and the main window (`src/routes/main/+page.svelte`, ignores it). `meeting::started` is now visible in the crate; only `again` and a test use it from outside. Intended side effect: after any Transcribe again, a later Try again or launch uses that choice, never the default.
7. **Not tested:** Not run in the real app, and the pill's Open was not screenshotted. A real power cut between write and rename is not simulated. A real disk-full at `COMMIT` is simulated only with the commit hook. The fault matrix runs Local choices only; a Transcribe again on an Endpoint goes through the same setter and is covered by the existing Endpoint tests, not by the matrix.

### Gate

- app builds: pass (38 s)
- Rust tests: pass (47 s), 559 passed, 11 ignored (before: 556 passed, 11 ignored)
- clippy: pass (19 s), 10 lib and 13 test warnings, the same counts as round 8, none in a changed file
- frontend types: pass (4 s), 0 errors, 0 warnings
- unit tests: pass (31 s), 66 (before: 66)
- extension tests: pass (0 s), 30 (before: 30)
- UI tests: pass (89 s), 434 passed (before: 433)

<details><summary>Last lines of each check</summary>

```
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.27 (src-tauri)
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 33.34s
       Built application at: src-tauri/target/debug/myna
app builds: pass (38s)

whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok
test meeting_session::tests::transcribe_again_on_local_then_try_again_sends_nothing_to_the_endpoint_whatever_fails ... ok

test result: ok. 559 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 8.28s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (47s)

   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.86s
clippy: pass (19s)

    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.86s
clippy: pass (19s)
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import ta
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from factory/dashboard/vite.config.ts
1796653019774 START "."
1796653019775 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (4s)

✔ without the meeting's length only the minutes sent show (AC45) (0.078833ms)
✔ a record from before #463 has no minutes text (0.048667ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1331.996333ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (402.765792ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (791.652084ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1138.945917ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (856.09275ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (551.56375ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1463.073041ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (975.088542ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (466.84625ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30651.254708
unit tests: pass (31s)

✔ the constants are the fixture's (1.741042ms)
✔ every message matches the fixture (0.444084ms)
✔ what the add-on doesn't understand is ignored (0.129291ms)
✔ frames match the fixture (0.189708ms)
✔ the bundled file is valid (1.009416ms)
✔ a good remote file is taken, and a numeric version is allowed (0.150709ms)
✔ anything off is refused (0.322125ms)
✔ a selector the page can't compile is refused when the caller can check (0.559958ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.359209ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.208458ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.183125ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 215.044958
extension tests: pass (0s)

[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 7:48:42 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregist
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  426 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (285ms)
  ✓  427 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  428 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (305ms)
  ✓  418 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  429 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  430 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (297ms)
  ✓  431 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (270ms)
  ✓  432 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (403ms)
  ✓  433 tests/pill.spec.ts:226:1 › a new dictation clears the question (305ms)
  ✓  434 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (471ms)

  434 passed (1.5m)
UI tests: pass (89s)

```

</details>

### Left running

None.

## Round 8

Fixes trial 7's blocking charges C81 and C82, one defect, as the owner confirmed (Q37 (a)). Nothing else is touched. Gate pass on the first run. Rust tests 554 -> 556 passed (11 ignored before and after), UI tests 433 -> 433.

### What changed

- `src-tauri/src/meeting_session.rs` (C81, C82, AC79): `again` reads the held pick with `self.unsaved(&db, id).ok().flatten()` before the transaction. When `tx.commit()` returns `Err`, it puts that pick back in `unsaved` and in the pick file (`keep_pick_file`, logging a failure to write it), then returns the error. The comment above it now covers a refusal at commit and why a damaged file must not block Transcribe again.
- `src-tauri/src/meeting_session.rs` tests: `transcribe_again_the_database_refuses_at_commit_keeps_an_unsaved_local_pick`, next to the AC79 test (phase two's case: `sqlite3_commit_hook` returning 1 turns every commit into a rollback; after `again` fails, the file and memory keep the pick; the hook is removed; `retry` makes 0 uploads, no Endpoint, picked `Some(Local)`). `a_damaged_pick_file_does_not_block_transcribe_again` (the pick only in a file holding `not json`; `again` returns `Ok`, the file goes, the column stays empty).
- `docs/wiki/product/stories/05-meeting-capture.md`, `03-models.md`, `README.md`: unchanged. The page already says that while the database refuses the pick, Transcribe again fails and the pick stays in the meeting and the file; that is now true for a refusal at commit too.

### Defaults taken

None.

### Oath

1. **Architecture:** Only `MeetingSession::again` (the Transcribe again command, `meeting_session.rs:347`) changed. Before: under the database lock, `tx = db.unchecked_transaction()`, `stt::keep(&tx, id, None)?`, `self.drop_unsaved(id)?` (removes `stt_pick.json` and the `unsaved` entry), `tx.commit()?`. A commit error lost the file and memory pick. Now: under the same lock it first takes `held = self.unsaved(&db, id).ok().flatten()` (memory first, then the file through the same connection), then the same three steps; on a commit `Err` it writes `held` back to the file with `meetings.keep_pick_file` and back into `unsaved`, then returns the error. State lives in the `meeting.stt_pick` column, the pick file and `unsaved`, as before.
2. **Why this approach:** The phase-two fix the ruling prescribes. Rejected: `?` on `unsaved` (a damaged pick file would make Transcribe again fail, and it is the way out that file's error names; the new test fails with `?`, checked); moving `drop_unsaved` after the commit (trial 6's C79 needs the commit only after the file is gone, so the column keeps its pick when the file can't go).
3. **Assumptions:** That a failed `commit` rolls the clear back, so the column is as before (rusqlite drops the transaction, rolling back; SQLite rolls back a commit the hook refuses). If not, the column would be cleared while the file holds the pick, and the file still outranks the column, so Try again uses the pick. That `keep_pick_file` can be rewritten at the same path after `remove_file`; if it fails, the pick stays in memory and the failure is logged, as in `save_pick`. That no other code writes on this connection while `again` holds its lock.
4. **Races & failure:** Everything runs under `self.db`'s lock, as before, so AC81 holds (its test passes). A crash after the file is removed and before the put-back leaves the column as it was (the commit never landed); a pick that only lived in memory and the file is then lost, the same window round 7 had, now only on a crash. An `unsaved` read that fails (damaged file) gives no `held`, so a refused commit after it leaves no file, which is the state Transcribe again was asked to reach anyway. Older builds: nothing stored changed shape.
5. **Proof:** `cargo test --lib -- transcribe_again_the_database_refuses a_damaged_pick_file` before the fix: the commit-hook test failed at "the pick stands, in the file and in memory"; the damaged-file and AC79 tests passed. After: 3 passed. Mutation: `.ok().flatten()` replaced with `?` makes `a_damaged_pick_file_does_not_block_transcribe_again` fail; reverted. `pnpm gate`: every check passes, counts under Gate.
6. **Blast radius:** Every Transcribe again (`again`), from the page and from the list. AC73, AC79, AC80, AC81 and the C78-C80 tests pass unchanged. No other caller of `unsaved`, `drop_unsaved` or `keep_pick_file` changed.
7. **Not tested:** Not run in the real app. A real disk-full or I/O error at `COMMIT` is simulated only with the commit hook. A failed `keep_pick_file` during the put-back is not tested (logged only, as in `save_pick`).

### Gate

- app builds: pass (17 s)
- Rust tests: pass (43 s), 556 passed, 11 ignored (before: 554 passed, 11 ignored)
- clippy: pass (18 s), 10 lib and 13 test warnings, the same counts as round 7, none in a changed file
- frontend types: pass (5 s), 0 errors, 0 warnings
- unit tests: pass (31 s), 66 (before: 66)
- extension tests: pass (0 s), 30 (before: 30)
- UI tests: pass (83 s), 433 passed (before: 433)

<details><summary>Last lines of each check</summary>

```
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.27 (src-tauri)
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.44s
       Built application at: src-tauri/target/debug/myna
app builds: pass (17s)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 556 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.39s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (43s)
warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.14s
clippy: pass (18s)
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from factory/dashboard/vite.config.ts
1796650619745 START "<path>
1796650619747 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
✔ without the meeting's length only the minutes sent show (AC45) (0.071292ms)
✔ a record from before #463 has no minutes text (0.041833ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (785.419208ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (404.658666ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (747.600791ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1090.642667ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (863.905875ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (612.054375ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1515.801542ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (959.90125ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (445.955083ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30215.432417
unit tests: pass (31s)
✔ the constants are the fixture's (0.9435ms)
✔ every message matches the fixture (0.205875ms)
✔ what the add-on doesn't understand is ignored (0.059042ms)
✔ frames match the fixture (0.093208ms)
✔ the bundled file is valid (1.868709ms)
✔ a good remote file is taken, and a numeric version is allowed (0.197291ms)
✔ anything off is refused (0.339667ms)
✔ a selector the page can't compile is refused when the caller can check (0.4005ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.163583ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.10825ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.231917ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 208.065042
extension tests: pass (0s)
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 7:08:35 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  425 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (284ms)
  ✓  426 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  427 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (289ms)
  ✓  421 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  428 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  429 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (288ms)
  ✓  430 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (263ms)
  ✓  431 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (369ms)
  ✓  432 tests/pill.spec.ts:226:1 › a new dictation clears the question (266ms)
  ✓  433 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (446ms)

  433 passed (1.4m)
UI tests: pass (83s)
```

</details>

### Left running

None.

## Round 7

Fixes trial 6's blocking charges C78 and C79 and the guilty quality charge C80, as the judge ruled (Q36 (a)). Nothing else is touched. Gate pass on the second run; the first failed on `a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, the flake round 6 noted. Rust tests 551 -> 554 passed (11 ignored before and after), UI tests 433 -> 433.

### What changed

- `src-tauri/src/meeting_session.rs` (C79, C80, AC80): `again` clears the column pick inside `db.unchecked_transaction()`, removes the pick file, and commits only after that. When the file can't go, the transaction is dropped without a commit, so the column keeps its pick exactly as stored. The `picked`/`keep(had)` put-back and its `eprintln` are gone. C66's order stays: column first, then file. The comment above it says so.
- `src-tauri/src/meeting_session.rs` tests: AC80's setup moves into `local_pick_over_a_locked_foreign_file`, which the AC80 test and two new ones share. `transcribe_again_that_cant_remove_the_file_keeps_the_column_pick_when_the_database_refuses_a_second_write` (C79: a trigger refuses any write that sets a pick; after `again` fails the pick is `Some(Local)`, and Try again sends nothing). `transcribe_again_that_cant_remove_the_file_keeps_a_pick_this_build_cant_read` (C80: `{"kind":"future"}` is the raw column value after the failed `again`). `a_pick_file_that_cant_be_opened_fails_the_write_up_as_an_unread_pick` (C78: a folder at `pick_file(id)`; the failure starts with `UNREAD_PICK`, contains "Couldn't open the file: ", 0 uploads).
- `docs/wiki/product/stories/05-meeting-capture.md`, `03-models.md`, `README.md`: unchanged. The page already says the pick stays when Transcribe again fails, which is now exactly true.

### Defaults taken

None.

### Oath

1. **Architecture:** Only `MeetingSession::again` (the Transcribe again command) changed. Before: under the database lock it read `had = stt::picked`, ran `stt::keep(&db, id, None)`, and when `drop_unsaved` failed wrote `had` back with a second `keep`, logging a failure of that write. Now: under the same lock it opens `tx = db.unchecked_transaction()`, runs `stt::keep(&tx, id, None)?`, then `self.drop_unsaved(id)?` (removes `meetings/<id>/stt_pick.json` and the in-memory `unsaved` entry), then `tx.commit()`. An `Err` from either step drops `tx`, which rolls the clear back. Then the lock is released and `write_up(id, With::Ready(t), false)` runs as before. State lives in the `meeting.stt_pick` column, the pick file and `unsaved`.
2. **Why this approach:** The judge's fix as written, the pattern of `stt::use_local`/`use_endpoint` and `transcript.rs:65`. Rejected: keeping the put-back and testing it, which still loses a value `picked` can't parse (C80) and adds a write that can fail.
3. **Assumptions:** That rusqlite's `Transaction` rolls back on drop (its default `DropBehavior::Rollback`); if it didn't, a failed removal would leave the column cleared, which the C79 and C80 tests would catch. That no other code writes on this connection while `again` holds the lock, so the transaction holds only `again`'s write. That `drop_unsaved` touches no database, so it can run inside the transaction.
4. **Races & failure:** Everything runs under `self.db`'s lock, as before, so AC81 holds (its test passes). A crash after the file is removed and before the commit leaves the column pick and no file: the meeting keeps its pick, the same outcome as a failed `again`. A failed commit after the file was removed returns the error with the column pick kept and the file and memory gone, so Try again still uses the column pick. Older builds: nothing stored changed shape; a pick a newer build wrote is now left exactly as it was.
5. **Proof:** `cargo test --lib -- meeting_session::tests::transcribe_again_that_cant meeting_session::tests::a_pick_file_that_cant_be_opened` before the fix: the C79 test failed with `(None, 2, Some("Cloud"))` against `(Some(Local { model: None }), 1, None)`, the C80 test with `None` against `Some("{\"kind\":\"future\"}")`; the C78 and AC80 tests passed. After: `cargo test --lib -- meeting`, 183 passed. C78 mutation: the arm at meeting.rs:1023 replaced with `Err(_) => return Ok(None)` gives 182 passed, 1 failed, the new C78 test; reverted. `pnpm gate`: every check passes, counts under Gate.
6. **Blast radius:** Every Transcribe again (`again`), from the page and from the list. AC73 and AC79 tests (file locked, database refusing the clear) pass unchanged. No other caller of `stt::keep` or `drop_unsaved` changed.
7. **Not tested:** Not run in the real app. A commit that fails after the file was removed is not tested. `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed in the first gate run ("one clock refreshes, not two") and passed 20 of 20 runs alone and in the second gate run; this job doesn't touch it, and I didn't look into it.

### Gate

- app builds: pass (16 s)
- Rust tests: pass (38 s), 554 passed, 11 ignored (before: 551 passed, 11 ignored). First run: fail (40 s), 553 passed, 1 failed, the clock flake above.
- clippy: pass (19 s), 10 lib and 13 test warnings, the same counts as round 6, none in a changed file
- frontend types: pass (5 s), 0 errors, 0 warnings
- unit tests: pass (31 s), 66
- extension tests: pass (0 s), 30
- UI tests: pass (85 s), 433 passed (before: 433)

<details><summary>Last lines of each check</summary>

```
$ scripts/gate.sh
  Wrote site to "build"
  ✔ done
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.27 (src-tauri)
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.59s
       Built application at: src-tauri/target/debug/myna
app builds: pass (16s)

gate: Rust tests: cargo test --manifest-path src-tauri/Cargo.toml
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 554 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.28s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (38s)

gate: clippy: cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.08s
clippy: pass (19s)

gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from factory/dashboard/vite.config.ts
1796646413544 START "<worktree>"
1796646413545 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)

gate: unit tests: pnpm test:unit
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.072083ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.081167ms)
✔ a record from before #463 has no minutes text (0.04525ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1436.986583ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (404.380541ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (806.032666ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1181.332292ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (888.090709ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (568.192125ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1555.897125ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1057.5095ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (526.171375ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30653.854208
unit tests: pass (31s)

gate: extension tests: pnpm test:extension
✔ only Teams' and Meet's own https pages are call pages (0.149583ms)
✔ the constants are the fixture's (1.017625ms)
✔ every message matches the fixture (0.223209ms)
✔ what the add-on doesn't understand is ignored (0.064375ms)
✔ frames match the fixture (0.100333ms)
✔ the bundled file is valid (0.964209ms)
✔ a good remote file is taken, and a numeric version is allowed (0.154ms)
✔ anything off is refused (0.317375ms)
✔ a selector the page can't compile is refused when the caller can check (0.046375ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.448375ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.091083ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (4.026709ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 223.11375
extension tests: pass (0s)

gate: UI tests: pnpm test:ui
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 5:58:31 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  425 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (280ms)
  ✓  426 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (343ms)
  ✓  427 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (289ms)
  ✓  421 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  428 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  429 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (291ms)
  ✓  430 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (257ms)
  ✓  431 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (381ms)
  ✓  432 tests/pill.spec.ts:226:1 › a new dictation clears the question (273ms)
  ✓  433 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (463ms)

  433 passed (1.4m)
UI tests: pass (85s)

```

</details>

### Left running

None.

## Round 6

Fixes trial 5's blocking charges C69 (Q34 (b), AC76 changed), C70 (AC80) and C71 (AC81), and the guilty quality charges C72, C73/C77 and C76. C74 and C75 were acquitted and C64 stays with #495; none of them is touched. Gate pass on the first run: Rust tests 548 -> 551 passed (11 ignored before and after), UI tests 432 -> 433.

### What changed

- `src-tauri/src/meeting.rs` (C69, AC76): `Meetings::stop` returns the meeting's id and start, as `running()` does. `keep_pick_file(id, pick, started)` takes the start from the caller and reads nothing from the database, so the file is written even when the meeting can't be read.
- `src-tauri/src/meeting_session.rs` (C69, AC76): `Pending` holds the stopped meeting's start, and `choose` passes it to `save_pick`. The in-memory `unsaved` map keeps the start beside each pick, and `file_pick` returns the start the file names, so every later `save_pick` writes the same start again.
- `src-tauri/src/meeting.rs`, `src-tauri/src/meeting_session.rs` (C71, C72, AC81): `file_pick(&self, db: &Connection, id)` and `unsaved(&self, db, id)` take the caller's connection. `write_up` reads the meeting's own pick inside its locked branch again, under the lock `again` holds while it clears the pick. The `Option<Result<Option<Pick>>>` match is gone.
- `src-tauri/src/meeting_session.rs` (C70, AC80): `again` keeps the C66 order (column first). It reads the column pick before clearing it, and when `drop_unsaved` then fails it writes that pick back under the same lock before it returns the error. AC73 and AC79 still hold.
- `src-tauri/src/meeting.rs` (C76): an unreadable pick file fails with the AC71 sentence, then "The file is damaged." for a parse error (serde's text goes to the log) or "Couldn't open the file: <cause>." for an I/O error. The `UNREAD_PICK` prefix stays.
- `src/lib/Meeting.svelte` (C73, C77): when the Transcribe again dialog was opened through `redoFirst`, its close handler gives focus to the page's Transcribe again button, after Escape, Cancel by keyboard or Cancel by mouse.
- Rust tests: `a_pick_the_database_refuses_is_kept_beside_the_recording_even_when_the_meeting_cant_be_read` (AC76, C69), `transcribe_again_that_cant_remove_another_meetings_pick_file_keeps_the_column_pick` (AC80, C70, the charge's experiment), `a_try_again_racing_transcribe_again_never_writes_the_cleared_pick_back` (AC81, C71: the test holds the database lock, starts the write-up, waits 100 ms and clears the pick as `again` does, then lets go). The AC71 test expects "The file is damaged.". `Meetings::stop`'s test expects the start.
- UI tests: `tests/meetings.spec.ts` gains the focus check for C73/C77 (Escape, Cancel by keyboard, Cancel by mouse); the unread-pick fixture text changes with C76.
- `docs/wiki/product/stories/05-meeting-capture.md`: the pick file takes its start from the recording (Q34), a failed Transcribe again keeps the pick, the plain-words reason, and focus after the list's dialog. `03-models.md` and `README.md` are unchanged: nothing they describe changed.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `keep_pick_file(db, id, pick)` ran `started(db, id)?` before writing, so a failed read meant no file (C69). `write_up` called `unsaved(id)` before locking, and `file_pick` locked `self.db` itself for `started` (C71, C72). `again` ran `keep(None)?` then `drop_unsaved(id)?`, so a remove failure left the column cleared (C70). Now `Meetings::stop` returns `(id, started)`. `MeetingSession::stop` passes the start to `ask`, which keeps it in `Pending`. `choose` calls `save_pick(db, id, pick, p.started)`. `save_pick` stores `(pick, started)` in `unsaved` and calls `keep_pick_file(id, pick, started)`. In `write_up`, every path but `With::Ready` locks the database first. `With::Own` then calls `unsaved(&db, id)`: memory, else `file_pick(&db, id)`, which returns the pick and its start only when the file's start equals the row's. An `Err` there fails the write-up after the lock is released, through `Meetings::fail`, as before. `again` reads `had = stt::picked`, runs `keep(None)?`, and when `drop_unsaved` fails, runs `keep(had)` before returning the error. In the frontend, `Meeting.svelte` sets `fromList` when `redoFirst` opens the dialog, and `redoClosed` (the dialog's `close` handler) focuses `redoBtn`, the failed page's Transcribe again.
2. **Why this approach:** C69 follows Q34 (b). The start comes from `Active.started`, the value `Meetings::start` inserted into the row, so it equals the database's. Rejected: reading `running()` before `stop`, which can race another stop. C70: of the judge's two fixes I took the column restore, because it also covers a file that can't be read and can't be removed, where "is it this meeting's?" has no answer. C71/C72 is the judge's fix as written. C76: the AC71 sentence stays whole and the cause follows it, so the page and the list still show AC71's words. Rejected: putting the cause after a colon inside the sentence, which breaks AC71's text. C73: a flag set only by `redoFirst`, so the page's own button keeps the browser's normal focus return.
3. **Assumptions:** That `Active.started` is the value in the row: both come from the one `now` in `Meetings::start`. If they differed, a meeting's own pick file would be ignored and the default used. That a database which accepted `keep(None)` a moment ago also accepts `keep(had)` under the same lock; if not, the error is logged and the column stays cleared (the C70 state, now needing a third failure). That the `close` event fires after the browser's own focus return, so the handler's `focus()` wins; the Playwright check shows it does in WebKit.
4. **Races & failure:** The pick is read, saved and resolved under one database lock, and `again` clears column, file and memory under that lock, so a Try again sees either the pick before Transcribe again or none (AC81). `file_pick` no longer takes the lock, so a caller holding it can't deadlock. A crash between `keep(None)` and the restore in `again` leaves the column cleared and the file there; a launch then uses the file if it is this meeting's, as in round 5. The pick in memory carries its start, so a second write-up rewrites the file with the same start. Older builds don't read `stt_pick.json`; no column, key or field changed.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib meeting_session` before the fix: 4 failed at their assertions (C69 "the pick file is written"; C70 `(1, None)` for `(b, picked)` after `again`; C71 `picked == Some(Endpoint { provider: 1, model: "whisper" })`; AC71 the old "Reason: EOF while parsing…" text). After: `cargo test … --lib meeting`, 180 passed. `pnpm exec playwright test tests/meetings.spec.ts -g "gives focus"`: failed on Escape ("inactive") before the Svelte change, passes after; the whole file 51 passed. `pnpm gate`: every check passes, counts under Gate.
6. **Blast radius:** Every stop (`Meetings::stop`'s new return; its other callers are tests that ignore it). Every pick the database refuses, every `With::Own` write-up (Try again, a launch, the countdown, `give_way`), every Transcribe again. The unread-pick text on the list, the page and the pill. The Transcribe again dialog's close on a failed meeting's page.
7. **Not tested:** Not run in the real app; focus was checked in Playwright WebKit, not the Tauri webview or VoiceOver. The I/O branch of the C76 text ("Couldn't open the file: …") has no test; the parse branch has. A failed restore in `again` (the database refuses `keep(had)` right after accepting `keep(None)`) is not tested. `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed once in my first red run and passed in every run after, including the gate; it is not a test this job touches, and I didn't look into it.

### Gate

- app builds: pass (34 s)
- Rust tests: pass (38 s), 551 passed, 11 ignored (before: 548 passed, 11 ignored)
- clippy: pass (16 s), 10 lib and 13 test warnings, the same counts as round 5, none in a changed file
- frontend types: pass (5 s), 0 errors, 0 warnings
- unit tests: pass (31 s), 66
- extension tests: pass (0 s), 30
- UI tests: pass (84 s), 433 passed (before: 432)

<details><summary>Last lines of each check</summary>

```
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.27 (./src-tauri)
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 30.10s
       Built application at: ./src-tauri/target/debug/myna
app builds: pass (34s)
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 551 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 5.29s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (38s)

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.11s
clippy: pass (16s)
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from ./factory/dashboard/vite.config.ts
1796643588136 START "./"
1796643588137 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.089417ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.087ms)
✔ a record from before #463 has no minutes text (0.045125ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1409.97775ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (391.1965ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (957.46625ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1350.922125ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (942.4965ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (726.154791ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1766.329625ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1324.822625ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (633.303833ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 31241.23375
unit tests: pass (31s)
✔ only Teams' and Meet's own https pages are call pages (0.318917ms)
✔ the constants are the fixture's (0.738791ms)
✔ every message matches the fixture (0.190583ms)
✔ what the add-on doesn't understand is ignored (0.057208ms)
✔ frames match the fixture (0.085209ms)
✔ the bundled file is valid (1.203792ms)
✔ a good remote file is taken, and a numeric version is allowed (0.176083ms)
✔ anything off is refused (0.336833ms)
✔ a selector the page can't compile is refused when the caller can check (0.052583ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.434292ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.099ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.493292ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 215.442125
extension tests: pass (0s)
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 5:11:29 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  425 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (268ms)
  ✓  426 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  427 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (305ms)
  ✓  412 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  428 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  429 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (288ms)
  ✓  430 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (293ms)
  ✓  431 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (372ms)
  ✓  432 tests/pill.spec.ts:226:1 › a new dictation clears the question (273ms)
  ✓  433 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (457ms)

  433 passed (1.4m)
UI tests: pass (84s)
gate passed
the pass is recorded for tree 805681b
```

</details>

### Left running

None.

## Round 5

Fixes trial 4's blocking charges C66 and C67 (AC79), C51, C58, C48 (Q29, AC76) and C68 (Q31, AC72 and AC78), the Q30 row button (C53, C54, AC77), and the guilty quality charges C50, C52/C56, C59, C60, C61, C63 and C65. C64 is left to #495 (Q32). Gate pass on the first run: Rust tests 542 -> 548 passed (11 ignored before and after), UI tests 430 -> 432.

### What changed

- `src-tauri/src/meeting_session.rs` (C66, C67, AC79): `again` clears the column first, then the pick file and memory. When the database refuses the clear, Transcribe again fails with the reason and the unsaved pick stays, in the file and in memory. A file that can't be removed after that still fails Transcribe again (AC73), and the pick it holds stays the meeting's.
- `src-tauri/src/meeting.rs`, `src-tauri/src/meeting_session.rs` (C48, C61, AC76): the pick file is now a `PickFile`, the pick with `started` beside it (`#[serde(default)]`, so a file without it still loads). `Meetings::keep_pick_file` writes it with the meeting's start read from the database. `Meetings::file_pick` reads it, and ignores a file whose `started` isn't the meeting's. The session's `unsaved` takes memory, else `file_pick`. `older` is private, and kept only for `endpoint.json` and the play file. `write_up` reads `started` once, with `ended`, and the drift check (`drifted`) is inline.
- `src-tauri/src/meeting.rs`, `src-tauri/src/meeting_session.rs` (C51, C58, C59, C60): `UNREAD_PICK` is now the stable marker "Myna couldn't read your pick for this meeting", matched with `starts_with`, as `INCOMPLETE` is. An unreadable file fails with the marker, then ". Use Transcribe again to choose how to write it up. Reason: <cause>". A database error reading the meeting fails with "Couldn't read the meeting: <cause>", so the meeting offers Try again. Both go through `write_up`'s one tail (notes, `recent`, `audio` and `compact`), and `transcribe` records its failure through `Meetings::fail`, so the failed-row SQL is written once.
- `src-tauri/src/meeting.rs` (C68, AC72, AC78): `start` fails with "Couldn't start the recording: an older meeting's file is in the way" when a leftover `mic.*` or `them.*` can't be removed. `audio` makes the play file again when the one there is older than the meeting.
- `src/lib/Meetings.svelte`, `src/routes/main/+page.svelte`, `src/lib/Meeting.svelte` (C53, C54, AC77): a failed row whose pick can't be read shows Transcribe again. A click opens the meeting's page with the Transcribe again dialog open (`openMeeting(id, true, true)`, the page's `redoFirst` prop).
- `src/lib/meetings.ts` (C65): `unread_pick` is required.
- `src/routes/pill/+page.svelte` (C52, C56): `.acts.call` centres its items, so the badge and both buttons sit on one centre line.
- Rust tests: `transcribe_again_the_database_refuses_keeps_an_unsaved_local_pick` (AC79), `a_local_pick_saved_after_the_clock_stepped_back_is_still_used` (AC76), `a_database_error_reading_the_meeting_fails_with_its_reason_not_as_an_unreadable_pick` (C51), `playback_ignores_a_play_file_older_than_the_meeting` (AC78), `a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why` (AC72), `a_failure_that_starts_with_the_unread_pick_marker_is_an_unread_pick_whatever_follows` (C58). The AC71 test expects the reason in the failure. The AC72 pick-file test no longer backdates the file: it relies on the file naming the old meeting's start. The AC74 test has a `shortcut:` comment naming C49 and #495 where it puts `mic.wav` back (C63).
- UI tests: `tests/meetings.spec.ts` gains AC77 and C50 (the getter's fake says a note just after it answers with none, so a getter called before the listeners loses it). `tests/calls.spec.ts`: the badge's centre is within 1 px of both buttons'.
- `docs/wiki/product/stories/05-meeting-capture.md`: the pick file naming its meeting, the play file and leftover tracks, the row's Transcribe again, the database-error failure, Transcribe again keeping a refused pick, and the decisions of Q29, Q31 and Q32. `README.md` and `03-models.md` are unchanged: README doesn't go down to the failed row's buttons.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `MeetingSession::unsaved(db, id)` ran its own `SELECT started` and compared it with the pick file's mtime (`meeting::older`, public), and turned any error, a database one included, into a failure that `write_up` replaced with the fixed sentence `UNREAD_PICK`, written through `Meetings::fail` on a second exit that skipped `idle`, `audio` and `compact`. `again` removed the pick file and memory before `stt::keep(None)`. `list` set `unread_pick` on an exact match. Now `Meetings::file_pick(id)` reads `stt_pick.json` as a `PickFile { pick (flattened), started: Option<i64> }` and returns the pick only when `started` equals the row's `started`. An unreadable file is an `Err` that starts with `UNREAD_PICK` and carries the cause; a database error is `Err("Couldn't read the meeting: …")`. `Meetings::keep_pick_file(db, id, pick)` writes the file with the row's `started` from the connection `save_pick` already holds. In `write_up`, `With::Own` calls `unsaved(id)` before it locks the database (the file check locks it itself). An `Err` from there skips transcribing and goes to `Meetings::fail(id, &e)`, then the same tail as every write-up. `Meetings::transcribe` records its own failure with `self.fail`. `again` runs `stt::keep(None)?` before `drop_unsaved(id)?`. `Meetings::start` notes when a leftover named `mic.*` or `them.*` couldn't be removed, and `open` then returns the new error, so the row and folder are cleaned up by the existing error path. `Meetings::audio` reads `state, started` in one query and rebuilds a play file older than `started`. In the frontend, the main window holds `redoing` (a meeting id), set by `openMeeting(id, show, redo)` when `show`, and `Meeting.svelte` runs `openRedo()` once when it mounts with `redoFirst`.
2. **Why this approach:** AC79: of the two fixes the judge named, I write the column first, because it needs no restore step. If the column clears and the file then can't go, the file still holds the pick the meeting had, so a failed Transcribe again leaves the meeting's effective pick as it was. Rejected: restoring memory and file after a failed `keep(None)`, which is more code and has its own failure. AC76 follows Q29 (a). A file with no `started` (only rounds 1 to 4 of this branch wrote that, never shipped) counts as no meeting's. Rejected: treating it as this meeting's, which could use an older meeting's pick. C51: a database error fails the write-up before it starts, with its own words, instead of going through `Transcriber::Unavailable` as on `4f09c5c`. That way nothing is transcribed while the meeting can't be read, the reason is kept, and Try again is offered. C58: the marker is the first clause of the AC71 sentence, so the page still shows the whole sentence, and the reason follows it. Rejected: a new `failure_kind` column (the architecture prosecutor's "deeper" fix), since a prefix is enough and adds no storage. C52: one line, `align-items: center` on the call row. It also levels the stt-ask buttons, a 28 px default beside a 24 px one, which were 2 px apart. Centring only the badge's wrapper fixed it against one button but not the other. AC77: the dialog opens from a prop on mount, so no new event or command.
3. **Assumptions:** That `started` in the `meeting` table never changes after `start`. Nothing writes it today. If something did, a meeting's own pick file would be ignored and the default used. That two meetings with the same id never start in the same millisecond. They can't: the id is only reused after Delete, and a write-up runs in between. That a play file is never written before its meeting started; with the clock stepped back, Play would only make the mix again, which is harmless. That only `mic.*` and `them.*` are tracks a new recording writes or Play mixes in. If a future track had another name, a leftover of it would be used. That a database refusing `UPDATE … stt_pick` also refuses `UPDATE … stt_pick = NULL`, as the test's trigger does.
4. **Races & failure:** `write_up` reads the pick file before it takes the database lock, and `file_pick` takes the lock once, for `started`. A pick saved between those reads is in memory, which comes first, so nothing is lost. `keep_pick_file` runs under the lock `save_pick` already holds and doesn't take it again. A crash between `keep(None)` and the file removal in `again` leaves the column cleared and the file there: a launch then uses the file's pick, the meeting's pick before Transcribe again. That's the same as a failed Transcribe again. A failed `Meetings::fail` (the database is down) sends its own error as the failure and leaves the row in its earlier state. Try again or a launch then reads it again. Older builds don't read `stt_pick.json`. A row failed with the new text shows the text and Try again there, which uses that build's setting. The change adds no column, key or field an older build reads.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting` before the fix: 7 failed at their assertions (AC79 `again` returned `Ok` with the pick gone; AC76 the file had no `started`; C51 failed with the fixed sentence; AC71 had no reason; AC78 returned the old play bytes; AC72 said "Couldn't create the recording"; C58 `unread_pick` false). After: 177 passed. `pnpm exec playwright test tests/meetings.spec.ts tests/calls.spec.ts tests/pill.spec.ts tests/meeting.spec.ts`: 123 passed. Before the frontend change, the AC77 test timed out waiting for the row's Transcribe again, and the badge test was 4 px off against Local (2 px against Whisper with only the badge centred). C50: with `meeting_stt_unsaved` called before the listeners in `main/+page.svelte`, the new test fails and the old AC75 test passes; reverted. `pnpm gate`: every check passes, the counts are under Gate.
6. **Blast radius:** Every `With::Own` write-up (Try again, launch) reads the pick file through `Meetings`. Every pick the database refuses writes `started` into the file. Every write-up's failure now goes through `Meetings::fail` (same SQL as before). `audio` runs one query instead of two and can rebuild a stale play file. `start` can now fail where it used to fail with another message. `Row.unread_pick` matches more rows (any starting with the marker). `Meetings.svelte` has a new required prop `onredo`, with one caller. The pill's call row is centred for the call offer and the call-ended countdown too; their buttons are the same height, so they don't move.
7. **Not tested:** Not run in the real app. The row button and the dialog were checked with `fakeTauri` only. A real clock step was simulated by backdating the file's mtime. The badge alignment was measured in Playwright's WebKit, not the Tauri webview. A leftover `them.wav` that can't be removed is covered by the same name check as `mic.wav`, which is the one tested. A file without `started` isn't tested: one comparison. `chflags` needs APFS or HFS+.

### Gate

- app builds: pass (24 s)
- Rust tests: pass (51 s), 548 passed, 11 ignored (before: 542 passed, 11 ignored)
- clippy: pass (17 s), 10 lib and 13 test warnings, the same counts as round 4, none on a changed line
- frontend types: pass (5 s), 0 errors, 0 warnings
- unit tests: pass (31 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (97 s), 432 passed (before: 430)

<details><summary>Last lines of each check</summary>

```
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.15s
app builds: pass (24s)
test result: ok. 548 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 7.83s
...
   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (51s)
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.15s
clippy: pass (17s)
1796638806683 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30867.185209
unit tests: pass (31s)
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 232.57975
extension tests: pass (1s)
  ✓  431 tests/pill.spec.ts:226:1 › a new dictation clears the question (285ms)
  ✓  432 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (461ms)

  432 passed (1.6m)
UI tests: pass (97s)
```

</details>

### Left running

None.

## Round 4

Fixes the blocking charges C37, C42, C43 and C44 of trial 3, with C40, C41 and C46, the owner's rulings Q26 (a) and Q27 (a) (AC71 to AC75), and the guilty quality charges C35, C39 and C45. This also closes the cause of #494 for new meetings: a new meeting never takes an older meeting's kept Endpoint answers. Gate pass on the second run, Rust tests 536 -> 542 passed (11 ignored before and after), UI tests 428 -> 430.

### What changed

- `src-tauri/src/meeting.rs` (C42, AC72, #494): `Meetings::start` empties a folder that is already there before it records, one entry at a time, and logs what it can't remove. The new `older(path, started)` tells whether a file was last written before the meeting started. The write-up ignores an `endpoint.json` older than the meeting.
- `src-tauri/src/meeting_session.rs` (C42, AC72): `unsaved` ignores a `stt_pick.json` older than the meeting. It now takes the database connection the write-up already holds, to read `started`.
- `src-tauri/src/meeting_session.rs` (C43, C40, AC73): `drop_unsaved` returns any `remove_file` error other than `NotFound`. `again` calls it before it clears the column, so a file it can't remove fails Transcribe again with "Couldn't clear this meeting's pick: <reason>", and nothing changes or is sent. `save_pick`'s success path logs that error: there, the file holds the same pick the database now has.
- `src-tauri/src/meeting.rs`, `src-tauri/src/meeting_session.rs` (C44, AC74): `Meetings::delete` returns the ids it deleted. `MeetingSession::delete` drops exactly those from `unsaved`, for Delete and Clear all, and no longer reads `unfinished()` after the folders are removed.
- `src-tauri/src/meeting_session.rs`, `src-tauri/src/lib.rs`, `src/routes/main/+page.svelte` (C37, C46, AC75): `save_pick` also keeps the note in a `notes` map. The write-up drops it before it says "done" or "failed". The new command `meeting_stt_unsaved` returns the map. The main window calls it once its listeners are in place, and takes a note only for a meeting whose write-up it hasn't seen end.
- `src-tauri/src/meeting.rs`, `src-tauri/src/meeting_session.rs`, `src/lib/meetings.ts`, `src/lib/Meeting.svelte`, `src/lib/Meetings.svelte` (C36, AC71): a pick file that can't be read fails the write-up before it starts, through the new `Meetings::fail`, with `meeting::UNREAD_PICK`, the words Q26 (a) chose. The raw error goes to stderr. `Row` gets `unread_pick`, set from that failure as `incomplete` is set from its prefix, so the page tells the case apart from a field and doesn't read the text. The page shows the words and Transcribe again (opening the Transcribe again dialog) where Try again was. The Meetings list leaves out Try again for that row.
- `src/routes/pill/+page.svelte`, `design/check-contrast.mjs` (C39): the "Stays on this Mac" badge has no fill and keeps `--hud-fg`. The contrast check checks it with no fill over a white and a black desktop.
- `src-tauri/src/meeting_session.rs` tests: AC72 (`a_pick_file_a_failed_delete_left_is_not_used_by_the_next_meeting_with_its_id`, which locks the file with `chflags uchg` and reuses the id through the real `delete`, `start` and `stop`), AC73 (`transcribe_again_fails_and_sends_nothing_while_the_pick_file_cant_be_removed`), AC74 with C41 (`delete_and_clear_all_forget_the_unsaved_pick_of_exactly_the_meetings_they_deleted`, replacing `transcribe_again_and_delete_drop_an_unsaved_pick`), AC75 (`a_launch_write_ups_unsaved_note_is_there_for_the_page_until_the_write_up_ends`), AC71 (`a_pick_file_that_cant_be_read_fails_the_write_up_with_words_that_point_to_transcribe_again`, which takes over the tail of the AC68 test). C45: the AC70 test's slow `end` sends on a channel when it starts, and the stop waits for that.
- `src-tauri/src/meeting.rs` tests: `a_new_meeting_empties_the_folder_a_deleted_meeting_with_its_id_left`, `kept_endpoint_answers_older_than_the_meeting_are_not_used` (AC72, #494).
- `tests/meetings.spec.ts`: AC75 (`a note a launch said before the main window listened shows on the meeting's page when it opens`), AC71 (`a meeting whose pick can't be read says to use Transcribe again, and offers it where Try again was`), and C35: the countdown test pauses the clock with `pauseAt`, then moves it with `runFor`. `tests/calls.spec.ts` (C39): the on-Mac badge has a transparent background.
- `docs/wiki/product/stories/05-meeting-capture.md`: the unreadable pick and Transcribe again (Q26), the reused folder (Q27, #494), Transcribe again failing on a file it can't remove, Delete dropping exactly what it deleted, and the note for a window that opens later. `README.md` and `03-models.md` are unchanged: what they describe didn't change.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `Meetings::start` reused an existing `meetings/<id>/` with `create_dir_all`, keeping its files. `MeetingSession::unsaved(id)` read `stt_pick.json` with no check of whose it was, and `Meetings::write_up` read `endpoint.json` the same way. `drop_unsaved` swallowed a failed `remove_file`, and `again` called it after clearing `stt_pick`. `MeetingSession::delete` pruned `unsaved` against `unfinished()`, read after `Meetings::delete` had removed the folders. The launch note went only as the `meeting-stt-unsaved` event. An unreadable pick file became `Transcriber::Unavailable`, so the failure read "Transcription incomplete (0 of n): Couldn't read the meeting's pick: <serde error>". Now `start` removes every entry of an existing folder before it opens the tracks. `unsaved(db, id)` and the `endpoint.json` read both skip a file whose mtime is before the meeting's `started` (`meeting::older`). `drop_unsaved` returns `Result`, and `again` runs it before `stt::keep(None)`. `Meetings::delete` returns `Vec<i64>`, and the session's `retain` drops exactly those. `MeetingSession::notes` (`Mutex<HashMap<i64, String>>`) holds each running write-up's note: `save_pick` puts it there, and `write_up` removes it right after `Meetings::transcribe` returns, before `notes(id, "done" | "failed")`. The command `meeting_stt_unsaved` returns the map. `main/+page.svelte` calls it after `Promise.all(un)`, so its listeners are registered first. With an unreadable file, `write_up` releases the database lock, calls `Meetings::fail(id, UNREAD_PICK)`, says "failed" with those words and `recent`, and returns without transcribing or compacting. `meeting::list` sets `Row.unread_pick` when `state` is "failed" and `failure` equals `UNREAD_PICK`.
2. **Why this approach:** Q27 (a) is the owner's choice. I empty entry by entry instead of using `remove_dir_all` on the folder, so one locked file doesn't keep the rest. For "older than the meeting" I used the file's mtime against `meeting.started`. Rejected: writing `started` into the file (Q27 (c), not chosen), and a new column. For AC73 I clear the file before the column, so a failed Transcribe again leaves the meeting exactly as it was. The other order would clear the column and then fail with the file still outranking it. For AC71 I followed `incomplete`, a field the backend derives from its own failure text. Rejected: a new column, since the failure text the backend writes is enough and nothing new is stored. Rejected: having the page compare the text, which is what the brief rules out. For AC75 I used a getter, the judge's first suggestion, not a replayed event: a replay needs to know when the window is listening. For C39 I dropped the fill, the first fix the charge offered, so no new token.
3. **Assumptions:** That a file's mtime is set when Myna writes it and the system clock doesn't go back past a meeting's start. If the clock goes back, a meeting's own pick file could look older and be ignored: the write-up then uses `stt::picked` or the default. With a Local pick and the default on Endpoint, that would send the audio. I don't know how likely a clock step back of minutes is between a stop and a write-up. That nothing but Myna writes into `meetings/<id>/`. That `chflags uchg` stands in for any file that can't be removed. A folder Myna can't write into at all still fails `start`, as before this job. That the main window's `progress` map has seen "done" or "failed" for a write-up that ended before the getter answered. If both the event and the answer cross, a stale note could show until the next `meeting-notes` for that meeting. The window takes no note for a meeting it has seen end.
4. **Races & failure:** `notes` is taken alone or inside the database lock (in `save_pick`), never the other way round. `delete` now has no gap: the ids come from the same `SELECT` that the transaction deletes. A recording that starts during Delete and gets a deleted id loses that id's in-memory pick. Its folder is emptied at `start`, or its files are ignored as older. If the app quits after `start` has emptied part of a folder, the rest is ignored by mtime, and the old meeting's row is already gone. If `drop_unsaved` fails in `again`, the memory entry is kept and the column untouched, so Try again on a failed meeting still uses the meeting's own pick, the one the failed Transcribe again didn't replace. An older build: `Meetings::start` there keeps a reused folder's files, as it always did. It doesn't read `stt_pick.json`, and it doesn't know `unread_pick`. A meeting failed with `UNREAD_PICK` shows the words and Try again there, which still sends nothing, since that build uses its setting. No schema, setting key or stored format changed. `meeting_stt_unsaved` and `Row.unread_pick` are additive.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml` reports 542 passed, 11 ignored (536 before). Before the fix, with only stubs for `unread_pick` and `unsaved_notes` so the tests compiled, the 7 new Rust tests failed at their assertions: AC72 sent to the Endpoint, AC73's `again` returned `Ok`, AC74 sent to the Endpoint (Delete variant), AC75 had no note, AC71 had the old words, and both `meeting.rs` tests found the old files. `pnpm exec playwright test tests/meetings.spec.ts` reports 48 passed. Before the frontend change, the AC71 and AC75 tests failed. C35: with `left(...) + 2` in Meetings.svelte and Meeting.svelte, the countdown test fails ("Received: … · 12 s"); reverted. C39: the badge test failed on `rgba(255, 255, 255, 0.14)` before the CSS change. `node design/check-contrast.mjs` reports "all contrast checks pass". `pnpm exec playwright test tests/calls.spec.ts tests/pill.spec.ts tests/meeting-stt.spec.ts` reports 52 passed. C45: with a 300 ms sleep added at the start of the spawned closure, the AC70 test passed 3 of 3; the trial showed the old test red 3 of 3 with 80 ms. `node --test tests/commands.node-test.mjs` reports 16 pass, so the fake `meeting_stt_unsaved` matches the real command. Clippy: 10 lib and 13 test warnings, the same as round 3. `pnpm check`: 0 errors, 0 warnings.
6. **Blast radius:** `Meetings::start` runs for every meeting. With a new id the folder isn't there and nothing changes. `Meetings::write_up` reads `started` once more for `endpoint.json`. Transcribe locally and Try again on an incomplete meeting keep their kept answers, which are newer than the meeting. `Meetings::delete` has one caller (`MeetingSession::delete`), plus the `meeting.rs` test, which ignores the ids. `again` can now fail on a file it can't remove. Every `With::Own` write-up does a `SELECT started`. `Row` has a new field, in the list and the page. The main window makes one more call when it loads. The pill's neutral badge loses its fill.
7. **Not tested:** Not run in the real app, so the launch note was checked only with `fakeTauri` and the Rust getter, not against Tauri's real event timing. The clock-going-back case is reasoned only. A folder that can't be read at all (`chmod 000`) at `start` isn't tested: it fails `create_dir_all` or `Rec::create`, as before. `chflags` from a test on a file system that doesn't support it (not APFS or HFS+) would fail the test. The UI screenshots aren't committed as exhibits; `test-results/meeting-stt-unreadable.png` and `test-results/pill-stt-badge-onmac.png` are made by the tests. Every fix has a test that failed first, except C45: its red-first is the trial's own experiment, and I showed only that the new form passes with the delay.

### Gate

- app builds: pass (33 s)
- Rust tests: pass (35 s), 542 passed, 11 ignored (before: 536 passed, 11 ignored)
- clippy: pass (16 s), 10 lib and 13 test warnings, the same counts as round 3, none on a changed line
- frontend types: pass (4 s)
- unit tests: pass (31 s), 66
- extension tests: pass (0 s), 30
- UI tests: pass (85 s), 430 passed (before: 428)

The first run failed at Rust tests: `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` saw 4 menu refreshes instead of 3, at a load average of about 8. That is the 40 ms timing test round 3 described, which this round doesn't touch. The second run passed.

<details><summary>Last lines of each check</summary>

```
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
   |
62 | impl Voice {
   | ---------- method in this implementation
...
72 |     pub fn is_clean(&self, key: &str) -> bool {
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.22s
app builds: pass (33s)
whisper_vad_segments_from_probs: VAD segment 0: start = 9.99, end = 11.61 (duration: 1.62)
whisper_vad_segments_from_probs: VAD segment 1: start = 11.78, end = 14.14 (duration: 2.36)
whisper_vad_segments_from_probs: VAD segment 2: start = 14.85, end = 19.07 (duration: 4.22)
test vad::tests::speech_placed_at_ten_seconds_is_found_there_in_samples ... ok
test meeting::tests::an_endpoint_gets_only_the_padded_speech_of_a_noisy_track ... ok

test result: ok. 542 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 5.15s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-88de7def97d7efcf)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (35s)
warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:426:9
    |
426 |         assert_eq!(files(&vault.join("Clients Acme")), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs
    = note: `#[warn(clippy::cloned_ref_to_slice_refs)]` on by default

warning: unnecessary use of `clone` to create a slice from a reference
   --> src/markdown.rs:436:9
    |
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.50s
clippy: pass (16s)
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

1796625846864 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (4s)
✔ each number is rounded to whole minutes and the second is never in hours (AC44) (0.054125ms)
✔ without the meeting's length only the minutes sent show (AC45) (0.072458ms)
✔ a record from before #463 has no minutes text (0.043ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1453.447625ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (450.134ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (849.945042ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1187.711375ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (1041.179958ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (690.475042ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1649.200917ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1083.299584ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (510.111708ms)
ℹ tests 66
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 30364.470292
unit tests: pass (31s)
✔ only Teams' and Meet's own https pages are call pages (0.123542ms)
✔ the constants are the fixture's (1.076833ms)
✔ every message matches the fixture (0.208167ms)
✔ what the add-on doesn't understand is ignored (0.058084ms)
✔ frames match the fixture (0.089875ms)
✔ the bundled file is valid (0.950333ms)
✔ a good remote file is taken, and a numeric version is allowed (0.151917ms)
✔ anything off is refused (0.318584ms)
✔ a selector the page can't compile is refused when the caller can check (0.290333ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.171709ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.105459ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.105417ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 207.346542
extension tests: pass (0s)
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 12:15:45 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  422 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (269ms)
  ✓  423 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (327ms)
  ✓  424 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (303ms)
  ✓  417 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  425 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  426 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (286ms)
  ✓  427 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (263ms)
  ✓  428 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (365ms)
  ✓  429 tests/pill.spec.ts:226:1 › a new dictation clears the question (274ms)
  ✓  430 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (457ms)

  430 passed (1.4m)
UI tests: pass (85s)
```

</details>

### Left running

None.

## Round 3

Fixes the blocking charges C18, C19 and C22 of trial 2 (with C20 and C21), the owner's rulings Q24 (b) and Q25 (a) (AC67 to AC70), and the guilty quality charges C25 to C33. Gate pass on the second run, Rust tests 532 -> 536 passed (11 ignored before and after), UI tests 427 -> 428.

### What changed

- `src-tauri/src/meeting_session.rs` (C18, C19, AC67, AC68): a pick the database refuses goes into the session's new `unsaved` map and into `stt_pick.json` beside the meeting's recording (`save_pick`). A write-up for the meeting's own pick (Try again, a launch, the countdown's end) reads `unsaved` first (memory, then the file), saves it again, and uses it; once the database takes it, the map entry and the file go (`drop_unsaved`). A file that is there but can't be read fails the write-up with the reason (P5). Transcribe again and Delete drop the unsaved pick too.
- `src-tauri/src/meeting_session.rs` (AC69, C30, C31): the page's note is now "Your pick (<Local or the provider's name>) couldn’t be saved: <reason>. Myna still uses it for this meeting.", sent at each write-up the database still refuses.
- `src-tauri/src/meeting_session.rs` (AC70, C20 to C22): one helper, `end`, takes `pending` and tells the pill under the lock; `ask`, `take` and `give_way` all call it (P6).
- `src-tauri/src/meeting.rs`: `Meetings::pick_file`, the path of `stt_pick.json`.
- `src-tauri/src/meeting_session.rs` tests: AC67 (Try again while the database refuses, then once it works), AC68 (a new session on the same data finishes the meeting from the file; an unreadable file fails it), Transcribe again and Delete drop an unsaved pick, AC70 (a slow "question over" on one thread and a stop on another), and the AC64 test checks the new note for Local and for the provider.
- `src/routes/main/+page.svelte` (AC69): the note goes when the meeting's `meeting-notes` says done or failed; the `shortcut:` comment is gone.
- `src/lib/Meetings.svelte`, `src/lib/Meeting.svelte` (C27 to C29): the seconds sit in an `aria-hidden` span inside the live region, on the list and the page. The pill is unchanged, as ruled.
- `src/lib/meetings.ts`, `src/lib/Meetings.svelte`, `src/lib/Meeting.svelte`, `src/routes/pill/+page.svelte` (C33): one `left(at, now)` helper for the countdown; the page now ticks every second, as the list does.
- `src/routes/pill/+page.svelte`, `design/check-contrast.mjs` (C25, C26): the neutral "Stays on this Mac" badge uses `--hud-fg` on `--hud-fill` (4.6:1 over a white desktop, 11:1 over black). The contrast check now checks both badges over a white and a black desktop.
- `src-tauri/src/lib.rs`, `src/lib/MeetingStt.svelte`, `tests/meeting-stt.spec.ts` (C32): `meeting_stt_endpoint_get` is now `meeting_stt_offered`, after `stt::offered`.
- `tests/meetings.spec.ts` (AC69, C27), `tests/calls.spec.ts` (C25: the badge test runs for both badges).
- `docs/wiki/product/stories/05-meeting-capture.md`: the unsaved pick kept beside the recording, the note while the write-up runs, and the decisions of Q24 and Q25. `03-models.md` and `README.md` are unchanged: nothing they describe changed.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `choose` saved the pick with `stt::keep` and, on failure, only emitted `meeting-stt-unsaved`. `retry`, `resume` and the countdown's end used `With::Own`, which read `stt::picked` and got no pick, so the default ran. Now `choose` calls `save_pick(db, id, pick)` under the database lock and then `write_up(id, With::Pick(pick))`. If `stt::keep` fails, `save_pick` stores the pick in `MeetingSession::unsaved` (a `Mutex<HashMap<i64, Pick>>`), writes it to `meetings/<id>/stt_pick.json` and emits `meeting-stt-unsaved` with the new words. In `write_up`'s thread, `With::Own` calls `unsaved(id)`: the map, then the file. If it finds a pick, it calls `save_pick` again and uses that pick; with none, it calls `stt::picked` as before. A successful save calls `drop_unsaved`, which removes the map entry and the file. `again` calls `drop_unsaved` after clearing the column, and `delete` prunes the map. In the main window, `unsaved[id]` is deleted when `meeting-notes` for that id is not "transcribing". `end(&mut Option<Pending>)` is the one place that takes the question and emits `ask(None)`; `give_way` calls it on a guard that lives to the end of its statement.
2. **Why this approach:** Q24 (b), the owner's choice: memory covers Try again, and the file covers a relaunch. I save in `choose` synchronously, as before, so the tests that read `stt_pick` right after a click hold, and the note is sent before "transcribing". Rejected: saving only on the write-up thread, since it would change when the pick lands. Rejected: a new table or column for unsaved picks, since the database is what refused. For C25, I reused `--hud-fg` instead of adding tokens, because it already reaches 4.6:1. For C27, `aria-hidden` on the number, the judge's first suggestion, keeps the existing locators. For C33, I picked a 1 s tick for the page, the list's rate, and didn't lift `now` into the route.
3. **Assumptions:** That the meeting's folder exists and is writable when the database refuses. If it isn't, only memory holds the pick, a relaunch loses it, and the default runs; Q24 (b) accepts that ("only a disk that refuses both writes loses it"), and stderr says so. That nothing but Myna writes `stt_pick.json`; a file that won't parse fails the write-up, and Transcribe again clears it. That a deleted meeting's id can come back (`INTEGER PRIMARY KEY` without AUTOINCREMENT): that is why Delete prunes the map, and the folder goes with the meeting. If removing the folder fails (`let _`), a stale file could reach a new meeting with the same id. I don't know how likely that is. That a 4.6:1 margin holds on real vibrancy: measured from the tokens, not on a Mac.
4. **Races & failure:** `save_pick` runs under the database lock and takes the `unsaved` lock inside it. `delete` takes them one after the other, never nested the other way, so there is no lock-order inversion. `end` emits under `pending`, so a stop's `ask(Some)` can't be followed by a stale `None` (AC70 test). Suppose the app quits after the file is written: the launch's `resume` reads it, saves it and deletes it (AC68 test). If the app quits between the save and the delete, the file and the column hold the same pick, which is harmless. An older build ignores `stt_pick.json`, doesn't read `stt_pick` and uses its setting, as before. Delete, in either build, removes the folder. No schema, key or stored value an older build reads has changed.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting_session:: stt::` reports 63 passed. Before the fix, 5 failed: AC67, AC68, AC70, the AC64 note, and the clock flake below. `pnpm exec playwright test tests/meetings.spec.ts tests/calls.spec.ts tests/meeting-stt.spec.ts tests/pill.spec.ts tests/meeting.spec.ts` reports 134 passed. `node design/check-contrast.mjs` reports "all contrast checks pass". `pnpm gate` reports "gate passed".
6. **Blast radius:** `write_up`'s `With::Own` path (`ask`'s earlier meeting and countdown, `give_way`, `retry`, `resume`) now reads the map and does a file read, which usually finds nothing. `again` and `delete` now drop unsaved picks. `Meetings::pick_file` is new and has no other callers. The renamed command has one caller (MeetingStt.svelte) and one test fake. `left` is used in three places. The pill's neutral badge text is brighter, and the caution badge is unchanged. The page's countdown ticks at 1 s instead of 250 ms.
7. **Not tested:** Not run in the real app, with VoiceOver, on a real full disk, or with real vibrancy over a light wallpaper. The case where both the database and the file write fail is covered by reading only: memory holds the pick for Try again, and a relaunch uses the default, as Q24 accepts. No test covers a file that can't be removed. The tests and code for AC67, AC68 and AC70 were written first and ran red (5 failing, one of them a pre-existing timing flake); the C25, C27 and C33 tests went in with the code. The first gate run failed on `a_stopped_meetings_clock_does_not_refresh_the_next_meeting`, a 40 ms timing test this round doesn't touch. It also failed once on the round 2 tree in this session, at a load average of about 10 from other jobs. It passed 20 of 20 alone and 5 of 5 with its module.

### Gate

- app builds: pass (18 s)
- Rust tests: pass (45 s), 536 passed, 11 ignored (before: 532 passed, 11 ignored)
- clippy: pass (21 s), 10 lib and 13 test warnings, the same counts as round 2, none on a changed line
- frontend types: pass (6 s)
- unit tests: pass (34 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (100 s), 428 passed (before: 427)

The first run failed at Rust tests: `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` saw 4 menu refreshes instead of 3. This is the load flake described in Oath 7. The second run passed.

<details><summary>Last lines of each check</summary>

```
== app builds
   |            ^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.38s
       Built application at: src-tauri/target/debug/myna
app builds: pass (18s)
== Rust tests

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (45s)
== clippy
436 |         assert_eq!(files(&vault), [name.clone()]);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#cloned_ref_to_slice_refs

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.08s
clippy: pass (21s)
== frontend types
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from factory/dashboard/vite.config.ts
1796622189216 START "."
1796622189218 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (6s)
== unit tests
ℹ suites 0
ℹ pass 66
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 33910.083125
unit tests: pass (34s)
== extension tests
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 207.999583
extension tests: pass (1s)
== UI tests
  ✓  424 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (295ms)
  ✓  425 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (265ms)
  ✓  426 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (371ms)
  ✓  427 tests/pill.spec.ts:226:1 › a new dictation clears the question (267ms)
  ✓  428 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (472ms)

  428 passed (1.7m)
UI tests: pass (100s)
```

</details>

### Left running

None.

## Round 2

Fixes the blocking charges C1 to C5 of trial 1, the owner's rulings Q20 to Q23 (AC62 to AC66), and the small guilty charges C7, C8, C11 to C14. Gate pass on the third run, Rust tests 528 -> 532 passed (11 ignored before and after), UI tests 423 -> 427.

### What changed

- `src-tauri/src/meeting_session.rs` (C1, C2, C3, AC64): `write_up` takes `With` (`Own`, `Pick`, `Ready`). `choose` passes the pick it holds, so the click decides the write-up whether or not `stt::keep` saved it. A failed save calls the new `World::pick_unsaved`, which emits `meeting-stt-unsaved` to the main window. `Own` (Try again, a launch, the countdown's end) fails the write-up with the reason when the pick can't be read (AC65).
- `src-tauri/src/meeting_session.rs` (AC63): `give_way` ends the pending question and writes the meeting up with the default. `Mac::ask` now emits `meeting-stt-ask` to every window, so the main window hears it too (AC62). `MeetingSession::offer` is renamed `ask` (C7).
- `src-tauri/src/meeting_session.rs` tests: AC24 (a stop with nothing recording, and one whose save fails, both with a saved Endpoint, C5), AC64 (a trigger aborts the `stt_pick` UPDATE; a Local click sends nothing; an Endpoint click still uses the Endpoint), AC65 (the `stt_pick` column renamed: Try again and a launch fail with the reason and send nothing), AC63.
- `src-tauri/src/stt.rs`: `picked` returns `Result<Option<Pick>, String>`. NULL, a value that doesn't parse and a missing meeting are no pick; a read error is an error (C3). The AC31 test checks `meeting_stt_endpoint` against the default each step leaves, not against a read of the same key (C4).
- `src-tauri/src/ai.rs`: `feature_set`'s Endpoint branch calls `save_endpoint`, so the stored form is written in one place (C8).
- `src-tauri/src/lib.rs`: a call offer calls `give_way` before the pill shows it (AC63). The command `meeting_stt_saved` is now `meeting_stt_endpoint_get` (C7).
- `src/routes/main/+page.svelte`, `src/lib/Meetings.svelte`, `src/lib/Meeting.svelte`: during the countdown the Meetings list shows the meeting's card and its page says "Waiting for your pick on the pill · N s", both counting down, with no progress (AC62). The page shows why a pick wasn't saved (AC64). It is kept in memory, marked as a `shortcut:`.
- `src/routes/pill/+page.svelte`: a call offer ranks above the question (AC63). The off-device badge uses the new tokens `--hud-caution-text` and `--hud-caution-soft` at weight 600 (C12).
- `design/tokens.css`, `extension/tokens.css`, `design/check-contrast.mjs`: the two HUD caution tokens, and a check that the badge reads at 4.5:1 over the HUD on a white desktop (4.77:1; 10.6:1 on black).
- `src/lib/MeetingStt.svelte`: the Endpoint row carries HostPill whenever an Endpoint is saved (C13), and Remove is `btn quiet sm` (C14). `src/lib/MeetingNotes.svelte`: "the choice of Local or Endpoint after each meeting" (C11).
- Tests: `tests/meetings.spec.ts` (AC62, AC64), `tests/calls.spec.ts` (AC63; the badge's weight and contrast over a white and a black desktop), `tests/meeting-stt.spec.ts` (C13, C14, screenshots `settings-meeting-stt-local-offdevice-{light,dark}.png`; the fake renamed).
- `CODE_STANDARDS.md`: R4 says a command name is snake_case with the domain first, and its last part need not be a verb (AC66). No command is renamed for R4.
- Docs: `docs/wiki/product/stories/05-meeting-capture.md` (the waiting text, a call offer during the question, a pick that can't be saved or read, and the decisions of Q20, Q21 and Q23) and `03-models.md` (the label on the Endpoint row). `README.md` is unchanged: its line on the choice still holds.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `choose` wrote the pick with `stt::keep`, logged a failure, and called `write_up(id, None, true)`. `write_up` then read `stt::picked` (`.ok().flatten()`) and fell back to the default. Now `choose` calls `write_up(id, With::Pick(pick), true)`, and the write-up thread resolves that pick with `stt::resolve` under the database lock (a Keychain read for an Endpoint). If `keep` fails, `World::pick_unsaved` emits `meeting-stt-unsaved` `{ id, error }`, which `main/+page.svelte` keeps in `unsaved[id]` and passes to `Meeting.svelte`. `retry`, `resume` and the countdown's end use `With::Own`: `stt::picked` returns `Err` on a read error, which becomes `Transcriber::Unavailable(reason)`. `retry_local` and `again` use `With::Ready`. In `watch_calls` (lib.rs), `Do::Offer` calls `MeetingSession::give_way`, which takes `pending`, emits `meeting-stt-ask` null and writes the meeting up with `With::Own`. `Mac::ask` uses `emit` (every window). The main window stores the payload in `asking`, refreshes the list when it isn't null, and `Meetings.svelte` and `Meeting.svelte` count down from `asking.at`.
2. **Why this approach:** I followed the judge's `next:` for C1 to C3: the pick is resolved on the write-up thread, because `meeting_stt_choose` is a sync command and would otherwise read the Keychain on the main thread. I chose `With` over a closure argument, and over resolving in `choose`, for that reason. Rejected for AC64: writing the warning to the meeting's `note` column. The write that just failed would probably fail too. Rejected for AC62: a new `meeting-notes` state such as "waiting". That would break AC18 ("no transcribing progress is sent") in spirit, and every `meeting-notes` listener would need to learn it. Rejected for C12: the dark theme's `--caution-*` tokens. They measure 3.75:1 over the HUD on a white desktop.
3. **Assumptions:** That `emit` to every window costs nothing extra for windows that don't listen. If it did, the cost is one small event per stop. That the main window stays loaded while hidden (it does today, `onFocusChanged`), so it hears `meeting-stt-ask`. A main window opened fresh during the countdown shows "Writing up your notes… 0%" until the pick, because nothing asks the backend for the pending question. That the HUD behind the badge is at its lightest as `--hud-bg` over white. Vibrancy and blur over a bright wallpaper weren't measured on a real Mac. That a call offer during the countdown always means a new call. `give_way` ends the question on any offer.
4. **Races & failure:** `give_way`, `take` (pick or countdown) and `ask` all take the question under the `pending` lock, so exactly one of them writes the meeting up. AC63's test checks that a later `choose` is refused. If `keep` fails, the write-up still uses the pick (AC64 test). A Try again or launch after that uses the default, which the page warns about. That warning is in memory only and is lost on relaunch (`shortcut:` comment). A read error of `stt_pick` fails the write-up and sends nothing (AC65 test); the meeting offers Try again. An older build is unaffected: no stored data changed in this round. The new tokens are CSS only.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting_session:: stt::` passes. With round 1's code put back (`With::Own` in `choose`, `.ok()` on the read in `picked`, `use_local` without its `feature_set`), six tests fail: the AC64, AC65 and AC31 tests among them. `pnpm exec playwright test tests/calls.spec.ts tests/meetings.spec.ts tests/meeting-stt.spec.ts` passes. `node design/check-contrast.mjs` gives "all contrast checks pass". `pnpm gate` gives `gate passed`, recorded for tree 180010d. Screenshots: `test-results/main-stt-waiting.png`, `meeting-stt-waiting.png`, `pill-stt-badge.png` and `settings-meeting-stt-local-offdevice-{light,dark}.png`.
6. **Blast radius:** `write_up`'s callers: `ask`, `give_way`, `choose`, `retry`, `retry_local`, `again` and `resume`. `stt::picked`'s callers: `write_up` and tests. Every call offer from the watcher now calls `give_way`, which does nothing when no question is pending. `meeting-stt-ask` now reaches the main window and the Settings window too; Settings doesn't listen. The command `meeting_stt_saved` was renamed `meeting_stt_endpoint_get`; its only caller, `MeetingStt.svelte`, and the test fake are updated. The new `--hud-caution-*` tokens are used only by the pill page. `extension/tokens.css` is a copy, as its test requires.
7. **Not tested:** Not test-first. The new tests and the code went in together, because the tests call new API (`give_way`, `pick_unsaved`). I showed that they bite by putting round 1's fallbacks back (6 failing). Not run in the real app: a full disk, a broken `stt_pick` column, a real call during the countdown, or the badge over a real light wallpaper with vibrancy. A main window opened fresh during the countdown doesn't show the waiting text (assumption 3). AC62's list card counts down on a 1 s tick, so it can lag the pill by up to a second. The pill's neutral "Stays on this Mac" badge (`--hud-2` on `--hud-fill`) wasn't changed; C12 charged only the caution badge.

### Gate

- app builds: pass (51 s)
- Rust tests: pass (72 s), 532 passed, 11 ignored (before: 528 passed, 11 ignored)
- clippy: pass (23 s), 10 lib and 13 test warnings, the same counts as round 1, none on a changed line
- frontend types: pass (7 s)
- unit tests: pass (34 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (139 s), 427 passed (before: 423)

The first run failed at extension tests: `extension/tokens.css` must be a copy of `design/tokens.css`, and it was copied. The second failed at UI tests: `tests/meeting.spec.ts` "the recording pill shows Recording, the timer…" read `1:10` for `1:05`, a timing test this round doesn't change. It passed 5 of 5 alone, and the third run passed.

<details><summary>Last lines of each check</summary>

```
app builds:
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 47.03s
       Built application at: src-tauri/target/debug/myna
app builds: pass (51s)
Rust tests:
test result: ok. 532 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 10.61s
Rust tests: pass (72s)
clippy:
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
clippy: pass (23s)
frontend types:
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (7s)
unit tests:
ℹ tests 66
ℹ pass 66
ℹ fail 0
unit tests: pass (34s)
extension tests:
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (1s)
UI tests:
  ✓  427 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (491ms)
  427 passed (2.3m)
UI tests: pass (139s)
gate passed
the pass is recorded for tree 180010d
```

</details>

### Left running

None.

## Round 1

Gate pass on the second run, Rust tests 506 -> 528 passed (11 ignored before and after), UI tests 413 -> 423.

### What changed

- `src-tauri/src/storage.rs`: one migration step, `ALTER TABLE meeting ADD COLUMN stt_pick TEXT;`, and the AC56 test. `migrations_only_add` is not edited.
- `src-tauri/src/ai.rs`: the key `meeting_stt_offer` (`OFFER`), `save_endpoint`, `stt_test(…, as_default)` that writes `OFFER` and writes `STT` only when `as_default`, and `remove` that deletes an `OFFER` pointing at the removed provider. `find` is now `pub(crate)`. AC57 test; the older `stt_test` tests pass `true`, today's behaviour.
- `src-tauri/src/stt.rs`: `offer` and `offered` (the saved Endpoint), `use_local` that copies `STT` to `OFFER` before deleting it, `use_endpoint`, `forget` (Remove), and `picked` and `keep` for `meeting.stt_pick`. Tests for AC27 to AC34, AC46, AC53, AC58.
- `src-tauri/src/meeting_session.rs`: the pending question (`Mutex<Option<Pending>>`), the countdown (a field, 10 s in the app), `offer` called by `stop`, `take`, `choose`, `World::ask` (`meeting-stt-ask` to the `pill` window), `write_up` that reads the meeting's pick first, and `again` that clears it. 15 tests for AC10, AC12 to AC20, AC22 to AC26, AC34, AC44 to AC55.
- `src-tauri/src/meeting.rs`: a `#[cfg(test)]` `without_backoff()` only, so the session tests can fail an Endpoint without 2 s waits. The design listed this file as unchanged; nothing outside tests changes.
- `src-tauri/src/lib.rs`: the commands `meeting_stt_saved`, `meeting_stt_endpoint`, `meeting_stt_remove`, `meeting_stt_choose`, the `as_default` argument of `meeting_stt_test`, all registered; the session gets its 10 s countdown.
- `src/lib/Pill.svelte`, `src/routes/pill/+page.svelte`, `src/lib/meetings.ts`: the `stt-ask` state, the two buttons with HostPill restyled for the HUD, the countdown from the backend's `at`, and the rules for when the question goes (AC42, AC43).
- `src/lib/MeetingStt.svelte`: Transcribe with is the default; the Endpoint row shows whenever a provider takes audio; a passing Test asks for the default only when the row says Endpoint; Remove. `src/lib/MeetingNotes.svelte`: Show the recording pill's description says the question still shows.
- Tests: `tests/calls.spec.ts` (5 new, AC1 to AC9, AC11, AC42, AC43); `tests/meeting-stt.spec.ts` (5 new for AC37, AC39, AC59 to AC61, AC40's screenshots). Changed by Q10 (a): "the Local model is the default…" (the Endpoint row now shows, so it checks there's no Remove instead of no Test), "an OpenRouter model is picked…" (`asDefault: true` in the calls), "back to Local model saves at once…" (now keeps the Endpoint and goes back with no Test, AC38), "Models: Transcribe with comes first…" (the Endpoint row beside the Local model row). `tests/meeting.spec.ts` "Models: the speech-to-text model…" now counts four rows. The pill page's listener count goes from 12 to 13 in `calls.spec.ts`, `pill.spec.ts` (twice) and `meeting.spec.ts` (ten times).
- Docs: `README.md` (a line under Planned, beside meeting notes), `docs/wiki/product/stories/05-meeting-capture.md` and `03-models.md`.

### Defaults taken

None.

### Oath

1. **Architecture:** Before, `MeetingSession::stop` called `write_up(id, None, true)`, which resolved `meeting_stt_endpoint` on its thread. Now `stop` calls `offer(id)`: it reads `stt::saved` and `stt::offer` under the database lock and releases it. With no usable Endpoint, or a default that is Not set, it calls `write_up` at once as before. Otherwise it stores `Pending { id, provider, model }` in `MeetingSession.pending` and emits `meeting-stt-ask` (`{ id, at, default, name, off }`) to the `pill` window while holding that lock. Then a thread sleeps for `countdown` and calls `take(id)`. A click on the pill invokes `meeting_stt_choose` → `choose(id, endpoint)` → `take(id)` → `stt::keep` writes `meeting.stt_pick` → `write_up`. `take` sends `null` to the pill. Whoever takes the pending question first starts the write-up; the other gets `None`. `write_up` with no transcriber now resolves `stt::picked(db, id)` through `stt::resolve`, so Try again (`retry`) and a launch (`resume`) use the pick. Storage: `setting.meeting_stt_endpoint` is the default, as before; `setting.meeting_stt_offer` is the saved Endpoint; `meeting.stt_pick` is the pick. Settings reads `meeting_stt_get` (unchanged) and `meeting_stt_saved` (new).
2. **Why this approach:** I followed design.md. Two alternatives came up. A timer in the page was rejected because a hidden or never-drawn pill would leave a meeting waiting (Must never 4). An `Option` returned from `stop` for the caller to handle was rejected because the seven stop paths would each need the same code (AC21). For the `{"kind":"local"}` form of AC46, `stt::keep` writes that literal. I didn't add `skip_serializing_if` to `Pick::Local`, because that would change what `meeting_stt_get` returns (AC36).
3. **Assumptions:** That emitting a Tauri event doesn't block, since `offer` and `take` emit while holding `pending`. If it blocked, the stop thread would wait on the webview, but no deadlock follows: `ask` takes neither lock. That the pill webview is loaded when the event comes. If it isn't, the countdown still runs out and the default writes the meeting up (AC14, AC15). That `ai::off_device(url)` is enough for HostPill on the pill. That a 720 px pill window fits a 160 px name; AC9's test runs at 720 px.
4. **Races & failure:** A pick and the countdown's end: both go through `take` under one lock, and only one gets the pending question (AC16 test, and five rounds with a 1 ms countdown). Two stops close together: `replace`/`take` of the earlier question happen under the same lock as the emit, so the earlier meeting is written up exactly once and the pill ends on the later question (AC20). A quit or crash during the countdown leaves the meeting `recorded` with no pick, and `resume` writes it up with the default and doesn't ask (AC25). If `stt::keep` fails in `choose`, the meeting is written up with the default and the error goes to stderr, so it never waits. An older build on this data sees `meeting_stt_endpoint` only while the default is Endpoint (AC31 runs the actions in four orders), ignores `meeting_stt_offer` and `meeting.stt_pick`, and its inserts into `meeting` still work (AC56). Builds up to 0.0.2-beta.7 refuse the newer `user_version`, as for every migration.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml -- stt:: meeting_session:: storage::` gives `ok`, 0 failed. `pnpm exec playwright test tests/calls.spec.ts tests/meeting-stt.spec.ts` gives all passed. `pnpm gate` gives `gate passed`, with the pass recorded for tree 9d927f2. Screenshots from the UI tests: `test-results/pill-stt-choice-local-dark.png`, `pill-stt-choice-endpoint-dark.png`, `settings-meeting-stt-saved-light.png` and `-dark.png`.
6. **Blast radius:** `MeetingSession::new` gains an argument (lib.rs and the test rigs). Every caller of `stop` (the notes switch, the call watcher, `call_stop`, quit, `toggle`) now gets the question when an Endpoint is saved. `write_up` callers: `retry` and `resume` now read the pick; `retry_local` and `again` pass a transcriber and don't read it. `again` clears `stt_pick`. `ai::remove` also deletes `meeting_stt_offer` when it points at the removed provider. `meeting_stt_test` needs `asDefault`; its only caller is `MeetingStt.svelte`. Meeting.svelte's Transcribe again still reads `meeting_stt_get`, unchanged.
7. **Not tested:** Tests were written alongside the code, not strictly red first. The first run had 4 failing, all test bugs (backoff waits, counting progress at 0 as a start). AC24's "save fails" half isn't tested: `Meetings::stop` can't be made to fail from the session tests, and the code path is the same `None` as before. AC19 and AC51's "key gone from the Keychain" are tested as "provider removed", the same `Unavailable` path. AC49's "keeps the chunks the Endpoint already did" relies on the existing `keep_done` path, which `meeting.rs` tests; the session test checks that the Endpoint is used and the default stays Local. The real pill window wasn't checked on Liquid Glass or with a real meeting. `a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (a 40 ms timing test that this job doesn't change) failed once in 17 loaded runs and passed in both gate runs.

### Gate

- app builds: pass (34 s)
- Rust tests: pass (37 s), 528 passed, 11 ignored (before: 506 passed, 11 ignored)
- clippy: pass (16 s), 10 lib and 13 test warnings, none in a changed file (the same files as on `main`: agent, download, folders, echo, markdown)
- frontend types: pass (5 s)
- unit tests: pass (34 s), 66
- extension tests: pass (1 s), 30
- UI tests: pass (99 s), 423 passed (before: 413)

The first gate run failed at UI tests: `tests/meeting.spec.ts` "Models: the speech-to-text model…" counted four rows where it expected three, because the Endpoint row now shows (AC59). The test was updated, and the second run passed.

<details><summary>Last lines of each check</summary>

```
=== app builds
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.85s
       Built application at: src-tauri/target/debug/myna
app builds: pass (34s)
=== Rust tests
test result: ok. 528 passed; 0 failed; 11 ignored; 0 measured; 0 filtered out; finished in 6.40s
   Doc-tests myna_lib
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (37s)
=== clippy
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.10s
clippy: pass (16s)
=== frontend types
COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
=== unit tests
ℹ tests 66
ℹ pass 66
ℹ fail 0
unit tests: pass (34s)
=== extension tests
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (1s)
=== UI tests
  ✓  422 tests/pill.spec.ts:226:1 › a new dictation clears the question (268ms)
  ✓  423 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (447ms)
  423 passed (1.6m)
UI tests: pass (99s)
gate passed
the pass is recorded for tree 9d927f2
```

</details>

### Left running

None.
