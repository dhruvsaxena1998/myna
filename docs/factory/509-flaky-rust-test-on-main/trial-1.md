---
tier: low
blocking: []
charges:
  C1: acquitted
  C2: acquitted
  C3: acquitted
---

## Verdict

Tier low. No blocking charges.

All three charges are acquitted. The experiments show the slow-mic test is the only deterministic guard against a fake that reads its own clock again (red 3 of 3 with the old fake), and that both tests catch a misplacement in `on_clock` (red with +0.2 s). C2 asks for scope Q1 ruled out. Verify: 8/8 proved, no manual rows.

## Tier

Low. The diff changes the tests module of `src-tauri/src/meeting.rs`, one wiki page and the pack.

- The *Concurrency* row (High) was read against the changed lines. They add one `Mutex` `.lock()`, inside the new test fake `Kept` in `mod tests`. No `.lock()`, `spawn`, thread or channel outside `mod tests` is added or moved, and no line of the meeting session lifecycle changes. So the row doesn't match: the lock is test code (*Low*: tests only).
- No other row of *High* or *Medium* matched.
- Roster *Low*: architecture, security, evidence. Standards added (`CODE_STANDARDS.md` has rules). No ui or ux: nothing under `src/routes/`, no `.svelte`, no `extension/`.

## Testimony

### Author witness

The oath in `build.md`, Round 1 (*Oath*), answered by the builder.

### Fresh witness

From the code and `spec.md` only. Ran `cargo test --lib them_wav_lines_up`: 2 passed.

1. **Architecture:** only `mod tests` of `src-tauri/src/meeting.rs` changed, plus one Decisions bullet in `docs/wiki/product/stories/05-meeting-capture.md`. Product flow is the same before and after: `Meetings::start` builds the mic sink `on`, which sets `origin` (now minus the sample length) on the mic's first sample, then writes mic.wav; then `self.them.open(ear)` runs, and `ear` turns `Heard::Audio(at, ..)` into `on_clock(origin, at)` and `Track::tap`. Before: `Call` read `Instant::now()` inside `Them::open`, after the fake mic's first write, so under load the sound landed late. After: `Kept` (`Arc<Mutex<Option<Ear>>>`) stores the ear; `origin(&Meetings)` reads `m.active…origin`; the test calls `ear(Heard::Audio(o + 3 s, 0.5 s, None))`. The second test wraps `Fake` in `Slow`, which sleeps 200 ms after `on()` returns.
2. **Why this approach:** product fix ruled out by Q1, wider tolerance rejected, an earlier clock read still racy (95 of 96). `Kept` removes the wall-clock dependence.
3. **Assumptions:** `origin` is set before `start` returns, because `Fake::open` calls `on` synchronously; otherwise `origin()` panics. No tab stream runs, so the sound goes straight to `put`. `o + 3 s` is in the past, which nothing compares. Tolerance unchanged.
4. **Races & failure:** the test holds `Kept`'s lock while calling the ear, which takes the track and db locks, never `Kept`'s; the guard drops before `m.stop()`. `Kept` holds the ear's Arcs until the test ends. No storage or format change.
5. **Proof:** `cargo test --lib them_wav_lines_up`: 2 passed (run). `research/loop.sh 6 …` not run.
6. **Blast radius:** `Kept` and `origin()` are used only by these two tests. `Call`, `Event`, `Fake` unchanged; `Call` still used at lines 1935, 2024, 2028.
7. **Not tested:** the slow-mic test is vacuous for the slowness: `origin` is captured before `Slow`'s sleep and the test places the sound from `o`, so it would pass with or without the sleep. Neither new test exercises the real `Them::open` timing, so `Meetings::start`'s ordering is covered only indirectly. Loop and full suite not run by the witness.

## Leads

1. Architecture: agree.
2. Why this approach: agree.
3. Assumptions: agree (both name `origin` set before `start` returns).
4. Races & failure: agree (both: the ear takes the track and db locks, never `Kept`'s).
5. Proof: agree. The witness ran the two tests, not the loop.
6. Blast radius: agree.
7. Not tested:
   - **L1** (witness): after the fix, the slow-mic test can't fail because of the slowness: it places the sound from `origin`, captured before the sleep. It pins the fake, not a regression in Myna.
   - **L2** (witness): neither test exercises the real `Them::open` timing in `Meetings::start`.
   - **L3** (author): no mutation of `on_clock` showed the tests catch a real misplacement.

## Charges

Security and standards filed no charges. Architecture filed three, one per lead.

### C1: The slow-mic test cannot fail on the slowness it names, so it adds no regression coverage over the first test (L1)
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1993-2019 (test them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write), `origin(&m)` at line 2009
- evidence: read of the code. `Kept` hands the ear to the test, and `o` is read from `origin` after `start` returns. The sound is placed at `o + 3 s` on the meeting clock, so the 200 ms `Slow` sleep never reaches the expected position. The test body is the first test with a sleep added. The same reasoning is in the Fresh witness's item 7, and the doc comment ("the call's sound still lands at 2.5 s") claims more than the test pins.
- experiment: remove the `Slow` sleep and run both tests, then run the slow-mic test alone; expect the same result either way. Optionally revert the fix, so the call reads its own `Instant::now()` in `Call`, and check that this test is no more discriminating than the first one.

### C2: Neither test runs the real `Them::open` timing, and the wiki Decision states a guarantee the tests don't give (L2)
- prosecutor: architecture
- class: architecture-debt
- where: src-tauri/src/meeting.rs:1840 (`Kept`), docs/wiki/product/stories/05-meeting-capture.md:84
- evidence: read of the code. `Kept` only stores the ear, so `Meetings::start`'s ordering (the mic's first write sets `origin`, then the call opens) is covered only through `origin()` panicking if the clock isn't set. The wiki bullet says the tests "place the call's sound against the meeting's own clock start". That is true, but the product's late-read race is no longer tested anywhere.
- experiment: none

### C3: No evidence that the tests catch a real misplacement in `on_clock` or `Track::tap` (L3)
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting.rs:1970-1992 (them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source)
- evidence: none yet. The tolerance is unchanged (RATE/20), and the expected 2.5 s is derived independently of `on_clock`, so the test should catch a misplacement.
- experiment: mutate `on_clock` (add 0.2 s) and check that the first test goes red.

### No charge

- Security: test code takes no webview, extension or model input; `research/loop.sh` takes its args from the developer's shell, quoted, with no network and no secrets; the wiki line is text.
- Standards: R2, R4, R8 (no command, event or module); R5 (the new `.unwrap()`s are test code); R7 (the new test is a snake_case sentence in `mod tests`); R10 (no outside contract); R11 (no `Drop`).
- Architecture: `Kept` duplicates nothing (`Call` is still used at lines 1935, 2024, 2028); the lock rule of `AGENTS.md` holds; P4 to P8 don't apply.

## Experiments

Evidence ran them in its own worktree (`trial-509`, at the job's HEAD), restored every mutation, and left `git status` clean.

- **C1, sleep removed, fix kept:** the slow-mic test passes (`1 passed`, 0.04 s).
- **C1, fix reverted in the slow-mic test only (old `Call`, `Slow` kept):** red 3 of 3 runs, each `starts at 2.5 s on the mic's clock, not 43430`, `1 failed`: about 200 ms late.
- **C1, first test with the old `Call` and no `Slow`:** `loop.sh 6` gave `96 1 passed`; it has no deterministic red of its own. The slow-mic test is the one that reproduces the flake.
- **C3, `on_clock` mutated to add 0.2 s:** both tests red, each `starts at 2.5 s on the mic's clock, not 43200`, `2 failed`.

## Rebuttal

The author witness is `build.md` (factory mode); these answers cite only the record.

- **C1:** Q3's answer (user) says "The slow-mic loop test is switched on with the same fake", and AC1 and AC2 pin it (`spec.md`). The experiments show the sleep is what makes the test go red when the fix is reverted (3 of 3, `not 43430`), while the first test with the old fake passed 96 of 96: the slow-mic test is the only deterministic guard against bringing back a fake that reads its own clock. Deleting it would undo an answered question (P4).
- **C2:** Q1's answer (user) settled the scope as test-only, because the diagnosis (`research/diagnosis.md`) found Myna places the call's audio right. The wiki bullet describes how the tests place the sound, not a product guarantee. No rebuttal on the missing seam for `Them::open` timing itself.
- **C3:** answered by the experiment: `on_clock` + 0.2 s turned both tests red (`not 43200`, `2 failed`).

## Rulings

The judge's rulings, verbatim.

C1: acquitted
- why: The experiments disprove the charge. With the 200 ms sleep and the old self-clocked `Call`, the slow-mic test went red 3 of 3 (`not 43430`). The first test with the old fake passed 96 of 96. So the sleep is what makes this test the only deterministic guard against a fake that reads its own clock again. AC2 (spec.md:45) also pins the test with its slow mic and the new fake (P4).
- next: none

C2: acquitted
- why: The charge brings no evidence of a defect. Q1 made the scope test-only (spec.md:32, 65). The wiki bullet at docs/wiki/product/stories/05-meeting-capture.md:84 says how the tests place the sound, which is the wording AC8 asks for, and it claims nothing about the product. Adding a seam for the real `Them::open` timing would reverse that answered scope (P4).
- next: none

C3: acquitted
- why: The experiment settled it. With `on_clock` mutated by +0.2 s, both tests went red (`not 43200`, `2 failed`), so the tests do catch a real misplacement.
- next: none

No blocking charges.

Remarks: the doc comment on the slow-mic test (meeting.rs, above line 1993) says "the call's sound still lands at 2.5 s". In fact the test guards the fake's clock and not the product's slow-mic timing. Rewording it is optional. The untested product late-read race (C2) could be a follow-up issue if the owner wants one.

## Precedents

No guilty charge applied a precedent, so no hit count changes. No new precedent proposed.

## Retro

None. No guilty `quality` charge.
