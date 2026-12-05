## Round 2

### What changed

- Rebased on `origin/main` (#443, #437). One conflict, in `.claude/skills/factory/SKILL.md`: *Status of one job* keeps #443's wiki item 3, this job's rule-proposal item becomes 4 and *Record* becomes 5; both *Done when* lines are merged. `factory-builder.md`'s *Read first* merged without a conflict. AC27 holds against the new merge base: `git diff origin/main -- .claude/skills/factory/format.md` has no removed lines.
- `docs/wiki/factory/trial.md` (C4): the standards prosecutor on the panel, `CODE_STANDARDS.md` and its rule form, `must` versus `should` blocking, the stop for an unclear `must` rule, the retro and factory step 7.7, two requirements and four decisions, each linking this pack. "A prosecutor never fixes" now cites step 9.
- `docs/wiki/factory/stages.md` (C4): one line for step 7.7.
- `context.md` (C4): a `## Wiki pages` section naming both pages.
- `.claude/skills/trial/SKILL.md` (C2): step 8's hand-run line points to factory step 7.7 instead of restating the id rule.
- `.claude/skills/factory/SKILL.md` (C3): step 7.7's *Kept* bullet fetches `origin` and brings `main` up to date first, and reuses the id of a rule already in `## Rules` instead of adding it twice. *Status of one job* item 4 points to step 7.7, so it gets the same.

### Oath

1. **Architecture:** markdown only. No data flow changes beyond round 1. The wiki pages describe the trial and the factory stages; the foreman reads step 7.7 of `.claude/skills/factory/SKILL.md` after the merge and from *Status of one job* item 4, and now fetches `origin` before it writes a kept rule to `CODE_STANDARDS.md` on `main`.
2. **Why this approach:** each fix is the one the ruling's `next` named. For C2 I took the pointer, not a copied rule, so the id rule lives in one place. For C3 I took the text fix, not the two-foremen experiment. For stages.md I added one line, since step 7.7 is a stage action that page lists.
3. **Assumptions:** that "the same rule text" is clear enough for the foreman to spot a duplicate; a reworded duplicate would still get a new id, and the owner sees it when asked. That nothing outside the historical packs cites *Status of one job* by item number: I grepped and only `docs/factory/443-*` records mention "item 3", as a record of that job.
4. **Races & failure:** no code runs. Two foremen keeping rules at once now each fetch first; a push from a stale `main` is still rejected by git. No stored app data changes.
5. **Proof:** `pnpm gate` passed on tree c29e6fb (below). `git diff origin/main -- .claude/skills/factory/format.md | grep -c '^-[^-]'` prints `0` (AC27). `git diff origin/main...HEAD -- docs/wiki` lists `trial.md` and `stages.md`. The relative links in both pages point to files that exist (`CODE_STANDARDS.md`, `prosecutors/standards.md`, this pack's `questions.md`).
6. **Blast radius:** readers of the two wiki pages, `/factory ask`, and `/factory status` item 3, which now checks these pages for this job. Step 7.7 runs one more `git fetch`.
7. **Not tested:** no link checker ran over the wiki; I checked the new links by hand. Step 7.7 has still never run on a real job.

### Gate

- app builds: pass, 40s
- Rust tests: pass, 38s
- clippy: pass, 17s (13 warnings, the same count as round 1, none in code this branch changes)
- frontend types: pass, 5s
- unit tests: pass, 34s
- extension tests: pass, 0s
- UI tests: pass, 87s

Test counts, before -> after: Rust 447 -> 475 (10 ignored), unit 24 -> 62, extension 30 -> 30, UI not run -> 407. The rise comes from `main` (#437) through the rebase; this round adds no tests.

<details><summary>app builds</summary>

```
Run npm run preview to preview your production build locally.

> Using @sveltejs/adapter-static
  Wrote site to "build"
  ✔ done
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 34.97s
       Built application at: src-tauri/target/debug/myna
app builds: pass (40s)
```

</details>

<details><summary>Rust tests</summary>

```
test voice::tests::the_cleanup_shortcut_starts_unassigned_and_never_equals_the_other ... ok
test voice::tests::sounds_are_on_unless_switched_off ... ok
test meeting::tests::a_meeting_written_up_before_echo_is_checked_once_from_its_stored_lines ... ok
test session::tests::level_bars_stop_when_the_recording_ends ... ok

test result: ok. 475 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 4.17s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

Rust tests: pass (38s)
```

</details>

<details><summary>clippy</summary>

```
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.82s
clippy: pass (17s)
```

</details>

<details><summary>frontend types</summary>

```
gate: frontend types: pnpm check
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796478228569 START "<worktree>"
1796478228570 COMPLETED 300 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (5s)
```

</details>

<details><summary>unit tests</summary>

```
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.707834ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.258417ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1290.234833ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (544.551833ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (2045.143792ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (2673.745375ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (1336.491ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (1180.738333ms)
✔ 437 AC20: setup installs an untracked shared pre-push hook that runs main's committed .githooks/pre-push, and no hooks path (1988.145792ms)
✔ 437 AC20, trial-2 C53, trial-3 C61: another core.hooksPath, or a global .githooks, fails setup naming scope and value, and stays set (1410.465917ms)
✔ 437 AC20, trial-2 C53: a .githooks core.hooksPath at worktree scope is removed and the hook is installed (672.046625ms)
ℹ tests 62
ℹ suites 0
ℹ pass 62
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 33676.610167
unit tests: pass (34s)
```

</details>

<details><summary>extension tests</summary>

```
✔ the constants are the fixture's (1.261458ms)
✔ every message matches the fixture (0.323875ms)
✔ what the add-on doesn't understand is ignored (0.076042ms)
✔ frames match the fixture (0.104125ms)
✔ the bundled file is valid (1.061375ms)
✔ a good remote file is taken, and a numeric version is allowed (0.170583ms)
✔ anything off is refused (0.338125ms)
✔ a selector the page can't compile is refused when the caller can check (0.357792ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.13575ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.098459ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (2.622958ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 217.047625
extension tests: pass (0s)
```

</details>

<details><summary>UI tests</summary>

```
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
[WebServer] 7:15:29 pm [vite] (client) [Unhandled rejection] TypeError: undefined is not an object (evaluating 'window.__TAURI_EVENT_PLUGIN_INTERNALS__.unregisterListener')
[WebServer]  > _unlisten node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:100:44
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/event.js:144:37
[WebServer]  > node_modules/.pnpm/@tauri-apps+api@2.12.4/node_modules/@tauri-apps/api/window.js:2138:45
[WebServer] 
  ✓  399 tests/voice.spec.ts:537:1 › Understand and Write show their rows while voice typing is on (269ms)
  ✓  400 tests/voice.spec.ts:543:1 › the recorders' right edges line up across Dictate and Dictate with cleanup (324ms)
  ✓  401 tests/voice.spec.ts:559:1 › Set up and the other end buttons share the shortcut buttons' right edge (287ms)
  ✓  396 tests/pill.spec.ts:150:3 › card: tap mode counts down its last 30 s (9.2s)
  ✓  402 tests/pill.spec.ts:160:1 › hold mode never counts down (9.6s)
  ✓  403 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (292ms)
  ✓  404 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (268ms)
  ✓  405 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (415ms)
  ✓  406 tests/pill.spec.ts:226:1 › a new dictation clears the question (273ms)
  ✓  407 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (450ms)

  407 passed (1.4m)
UI tests: pass (87s)
```

</details>

### Left running

None.

## Round 1

### What changed

- `CODE_STANDARDS.md`: new. The lead (form, severity, which lines, disputed reading, new rules, promote, ids), `## Rules` with R1 to R9 as `design.md` gives them, and `## Retired` with `None.`
- `.claude/skills/trial/prosecutors/standards.md`: new prosecutor. It reads the diff and the rules in its brief, runs nothing, and charges only added or changed lines, with `class: standards` and `rule: R<n> (<severity>)`.
- `.claude/skills/trial/SKILL.md`: the step 4 brief for standards, `standards` in the charge schema with a `rule:` line, style patterns sent to the retro in step 6, the `must` and `should` blocking rules in step 7, a new step 8 *Retro*, *Retrial* moved to step 9, and the *Factory mode* ruling and record lines.
- `.claude/skills/trial/risk.md`: standards joins every panel when `CODE_STANDARDS.md` has a rule; the largest panel is now 8 prosecutors, 10 agents.
- `.claude/skills/trial/judge.md`: how to rule on a `standards` charge, and when to escalate one.
- `.claude/skills/trial/precedents.md`: *Not a copy* names `CODE_STANDARDS.md`.
- `.claude/skills/factory/format.md`: added lines only. The `## Retro` paragraph under *`trial-<n>.md`*, and `standards: pass` in the `state.md` `reviews` example.
- `.claude/skills/factory/SKILL.md`: step 5 stops on an escalated `must` rule reading as `spec-change`; step 7.7 asks about rule proposals after the merge report; *Status of one job* asks about proposals still `pending`.
- `.claude/agents/factory-builder.md`: *Read first* names `CODE_STANDARDS.md`.
- `AGENTS.md`: a `### Code standards` line, and `CODE_STANDARDS.md` in the *Writing* list.
- `factory/dashboard/src/lib/api.ts`: `["std", "standards"]` in `CHIPS`.

No wiki page: `context.md` names none, and no page in `docs/wiki/` describes the trial. `README.md` and `GLOSSARY.md` don't change (`design.md`, *Outputs*).

### Oath

1. **Architecture:** no runtime data flow changes. The trial skill (`.claude/skills/trial/SKILL.md`) gains a prosecutor (`prosecutors/standards.md`), which `risk.md` *Roster* adds to the panel. Its brief is built in step 4 from `CODE_STANDARDS.md` rules whose `paths` match the diff. Its charges go to the judge (`judge.md`) and are blocking by step 7. Step 8 writes `## Retro` into the trial record. The foreman (`.claude/skills/factory/SKILL.md`) reads `## Retro` after the merge (step 7.7) and in *Status of one job*, and writes kept rules into `CODE_STANDARDS.md` on `main`. The dashboard reads `state.md` `reviews.standards` through `CHIPS` in `factory/dashboard/src/lib/api.ts` and shows it in `JobRow.svelte`.
2. **Why this approach:** the design and Q1 to Q17 chose the alternatives (rules in the architecture prosecutor's brief, a local override file, a new `waiting` value). I followed `design.md`. My choices were wording only: I put the standards line in `risk.md` as its own sentence below the ui and ux line, and gave `judge.md` a bold *Standards charges* paragraph before *Output*.
3. **Assumptions:** that `design.md`'s step 7.7 numbering fits. Step 7 had six items, so the new one is item 7, and *Status of one job*'s new item pushed *Record* to 4. If another skill refers to "*Status of one job* item 3" by number, that reference is now wrong. I grepped `.claude/` and found no such reference. I also assumed `format.md` on `main` (four commits ahead, with #443's `## Wiki pages` paragraph) merges cleanly with my two additions, since they touch other lines. If it doesn't, the rebase conflicts.
4. **Races & failure:** no code runs, so nothing interleaves. A foreman that stops halfway through step 7.7 leaves some proposals at `pending`; *Status of one job* asks about them later. No stored app data changes, so an older Myna is unaffected.
5. **Proof:** `pnpm test` in `factory/dashboard/` gives `tests 80, pass 80`, as on the branch before the change (AC28). `pnpm check` in `factory/dashboard/` gives `0 ERRORS 0 WARNINGS`. `git diff $(git merge-base main HEAD) -- .claude/skills/factory/format.md | grep -c '^-[^-]'` prints `0` (AC27). Each `[reading]` criterion is the text of its file in the diff.
6. **Blast radius:** every `/trial` run, by hand or in the factory, now has one more prosecutor while `CODE_STANDARDS.md` has rules, and its records end with `## Retro`. Every factory job's step 7 and `/factory status` may now ask the user about proposals. The dashboard shows one more chip on every job row, `off` when `reviews` has no `standards` key. Every agent and session that reads `AGENTS.md` is told to follow `CODE_STANDARDS.md`.
7. **Not tested:** no trial has run with the new prosecutor yet. This job's own trial is the first. Nothing checks how the `std` chip renders beside the others, and no test names `CHIPS`. Against `main` itself, `git diff main -- format.md` shows `-` lines from #443 until the foreman rebases; I checked AC27 against the merge base.

### Gate

- app builds: pass, 159s
- Rust tests: pass, 115s
- clippy: pass, 130s
- frontend types: pass, 6s
- unit tests: pass, 5s
- extension tests: pass, 0s
- UI tests: not run. The diff touches neither `src/` nor `tests/`.
- clippy: 13 warnings, all in Rust code this branch doesn't change, so none is new against `main`.

<details><summary>app builds</summary>

```
   Compiling rusqlite v0.41.1
   Compiling parakeet-rs v0.4.4
   Compiling text2num v2.8.0
   Compiling ureq v3.5.0
   Compiling rubato v5.1.0
   Compiling objc2-av-foundation v0.3.2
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 32s
       Built application at: src-tauri/target/debug/myna
```

</details>

<details><summary>Rust tests</summary>

```
whisper_init_with_params_no_state: backends   = 3
whisper_model_load: loading model
whisper_model_load: invalid model data (bad magic)
whisper_init_with_params_no_state: failed to load model
test models::tests::a_path_that_loads_is_added_in_place_and_one_that_doesnt_isnt ... ok

test result: ok. 447 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 9.72s

     Running unittests src/main.rs (src-tauri/target/debug/deps/myna-2ae530deddc2700d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests myna_lib

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

</details>

<details><summary>clippy</summary>

```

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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 09s
```

</details>

<details><summary>frontend types</summary>

```
$ svelte-kit sync && svelte-check --tsconfig ./tsconfig.json
1796477579316 START "."
1796477579317 COMPLETED 295 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>unit tests</summary>

```
✔ an unchanged line has nothing marked, and words only taken out don't show (0.153042ms)
✔ a word cleanup added is marked with nothing heard (0.110834ms)
✔ one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another (0.222459ms)
✔ left-out lines collapse into their own row, and an included line never joins ordinary ones (0.0985ms)
✔ a speaker's clips are their three longest paragraphs, longest first, never a line left out (0.6515ms)
✔ a left-out run splits where the reason changes: muted, then echo (0.0995ms)
✔ AC11: .env.local is copied; .scratch/, .impeccable/ and factory/state/ are not (1058.39225ms)
✔ AC12: the worktree's mise.local.toml has the cmake pin and one [env] section equal to the main checkout's (375.050959ms)
✔ AC13: no mise.local.toml, or none with [env], in the main checkout: exit 0 and only the cmake pin (857.20325ms)
✔ AC14: a second run changes nothing; a worktree with only the pin gains [env] once and keeps the pin (918.531541ms)
✔ AC39: with no cmake in mise, [env] is still copied; a later run with cmake adds one pin and keeps [env] (738.122625ms)
✔ trial-1 C4: a hand-made [tools] without cmake gets the pin under it, never a second [tools] header (627.608625ms)
ℹ tests 24
ℹ suites 0
ℹ pass 24
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 4826.40425
```

</details>

<details><summary>extension tests</summary>

```
✔ only Teams' and Meet's own https pages are call pages (0.485958ms)
✔ the constants are the fixture's (2.315416ms)
✔ every message matches the fixture (0.6985ms)
✔ what the add-on doesn't understand is ignored (0.24875ms)
✔ frames match the fixture (0.289625ms)
✔ the bundled file is valid (2.518875ms)
✔ a good remote file is taken, and a numeric version is allowed (0.458959ms)
✔ anything off is refused (0.989958ms)
✔ a selector the page can't compile is refused when the caller can check (0.771959ms)
✔ unreachable, failing or invalid remote falls back to the bundled copy (0.420125ms)
✔ a miss with a remote table is still unknown and unavailable, never a guess (0.262458ms)
✔ the tap worklet mixes to mono and posts 4096-sample batches (6.077583ms)
ℹ tests 30
ℹ suites 0
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 312.181458
```

</details>

Test counts, before -> after: Rust 447 -> 447 (10 ignored), unit 24 -> 24, extension 30 -> 30, dashboard 80 -> 80.

### Left running

None.
