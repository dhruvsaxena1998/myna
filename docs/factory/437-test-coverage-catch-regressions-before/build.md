Gate passed in round 4: 7 of 7 checks. Both charges of trial 3 are fixed, each with a test that failed first: C61 (setup no longer removes a global or system `.githooks` hooks path, it fails instead, Q19) and C60 (the deadline wrapper blocks INT, TERM and HUP across `fork`).

## Round 4

### What changed

- `scripts/install-hook.sh`: removes a `core.hooksPath` of `.githooks` at worktree and local scope only. A global or system value, `.githooks` included, stays set; the existing check then names its scope and value, exits 1 and writes no hook (C61, Q19 (a), AC20).
- `tests/worktree-setup.node-test.mjs`: the scope test gains a global `.githooks` case, and every case now checks that the value is still set after setup. The cleanup unset no longer throws, so it can't hide the real assertion (C61).
- `scripts/gate.sh`, `.claude/agents/factory-builder.md`: the deadline wrapper loads POSIX, blocks INT, TERM and HUP with `sigprocmask` before `fork` and unblocks them once `$p` is assigned; the child resets its handlers, then unblocks. Both copies are still byte-identical (C60).
- `tests/gate.node-test.mjs`: a new test widens the window between `fork` and `$p` being assigned to 1 s in a copy of the wrapper, sends INT at 0.4 s, and checks for exit 130 and that a child that ignores TERM is gone (C60).
- `AGENTS.md` *Worktrees*: setup removes a `.githooks` hooks path only from the repo's own config and fails on any other, a global or system `.githooks` included (C61).

### Oath

1. **Architecture.** Two parts change. (a) `scripts/install-hook.sh`, run by `scripts/worktree-setup.sh` and by the `prepare` script: the unset loop now runs over `--worktree --local` only. Everything after it is unchanged: `git config --show-scope --get-all core.hooksPath` lists what is left; any line means one message per scope and value on stderr, exit 1, no hook. A global or system `.githooks` now reaches that check instead of being unset. (b) The perl deadline wrapper (`deadline()` in `scripts/gate.sh`, the same one-liner in `factory-builder.md`): it sets its handlers, builds a `POSIX::SigSet` of INT, TERM, HUP, blocks it, forks, and in the parent unblocks right after `$p=fork` returns, so any of those signals that arrived during `fork` is delivered with `$p` set and `stop` kills the child's group and descendants. The child resets ALRM, INT, TERM, HUP to default, unblocks the set, `setpgrp`, `exec`.
2. **Why this approach.** For C61, dropping two words from the loop is the whole fix: the check after it already gives the scope-and-value message that Q19 asks for. I didn't add a special message for a global `.githooks`; the generic one names the scope and gives the unset command. For C60, the ruling's own fix. `use POSIX;` inside the code rather than `perl -MPOSIX`, so the code between the quotes is still the whole wrapper: the tests take it with `perl -e '([^']+)'`. The child unblocks after resetting its handlers, so a signal pending in it (none can be, since pending signals aren't inherited, but the order is safe either way) takes the default action rather than run the parent's `stop`.
3. **Assumptions.** Perl's `POSIX` module is present (it is core perl; macOS's `/usr/bin/perl` has it). If it weren't, `use POSIX` fails at compile time and every gate check fails at once, loudly. Perl's deferred signals: a signal unblocked by `sigprocmask` runs its handler at the next safe point, which is after `$p` is assigned; the widened-window test shows it. A developer whose global config has `core.hooksPath=.githooks` now gets a failed `pnpm install` and worktree setup until they remove it by hand: that is Q19 (a).
4. **Races and failure.** The wrapper's window between `fork` and `$p` is closed: INT, TERM or HUP in it waits until `$p` is set. ALRM isn't blocked, and doesn't need to be: `alarm $t` is set after `fork`. A signal before the block (before `fork`) still exits with its code and nothing started. `install-hook.sh` now writes git config only in the repo's own config files (`.git/config`, `config.worktree`). No data Myna stores changes.
5. **Proof.** `pnpm test:unit`: 62 pass (61 before). `437 AC20, trial-2 C53, trial-3 C61: …` failed first on round 3's script (setup removed the global `.githooks`), passes now. `trial-3 C60: INT that arrives between fork and the child's pid being kept still stops the child` failed first on round 3's wrapper ("the child is gone" false: it exited 130 with the child still running), passes now. `trial-2 C52: the wrapper in gate.sh and in factory-builder.md are the same` passes. Every hook and config experiment ran in temp repos with a sandboxed `HOME` and `GIT_CONFIG_NOSYSTEM=1`. The full gate below.
6. **Blast radius.** `pnpm install` and `scripts/worktree-setup.sh` in every checkout: they never change the global or system git config now. Every gate run and every script a builder writes from now on uses the changed wrapper.
7. **Not tested.** The system scope: the tests run with `GIT_CONFIG_NOSYSTEM=1`, so a system value isn't set in any test; the code path is the same as global (no unset, then the check). The race in the real, unwidened wrapper: too short to hit on purpose. The real repo's `.git/hooks` and git config were not touched.

### Gate

The whole gate of `config.md` (no `config.local.md`), run as `scripts/gate.sh` on commit `b967ba9` with a clean tree, at 06:05. It passed, and recorded the pass for tree `b88fa84`.

- app builds: pass, 30 s
- Rust tests: pass, 28 s (475 passed, 10 ignored)
- clippy: pass, 14 s. No Rust file changed this round; the warnings are those of round 3.
- frontend types: pass, 5 s
- unit tests: pass, 30 s
- extension tests: pass, 0 s
- UI tests: pass, 79 s (407 passed)

Two earlier runs this round failed UI tests on the clock, not on this change: `tests/history.spec.ts:34` and `tests/traces.spec.ts:76, 98` build their rows with `ago(h)` from `Date.now()` and expect "Today" for 1 hour ago and "Yesterday" for 30 hours ago, so they fail between 00:00 and 06:00 local time. The browser ignores `TZ`. These fixtures come from `main`; this job changed only their import line. Run at 00:06 (3 failed) and 01:10 (2 failed); the run at 06:05 passed. Not fixed here: the brief allowed C60 and C61 only.

Tests: unit 61 -> 62; Rust 475 -> 475; extension 30 -> 30; UI 407 -> 407.

<details><summary>app builds: last lines</summary>

```
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.26 (./src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.35s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests: last lines</summary>

```
test voz::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test voz::tests::errors_and_segments_come_through ... ok
test who::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test who::tests::errors_and_turns_come_through ... ok
test voice::tests::each_action_takes_a_second_key ... ok
test voice::tests::fn_alone_is_a_shortcut ... ok
test voice::tests::missing_unknown_and_invalid_saved_values_fall_back ... ok
test voice::tests::saving_writes_every_key_as_text_and_an_unset_key_as_empty ... ok
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok
test result: ok. 475 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 2.98s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy: last lines</summary>

```
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#chars_last_cmp
    = note: `#[warn(clippy::chars_last_cmp)]` on by default
warning: returning the result of a `let` binding from a block
    --> src/lib.rs:1180:9
     |
1179 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1180 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1179 ~         
1180 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.68s
```

</details>

<details><summary>frontend types: last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m
failed to load config from ./factory/dashboard/vite.config.ts
1796431029656 START "."
1796431029657 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.06975ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.876709ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.082625ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1298.599166ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (402.247ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (744.163042ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1148.30975ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (955.017542ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (662.543417ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1514.7875ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (945.207ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (530.694458ms)
ℹ tests 62
ℹ suites 0
ℹ pass 62
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 29731.172916
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.280166ms)
✔ the constants are the fixture's (0.734167ms)
✔ every message matches the fixture (0.188167ms)
✔ what the add-on doesn't understand is ignored (0.054709ms)
✔ frames match the fixture (0.083ms)
✔ the bundled file is valid (1.550833ms)
✔ a good remote file is taken, and a numeric version is allowed (0.216375ms)
✔ anything off is refused (0.487458ms)
✔ a selector the page can't compile is refused when the caller can check (0.312208ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.354542ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.228375ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.27675ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 176.064916
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 6:08:37 am [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  398 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (285ms)
  ✓  399 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (325ms)
  ✓  377 tests/pill.spec.ts:150:3 › wave: tap mode counts down its last 30 s (9.1s)
  ✓  400 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (310ms)
  ✓  401 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  402 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (292ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (261ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (369ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (264ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (449ms)
  407 passed (1.3m)
```

</details>

### Left running

None.

## Round 3

### What changed

- `scripts/install-hook.sh`: removes a `core.hooksPath` of `.githooks` at worktree, local, global and system scope; when `git config --show-scope --get-all core.hooksPath` still prints anything, it names each scope and value on stderr, exits 1 and never prints "push hook: installed". Outside a git checkout it exits 0 (C53, Q18, AC20).
- `package.json` `prepare`: `scripts/install-hook.sh && (svelte-kit sync || echo '')`, so a failed install stops `pnpm install` with its message shown; `svelte-kit sync` still runs outside a git checkout (C53).
- `tests/worktree-setup.node-test.mjs`: setup runs with a sandboxed `HOME` and no system config; new tests for a global value, another local value, and a worktree-scope `.githooks` (C53).
- `tests/commands.node-test.mjs`: `VARIABLE` is now file -> function -> commands. A non-literal `invoke` passes only inside a listed function (C51); an arguments object written out in it is checked against each listed command (C50). `HELPERS` is gone: the listed functions are the helpers. The positional `act("fix_add", key)` calls join `UNREAD`. New tests for C50, C51 and the record's `go` and `fix_add` cases on the real tree.
- `scripts/gate.sh`, `.claude/agents/factory-builder.md`: the deadline wrapper sets its handlers before `fork`, resets them in the child, and `stop` starts with `alarm 0` and exits without killing when there is no child yet (C52). Both copies are still identical.
- `tests/gate.node-test.mjs`: the two wrapper copies must match; INT at 1.5 s of a 3 s deadline must exit 130 (C52).
- `docs/wiki/testing/coverage.md`: the nyc note moved under the UI table (C41).
- `AGENTS.md` *Worktrees*: setup and `pnpm install` fail when another `core.hooksPath` is set.

### Oath

1. **Architecture.** Three parts change. (a) `scripts/install-hook.sh`, run by `scripts/worktree-setup.sh` (under `set -e`) and by `prepare`: it first exits 0 outside a git checkout, then for each of `--worktree --local --global --system` reads `core.hooksPath` and unsets it when it is `.githooks`, then reads every remaining value with `git config --show-scope --get-all core.hooksPath`. Any line left: one message per scope and value on stderr, exit 1, no hook written. Otherwise it writes the shared `pre-push` as before. (b) The command check (`tests/commands.node-test.mjs`): `functions(text)` finds named functions (`function f(…) {…}`, `const f = (…) => …`) and their ranges; `calls()` now returns each call's offset. In `check()`, a call whose name isn't a literal looks up its innermost enclosing function in `VARIABLE[path]`; missing: a finding naming the function; listed: the listed names replace the literal names, so the usual AC27/AC28 checks run on a written-out arguments object. The listed functions are also the helpers whose callers are checked like `invoke` (AC64). (c) The perl deadline wrapper: handlers for ALRM, INT, TERM, HUP are set before `fork`; the child resets them to default before `setpgrp` and `exec`; `stop` cancels the alarm first and, with no child yet, exits with its code.
2. **Why this approach.** The ruling's own fix for C52 (handlers before fork, `alarm 0`), rather than the experiment route, because it removes the window instead of measuring it. The `exit unless $p` guard is mine: with the handlers set before `fork`, a signal before `fork` returns would otherwise run `kill TERM => -0`, the wrapper's own process group, which includes `gate.sh`. For C51 I folded `HELPERS` into `VARIABLE` rather than keep two hand lists, so naming a forwarding function in one place both allows its variable `invoke` and checks its callers. For C53, failing before the hook is written (instead of writing it and then failing) keeps one exit path; the hook would do nothing anyway while another hooks path is set. In `prepare` I chose `&&` over `;` so the install failure stops `pnpm install`, as Q18's "setup fails" reads; the `2>/dev/null` went so the message is seen.
3. **Assumptions.** `git config --show-scope` exists (git 2.26+; this Mac has 2.54). Without it the `if` sees an error, prints nothing on stdout and the install goes on: a too-old git loses the check, not the install. `git config --worktree` errors when `extensions.worktreeConfig` is off; the loop ignores that. A system-scope `.githooks` can't be unset without root: the unset fails quietly, then the check reports it at system scope and the install fails. The function finder reads `.svelte` and `.ts` source text, not a parse: an arrow function with an expression body that doesn't start with a bracket ends at its line's end (comment in the code). A forwarding function written another way (an object method, `export default function`) isn't found, so its variable `invoke` fails the check as "not a string literal" until the finder learns that shape: a false failure, never a silent pass.
4. **Races and failure.** `install-hook.sh` edits git config only for a `.githooks` value, one `git config --unset` per scope; a crash between scopes leaves fewer values, and a re-run finishes. A developer with a global `core.hooksPath` (husky, a company hooks folder) now gets a failed `pnpm install` and worktree setup until they unset it: that is Q18 (a). The wrapper: a signal before `fork` returns exits with the signal's code and starts nothing; a signal in the child before `exec` now kills the child by default action, and the parent's handler stops what is left. An INT before the deadline no longer turns into a 124 "stopped at the deadline" when stopping crosses it. No data Myna stores changes.
5. **Proof.** `pnpm test:unit`: 61 pass. New: `437 AC20, trial-2 C53: another core.hooksPath at global or local scope fails setup…` and `…a .githooks core.hooksPath at worktree scope is removed…` (both failed on round 2's script); `437 AC27, AC28, trial-2 C50…` and `trial-2 C51…` (failed on round 2's check); `437 AC33` now also renames `fix_add`'s `key` (finding `src/lib/Fixes.svelte: invoke("fix_add") passes key, …`) and adds the record's `go` helper to `Meetings.svelte` (finding naming `go`); `trial-2 C52: INT before the deadline exits 130…` gave 124 on round 2's wrapper, 130 now. By hand: Fixes.svelte changed to `invoke<Fix[]>(cmd, { keyy: key })` fails AC33 with four findings naming the file, both commands and `keyy` (file restored). A temp copy of the wrapper with a 1 s pause after `fork`, INT at 0.3 s on `sleep 300`: exit 130, no `sleep 300` left. `install-hook.sh` in an empty temp folder: exit 0. The full gate below passed.
6. **Blast radius.** `pnpm install` and `scripts/worktree-setup.sh` in every checkout: they now fail when any non-`.githooks` `core.hooksPath` is set, and they may unset a `.githooks` value in the user's global config. Every new variable `invoke` in `src/` must sit in a function named in `VARIABLE`. Every script a builder writes from now on uses the changed wrapper.
7. **Not tested.** The real `pnpm install` with a global `core.hooksPath` (the shell `&&` is the whole path; the script's exit code is tested). The system-scope case: it needs root or a writable system config. The real repo's `.git/hooks` and git config: untouched; every hook and config test ran in temp repos with a sandboxed `HOME`. The fork-window race in the unchanged code wasn't hit; the new code was checked with a widened window in a temp copy only.

### Gate

The whole gate of `config.md` (no `config.local.md`), run as `scripts/gate.sh` on commit `e4e807d` with a clean tree. It passed, and recorded the pass for tree `a3b0986`.

- app builds: pass, 34 s
- Rust tests: pass, 30 s
- clippy: pass, 15 s. No Rust file changed this round; the warnings are those of round 2.
- frontend types: pass, 5 s
- unit tests: pass, 27 s
- extension tests: pass, 1 s
- UI tests: pass, 87 s

<details><summary>app builds: last lines</summary>

```
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.26 (./src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.30s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests: last lines</summary>

```
test meeting::tests::a_meeting_written_up_before_echo_is_checked_once_from_its_stored_lines ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok

test result: ok. 475 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 3.26s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy: last lines</summary>

```

warning: returning the result of a `let` binding from a block
    --> src/lib.rs:1180:9
     |
1179 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1180 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1179 ~         
1180 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |

warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.63s
```

</details>

<details><summary>frontend types: last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [33m[UNRESOLVED_IMPORT] [0mCould not resolve '@tailwindcss/vite' in vite.config.ts
   [38;5;246m╭[0m[38;5;246m─[0m[38;5;246m[[0m vite.config.ts:3:25 [38;5;246m][0m
   [38;5;246m│[0m
 [38;5;246m3 │[0m [38;5;249mi[0m[38;5;249mm[0m[38;5;249mp[0m[38;5;249mo[0m[38;5;249mr[0m[38;5;249mt[0m[38;5;249m [0m[38;5;249mt[0m[38;5;249ma[0m[38;5;249mi[0m[38;5;249ml[0m[38;5;249mw[0m[38;5;249mi[0m[38;5;249mn[0m[38;5;249md[0m[38;5;249mc[0m[38;5;249ms[0m[38;5;249ms[0m[38;5;249m [0m[38;5;249mf[0m[38;5;249mr[0m[38;5;249mo[0m[38;5;249mm[0m[38;5;249m [0m"@tailwindcss/vite"[38;5;249m;[0m
 [38;5;240m  │[0m                         ─────────┬─────────  
 [38;5;240m  │[0m                                  ╰─────────── Module not found, treating it as an external dependency
[38;5;246m───╯[0m

failed to load config from ./factory/dashboard/vite.config.ts
1796407986223 START "."
1796407986224 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.096542ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.967792ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.117417ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (613.255875ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (504.102709ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (904.816417ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (1297.877ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (612.80075ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (611.939041ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1196.976458ms)
✔ 437 AC20, trial-2 C53: another core.hooksPath at global or local scope fails setup, naming scope and value (688.02625ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (508.416583ms)
ℹ tests 61
ℹ suites 0
ℹ pass 61
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 27624.250958
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.135ms)
✔ the constants are the fixture's (0.945916ms)
✔ every message matches the fixture (0.209541ms)
✔ what the add-on doesn't understand is ignored (0.060291ms)
✔ frames match the fixture (0.092875ms)
✔ the bundled file is valid (1.414791ms)
✔ a good remote file is taken, and a numeric version is allowed (0.280959ms)
✔ anything off is refused (0.335458ms)
✔ a selector the page can't compile is refused when the caller can check (0.371375ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.129292ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.099166ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (3.408541ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 221.891167
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 11:44:38 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  398 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (281ms)
  ✓  399 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (327ms)
  ✓  400 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (304ms)
  ✓  380 tests/pill.spec.ts:150:3 › wave: tap mode counts down its last 30 s (9.2s)
  ✓  401 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  402 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (294ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (274ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (372ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (272ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (461ms)

  407 passed (1.4m)
```

</details>

Test counts, round 2 -> round 3:

- Rust tests: 475 -> 475 passed (10 ignored both times).
- Unit tests (`pnpm test:unit`): 55 -> 61.
- Extension tests: 30 -> 30.
- UI tests: 407 -> 407.

### Left running

None.

## Round 2

### What changed

- `scripts/install-hook.sh` (new), `scripts/worktree-setup.sh`, `package.json` `prepare`: the push hook is an untracked `pre-push` in `$(git rev-parse --git-common-dir)/hooks` that runs `git show refs/heads/main:.githooks/pre-push`; a `core.hooksPath` of `.githooks` is removed, and a pre-push hook that isn't ours is left alone (C40, Q16, AC20, AC21).
- `.githooks/pre-push`: `git diff --no-renames`, so a code file moved into `docs/` is a code change (C2).
- `scripts/gate.sh`: the record is the tree taken before the first check, written only when the tree was clean at the start and the end and `HEAD`'s tree didn't change (C3). The perl wrapper also stops every descendant at the deadline, one in its own process group too (C10), and stops the check on INT, TERM or HUP, exiting 130, 143 or 129 (C11).
- `.claude/agents/factory-builder.md`: the same wrapper, ported (judge's remark on C11).
- `tests/commands.node-test.mjs`: `HELPERS` (`act` in `Meetings.svelte`, `folderAct` in `Meeting.svelte`) are checked like `invoke` (C4, Q17, AC64); fakes written as a method, a `function` expression or a reference have their names checked (C12); what the check can't read is pinned in `UNREAD` (C33); every spec must import `test` from `"./coverage"` (C34).
- `src-tauri/src/mcp.rs`: `transcript_and_summary_each_reach_their_reader` checks each tool's text (C13).
- `tests/gate.node-test.mjs`, `tests/worktree-setup.node-test.mjs`: tests for C2, C3, C10, C11 and the new AC20 (with C40's experiment); the push tests install the hook with `scripts/install-hook.sh`.
- `docs/wiki/testing/coverage.md`: the UI column is "Uncovered lines (nyc)" with a note on what nyc lists; `apple.rs`, `voz.rs`, `who.rs` join the Medium group (C5).
- `.claude/factory/config.md`: one sentence on how `scripts/gate.sh` reads the *Gate* table (C30).
- `.claude/skills/factory/SKILL.md`: "step 4 (Build)" at 6.1 and 7.1 (C32).
- `AGENTS.md` *Worktrees*, `README.md`: worktree setup and `pnpm install` install the push hook; never set `core.hooksPath` (AC22).

### Oath

1. **Architecture.** Round 1's four parts stand; this round changes three. (a) The hook's install: `scripts/install-hook.sh`, called by `scripts/worktree-setup.sh` (before the main-checkout exit) and by `prepare`, writes `<git common dir>/hooks/pre-push`. That file holds no logic: it reads `.githooks/pre-push` from the local `refs/heads/main` with `git show` and runs it with `bash -c`, passing the hook's arguments and stdin, or exits 0 when `main` has none. The committed hook is unchanged except `--no-renames`. `scripts/gate.sh` now reads `HEAD^{tree}` and `git status --porcelain` before the first check and records that tree only if nothing changed by the end. Its perl wrapper, at the deadline or on INT/TERM/HUP, walks `ps -A -o pid=,ppid=` from the child, sends TERM to the child's group and every descendant, waits 2 s, sends KILL. (b) The command check: `calls(text, helpers)` matches `invoke` and the file's helpers from `HELPERS`, skipping their definitions (`function act(`); `fakes()` also reads the top-level entries of each ``fakeTauri(page, `{…}`)`` for method, `function` and reference shapes, as `reads: null`. (d) One new Rust test in `mcp.rs`; no app code changed.
2. **Why this approach.** The hook install follows Q16 (the user's choice over an absolute `core.hooksPath` copy). I put the install in one script that both callers run, rather than the same lines twice. The extra fake shapes are read only inside a `fakeTauri` template's top level: a first try that matched them anywhere in a spec reported every `if (…) {` and every `{ key: value }` in answers as a fake. For C10 I walk the process tree in perl rather than killing whatever listens on port 1430, because it covers any check, not only the UI tests. For C3, the check that commits runs inside the check itself, which is deterministic where a commit from the test racing a `sleep` would not be.
3. **Assumptions.** `git show refs/heads/main:…` reads the local `main`, not `origin/main`: a stale local `main` runs an older hook (Q16 says local `main`). Git runs `pre-push` from the top of the work tree (as round 1). `ps -A -o pid=,ppid=` is macOS's and Linux's form. A descendant whose parent exited before the deadline is reparented to pid 1 and is not found by the walk; the process group kill still reaches it unless it also left the group. An existing `pre-push` without the `myna-push-hook` marker is someone's own: the script leaves it and prints that it did, so that checkout has no push gate until they merge the two.
4. **Races and failure.** A commit during a gate run now records nothing (C3's test). Two gate runs in one worktree still race on the record; each writes the tree it started on, and only if unchanged. Ctrl-C during a check now stops the check and its descendants within about 2 s and fails the gate; nothing is recorded. `install-hook.sh` writes the hook in one `cat >`; a crash in between leaves a partial file that the next run rewrites (the marker is on line 2). No data Myna stores changes.
5. **Proof.** `pnpm test:unit`: 55 pass, among them `trial-1 C2`, `trial-1 C3`, `trial-1 C10` (fails at 60 s on the old wrapper, passes in 5 s), `trial-1 C11` (fails on the old wrapper), `trial-1 C12`, `437 AC20` (which repeats C40's experiment: a branch with `.githooks/post-checkout` and a changed `.githooks/pre-push` runs neither, only `main`'s hook runs), `437 AC64`, and `437 AC33` (now with the real-tree rename of `folder_rename`'s `name`, the `UNREAD` pin and the import rule). I ran each new gate test against round 1's `gate.sh` or `pre-push` and saw it fail. `cargo test … mcp::`: 9 pass; with `get_summary` pointed at `agent_read::transcript`, `transcript_and_summary_each_reach_their_reader` fails. The full gate below passed.
6. **Blast radius.** Every checkout that runs `pnpm install` or worktree setup gets the shared hook; it does nothing until `main` has `.githooks/pre-push`, then gates only code pushes to `main`. A shared `core.hooksPath=.githooks` is removed. `factory-builder.md`'s wrapper changes for every script a builder writes from now on. The command check now also fails on helper calls in `Meetings.svelte` and `Meeting.svelte`, on a new unreadable fake or call, and on a spec importing `@playwright/test`.
7. **Not tested.** The real `pnpm test:ui` timeout with Playwright's vite (C10's original case): the test uses a perl grandchild in its own group, the same shape. Installing into this repo's real `.git/hooks`: I didn't run `pnpm install` here, so the real repo has no hook and no `core.hooksPath`; the tests use temp repos. A real push to `main` through the installed hook. The possible `model_download` bug from round 1, question 7, is still left alone.

### Gate

The whole gate of `config.md`, run as `scripts/gate.sh` on commit `cdc7bae` with a clean tree. It passed, and recorded the pass for tree `197f0ef`.

- app builds: pass, 31 s
- Rust tests: pass, 32 s
- clippy: pass, 16 s. No warning in `mcp.rs`, the one Rust file this round changes.
- frontend types: pass, 5 s
- unit tests: pass, 23 s
- extension tests: pass, 0 s
- UI tests: pass, 85 s

<details><summary>app builds: last lines</summary>

```
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-updater v2.14.1
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling myna v0.0.2-beta.26 (./src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.99s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests: last lines</summary>

```
test voice::tests::sounds_are_on_unless_switched_off ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok

test result: ok. 475 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 3.17s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy: last lines</summary>

```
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.30s
```

</details>

<details><summary>frontend types: last lines</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯

failed to load config from ./factory/dashboard/vite.config.ts
1796406421387 START "."
1796406421388 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.375625ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.11875ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.493708ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.090375ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (516.777541ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (432.2105ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (773.701916ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (992.298459ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (569.865375ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (582.625083ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1263.579291ms)
ℹ tests 55
ℹ suites 0
ℹ pass 55
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 22905.52425
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ the constants are the fixture's (1.893333ms)
✔ every message matches the fixture (0.576584ms)
✔ what the add-on doesn't understand is ignored (0.155833ms)
✔ frames match the fixture (0.2115ms)
✔ the bundled file is valid (1.072542ms)
✔ a good remote file is taken, and a numeric version is allowed (0.163667ms)
✔ anything off is refused (0.343666ms)
✔ a selector the page can't compile is refused when the caller can check (0.401958ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.13075ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.088792ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.273667ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 213.210125
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  399 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (284ms)
  ✓  400 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (330ms)
  ✓  401 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (303ms)
  ✓  398 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  402 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (291ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (298ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (368ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (273ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (502ms)

  407 passed (1.4m)
gate passed
the pass is recorded for tree 197f0ef
exit 0
```

</details>

Test counts, round 1 -> round 2:

- Rust tests: 474 -> 475 passed (10 ignored both times).
- Unit tests (`pnpm test:unit`): 49 -> 55.
- Extension tests: 30 -> 30.
- UI tests: 407 -> 407.

### Left running

None.

## Round 1

### What changed

- `.claude/skills/factory/SKILL.md`: steps 6.1 and 7.1 stop on a failing gate and go back to build; *A failing gate at step 6.1 or 7.1* holds the round count, `rounds-exhausted` and the event line; step 6.3 edits an open PR instead of opening a second one (#438).
- `scripts/gate.sh`, `package.json` `gate`: `pnpm gate` runs `config.md`'s *Gate* table in order with each deadline, stops at the first failure, and records a pass on a clean tree in `git rev-parse --git-path gate-passed` (#438).
- `.githooks/pre-push`, `scripts/worktree-setup.sh`, `package.json` `prepare`: the hook, and `core.hooksPath` set by worktree setup and by `pnpm install` (#438).
- `AGENTS.md` (*Tests*, *Worktrees*), `README.md`, `.claude/skills/release/SKILL.md` step 4: the push rule, the hooks path, and the release push that runs the gate (#438).
- `tests/gate.node-test.mjs`, `tests/worktree-setup.node-test.mjs`: 12 + 1 tests on temporary repos with a bare remote (#438).
- `tests/commands.node-test.mjs`: the check of fakes, default answers, app calls and registration against the real commands (#439). `tests/models.spec.ts` writes its `model_select` fake as a literal handler, which the check reads.
- `mise.toml`, `package.json`, `pnpm-lock.yaml`, `vite.config.js`, `tests/coverage.ts`, every `tests/*.spec.ts` import, `tests/coverage.spec.ts`, `.gitignore`: `pnpm coverage:rust`, `coverage:ui`, `coverage:unit`; `vite-plugin-istanbul` and `nyc` as dev dependencies (#440).
- `docs/wiki/testing/coverage.md`, `docs/wiki/README.md`, `README.md`: the report and how to measure again (#440). This pack's `tickets.md`: seven proposed tickets.
- `src-tauri/src/lib.rs`, `permissions.rs`, `mcp.rs`, `notify.rs`: logic moved out of command bodies into plain functions in the same file, and 27 new tests (#441).

### Oath

1. **Architecture.** Four parts. (a) `pnpm gate` (`scripts/gate.sh`) reads the *Gate* table of `.claude/factory/config.md` with awk, runs each command under a perl process-group deadline, and on a pass with a clean tree writes the tree hash of `HEAD` to the per-worktree file `git rev-parse --git-path gate-passed`. `.githooks/pre-push` reads git's ref lines, and for a push to `refs/heads/main` that changes a file outside `docs/` and not ending in `.md`, lets it through when that file holds the pushed tree, runs `scripts/gate.sh` when the pushed commit is `HEAD` on a clean tree, and refuses otherwise. `core.hooksPath` lives in the shared git config, set by `scripts/worktree-setup.sh` and `pnpm install`. The factory skill's steps 6.1 and 7.1 now send a failing gate back to step 4. (b) `tests/commands.node-test.mjs` reads source text only: `#[tauri::command]` signatures, `generate_handler!`, the `fakeTauri` handlers in `tests/*.spec.ts`, the default answers in `tests/tauri.ts`, and `invoke(…)` calls in `src/`. (c) The coverage switch `MYNA_COVERAGE` adds `vite-plugin-istanbul` to Vite's plugins; the auto fixture in `tests/coverage.ts` saves `window.__coverage__` per page to `coverage/ui/raw/` on `beforeunload` and at test end; `nyc report` turns it into line coverage. `cargo llvm-cov` and Node's `--experimental-test-coverage` do the other two layers. (d) In the four Rust files, decisions moved out of command bodies into functions in the same file that take values (`asks`, `deletable`, `active_after`, `downloadable`, `runtime_clash`, `keep_ok`, `web_link`, `meeting_of`, `audio_from`, `mic_from`, `pane_after_ask`, `pane_url`, `dir_from`, `reply`, `c_texts`, `keep`, …). `mcp::Reader` now holds its data folder, set from `data_dir()` in `run`. Lock calls, `spawn`, emits and the `Command::new` line stay where they were.
2. **Why this approach.** The design chose it, and I followed it. Within it: the gate's table parser is awk inside the script rather than a Node script, so `pnpm gate` works with no build. The command check reads text with small scanners instead of a TypeScript or Rust parser, because it must add no dependency; the fixture cases pin what it reads. For `models.spec.ts` I changed the fake to a literal handler instead of teaching the check the `${select}` form, because a `name: ${…}` key can't be told apart from a value inside an answer. In the Rust files I extracted small functions instead of building a mock Tauri app (the `test` feature is there), since `AppHandle` commands use the Wry runtime and the design asked for plain functions.
3. **Assumptions.** Git runs `pre-push` from the top of the work tree, so the relative record path resolves; if not, the hook runs the gate when it need not (safe). Git gives the hook `GIT_*` variables; the hook unsets them before running the gate, because the gate's own tests make temp repos and a leaked `GIT_DIR` would point them at this repo. Every command signature is on one line after `#[tauri::command]` today; the scanner handles more, but a `rename` attribute would be missed. `beforeunload` reaches Playwright's exposed function before the page goes; if not, a test that loads two pages loses the first page's counts (a lower number, not a failure). `cargo llvm-cov` asks on stdin to add `llvm-tools-preview` the first time; without a terminal it waits, so I added the component by hand and the README says it asks. `nyc report` maps through the plugin's source maps; the per-file numbers for `.svelte` files depend on them.
4. **Races and failure.** Two gate runs in one worktree write the same record file; the last writer wins and both write the tree they ran on. A gate killed partway writes no record. A push refused by the hook changes nothing on the remote. The deadline kills the whole process group, also a child that ignores `SIGTERM`. In Rust, no lock is held in a new place: `deletable` gets the `downloads` guard as a temporary for one statement, as the old `contains_key` line did. Nothing Myna stores changes, so an older build reads the same data.
5. **Proof.** `pnpm test:unit`: 49 pass, among them `AC9` to `AC19`, `AC62`, `437 AC20` and `437 AC23` to `437 AC33`. `cargo test --manifest-path src-tauri/Cargo.toml`: 474 pass, among them the new tests in the tables below. `pnpm test:ui`: 407 tests, `tests/coverage.spec.ts` checks AC40. The three coverage commands, the build check and the signature proof are below with their output.
6. **Blast radius.** Every `git push` in a checkout with this hooks path runs the hook; only pushes to `main` that change code are affected. A push to `main` from a checkout on an older commit has no `.githooks/` and runs no hook. Every UI spec now imports `test` from `tests/coverage.ts`, which re-exports `@playwright/test`; with the switch unset the fixture does nothing. `vite.config.js` changes only when `MYNA_COVERAGE` is set. In Rust, the moved code is called from the same commands; `models.spec.ts`'s helper `open` lost its `select` parameter.
7. **Not tested.** The hook under a real 15 to 30 minute gate: the tests use tiny gate commands. A real push to `main` with the hook: this job pushes only its branch. The release step's push. `pnpm gate` against the real table ran once, below. The UI collector's `beforeunload` path is used but not checked on its own. The commands marked `needs window or hardware` below. A possible bug I saw and left alone (no change the app can see): `model_download` inserts the new cancel flag before it finds the model already downloading, so a second start replaces the running download's flag, and Cancel then can't stop it.

### Gate

The whole gate of `config.md`, run as `pnpm gate` on commit `05c9692` with a clean tree. It passed, and recorded the pass for tree `945d28d`. The first run failed at *frontend types* (`tests/coverage.ts` used `node:fs` and `process`, which have no types here); the fix is commit `Coverage fixture: no @types/node`.

- app builds: pass, 30 s
- Rust tests: pass, 33 s
- clippy: pass, 15 s. No warning in the four changed Rust files; the warnings it prints are in files this job doesn't change, and `lib.rs`'s one (`let_and_return` in `chat_ask`) is in a line this job doesn't change.
- frontend types: pass, 5 s
- unit tests: pass, 13 s
- extension tests: pass, 0 s
- UI tests: pass, 94 s

<details><summary>app builds: last lines</summary>

```
   Compiling tauri-runtime v2.12.2
   Compiling tray-icon v0.25.1
   Compiling tauri-runtime-wry v2.12.3
   Compiling tauri v2.12.5
   Compiling tauri-plugin-global-shortcut v2.4.1
   Compiling tauri-plugin-updater v2.14.1
   Compiling myna v0.0.2-beta.26 (./src-tauri)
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.69s
       Built application at: ./src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests: last lines</summary>

```
test voz::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test voz::tests::errors_and_segments_come_through ... ok
test who::tests::an_empty_folder_is_not_installed_and_wont_load ... ok
test who::tests::errors_and_turns_come_through ... ok
test voice::tests::each_action_takes_a_second_key ... ok
test voice::tests::fn_alone_is_a_shortcut ... ok
test voice::tests::missing_unknown_and_invalid_saved_values_fall_back ... ok
test voice::tests::saving_writes_every_key_as_text_and_an_unset_key_as_empty ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test voice::tests::settings_from_a_build_without_second_keys_still_load ... ok
test update::tests::settings_default_to_the_builds_channel_and_save_only_valid_choices ... ok
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok
test result: ok. 474 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 3.10s
     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

</details>

<details><summary>clippy: last lines</summary>

```
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#chars_last_cmp
    = note: `#[warn(clippy::chars_last_cmp)]` on by default
warning: returning the result of a `let` binding from a block
    --> src/lib.rs:1180:9
     |
1179 | ...   let r = ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")));
     |       -------------------------------------------------------------------------------------------------------------------------------------------------- unnecessary `let` binding
1180 | ...   r
     |       ^
     |
     = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html#let_and_return
     = note: `#[warn(clippy::let_and_return)]` on by default
help: return the expression directly
     |
1179 ~         
1180 ~         ai_log::about(Some(format!("meeting:{id}")), || chat::ask(&d.db, &open, id, &question, &mut said("chat-stream"), &mut said("chat-step")))
     |
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.24s
```

</details>

<details><summary>frontend types: last lines</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
vite.config.ts (3:24) [UNRESOLVED_IMPORT] Could not resolve '@tailwindcss/vite' in vite.config.ts
   ╭─[ vite.config.ts:3:25 ]
   │
 3 │ import tailwindcss from "@tailwindcss/vite";
   │                         ─────────┬─────────  
   │                                  ╰─────────── Module not found, treating it as an external dependency
───╯
failed to load config from ./factory/dashboard/vite.config.ts
1796393398463 START "."
1796393398464 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests: last lines</summary>

```
✔ a word cleanup added is marked with nothing heard (0.090459ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.400459ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.232708ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.984458ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.095584ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (892.2285ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (313.969834ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (570.195417ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (832.951375ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (743.231958ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (426.433916ms)
✔ 437 AC20: setup sets core.hooksPath to .githooks, seen in the worktree and the main checkout, also when run in the main checkout (547.550958ms)
ℹ tests 49
ℹ suites 0
ℹ pass 49
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 12542.629042
```

</details>

<details><summary>extension tests: last lines</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.1675ms)
✔ the constants are the fixture's (1.192292ms)
✔ every message matches the fixture (0.269833ms)
✔ what the add-on doesn't understand is ignored (0.07425ms)
✔ frames match the fixture (0.118375ms)
✔ the bundled file is valid (1.957334ms)
✔ a good remote file is taken, and a numeric version is allowed (0.405917ms)
✔ anything off is refused (0.770125ms)
✔ a selector the page can't compile is refused when the caller can check (0.548042ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.302834ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.18525ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.382083ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 221.471167
```

</details>

<details><summary>UI tests: last lines</summary>

```
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 7:41:29 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  399 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (284ms)
  ✓  400 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (326ms)
  ✓  401 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (289ms)
  ✓  389 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  402 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (298ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (261ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (379ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (308ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (458ms)
  407 passed (1.6m)
```

</details>

Test counts, before (the merge base) and after:

- Rust tests: 447 -> 474 passed (10 ignored both times). The Rust tests ran in 33 s inside their 10 minute deadline (AC60).
- Unit tests (`pnpm test:unit`): 24 -> 49.
- Extension tests: 30 -> 30.
- UI tests (`pnpm test:ui`): 406 -> 407.

### Left running

None.

### Mismatches the command check found on `main` (AC34)

None. The check found no fake, default answer or app call with an unknown command or argument, and no unregistered command. One form change, not a mismatch: `tests/models.spec.ts` passed its `model_select` fake as `${select}`, which the check can't read; it is now a literal handler that a test's `extra` handlers can replace.

### The command layer (AC53)

A *branch of logic* here follows the Glossary: an `if`, a `match` arm, an early return, a default value, or an error the code builds on its own condition. A `?` that passes on a callee's error, or a `map_err` that adds words to it, is not counted. Judgment calls are named in their row.

#### lib.rs

`lib.rs`: 185 rows. 24 tested, 37 needs window or hardware, 124 pass-through.

| Function | Mark | Test or reason |
|---|---|---|
| `last_dictation` | tested | `the_last_dictation_is_the_newest_with_text` |
| `sync_last_item` | needs window or hardware | reads app state through `AppHandle` and sets a menu item |
| `storage_status` | pass-through |  |
| `models_list` | pass-through | asks Apple Speech through the Swift bridge, no branch |
| `model_select` | pass-through | asks Apple Speech through the Swift bridge, no branch |
| `model_event` | needs window or hardware | emits through `AppHandle`; its branch is in `model_payload` |
| `model_payload` | tested | `model_events_carry_id_state_and_extra_fields` |
| `find_model` | tested | `a_download_is_refused_with_the_reason`, `a_downloading_model_is_not_deleted` |
| `downloadable` | tested | `a_download_is_refused_with_the_reason` |
| `runtime_clash` | tested | `a_download_is_refused_with_the_reason` |
| `model_download` | needs window or hardware | starts the download thread, which emits through `AppHandle`; asks Apple Speech. Its checks are in `find_model`, `downloadable` and `runtime_clash`; "already downloading" stays beside the lock on `downloads` |
| `model_cancel` | needs window or hardware | emits "canceled" through `AppHandle` when a download was running |
| `model_delete` | needs window or hardware | asks Apple Speech through the Swift bridge (`models::list`). Its branches are in `deletable`, `forget_model` and `active_after` |
| `deletable` | tested | `a_downloading_model_is_not_deleted` |
| `forget_model` | tested | `deleting_forgets_the_pick_and_an_added_model_leaves_the_list` |
| `active_after` | tested | `after_a_delete_the_task_says_its_active_model` |
| `model_add` | pass-through |  |
| `debug_on` | pass-through | reads `MYNA_DEBUG`, decides in `switch_on` |
| `switch_on` | tested | `switches_and_defaults` |
| `ai_get` | pass-through |  |
| `ai_add` | pass-through |  |
| `ai_remove` | pass-through |  |
| `ai_order` | pass-through |  |
| `ai_set` | pass-through |  |
| `ai_models` | pass-through |  |
| `ai_test` | pass-through |  |
| `ai_decide_models` | pass-through |  |
| `ai_decide_set` | pass-through |  |
| `ai_decide` | pass-through |  |
| `meeting_stt_get` | pass-through |  |
| `meeting_stt_local` | pass-through |  |
| `meeting_stt_models` | pass-through |  |
| `meeting_stt_test` | pass-through |  |
| `ai_test_draft` | pass-through |  |
| `ai_log_list` | pass-through | its default is in `errors_only` |
| `errors_only` | tested | `switches_and_defaults` |
| `ai_log_get` | pass-through |  |
| `ai_log_clear` | pass-through |  |
| `permissions_state` | needs window or hardware | asks macOS for the three permissions |
| `permission_ask` | needs window or hardware | runs a macOS permission action; the choice is in `asks` |
| `asks` | tested | `permission_ask_picks_one_action` |
| `stt_unload_get` | pass-through |  |
| `stt_unload_set` | pass-through |  |
| `pill_look_get` | pass-through |  |
| `pill_look_set` | pass-through |  |
| `look_get` | pass-through |  |
| `look_set` | pass-through |  |
| `glass_set` | needs window or hardware | draws glass behind a window (`look::glass` with the window); chooses glass or none from the look |
| `rules_get` | pass-through |  |
| `rules_set` | pass-through |  |
| `cleanup_get` | pass-through |  |
| `cleanup_set` | pass-through |  |
| `cleanup_spell` | pass-through |  |
| `traces_list` | pass-through |  |
| `traces_all` | pass-through |  |
| `trace_get` | pass-through |  |
| `dictation_fix` | pass-through |  |
| `fix_take` | pass-through |  |
| `trace_delete` | pass-through |  |
| `traces_clear` | pass-through |  |
| `history_keep_get` | pass-through |  |
| `history_keep_set` | pass-through | its check is in `keep_ok` |
| `keep_ok` | tested | `keep_history_takes_only_its_choices` |
| `now_ms` | tested | `switches_and_defaults` |
| `feedback_set` | pass-through |  |
| `fixes_get` | pass-through |  |
| `fix_add` | pass-through |  |
| `fix_dismiss` | pass-through |  |
| `feedback_export` | needs window or hardware | writes to the user's Downloads folder and shows it in Finder (`open -R`) |
| `text_copy` | pass-through |  |
| `settings_open` | needs window or hardware | opens the Settings window and emits a page through `AppHandle` |
| `voice_get` | pass-through |  |
| `voice_set` | needs window or hardware | registers global shortcuts (`Shortcuts` through `AppHandle`) and sets the menu; its branches undo a refused shortcut |
| `voice_pause` | pass-through |  |
| `meeting_get` | pass-through |  |
| `meeting_set` | needs window or hardware | registers global shortcuts, sets the menu and the pill, starts Markdown writes and stops a recording through `AppHandle`; its Keep my voice check is in `keep_changed` |
| `keep_changed` | tested | `keep_my_voice_changes_for_either_app` |
| `addon_get` | pass-through |  |
| `addon_disconnect` | pass-through |  |
| `addon_folder` | needs window or hardware | reads the app bundle's resource folder through `AppHandle` and opens Finder |
| `onboarding_open` | pass-through |  |
| `onboarding_done` | needs window or hardware | hides the setup window when it is open |
| `storage_reveal` | needs window or hardware | opens Finder |
| `meeting_retry` | pass-through |  |
| `meeting_local` | pass-through |  |
| `meeting_again` | pass-through |  |
| `meeting_audio` | pass-through |  |
| `meeting_audio_scheme` | needs window or hardware | reads app state and answers through `UriSchemeResponder`; its decisions are in `byte_range` and `audio_mime` |
| `audio_mime` | tested | `small_choices` |
| `byte_range` | tested | `ranges_go_out_whole` |
| `meeting_pause` | pass-through |  |
| `folders_list` | pass-through |  |
| `folder_create` | pass-through |  |
| `folder_rename` | pass-through |  |
| `folder_delete` | pass-through |  |
| `meeting_move` | pass-through |  |
| `folder_hint_dismiss` | pass-through |  |
| `folder_suggest` | pass-through |  |
| `folder_suggest_set` | pass-through |  |
| `meeting_rename` | pass-through |  |
| `meeting_delete` | pass-through |  |
| `meetings_search` | pass-through |  |
| `meetings_list` | pass-through |  |
| `speaker_rename` | pass-through |  |
| `meeting_page` | pass-through |  |
| `meeting_running` | pass-through |  |
| `on_addon` | needs window or hardware | emits through `AppHandle` and passes the event to the meeting session; the choice is in `addon_status` |
| `addon_status` | tested | `small_choices` |
| `meeting_toggle` | pass-through |  |
| `watch_calls` | needs window or hardware | a thread that reads which apps use the microphone (`calls::read`), emits to the pill and stops recordings, through `AppHandle` |
| `call_start` | needs window or hardware | starts a recording through `AppHandle` |
| `call_dismiss` | pass-through |  |
| `call_keep` | pass-through |  |
| `call_stop` | pass-through |  |
| `title_prefs_get` | pass-through |  |
| `title_prefs_set` | pass-through |  |
| `transcript_prefs_get` | pass-through |  |
| `transcript_prefs_set` | pass-through |  |
| `summary_get` | pass-through |  |
| `summary_pick` | pass-through |  |
| `summary_delete` | pass-through |  |
| `summary_edit` | pass-through |  |
| `summary_run` | pass-through |  |
| `summary_estimate` | pass-through |  |
| `summary_model` | pass-through |  |
| `chat_get` | pass-through |  |
| `chat_clear` | pass-through |  |
| `chat_model` | pass-through |  |
| `chat_prefs_get` | pass-through |  |
| `chat_prefs_set` | pass-through |  |
| `chat_ask` | pass-through |  |
| `summary_prefs_get` | pass-through |  |
| `summary_prefs_set` | pass-through |  |
| `summary_templates_get` | pass-through |  |
| `summary_templates_set` | pass-through |  |
| `meeting_open` | pass-through |  |
| `globe_ok` | pass-through |  |
| `globe_open` | pass-through |  |
| `prerelease` | needs window or hardware | reads the app's version from `AppHandle` |
| `updates_get` | pass-through |  |
| `updates_set` | needs window or hardware | on a channel change, forgets the update through `AppHandle` and emits |
| `update_state` | pass-through |  |
| `update_check` | pass-through |  |
| `update_cancel` | pass-through |  |
| `update_open` | pass-through |  |
| `open_link` | needs window or hardware | opens the browser; its check is in `web_link` |
| `web_link` | tested | `small_choices` |
| `update_download` | pass-through |  |
| `update_restart` | pass-through |  |
| `watch_updates` | needs window or hardware | a thread through `AppHandle`, release builds only |
| `tell_update` | needs window or hardware | sends a notification through the Swift bridge |
| `sync_shortcut` | pass-through |  |
| `menu_key` | tested | `small_choices` |
| `voice_menu` | needs window or hardware | sets a menu item |
| `sync_meeting` | needs window or hardware | starts or stops the add-on's socket and sets menu items; the note text is in `meeting_note` |
| `meeting_note` | tested | `small_choices` |
| `toggle_meeting` | pass-through |  |
| `meeting_text` | pass-through |  |
| `segments_include` | needs window or hardware | writes the meeting's Markdown file through `AppHandle` when it finds the meeting; the lookup is in `meeting_of` |
| `meeting_of` | tested | `included_lines_find_their_meeting` |
| `markdown_sync` | needs window or hardware | reads app state, starts a thread and emits through `AppHandle` |
| `markdown_get` | pass-through |  |
| `markdown_set` | pass-through |  |
| `markdown_pick` | needs window or hardware | opens the folder picker |
| `markdown_backfill` | pass-through |  |
| `markdown_each` | needs window or hardware | reads app state, starts a thread and emits through `AppHandle` |
| `markdown_reveal` | needs window or hardware | opens Finder; says "No folder is set." first |
| `markdown_note` | pass-through |  |
| `agents_read_get` | pass-through |  |
| `agents_read_set` | pass-through |  |
| `emit` | pass-through | `impl follow_up::App for Tauri` |
| `recent` | pass-through | `impl follow_up::App for Tauri` |
| `short` | tested | `long_meeting_names_are_cut_for_the_menu` |
| `recent_label` | tested | `small_choices` |
| `recent_id` | tested | `small_choices` |
| `sync_recent` | needs window or hardware | rebuilds the Recent menu section |
| `sync_clean_item` | needs window or hardware | puts the cleanup menu item in or takes it out; its shortcut goes through `menu_key` |
| `on_fn` | pass-through |  |
| `act` | needs window or hardware | runs what the shortcut module said through `AppHandle`: a dictation, a meeting or an event |
| `open_window` | needs window or hardware | shows a window |
| `open_main` | pass-through |  |
| `open_onboarding` | pass-through |  |
| `leave_dock` | needs window or hardware | reads which windows show and sets the Dock policy |
| `open_update` | pass-through |  |
| `run` | needs window or hardware | the app itself: setup, the tray menu and its events, window events |

#### permissions.rs

`permissions.rs`: 15 rows. 10 needs window or hardware, 5 tested.

| Function | Mark | Test or reason |
|---|---|---|
| `state` | needs window or hardware | asks macOS for the three permissions |
| `myna_audio_capture_state` | needs window or hardware | Swift bridge declaration |
| `myna_audio_capture_ask` | needs window or hardware | Swift bridge declaration |
| `audio` | needs window or hardware | asks the Swift bridge; maps the code in `audio_from` |
| `audio_from` | tested | `audio_codes_map_to_states` |
| `ask_audio` | needs window or hardware | asks macOS or opens System Settings; the choice is in `pane_after_ask` |
| `pane_after_ask` | tested | `system_settings_opens_unless_macos_shows_its_own_pop_up` |
| `mic` | needs window or hardware | asks AVFoundation; maps the status in `mic_from` |
| `mic_from` | tested | `mic_statuses_map_to_states` |
| `ax` | needs window or hardware | asks macOS (`AXIsProcessTrusted`) |
| `ask_mic` | needs window or hardware | shows macOS's microphone pop-up and waits |
| `ask_ax` | needs window or hardware | asks macOS and opens System Settings |
| `open_pane` | needs window or hardware | opens System Settings (`/usr/bin/open`) |
| `pane_url` | tested | `panes_open_at_their_anchor` |
| `State` (serialised) | tested | `state_serialises_as_the_ui_reads_it` |

#### mcp.rs

`mcp.rs`: 10 rows. 5 pass-through, 5 tested.

| Function | Mark | Test or reason |
|---|---|---|
| `data_dir` | pass-through | reads `MYNA_DIR` and `HOME`, decides in `dir_from` |
| `dir_from` | tested | `the_data_folder_is_myna_dir_or_the_dev_folder_under_home` |
| `tool` | tested | `four_read_only_tools_with_their_required_arguments` |
| `tools` | tested | `four_read_only_tools_with_their_required_arguments` |
| `answer` | tested | `no_database_says_where_it_looked`, `the_settings_switch_off_answers_nothing`, `bad_calls_say_what_is_wrong`, `list_shows_twenty_by_default_and_never_more_than_a_hundred`, `each_tool_reaches_its_reader` |
| `get_info` | pass-through |  |
| `list_tools` | pass-through |  |
| `call_tool` | pass-through | runs `answer` off the async threads and passes its result to `reply`. Judgment call: it also reads absent arguments as an empty object and turns a panicked worker into an error; a test can't build the `RequestContext` it takes |
| `reply` | tested | `errors_reach_the_agent_as_tool_errors` |
| `run` | pass-through | builds the server and serves stdio until the agent closes it |

#### notify.rs

`notify.rs`: 7 rows. 4 needs window or hardware, 3 tested.

| Function | Mark | Test or reason |
|---|---|---|
| `myna_notify_setup` | needs window or hardware | Swift bridge declaration |
| `myna_notify` | needs window or hardware | Swift bridge declaration |
| `clicked` | tested | `a_click_runs_the_kept_closure` |
| `setup` | needs window or hardware | calls the Swift bridge; keeps the closure through `keep` |
| `keep` | tested | `a_click_runs_the_kept_closure` |
| `send` | needs window or hardware | calls the Swift bridge; converts the text in `c_texts` |
| `c_texts` | tested | `a_nul_byte_sends_nothing` |

### Lines not run in the four files (AC55)

From `coverage/rust/lcov.info` of the second measurement, each line given to the function it is in (an attribute line to the function under it). Every function named here is marked `pass-through` or `needs window or hardware` above. The two lines in `notify.rs`'s test module are the closure that the test passes second, which must never run.

```
## lib.rs: 1108 lines not run
sync_last_item: 96-97, 99-101
storage_status: 116-118
models_list: 121-124
model_select: 126-129
model_event: 133-135
model_download: 167-188, 190-192, 194-196, 198-199, 202-219, 221-223
model_cancel: 226, 228-232
model_delete: 236-246
model_add: 272-278
debug_on: 282-284
ai_get: 292-294
ai_add: 297-299
ai_remove: 302-306
ai_order: 309-311
ai_set: 314-318
ai_models: 321-327
ai_test: 329-338
ai_decide_models: 340-346
ai_decide_set: 349-351
ai_decide: 353-359
meeting_stt_get: 363-365
meeting_stt_local: 368-370
meeting_stt_models: 372-376
meeting_stt_test: 379-383
ai_test_draft: 385-389
ai_log_list: 394-398
ai_log_get: 405-409
ai_log_clear: 411-415
permissions_state: 418-420
permission_ask: 423-429, 431
stt_unload_get: 452-454
stt_unload_set: 457-461
pill_look_get: 464-466
pill_look_set: 469-473
look_get: 476-478
look_set: 482-488
glass_set: 492-496
rules_get: 500-503
rules_set: 507-509
cleanup_get: 513-516
cleanup_set: 520-522
cleanup_spell: 526-528
traces_list: 532-534
traces_all: 538-540
trace_get: 543-545
dictation_fix: 553-557
fix_take: 561-563
trace_delete: 567-571
traces_clear: 575-579
history_keep_get: 583-585
history_keep_set: 588-589, 591-593, 595-597
feedback_set: 612-616
fixes_get: 619-621
fix_add: 625-629
fix_dismiss: 633-637
feedback_export: 641-648
text_copy: 652-654
settings_open: 658-663
voice_get: 666-668
voice_set: 674-687, 689-695
voice_pause: 699-705
meeting_get: 708-710
meeting_set: 714-739, 741-748
addon_get: 757-759
addon_disconnect: 763-765
addon_folder: 769-771, 773, 775-776
onboarding_open: 780-783
onboarding_done: 787-794
storage_reveal: 798-801
meeting_retry: 805-807
meeting_local: 811-813
meeting_again: 817-819
meeting_audio: 822-824, 826-827
meeting_audio_scheme: 831, 834-847, 849-851, 853-855
meeting_pause: 876-878
folders_list: 882-885
folder_create: 888-890
folder_rename: 894-898, 900-902
folder_delete: 906-910
meeting_move: 914-918
folder_hint_dismiss: 922-924
folder_suggest: 927-930
folder_suggest_set: 934-936
meeting_rename: 940-944
meeting_delete: 948-950
meetings_search: 954-956
meetings_list: 960-962
speaker_rename: 966-970
meeting_page: 974-976
meeting_running: 981-983
on_addon: 986-991
meeting_toggle: 1005-1007
watch_calls: 1012-1023, 1025-1028, 1030-1033, 1035-1036, 1039, 1042
call_start: 1046-1049
call_dismiss: 1053-1055
call_keep: 1059-1061
call_stop: 1065-1067
title_prefs_get: 1070-1072
title_prefs_set: 1075-1077
transcript_prefs_get: 1080-1082
transcript_prefs_set: 1085-1087
summary_get: 1091-1094
summary_pick: 1097-1101
summary_delete: 1104-1108
summary_edit: 1112-1116
summary_run: 1120-1126
summary_estimate: 1130-1132
summary_model: 1136-1139
chat_get: 1143-1145
chat_clear: 1149-1151
chat_model: 1155-1158
chat_prefs_get: 1162-1165
chat_prefs_set: 1168-1170
chat_ask: 1173-1184
summary_prefs_get: 1187-1189
summary_prefs_set: 1192-1194
summary_templates_get: 1197-1199
summary_templates_set: 1202-1204
meeting_open: 1208-1211
globe_ok: 1215-1217
globe_open: 1220-1222
prerelease: 1224-1226
updates_get: 1229-1231
updates_set: 1234-1243
update_state: 1246-1248
update_check: 1251-1258
update_cancel: 1261-1263
update_open: 1266-1268
open_link: 1272-1275
update_download: 1284-1288
update_restart: 1292-1295
watch_updates: 1299-1303, 1305-1311, 1313-1319, 1322
tell_update: 1325-1333
sync_shortcut: 1336-1341
voice_menu: 1348-1355
sync_meeting: 1358-1361, 1363-1378
toggle_meeting: 1385-1388
meeting_text: 1392-1394
segments_include: 1398-1407
markdown_sync: 1415-1424
markdown_get: 1429-1433
markdown_set: 1437-1439
markdown_pick: 1442-1450
markdown_backfill: 1454-1457
markdown_each: 1460-1468, 1470-1471
markdown_reveal: 1475-1478
markdown_note: 1482-1484
agents_read_get: 1488-1491
agents_read_set: 1495-1497
emit: 1504-1506
recent: 1507-1509
sync_recent: 1526-1527, 1529-1546, 1548-1550, 1552-1557
sync_clean_item: 1561-1562, 1564-1579
on_fn: 1582-1585
act: 1588-1596, 1598
open_window: 1600-1606
open_main: 1609-1612
open_onboarding: 1615-1618
leave_dock: 1621-1626
open_update: 1630-1633
run: 1636-1643, 1647-1688, 1690-1698, 1700-1716, 1718, 1720-1721, 1725-1727, 1729, 1731-1739, 1741-1743, 1745-1747, 1749-1755, 1757-1760, 1762-1776, 1778-1781, 1783-1786, 1788-1795, 1797-1799, 1801-1806, 1808-1819, 1821-1823, 1825-1834, 1836-1841
## permissions.rs: 37 lines not run
state: 38-40
audio: 47-49
ask_audio: 62-66
mic: 73-76
ax: 92-94
ask_mic: 97-105
ask_ax: 108, 110-114
open_pane: 116-119
## mcp.rs: 23 lines not run
data_dir: 19-21
get_info: 115-118
list_tools: 120-122
call_tool: 124-125, 127-129
run: 141-148
## notify.rs: 11 lines not run
setup: 20-23
send: 31-35
a_click_runs_the_kept_closure: 63-64
```

### Signatures and registration (AC56, AC57)

```sh
$ base=$(git merge-base origin/main HEAD)
$ for f in lib pill; do diff <(git show "${base}:src-tauri/src/${f}.rs" | grep -A1 '#\[tauri::command' | grep 'fn ' | sort) <(grep -A1 '#\[tauri::command' src-tauri/src/${f}.rs | grep 'fn ' | sort); done
$ diff <(git show "${base}:src-tauri/src/lib.rs" | grep generate_handler) <(grep generate_handler src-tauri/src/lib.rs)
$
```

All three diffs print nothing. The diff changes no migration or SQL in `storage.rs`, no `setting` key, and no field or serde attribute of a type that a command returns or Myna saves (AC61): `git diff origin/main -- src-tauri/src/storage.rs` is empty, and the Rust diff adds functions and tests only.

### Coverage output (AC36 to AC39, AC41)

`pnpm coverage:rust`, before #441: `lib.rs` 2.45% (1274 of 1306 lines not run), `permissions.rs`, `mcp.rs`, `notify.rs` 0.00%, total 80.63%. After, per file (lines, not run, coverage):

```
Filename               Functions Executed    Lines
addon.rs                  580     10   98.28%
agent.rs                  368    232   36.96%
agent_read.rs             352     23   93.47%
ai.rs                    1388     91   93.44%
ai_log.rs                 358     82   77.09%
apple.rs                   28     18   35.71%
calls.rs                  318     14   95.60%
chat.rs                   360     30   91.67%
cleanup.rs                333     26   92.19%
dictation.rs              321    122   61.99%
download.rs               241     44   81.74%
echo.rs                   354     39   88.98%
feedback.rs               301      7   97.67%
fnkey.rs                   65     45   30.77%
folder.rs                  21     21    0.00%
folders.rs                207     18   91.30%
follow_up.rs              155     17   89.03%
lib.rs                   1509   1230   18.49%
look.rs                   203     63   68.97%
main.rs                    10     10    0.00%
markdown.rs               403     18   95.53%
mcp.rs                    177     32   81.92%
meeting.rs               2248    124   94.48%
meeting_session.rs        974    162   83.37%
models.rs                 695     42   93.96%
notify.rs                  37     12   67.57%
permissions.rs             90     40   55.56%
pill.rs                   129     87   32.56%
rules.rs                  448      5   98.88%
runtime.rs                263    115   56.27%
session.rs                974    100   89.73%
shortcuts.rs              371     12   96.77%
speakers.rs               108      0  100.00%
storage.rs                219      9   95.89%
stt.rs                     64      1   98.44%
summary.rs                633     34   94.63%
title.rs                   96     12   87.50%
trace.rs                  240      8   96.67%
transcript.rs             281     13   95.37%
update.rs                 460     33   92.83%
voice.rs                  169      2   98.82%
voz.rs                     48     20   58.33%
who.rs                     34     14   58.82%
TOTAL                   16633   3037   81.74%
```

`pnpm coverage:ui`, last lines (the full table is in the report):

```
  1 skipped
  406 passed (3.3m)

File                       | % Stmts | % Branch | % Funcs | % Lines | Uncovered Line #s             
---------------------------|---------|----------|---------|---------|-------------------------------
All files                  |   93.69 |    79.12 |   90.64 |   95.28 |                               
 lib                       |   94.19 |     79.1 |    93.3 |   95.52 |                               
  AgentsRead.svelte        |   97.14 |      100 |     100 |   93.75 | 18                            
  AiLog.svelte             |   94.03 |    78.65 |   91.95 |   94.77 | 40,104,114,145-146,191,216    
  AiProviders.svelte       |   96.98 |    85.84 |   95.42 |   97.76 | 145,159-160,239,274-275,474   
  AskPanel.svelte          |   76.88 |    59.72 |   76.08 |   82.29 | 44,73-75,82-98,129-132        
  BrowserAddon.svelte      |   97.36 |      100 |    92.3 |   97.14 | 23                            
  CleanupStyles.svelte     |   97.12 |     72.5 |   93.47 |     100 | 42,53-59,79,107-122           
…
 routes                    |   86.66 |      100 |      80 |     100 |                               
 routes/main               |    87.5 |     74.1 |   76.42 |   94.67 |                               
 routes/pill               |   95.28 |    87.28 |   83.33 |   95.62 |                               
 routes/settings           |   89.68 |     75.8 |   78.82 |   91.15 |                               
 routes/update             |   96.71 |    91.66 |      80 |     100 |                               
```

`pnpm coverage:unit`:

```
ℹ start of coverage report
ℹ ----------------------------------------------------------------------
ℹ file          | line % | branch % | funcs % | uncovered lines
ℹ ----------------------------------------------------------------------
ℹ src           |        |          |         | 
ℹ  lib          |        |          |         | 
ℹ   meetings.ts |  91.11 |   100.00 |   50.00 | 104-109 115-117 120-122
ℹ ----------------------------------------------------------------------
ℹ all files     |  91.11 |   100.00 |   50.00 | 
ℹ ----------------------------------------------------------------------
ℹ end of coverage report
```

AC39, with `MYNA_COVERAGE` unset:

```sh
$ env -u MYNA_COVERAGE pnpm build    # exit 0
$ grep -rl __coverage__ build/        # prints nothing, exit 1
```

AC41: after the three runs, `git status --porcelain` printed only `README.md` and this pack's `events.md`, both edited by hand.
