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
1796477579316 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-442-trial-check-repo-coding-rules"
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
