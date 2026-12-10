---
tier: high
blocking: [C3, C4, C5]
charges:
  C1: guilty
  C2: guilty
  C3: guilty
  C4: guilty
  C5: guilty
  C6: guilty
  C7: guilty
  C8: guilty
  C9: guilty
  C10: guilty
  C11: escalated
  C12: escalated
  C13: guilty
---
## Verdict

Tier high. Blocking: C3, C4, C5. C11 and C12 have gone to the owner because their fixes change the spec.

- C3: a download of any model loads the dictation model whenever the dictation slot is empty, against AC11.
- C4: deleting the dictation model leaves it loaded under the new Never default, and the model that takes over is not preloaded.
- C5: the same defect as C3, seen after the slot was freed. The same fix closes both.

The other guilty charges are quality issues and don't block: C1, C2, C6, C7, C8, C9, C10 and C13. The builder fixes them in round 2 because each fix is small.

## Tier

High.

- Concurrency (high): the diff adds an `mpsc::channel` speech thread (`session.rs`, `std::thread::Builder::new().spawn`, `pthread_set_qos_class_self_np`), new `.lock()` sites on `transcriber` and `meeting_transcriber`, and a launch `std::thread::spawn` with a 3 s sleep in `lib.rs`. It changes the dictation and meeting session lifecycle.
- Stored data (high): `models.rs` changes `UNLOAD_DEFAULT`, the default read for a `setting` table key.
- Background work (medium): model loading at launch and the warm-up.
- ui and ux join the panel: `src/lib/UnloadAfter.svelte` changes.
- standards joins the panel: rules R1–R11 match the changed `.rs` and `.svelte` files.

## Testimony

### Author witness (build.md Round 1, Oath)


1. **Architecture:** `Session::new` (`session.rs`) starts the `speech` thread, which raises its QoS and runs boxed jobs from an `mpsc` channel in order. Before: `start` spawned a thread to load; `stop`'s thread locked the dictation slot, loaded and transcribed; a meeting chunk did the same on the meeting's thread. After: `start` sends a job that calls `ready(.., rewarm: true)`; `stop`'s thread stops the mic, shows Writing, reads the voice and rules settings, then waits (`on_speech`) on a job that locks the slot, calls `ready` and runs `dictation::text` through `run`; cleanup, paste and the trace stay on `stop`'s thread. A meeting chunk on the dictation model sends a job through `Session::me` (a `Weak<Session>`) with a copy of the audio; a different model stays on the meeting's thread in `meeting_transcriber`. Entry points that load with no key press: `launch_load` (from a 3 s thread in `setup`, checks `storage::ONBOARDED`) and `preload` (from it, `model_select` for `stt`, and the download thread). State: the dictation slot `Mutex<Loaded>` now holds the last-run `Instant`; the pick stays in the database.
2. **Why this approach:** I kept both slots and their locks and moved only the dictation slot's model work onto the thread, as the design says. I turned down `impl Stt for Arc<Session>`, which would have changed every caller, and took a `Weak` self in its place. For the re-warm I passed a flag to `ready` instead of a second helper. I added a last-run check to the unload timer, so a timer that runs out during a warm-up does not free the model the moment the warm-up ends. I turned down a gen bump in `preload`, because it doesn't cover a meeting chunk.
3. **Assumptions:** (a) `pthread_set_qos_class_self_np` on a thread we made keeps that QoS for the life of the thread. If wrong, the thread runs at the default QoS and only speed is lost. (b) `mpsc::Sender` is `Sync` (Rust 1.72+), so `Session` stays `Sync`; the build would fail if not. (c) Dropping a transcribe.cpp model off the speech thread (the unload timer, `free_meeting`) is safe, as it was before this job. (d) A meeting chunk's audio is small enough to copy once per chunk. (e) The fake's timing tests use 5 ms test seconds and a 100 ms margin; a much slower machine could make AC15 or AC16 flaky.
4. **Races & failure:** The press job, a launch or pick `preload`, `stop`'s job and a shared meeting chunk all queue on one thread, so they never overlap (AC4) and release during a load or warm-up waits behind it (AC10, AC17). The slot lock is held across load, warm-up and run, so the unload timer waits and then finds a recent last run and frees nothing. A panic in a job ends the thread: its reply sender drops, so the waiting `stop` gets "Speech-to-text stopped. Restart Myna." and every later send fails the same way (AC32); the slot lock is poisoned and `busy()` now ignores that. No job waits on another job. A quit before the 3 s launch load just skips it. Stored data: only the default read of `stt_unload_secs` changed and nothing writes it, so an older build reads a user's saved value as before and its own 300 s default when nothing is saved.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib`: 648 passed, 13 ignored. Before the code, against empty stubs, 22 of the new and changed tests failed (`tests red (22 failing)` in `events.md`). The measurement command above prints the table. The gate below.
6. **Blast radius:** Every dictation and every meeting chunk on the dictation model now passes through the speech thread. `busy()` (call offer, update install) is also true during a launch load and a warm-up. The trace's `load_ms` is still release to model ready; the speech-to-text step's `ms` now also counts the bias call, which is microseconds. The unload timer no longer frees a meeting's own model; `Mac::idle` does. Settings shows Never for a user with nothing saved.
7. **Not tested:** The real app was not run by hand: the launch load after 3 s, the pick and download preloads and the AC27 screenshot of Settings were not checked in the app. AC3, AC5, AC14, AC30 and AC31 are checked by reading. The 5 to 12.6 s first-launch Metal compile was not caught by the measurement, since the shader cache was already warm. A real Metal failure in a warm-up I don't know how to cause.


### Fresh witness (from the code alone; ran nothing)

1. **Architecture:** `Session::new` starts one long-lived "speech" thread, which sets `QOS_CLASS_USER_INTERACTIVE` and runs jobs from an `mpsc::channel<Job>`. `on_speech_later` sends without waiting; `on_speech` blocks on a reply channel, and a send or receive error maps to `STOPPED`. `Loaded` now holds the model's last-run `Instant`; `me: Weak<Session>` (from `Arc::new_cyclic`) lets `meeting::Stt::transcribe` send a job. Press: `start` sends `ready(.., rewarm=true)`; `ready` = `load`, plus a warm-up on 24,000 zero samples when a model was made, or when `rewarm` is set and the last run is older than `second*60`. Release: `stop` reads voice and rules, then `on_speech(ready(false) + run(bias + dictation::text))`, queued behind the press job. Meeting chunk on the dictation model: through `on_speech`; on a different model: stays on the meeting thread in `meeting_transcriber`. `run()` stamps the last-run time and clears the slot on failure. Entry points: `lib.rs` `setup` spawns a 3 s sleeper → `launch_load` (reads `ONBOARDED`) → `preload`; `model_select` for `stt` → `preload`; `model_download`'s thread → `preload` after "done", for every model downloaded; `Mac::idle` → `free_meeting()` then `schedule_unload()`. `schedule_unload` now frees only the dictation slot, and only when `last.elapsed() >= idle` under the lock. `UNLOAD_DEFAULT` 300 → -1. `UnloadAfter.svelte` text changed. An `#[ignore]` timing test in `runtime.rs`.
2. **Why:** one serial thread gives ordering for free (release queues behind the press's load or warm-up). Silence warm-up is engine-agnostic (AC14). Alternatives: raise priority on existing threads (owner chose Hex's thread), no warm-up, meeting's other model on the thread too (Q3 rules out), write the new default (ruled out by compatibility, AC26).
3. **Assumptions:** (a) Panic recovery assumes unwinding, but `src-tauri/Cargo.toml` `[profile.release]` sets `panic = "abort"`: in a shipped build a model panic kills the app; AC32 holds only in dev and test. (b) Every engine returns `Ok` on 1.5 s of silence. If one (Apple Speech's bridge, ONNX Parakeet) returns `Err`, `run()` frees the model and it reloads: a second full load after every load, and on every cold press the re-warm fails, so release waits for a full load. (c) `ONBOARDED` is set before the 3 s timer; if not, the launch load is quietly skipped. (d) 3 s is enough for UI responsiveness. (e) Any successful download (diarization, Who, an LLM) calls `preload`: if the dictation model was freed, an unrelated download loads and warms it again; the test covers only the already-loaded case (AC11). (f) A saved 0 makes the launch, pick and download loads wasted. (g) `second*60` vs ggml's ~3 min residency not verified. (h) The trace's `load_ms` now includes queue wait (the press's warm-up and any meeting chunk ahead); old and new traces are not comparable.
4. **Races and failure:** dictations and shared meeting chunks are serialized (AC4). A dictation waits behind any queued press, preload or launch job, each possibly a full load. Unload timer: re-checks `last.elapsed()` under the lock; with idle 0 it can free the model between the press job and the release job (a delay, not lost words). A pick or download during a recording swaps the model; release uses the new pick. `free_meeting` waits for a running chunk; two overlapping meeting transcriptions could free each other's model between chunks. Quit: the thread isn't joined; a pending dictation is lost as before. Panic (debug only): the lock is poisoned, `on_speech` returns `STOPPED`, `busy()` treats poisoned as not busy, every later `schedule_unload` timer panics on `transcriber.lock().unwrap()` (noisy, harmless), `start`'s send fails silently. `busy()` is now true during the launch load, preloads and warm-ups: up to 12 s at launch, `update::install` returns BUSY and the call offer (`lib.rs:1067`) is suppressed; the doc comment on `busy()` is stale. Older builds: no schema or key change; nothing saved reads 300 there and -1 here.
5. **Proof:** `cargo test --lib session::` (the AC-named tests: AC1, AC2, AC4, AC6/13, AC7–AC12, AC15–AC19, AC21–AC24, AC32), `cargo test --lib models::` (default Never, unknown reads Never, reading writes nothing), the ignored GGUF timing test, `pnpm check`, clippy. App: launch with onboarding done; Settings shows "loaded" about 3 s later with no pill; first dictation pastes with no load wait; Never selected on a fresh database.
6. **Blast radius:** `key`/`toggle` → `start`/`stop`; `meeting::Stt for Session` (meeting transcription, retry, Transcribe again); `schedule_unload` callers (`stt_unload_set`, `cancel`, `stop`, `preload`, `Mac::idle`); `busy()` at `lib.rs:1067` and `lib.rs:1337`. Side effects: loads at launch, pick, download; extra warm-up inference; resident memory by default; a different meeting model is freed per transcript; trace `load_ms` meaning; default change for users who never saved. Possibly unintended: any download triggers a dictation-model load.
7. **Not tested:** release `panic = "abort"`; real engines on silence (Apple Speech, ONNX Parakeet, Whisper); QoS beyond reading it back; `lib.rs` wiring (3 s spawn, `preload` in `model_select`/`model_download`, `Mac::idle`); a non-dictation download while the dictation model is unloaded; `busy()` during a launch load blocking update install or the call offer; two meetings at once vs `free_meeting`; the idle-0 timer race; AC27 screenshot and README (AC29).

## Leads

| Oath | Result |
|---|---|
| 1. Architecture | agree |
| 2. Why | agree |
| 3. Assumptions | **L1:** release `panic = "abort"` makes AC32's recovery dead code in shipped builds; the author assumes unwinding. **L2:** an engine that errors on silence (Apple Speech, ONNX) turns every load into two and every cold press into a full load. **L3:** any model download calls `preload`, so an unrelated download reloads a freed dictation model (AC11). |
| 4. Races & failure | **L4:** `busy()` is true through the launch load and warm-ups (up to 12 s): update install refused, call offer suppressed; stale doc comment. **L5:** idle-0 timer can free the model between the press job and the release job. **L6:** two meetings transcribing at once can free each other's model via `free_meeting`. **L7:** after a panic, every `schedule_unload` timer thread panics on the poisoned lock. |
| 5. Proof | agree |
| 6. Blast radius | **L8:** author says the trace's `load_ms` is "still release to model ready"; witness says it now includes queue wait (press warm-up, meeting chunk ahead). |
| 7. Not tested | **L9:** real app not run (launch load, pick and download preloads, AC27). **L10:** `lib.rs` wiring untested. **L11:** QoS proven only by reading it back. **L12:** first-launch Metal compile not measured (shader cache warm). **L13:** no real Metal warm-up failure caused. |

## Evidence, phase zero

31 of 32 criteria proved, none failing; AC28 waits for the PR body (the measurement is in `build.md`). Matrix: [verify.md](verify.md). Each `[test]` criterion's test went red under a mutation of the lines that implement it (25 mutations). `cargo test --lib` 648 passed, 13 ignored; `session::` and `models::tests` 25 more runs, 10 under full CPU load, no failures in this job's tests; clippy clean on added lines; `pnpm check` clean; `pnpm test:ui` 462 passed on port 1437. Exhibits for AC27: `exhibits/settings-understand-unload-*.png` (fresh database Never, saved 5 min; dark and light). Wiki: the three pages in `context.md` updated, no charge. Real app not run. Pre-existing flake not caused by the diff: `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` (5 of 35).

## Charges

Phase one: correctness 2, compatibility 0, architecture 5, security 0, ui 1, ux 2, standards 0; Evidence 2 from phase zero. Every lead was covered or closed with a reason in the prosecutors' lead lists (L1 → C8; L2 no charge: no engine shown to fail on silence; L3 → C3, C5; L4 → C6, C12; L5 → C11; L6 → C7; L7 no charge: debug builds only; L8 no charge: compatibility found queue wait was already counted as the slot-lock wait; L9 → C10, phase two; L10 → C3, C4; L11–L13 no charge: proven by the measurement test or outside a test's reach).

### C1: The AC4 and AC16 timing tests can fail when nothing they cover is broken, and dictation order is decided by timing, not by the code
- prosecutor: evidence
- class: quality
- where: src-tauri/src/session.rs:396–425 (each release's `stop` thread sends its own job), session.rs:1566–1578 (AC4 test), session.rs:1730–1744 (AC16 test)
- evidence: `two_dictations_in_a_row_paste_in_order_and_never_run_at_once` failed at `session.rs:1577` under mutation M2, which only turns off the speech thread's QoS and has nothing to do with order. `a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run` failed at `session.rs:1743` under M2 and under M7, which only shows a pill when a preload fails. Both passed 100/100 alone and in 25 clean full runs. Cause: two releases close together each start a `stop` thread, and the two threads race to send their speech-thread jobs, so dictation 2 can be transcribed and pasted before dictation 1 when the second release comes within the few ms the first thread needs (`rec.finish`, `voice::get`, `rules::load`). Already true with the slot mutex before the job; a person can't let go twice that fast, so the real risk is a flaky gate. The builder's oath (assumption e) admits the 5 ms test second could make AC15 or AC16 flaky.
- experiment: run the two tests 500 times inside the full `session::` suite in parallel while a second `cargo test` builds, and count failures; print `heard` on failure to confirm the [24000, 32000, 16000] reorder.

### C2: The UI tests' default fake for the unload setting still returns the old default
- prosecutor: evidence
- class: quality
- where: tests/tauri.ts:24
- evidence: `if (cmd === "stt_unload_get" && !(cmd in h)) return 300;`. The real `stt_unload_get` → `models::unload_after` now returns -1 on a fresh database (models.rs:446, `UNLOAD_DEFAULT = -1`). Every Settings test that doesn't override it shows "After 5 minutes". No current test fails.
- experiment: none (reading). Fix: default to -1.

### C3: A download of any model loads the dictation model whenever the dictation slot is empty, against AC11's "a download of a model that is not the dictation model loads nothing"
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/lib.rs:224-227 (download thread calls `preload()` for every model, comment claims "any other loads nothing"); src-tauri/src/session.rs:183-192 (`preload` loads the active dictation model whatever was downloaded)
- evidence: `preload` takes no id. It reads `active_stt()` and calls `ready`, which loads and warms whenever the slot does not already hold that model. The AC11 test (session.rs:1688-1691) checks the unrelated download only right after the dictation model was loaded, so `load` is a no-op there. The slot is empty after a saved time ran out (60/300/900/3600), always with a saved 0, after a failed launch load, after a failed run (`run` frees the slot), and during onboarding before the first load. In each case downloading diarization, Who, an LLM or a meeting model runs a full load plus warm-up of the dictation model (up to 12.6 s of Metal compile, `busy()` true throughout, so update restart is refused and call offers are withdrawn), and with a saved time the timer then frees it again. With a saved 0 every unrelated download is a load and an immediate free.
- experiment: in `session.rs` tests: `session("hold")`, `onboarded`, dictation model on disk, nothing loaded (no launch load, or set `stt_unload_secs` to 0 and run one dictation so the slot is freed). Call `s.preload()` as the download of an unrelated model does, `drained(&s)`, assert `loaded` is unchanged. Expected today: it grows by the dictation model and `heard` gains a 24,000 warm-up. Fix direction: the download thread calls `preload` only when `m.id` is the active `stt` pick (or `preload` takes the id it was called for).

### C4: Deleting the dictation model leaves it loaded indefinitely under the new Never default, and the default model that takes over is not preloaded
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/lib.rs:247-256 (`model_delete` changes the effective `stt` pick but calls no `preload`); src/lib/ModelList.svelte:35 ("the default takes over from a deleted pick", no `model_select` after); src-tauri/src/models.rs:446 (`UNLOAD_DEFAULT = -1`)
- evidence: before this job the 5-minute default freed a deleted model's memory soon after its last use. Now, with nothing saved, the dictation slot keeps the deleted model (a Whisper large GGUF is over 1 GB) until the next key press, because only `load` with a different id frees it and no timer is set. The spec's "Load on pick" also misses this path: the default that takes over is picked without `model_select`, so the next dictation waits for a full load, which is the wait this job removes.
- experiment: reading, or a test: load model A at launch, remove A's files and its pick as `model_delete` does, assert the slot is freed and the new active model is loaded. Fix direction: call `s.preload()` at the end of `model_delete` (its `load` frees A and loads the new pick when it is on disk); when nothing is on disk, free the slot.

### C5: Any finished download loads the dictation model, so a download of an unrelated model reloads a freed dictation model, against AC11's last sentence
- prosecutor: architecture
- class: correctness
- where: src-tauri/src/lib.rs:226 (`app.state::<Arc<Session>>().preload()` for every `Ok(true)` download); src-tauri/src/session.rs:183 (`preload` takes no model id)
- evidence: `preload` loads whatever `active_stt()` returns when the slot doesn't hold it. The download thread calls it for every model (diarization, Who, an LLM), and its comment says "any other loads nothing". That holds only while the dictation model is already loaded. With a saved time (60, 300, 900, 3600) or 0, or after a failed run freed the slot (`run` sets it to `None`), a download of any other model does a full load plus warm-up (5 to 12.6 s of Metal compile on first launch). AC11 says "A download of a model that is not the dictation model loads nothing". The AC11 test (session.rs:1688) calls `preload` only while the dictation model is loaded, so it can't see this. The knowledge "is this download the dictation model?" lives in neither caller nor callee.
- experiment: in the AC11 test, set `unload_after(&s, 60)`, free the slot (`*s.transcriber.lock().unwrap() = None`), call `s.preload()` as a non-dictation download does, drain, and assert `loaded.len()` is unchanged. Expected today: one more load and one more warm-up. Fix: pass the downloaded id (`preload_if(&m.id)`, or check `s.active_stt() == Ok(m.id)` in lib.rs before calling `preload`).

### C6: `busy()` now means "the dictation slot is locked", so a launch load, a pick or download preload, or a warm-up refuses an update restart with "Finish recording first" and holds back the call offer
- prosecutor: architecture
- class: quality
- where: src-tauri/src/session.rs:243 (`busy`, doc comment still "Recording, or still turning the last recording into text"); callers src-tauri/src/lib.rs:1067 (call offer, "never over a dictation") and lib.rs:1337 (`update::install(&app, s.busy())`, error `update::BUSY` = "Finish recording first")
- evidence: `busy()` reads the slot lock as a stand-in for "a dictation is after release". Before this job only a dictation held that lock for long. Now `preload` and `launch_load` hold it for a full load plus warm-up: up to 12.6 s at launch, and again on every pick and download. Both callers mean "a dictation is under way". During those seconds a user who clicks Restart now sees "Finish recording first" with nothing recording, and a call that starts at launch isn't offered until the load ends. The inline comment admits the change ("and during a load or a warm-up"). The doc comment and both callers still assume the old meaning. The fresh witness raised it (L4). No test covers `busy()` during a preload.
- experiment: in a session test, set `hold_load`, call `s.launch_load()` with onboarding done, and assert `s.busy()` is true while nothing records. That shows the conflation. Fix: track the dictation itself, from press to paste (for example a flag `stop` sets and clears around its `on_speech` call, next to `recording`), and make `busy()` read that, not the slot lock.

### C7: A finished meeting frees the meeting slot even while another write-up is using it, and the comment at the call site still says the model idles out
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:695–699 (`Mac::idle` calls `free_meeting()` at once); src-tauri/src/session.rs:202 (`free_meeting` ignores `unload_gen`); meeting_session.rs:523 (`w.idle(); // the model idles out like after a dictation`)
- evidence: `write_up` spawns one thread per meeting (`resume` loops over every unfinished meeting; Retry and Transcribe again start more), so two write-ups on the same non-dictation model can run at once. The meeting slot's lock is let go between chunks. Before this job the slot was freed only by the unload timer, and every chunk bumped `unload_gen`, so a write-up still running kept it loaded. Now the first write-up to finish drops the model between the other's chunks, and that write-up's next chunk reloads it. That costs a full load, not lost words. The slot's lifetime belongs to "no write-up is using it", but the code ties it to "one transcript ended". The comment at :523 now describes the old behaviour.
- experiment: in a session test with meeting notes on Whisper and dictation on Apple Speech, run one meeting chunk, call `s.free_meeting()` as meeting A's `idle` would, run a second chunk as meeting B, and count `loaded` (expected today: Whisper loaded twice). Fix: count write-ups in progress (or bump a meeting generation per chunk) and free only when none is running. At the least, fix the stale comment.

### C8: The comments on the speech thread's panic recovery describe behaviour a shipped build never has: release builds use `panic = "abort"`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/session.rs:95 (`STOPPED` doc: "once the speech thread is gone (a model panicked): every later one fails the same way"), session.rs:170 (`on_speech_later`: "gone only after a panic: the next dictation says so"), session.rs:243 (`busy`: "A slot poisoned by a panic is not a dictation in progress"); src-tauri/Cargo.toml:62 (`panic = "abort"`)
- evidence: in a release build a model panic aborts the whole app, so `STOPPED`, the poisoned-lock match in `busy()` and the `rx.recv()` error path run only in dev and tests. AC32 pins the test behaviour, and this charge doesn't ask to remove it (P4). The comments do tell a reader that Myna survives a model panic and shows an error pill, and the shipped app doesn't. The fresh witness found it (L1). The author's oath assumed unwinding.
- experiment: none (reading). Fix: one line on `STOPPED` saying that release builds abort on panic, so this path is for dev builds and tests.
- precedent: P4 (AC32 pins the behaviour, so only the comments change)

### C9: The warm-up's length is written as a bare `24_000` in the session code and again in the measurement test, which can drift apart
- prosecutor: architecture
- class: quality
- where: src-tauri/src/session.rs:316 (`m.transcribe(&[0.0; 24_000])`), src-tauri/src/runtime.rs:742 (the AC28 measurement test's own `[0.0; 24_000]`), session.rs:314 (`self.second * 60`, the re-warm age)
- evidence: AC28's numbers prove the warm-up only while the `#[ignore]` test warms with the same audio as `ready`. The two copies of `24_000` have no shared name, so a change to one leaves the measurement measuring a different warm-up. `runtime::RATE` exists and would make the 1.5 s visible. The 60 s re-warm age is also a bare literal in the expression.
- experiment: none (reading). Fix: `pub const WARM_UP: usize = 3 * runtime::RATE as usize / 2;` (and a `REWARM_AFTER` constant), used by `ready` and the runtime test.

### C10: At the Settings window's real size the new "Unload model when idle" text is cut off by an ellipsis before it names the cost of Never, and the row has no title tooltip to show the rest
- prosecutor: ui
- class: quality
- where: src/lib/UnloadAfter.svelte:28 (`<span class="desc" id="unload-h">` has no `title`); design/tokens.css:305-306
- evidence: `design/tokens.css:305-306` makes every row description one line (`.prefs .row .desc { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }`), with the comment "the full text goes in the row's title". DESIGN.md:95 also says "one line of description". The rows that already have long text follow this (`src/routes/settings/+page.svelte:305, 347, 355`: `class="desc" title={...}`). The old text ("Loading it again takes a few seconds.") fit on one line. The new text is about 140 characters and spans x=256 to x=984 (~728px) in `exhibits/settings-understand-unload-fresh-never-*.png`. Those exhibits were taken in a 1280px viewport. The Settings window opens at 880px wide and can shrink to 640px (`src-tauri/tauri.conf.json`, label `settings`). In the exhibits the row text gets ~806px at 1280px. At 880px that drops to roughly 400px, so the line cuts off at about "Never keeps it ready, so your words appear soon…". The memory and battery cost, which AC27 and Q6 exist to show, is in the hidden part, and hovering shows nothing. VoiceOver still reads the full text through `aria-describedby`, so this is a visual failure, not an accessibility block. Q6 pins the wording (P4), so the fix is to add `title` with the same string, not to shorten the text.
- experiment: Screenshot Settings › Understand with a fresh database at the settings window's default size (880x520) and at its minimum (640x420), in dark and light. Check whether the "Unload model when idle" description ends in an ellipsis before "memory and saves battery", and whether hovering it shows a tooltip.
- precedent: P4 (only constrains the fix: keep the Q6 text, add the title)
- spec-change: no

### C11: With "Unload model when idle" set to "Right after each use", Myna now loads and warms the model at every launch, every pick and every download, then frees it at once
- prosecutor: ux
- class: quality
- where: src-tauri/src/session.rs:70-86 (`preload` calls `ready` then `schedule_unload`; `launch_load` checks only `ONBOARDED`), src-tauri/src/lib.rs:1715-1720 (launch), lib.rs:133 (`model_select`), lib.rs:224-227 (download thread)
- evidence: Reading. A user who saved 0 chose memory and battery over speed: the Settings text added in this job says "A time frees memory and saves battery". `preload` ignores that choice. 3 s after every launch it loads the model (hundreds of MB, up to 12.6 s of Metal shader compile after an update), runs a 1.5 s warm-up, and `schedule_unload` with 0 frees it straight away (`last.elapsed() >= idle` holds for a zero idle). The same happens after every successful download, even one that has nothing to do with dictation (diarization, an LLM), and after every pick. The first dictation gets nothing from it, because the model is already gone. No AC pins a launch load when 0 is saved: AC24 only says 0 frees the model right after each use. While this load runs, `busy()` is true (see ux-2).
- experiment: A `session.rs` test with `unload_after(&s, 0)`, `onboarded(&s)`, `s.launch_load()`, `drained(&s)`, then wait 50 ms. Expect 1 load, 1 warm-up and 1 free (`l.freed`) with no key press. Fix: `preload` returns early when `models::unload_after` is 0.

### C12: Clicking "Restart to update" during the launch load, or right after picking or downloading a model, says "Finish recording first" when nothing is being recorded
- prosecutor: ux
- class: quality
- where: src-tauri/src/session.rs:240-246 (`busy()` is now true while the slot is locked for a preload or a warm-up), src-tauri/src/lib.rs:1337 (`update::install(&app, s.busy())`), src-tauri/src/update.rs:21 (`BUSY = "Finish recording first"`)
- evidence: Reading. The speech thread holds `transcriber` through the whole preload, which is load plus warm-up: up to about 12.6 s on the first launch of a new build. That is exactly when a user who just installed an update, or who was offered one at launch, clicks Restart. `busy()` reads the lock as a dictation in progress, so the update refuses and tells the user to finish a recording they never started. The same refusal follows a pick in Settings › Understand or the end of a model download. The doc comment on `busy()` still says "Recording, or still turning the last recording into text". The call offer (lib.rs:1067) is held back during the same window too, but it polls every 500 ms, so it only shows a few seconds late. Not pinned by any AC (the spec's Q12 notes that `busy()` is true during these, but says nothing about what the user sees).
- experiment: A `session.rs` test: set `hold_load = true`, `onboarded(&s)`, `s.launch_load()`, wait until the load starts. Then assert `update::can_install(s.busy(), &Downloaded{..}) == Err(BUSY)` while no key was pressed. Fix options: `busy()` counts only a recording or a dictation that was let go (for example a flag `stop` sets), not a preload, or the update waits for the preload rather than refusing it.

## Evidence, phase two


Courtroom: `/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.trial-482-speech-to-text`, fast-forwarded to `bf79cba` (the target's HEAD; only docs moved since `ddc847b`). The experiment tests were appended to `src-tauri/src/session.rs`'s `tests` module, run, then reverted (`git checkout src-tauri/src/session.rs`; tree clean). A copy of the file with the tests is at `/tmp/482-session-with-exp.rs`. Each test asserts what the charge says happens today, so a pass proves the charge.

Run: `cargo test --lib exp_c -- --nocapture` → `test result: ok. 5 passed; 0 failed` (0.11 s).

### C1
- result: proved
- command: built the lib test binary, then two workers ran `target/debug/deps/myna_lib-3ffd2b39c0157db2 session::` 250 times each in parallel (500 full runs of the `session::` filter, 131 tests each, which includes `meeting_session::`). Meanwhile `CARGO_TARGET_DIR=/tmp/482-load-target{,2,3} cargo build --lib` ran as a second cold build, restarted twice so the load covered the whole run. Script: `/tmp/482-stress/run.sh`, logs `/tmp/482-stress/out{1,2}.log`.
- decisive output (of 500 runs):
  ```
  11 session::tests::two_dictations_in_a_row_paste_in_order_and_never_run_at_once ... FAILED   (session.rs:1577)
   8 session::tests::a_dictation_a_meeting_chunk_and_a_warm_up_each_count_as_the_last_run ... FAILED   (session.rs:1743, left: 2 right: 1)
  ```
  All 11 AC4 failures are the reorder:
  ```
  left: [24000, 32000, 16000]
  right: [24000, 16000, 32000]
  ```
  So the 2 s dictation (sent second) was transcribed before the 1 s one, which confirms the race between the two `stop` threads. The AC16 failures are a second warm-up: the 200 ms sleeps against the 300 ms "minute" drift past it under load.
- Under the same load, these also failed once each: `a_key_press_warms_the_model_again_after_a_minute_without_a_run` (AC15, filed as C13), `a_dictation_during_the_idle_time_restarts_the_wait` (session.rs:1165, left 1 right 0), `the_model_is_never_freed_mid_dictation` (session.rs:1149, left 1 right 0), and `meeting_session::tests::transcribe_again_that_cant_replace_the_file_writes_nothing_to_the_database` (meeting_session.rs:1004). `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed 49 times (meeting_session.rs:1047, left 4 right 3). That test is untouched by this diff (blame: commit 2ab7b9a8), so it is a timing flake that was there before the job, and no charge is filed for it here. No run hit the 120 s per-run alarm (no hang).

### C2
- result: proved (reading)
- `tests/tauri.ts:24`: `if (cmd === "stt_unload_get" && !(cmd in h)) return 300;`
- `src-tauri/src/models.rs:446`: `const UNLOAD_DEFAULT: i64 = -1; // Never ...`, returned by `unload_after` when nothing is saved (models.rs:450).

### C3
- result: proved
- test `exp_c3_c5_unrelated_download_loads_dictation_into_an_empty_slot`, part 1: `session("hold")`, `onboarded`, `unload_after(&s, 60)`, nothing loaded, then `s.preload()` (as a download of an unrelated model does) and `drained`.
- output: `C3 loaded=["apple-speech"] heard=[24000]`. The dictation model was loaded and warmed although nothing dictation-related was downloaded.

### C4
- result: proved
- test `exp_c4_deleted_dictation_model_stays_loaded`: Whisper picked and loaded by `launch_load`, then its folder removed and `crate::forget_model` called (what `model_delete` does). `active_stt()` is now `apple-speech`. After 50 ms and a drain:
- output: `C4 slot=Some("whisper-large-v3-turbo") loaded=["whisper-large-v3-turbo"] freed=[]`. The deleted model stays in the slot under the Never default, and the default that takes over is not preloaded.

### C5
- result: proved
- same test, part 2: `launch_load` → loaded, then `unload_after(&s, 60)`, `*s.transcriber.lock().unwrap() = None`, `s.preload()`, `drained`.
- output: `C5 loaded=["apple-speech", "apple-speech"] heard=[24000, 24000]`, one more load and one more warm-up from an unrelated download.

### C6
- result: proved
- test `exp_c6_c12_busy_during_launch_load_with_nothing_recording`: `onboarded`, `hold_load = true`, `launch_load`, wait until the load starts, `recording` is `None`.
- output: `C6/C12 busy=true can_install=Err("Finish recording first")`. `busy()` became false again once the load was released (asserted).

### C7
- result: proved
- test `exp_c7_one_write_up_ending_frees_the_meeting_model_another_uses`: meeting notes on Whisper, dictation on Apple Speech. Chunk (meeting B), then `s.free_meeting()` (meeting A's `idle`), then chunk (meeting B).
- output: `C7 loaded=["whisper-large-v3-turbo", "whisper-large-v3-turbo"] freed=["whisper-large-v3-turbo"]`. Whisper was loaded twice. The stale comment is at `meeting_session.rs:523` as charged.

### C8
- result: proved (reading)
- `src-tauri/Cargo.toml:58-62`: `[profile.release]` … `panic = "abort"`. The comments at session.rs:94-95 (`STOPPED`), :170 (`on_speech_later`) and the `busy` comment ("A slot poisoned by a panic…") describe recovery that only a dev or test build reaches.

### C9
- result: proved (reading)
- `session.rs:316` `run(slot, |m| m.transcribe(&[0.0; 24_000]))`, `runtime.rs:742` `t.transcribe(&[0.0; 24_000])`, `session.rs:314` `self.second * 60`. There is a third copy in the test fake (`session.rs:706`, `audio.len() == 24_000`), plus `warm_ups()` (`**n == 24_000`). `runtime::RATE = 16_000` exists (runtime.rs:11).

### C10
- result: proved at the default size 880x520; disproved at the minimum 640x420
- command: a throwaway `tests/exhibits.spec.ts` with a scratch config on port 1437 (vite `--strictPort`), fakes: `MODELS`, `stt_unload_get: -1` (fresh database), `storage_status`. Viewport set to each size, Understand opened, the description hovered, screenshot taken. Spec and config deleted afterwards.
- output:
  ```
  C10 880x520 dark  {"title":null,"parentTitle":null,"clientW":406,"scrollW":729,"overflow":"ellipsis","ws":"nowrap"} truncated=true
  C10 880x520 light {"title":null,"parentTitle":null,"clientW":406,"scrollW":729,"overflow":"ellipsis","ws":"nowrap"} truncated=true
  C10 640x420 dark  {"title":null,"parentTitle":null,"clientW":352,"scrollW":352,"overflow":"ellipsis","ws":"normal"} truncated=false
  C10 640x420 light (same as dark)
  ```
  At 880x520 the screenshot shows "Never keeps it ready, so your words appear sooner. A time frees mem…": the memory and battery cost is cut off, and no `title` is set on the description or any parent, so hovering shows no tooltip. At 640x420 the narrow layout switches the row to `white-space: normal`, and the full text wraps over three lines with the select below it, so nothing is cut off there.
- exhibits (in the witness pack, untracked): `docs/factory/482-speech-to-text-on-its-own/exhibits/settings-understand-unload-880x520-dark.png`, `-880x520-light.png`, `-640x420-dark.png`, `-640x420-light.png`.

### C11
- result: proved
- test `exp_c11_unload_zero_launch_loads_warms_and_frees`: `unload_after(&s, 0)`, `onboarded`, `launch_load`, `drained`, sleep 50 ms.
- output: `C11 loaded=["apple-speech"] heard=[24000] freed=["apple-speech"] pasted=[]`: one load, one warm-up and one free, with no key press.

### C12
- result: proved
- same test as C6: `update::can_install(s.busy(), &State::Downloaded{..})` == `Err("Finish recording first")` while the launch load runs and nothing records.

### C13: The AC15 re-warm test also fails under load, because a 5 ms test second makes a "minute" 300 ms and the test's own gaps are timed against it
- prosecutor: evidence
- class: quality
- where: src-tauri/src/session.rs:1720-1728 (`a_key_press_warms_the_model_again_after_a_minute_without_a_run`)
- evidence: in the C1 stress run (500 runs of `session::` in parallel with a cold `cargo build`), it failed once at session.rs:1727 with `left: [24000, 16000, 24000, 16000, 24000, 16000]` and `right: [24000, 16000, 24000, 16000, 16000]`. The third dictation got a warm-up of its own, because under load more than 300 ms passed between the end of the second run and the third key press. That is the same cause as AC16 in C1, and the builder's oath (assumption e) foresaw it. A gate run on a busy machine can fail on it with nothing broken.
- experiment: the C1 stress run above, done. Fix direction: with a test second of 5 ms or more, make the "under a minute" gaps small against 300 ms, or set `last` directly instead of sleeping.

## Processes left running
None. The stress workers and the three load builds have finished, and their target dirs are deleted. The vite server on 1437 was stopped by Playwright.

## Rebuttal


### C1
no rebuttal. The phase-two stress run reproduced the reorder (11/500) and the extra warm-up (8/500). My oath, assumption (e), predicted exactly this.

### C2
no rebuttal. `tests/tauri.ts:24` still returns 300, and `models.rs:446` makes the default -1.

### C3
no rebuttal. AC11 (spec.md:68) says "A download of a model that is not the dictation model loads nothing", and test `exp_c3_c5_…` printed `loaded=["apple-speech"] heard=[24000]`.

### C4
no rebuttal. Test `exp_c4_…` showed the deleted model still in the slot and the model that takes over not preloaded.

### C5
no rebuttal. This is the same defect as C3. Test output: `loaded=["apple-speech","apple-speech"]`.

### C6
Partial rebuttal. The change of meaning was an agreed design decision. design.md:27 says: "`busy()` is then true during a launch load and a warm-up too, so its two readers (the call offer and the update install, in `lib.rs`) treat those seconds as a dictation". Enrich recorded it in questions.md:100 (Q12). So the conflation is in the spec pack and the build did not invent it. The stale `busy()` doc comment and the missing test both still hold, so on those points: no rebuttal.

### C7
Partial rebuttal. Freeing the meeting slot when a transcript ends is what the spec asks for. spec.md:33 says "frees it when that meeting's transcript is done", and AC22 (spec.md:89) and AC31 (spec.md:108) say the same. design.md:49 accepts the effect this charge describes: "A second transcript running at that moment loads its model again on its next chunk; the slot lock keeps that safe." The stale comment at meeting_session.rs:523 ("the model idles out like after a dictation") does hold. On the comment: no rebuttal.

### C8
no rebuttal. `Cargo.toml:62` sets `panic = "abort"`, so the comments describe a recovery that only dev and test builds have.

### C9
no rebuttal. The literal `24_000` appears at session.rs:316, at runtime.rs:742 and in the test fake.

### C10
no rebuttal at 880x520, where `clientW 406 < scrollW 729` and there is no `title`. At 640x420 the charge is already disproved by its own evidence.

### C11
no rebuttal. Test `exp_c11_…` showed one load, one warm-up and one free with a saved 0 and no key press.

### C12
Partial rebuttal. The rebuttal is the same as C6's: design.md:27 and questions.md:100 accept that `update::install` treats a launch load or a warm-up as a dictation. The user-facing text "Finish recording first" is still wrong when nothing is recording, and no spec line accepts that. On the text: no rebuttal.

### C13
no rebuttal. This is the same cause as C1's AC16 failure, and oath assumption (e) foresaw it.

## Ruling


C1: guilty
- why: the phase-two stress run failed AC4 11/500 at session.rs:1577 with `[24000, 32000, 16000]` (the reorder from the two `stop` threads racing to send their jobs, session.rs:396–425) and AC16 8/500 at session.rs:1743; the author does not rebut.
- next: fix the order in the code, not only in the test: send each dictation's speech-thread job in release order (for example, queue it on the releasing thread before the `stop` thread does `rec.finish`, `voice::get`, `rules::load`), so AC4's "paste in order" holds by construction. Make AC16's gaps small against the 300 ms test "minute", or set `last` directly in place of sleeping. Prove it with the same 500-run stress under load.

C2: guilty
- why: tests/tauri.ts:24 returns 300 for `stt_unload_get`, while models.rs:446–450 makes the default -1 when nothing is saved; author concedes.
- next: default the fake to -1.

C3: guilty
- why: test `exp_c3_c5_…` printed `loaded=["apple-speech"] heard=[24000]` after a `preload()` with an empty slot, as the unrelated download at lib.rs:226 does; this breaks AC11's "a download of a model that is not the dictation model loads nothing". `preload` (session.rs:183–192) takes no id.
- next: in the download thread, call `preload` only when `m.id` is the active `stt` pick. Add an AC11 test with an empty slot (saved time, slot freed) where an unrelated download loads nothing.

C4: guilty
- why: test `exp_c4_…` printed `slot=Some("whisper-large-v3-turbo") … freed=[]` after the model's files and pick were removed as `model_delete` (lib.rs:247–256) does; the deleted model stays loaded under the Never default and the model that takes over is not preloaded.
- next: end `model_delete` with `s.preload()` (its `load` frees the deleted model and loads the new pick when it is on disk), and free the slot when no dictation model is on disk. Add a test that deletes the loaded dictation model and asserts it is freed.

C5: guilty
- why: same defect as C3, shown from a freed slot: `exp_c3_c5_…` part 2 printed `loaded=["apple-speech","apple-speech"] heard=[24000, 24000]`; the comment at lib.rs:226 ("any other loads nothing") is false.
- next: the same fix and test as C3. One fix closes both.

C6: guilty
- why: test `exp_c6_c12_…` printed `busy=true` during the launch load with nothing recording, and the doc comment at session.rs:243 still says "Recording, or still turning the last recording into text". design.md:27 (Q12, an enrich decision) accepted that `busy()` is true during a load, so the change of meaning was designed. The stale doc comment and the missing test were not.
- next: fix the doc comment to say what `busy()` now covers, and add the `busy()`-during-launch-load test. What `busy()` should mean to its callers is decided under C12.

C7: guilty
- why: only the stale comment is proven: meeting_session.rs:523 says "the model idles out like after a dictation", while `idle` now frees the meeting slot at once. The reload that `exp_c7_…` showed (Whisper loaded twice) is what spec.md:33, AC22 and design.md:49 ask for and accept, so that part is acquitted.
- next: rewrite the comment at meeting_session.rs:523 to say the meeting slot is freed when the transcript ends. Change no code.

C8: guilty
- why: Cargo.toml:62 sets `panic = "abort"` for release, so the recovery that the comments at session.rs:95 (`STOPPED`), :170 and :245 describe runs only in dev builds and tests; author concedes.
- next: one line on `STOPPED` saying that release builds abort on a panic, so this path is for dev builds and tests. AC32's behaviour stays (P4).

C9: guilty
- why: `[0.0; 24_000]` is written separately at session.rs:316 and runtime.rs:742 (plus the test fake), and `self.second * 60` at session.rs:314 has no name, so the AC28 measurement can drift from the real warm-up; author concedes.
- next: a shared `WARM_UP` constant built from `runtime::RATE`, used by `ready`, the runtime measurement test and the fake. Name the 60 s re-warm age as well.

C10: guilty
- why: at the Settings window's default 880x520, phase two measured `clientW 406 < scrollW 729`, `ellipsis`, and no `title` on the description or a parent (UnloadAfter.svelte:28), so the memory and battery cost that AC27 and Q6 exist to show is cut off and hovering shows nothing. At 640x420 the text wraps, so that size is acquitted.
- next: add `title` with the same string to the `desc` span, as the other long rows do (settings/+page.svelte:305). Keep the Q6 text (P4). Retake the AC27 screenshot at 880x520.

C11: guilty
- why: test `exp_c11_…` printed `loaded=["apple-speech"] heard=[24000] freed=["apple-speech"] pasted=[]` with a saved 0 and no key press. `preload` (session.rs:183–192) ignores the saved 0, so each launch, pick and download does a load and warm-up that is freed at once.
- next: skip the launch, pick and download preload when the saved time is 0. That changes AC6 and the spec's "Load at launch" bullet, which load with no exception for a saved 0, so the user decides: (a) no preload when 0 is saved, with AC6 amended, or (b) keep loading at launch with 0 and accept the wasted load.
- spec-change: yes

C12: guilty
- why: test `exp_c6_c12_…` showed `update::can_install(s.busy(), …) == Err("Finish recording first")` during the launch load with nothing recording (session.rs:240–246, lib.rs:1337, update.rs:21). design.md:27 accepts that the update treats a load as a dictation, but no spec line accepts telling the user to finish a recording they never started.
- next: the user picks what Restart does during a preload, which changes what the user sees and the design.md:27 decision: (a) `busy()` counts only a recording or a dictation that was let go, so Restart works during a preload; (b) the update waits for the preload to end and then restarts; (c) keep the refusal with a message that fits, such as "Loading the speech model". Add a test of the chosen behaviour.
- spec-change: yes

C13: guilty
- why: in the same 500-run stress the AC15 test failed at session.rs:1727 with an extra warm-up: under load, more than the 300 ms test "minute" passed between runs. Same cause as C1's AC16 failure; author concedes.
- next: keep the test's "under a minute" gaps small against 300 ms, or set the slot's `last` directly in place of sleeping. Prove it with the stress run.

### Escalated to the user

C11 and C12 carry `spec-change: yes`. No security or compatibility charge was filed. The options for each are in its `next` above.

### Remarks

- `meeting_session::tests::a_stopped_meetings_clock_does_not_refresh_the_next_meeting` failed 49/500 under load (meeting_session.rs:1047). It is older than this job (2ab7b9a8), so no charge was filed, but it can fail the gate on a busy machine.

## Retro

### R12: A number that two places must agree on (a buffer length, a time limit) is a named constant, never a literal written in each place
- severity: should
- paths: src-tauri/src/**/*.rs
- why: the warm-up's `24_000` was written separately in the session, the measurement test and the fake, so the measurement could stop matching the real warm-up
- from: C9
- decision: pending

Skipped: C1 and C13 are about timing races, so they belong with the precedents, not the rules. C2, C7, C8 and C10 are one-off facts that went stale, not habits of writing code. C6 is a doc comment that no longer matches the code, which is the same case as C7.
