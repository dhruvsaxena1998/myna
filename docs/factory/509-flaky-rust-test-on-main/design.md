# Design: place the call's sound on the meeting's own clock (#509)

All code changes are in `mod tests` of `src-tauri/src/meeting.rs`. Nothing outside it changes ([spec AC6](spec.md#the-fix-stays-in-the-test)).

## Outputs

- A fake call, `Kept`, that stores the ear `Meetings::start` hands it.
- A helper, `origin(&Meetings) -> Instant`, that reads the running meeting's origin.
- `them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source` rewritten on `Kept`.
- `them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write` on `Kept`, with its `#[ignore]` and its "#509 loop" doc comment removed.
- One entry in the `### Decisions` under `## How it works today` of `docs/wiki/product/stories/05-meeting-capture.md`.
- `build.md` with the red run (step 1) and the two loop runs (step 5).

## Steps

1. **Record red.** From `src-tauri/`, run `cargo test --lib meeting::tests::them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write -- --exact --include-ignored` with a 10-minute limit. It must fail with "not <n>", n above 40,800. Put the command and the panic line in `build.md` (AC1). If it passes, stop: the cause is not what the diagnosis says.

2. **Add `Kept`** below `impl Them for Call`:

   ```rust
   /// A call that keeps the ear it's given, so a test can hand it sound at a moment on the meeting's own clock.
   #[derive(Clone, Default)]
   struct Kept(Arc<Mutex<Option<Ear>>>);
   impl Them for Kept {
       fn open(&self, on: Ear) -> Result<Stop, String> {
           *self.0.lock().unwrap() = Some(on);
           Ok(Box::new(|| {}))
       }
   }
   ```

   And the helper, near `meetings_with`:

   ```rust
   /// The running meeting's clock start: when the mic's first sample was heard.
   fn origin(m: &Meetings) -> Instant {
       *m.active.lock().unwrap().as_ref().unwrap().origin.get().expect("the mic's first sample starts the clock")
   }
   ```

   The `active` lock is a temporary and is released when `origin` returns. Never call the ear while holding `m.active`: the rule in `AGENTS.md` (*Tests*) on holding a lock across a call.

3. **Rewrite the original test.** Keep its name. Pass `kept.clone()` to `meetings_with` with `Fake(RATE as usize * 4)`. After `m.start(1_000)`:
   - read `let o = origin(&m);`
   - take the ear once: `let mut g = kept.0.lock().unwrap(); let ear = g.as_mut().unwrap();`
   - call it in this order: `Heard::Apps(vec!["Zoom".into()])`, then `Heard::Audio(o + Duration::from_secs(3), &vec![0.5; RATE as usize / 2], None)`, then `Heard::Apps(vec!["Google Chrome".into()])`
   - `drop(g)` before `m.deaf()` and `m.stop()`.

   Then keep every assertion it has on `main`, unchanged: `!m.deaf()`, equal lengths, the position check `(first - RATE as i64 * 5 / 2).abs() < RATE as i64 / 20`, and `source_app == "Zoom"`. Update its comment: the half second of sound ends 3 s into the meeting clock, so it starts at 2.5 s. `Heard::Audio`'s instant is when the samples end (the `Call` fake's "heard 1 s before" meant the same).

4. **Switch on the slow-mic test.** Remove `#[ignore]` and the "#509 diagnosis loop" doc comment, and give it a one-line doc comment: the mic's first write takes 200 ms, as on a loaded machine, and the sound still lands at 2.5 s. Keep the `Slow` mic. Replace `Call` with `Kept` and hand the ear the same `Zoom` and audio events as step 3 (no Chrome event, no `deaf` or `source_app` checks). Keep its position assertion as it is.

5. **Loop.** Run `docs/factory/509-flaky-rust-test-on-main/research/loop.sh 6 meeting::tests::<test>` for each of the two tests, with the `meeting::tests::` path (`loop.sh` runs the test `--exact`), in the background watched by Monitor. Each must print `96 1 passed` and no `not` line. Put both outputs in `build.md` (AC5).

6. **Wiki.** Add to the `### Decisions` under `## How it works today` of `docs/wiki/product/stories/05-meeting-capture.md` (not the one under `## Plan (history)`), in that list's form: **The tests that them.wav lines up with mic.wav place the call's sound against the meeting's own clock start.** Why: a fake call that read its own clock read it after the mic's first write, so on a busy machine the sound landed late and the test failed with Myna right. Why not widen the tolerance: it would let a real misplacement through. Link: `([Q3](../../../factory/509-flaky-rust-test-on-main/questions.md))`.

7. **Gate.** `pnpm gate` as `AGENTS.md` (*Tests*) says, in the background watched by Monitor.

## Rules

- Leave `Call` and every other test that uses it as they are.
- Don't touch `on_clock`, `Track`, `Meetings::start` or any code outside `mod tests`.
- Leave `research/loop.sh` in the pack: it is the loop command the spec names.
