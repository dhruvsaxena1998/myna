---
tier: high
blocking: []
findings: {}
---

## Verdict

Tier: high (*Concurrency*: the diff adds `Mutex` locks, threads and channels in the dictation session lifecycle, `src-tauri/src/session.rs` `start`, `stop` and the tail thread; and the mic recorder's buffer lock in `src-tauri/src/dictation.rs` `Samples`). No blocking findings. No follow-ups, so no follow-up issue.

The reviewed range is `8270bebc..e875ab71`.

## Frozen tests

```
25 frozen tests unchanged
```

## Spec

No findings. The reviewer's restatement matches Q1 and Q37: a 250 ms tail that grows to 650 ms until 160 ms of quiet, the stop sound and Writing at the stop, no tail for Esc while recording, a quick tap, a drop or a discard, and a press during the tail that cuts the old clip first. Every frozen test name exists. AC9 holds by `build.md` (the A1 probe found no model that writes a word for the stop sound, so the clip goes whole). AC29 holds: `README.md`, the `GLOSSARY.md` Tail entry and `04-dictation.md` agree with the spec. AC30 holds by reading `Session::stop` and `Session::start`. Every changed line traces to a criterion.

## Standards

No findings against `CODE_STANDARDS.md` R2, R4, R5, R7, R8, R10 and R11, or `smells.md`.

## Correctness

No findings. The reviewer checked the lock order (the recording slot, then the tail slot, with every tail-slot lock released before a cut is called), the cut against the mic callback (both under the `Samples` buffer lock, and `clip` truncates to the limit before resampling), a start racing a stop, threads that could outlive their dictation (bounded by `TAIL_MAX`, and the speech thread by `recv_timeout`), and the sample positions of `heard`, `latest` and the window's end.

It noted one race and ruled it out of scope: a start in the microseconds between `drop(slot)` and the stop sound and Writing pill can play the old stop sound after the new start sound and show Writing over Listening. The same window exists on `main`, where the stop sound and Writing come after the mic closes, so the diff makes it shorter, not new.

## Manual checks

None. AC26, AC27 and AC28 are `[after apply]`: the owner checks them in the built app before the merge.
