## Tier

High. Rows matched (risk.md), with the changed line that matched:

- **High, Stored data:** `src-tauri/src/model_move.rs:3`, "its state is one `setting` row per pair (`model_move_<ONNX id>`)": a new `setting` table key.
- **High, Concurrency:** `src-tauri/src/lib.rs`, `std::thread::spawn(move || { std::thread::sleep(model_move::MOVE_DELAY);` and `model_move::at_launch(&db.lock().unwrap(), ...)`: a new thread and new `.lock()` calls around the model lifecycle.
- **Medium, IPC:** `lib.rs`, two new `#[tauri::command]`s, `model_moves` and `model_move_keep`.
- **Medium, Background work:** the background GGUF download and `runtime::check` after it.
- **Medium, Shared frontend state:** `src/lib/models.ts`, used by onboarding and Settings.

## Testimony

### Author (build.md Round 1, oath)

See `build.md`, Round 1, *Oath*. Not copied here.

### Fresh witness

From the code alone, without build.md. Summarised answers, kept to what bears on the leads:

1. **Architecture.** `model_move.rs` holds the rules: `PAIRS` (one row, `parakeet-tdt-v3` → `parakeet-tdt-v3-gguf`), state in `setting` key `model_move_<from>` (None, `started`, `ready`, `moved`, `closed`, Unknown). `at_launch` in setup, under the db lock, before `Session::new`: `ready` + GGUF installed → one transaction updating `active_model` and writing `moved`; else back to `started`. A setup thread sleeps 30 s, then `in_background` computes models in use with `models::list`, calls `start()` (transaction, rolls back if the models in use changed), drops the lock and calls `model_download`. After `Ok(true)`, `model_download` calls `downloaded`, which runs `runtime::check` with no lock and writes `ready`. `models::list` holds no-pick tasks on ONNX v3 via `model_move::held(conn, "parakeet-tdt-v3")`. New commands `model_moves`, `model_move_keep`; `model_delete` goes through `delete_model`; `forget_model` calls `close`. `ModelList.svelte` gets a `moves` prop on the two Settings lists.
2. **Why.** Switch at launch keeps `session.rs` untouched; reuse `model_download` for progress and Cancel; state in `setting` for compatibility; table-driven for #503. Rejected alternatives: don't know.
3. **Assumptions.** Session resolves its model through `models::list` at use time (unchecked). The check's memory spike is tolerable. `apple::status()` is safe off the main thread. `is_installed` checks sizes only, so a corrupt file of the right size fails the check at every launch forever. **The hold is hard-coded to `"parakeet-tdt-v3"` in `models::list`, not taken from `PAIRS`: a second pair (#503) gets no hold for no-pick tasks.** beta.28 falls back on an unknown saved id (unverified).
4. **Races and failure.** A manual GGUF download already running makes the background `model_download` return "already downloading"; the manual one's hook still checks. Quit at each point leaves `started` or the old/new picks whole. `delete_model` removes files first, then forgets and closes: a failure after the files are gone shows an error and leaves `moved`. **The two Settings lists load offers only on mount, so Keep in one updates the other only on remount.**
5. **Proof.** `cargo test model_move` (~22 tests, incl. the AC14 fault matrix); 7 Playwright tests in `tests/model-move.spec.ts`; in the app, a 30 s download then `moved` after a restart.
6. **Blast radius.** `models::list` (every load and Settings) reads one more `setting` row; `model_download` runs a check after a pair's GGUF download; every delete tries `close`; `runtime_needed` extracted from `download::remove`; `ModelList.svelte` shared by three lists, `moves` only on two.
7. **Not tested.** The `lib.rs` wiring (the 30 s thread, `model_download` from it, the hook, `at_launch` in setup); the unit tests' fake download copies `model_download`'s logic rather than calling it. Real download and real check. Session picking up the switch and hold. The hard-coded hold for a second pair. AC29 against beta.28. Two lists open at once after Keep/Delete. Memory and GPU contention during the check.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree; the author names the rejected alternatives, the witness doesn't know them |
| 3 Assumptions | **L1:** the hold in `models::list` is hard-coded to `"parakeet-tdt-v3"`, not from `PAIRS`; the author says the move is built per pair (Q1). **L2:** a corrupt GGUF file of the catalog size is never fetched again, so the check fails at every launch (only the witness names it). |
| 4 Races and failure | **L3:** the two Settings lists don't share offer state; Q9 (a) says a choice in one closes the line in both. **L4:** `delete_model` removes files, then a failed `forget_model`/`close` leaves `moved` with picks on a deleted model. **L5:** a manual GGUF download already running when the background step fires (author silent). |
| 5 Proof | agree (author 8 Playwright tests, witness counted 7: counting only) |
| 6 Blast radius | agree; the author adds the removed `.btn.danger` rule (**L6:** the confirm Delete's look changes outside this feature) |
| 7 Not tested | **L7:** `lib.rs` wiring, the 30 s thread and the hook inside the real `model_download` (both witnesses); the fake download copies the command's logic. **L8:** `runtime::check` on the real GGUF and memory during dictation (both). **L9:** Session picking up the hold mid-launch (witness). |

## Charges

Panel (tier high, UI touched): evidence, correctness, compatibility, architecture, security, ui, ux, standards. Security and standards found little: security no charges (it checked `model_move_keep`/`model_delete` inputs, SQL binding, the pinned revision and sha256 of the unattended download, logs); standards one.

### E1: The no-pick hold isn't driven by the pair table
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/models.rs:181 (also model_move.rs:63-66)
- evidence: models.rs:181 `let hold = crate::model_move::held(conn, "parakeet-tdt-v3")?;`; model_move.rs:64 `let Some(p) = pair(PAIRS, from) else { return Ok(false) };`. A second pair (#503) would need another edit in models.rs, against "the move takes its pairs from one table" (AC24, design). AC24's test covers launch, background, check and offer for a second pair, but not the hold. Harmless for the one pair that ships now.
- experiment: see C40

### C1: After the move, the offer stays open when the GGUF model is gone, and its Delete removes the model the user is actually on
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/model_move.rs:163-176 (`offers` checks only that `p.from` is installed, never `p.to`); src-tauri/src/models.rs:942 (the fallback to ONNX v3)
- evidence: by reading. In state `moved` the user deletes GGUF v3 on its row. `forget_model` clears the GGUF picks; `close` does nothing (the id is not a `from`). A no-pick task falls through to ONNX v3, now in use again. `in_background` doesn't download again (`moved`, AC12). `offers` still returns `open: true`: both lists say "Parakeet v3 now runs on the faster engine. Delete the older version…", which is false, and Delete on the line (no confirm) removes the only Parakeet the user has, a legacy entry that can't be downloaded again.
- experiment: ONNX v3, put(GGUF), state `moved`, `crate::delete_model` on GGUF v3; assert in_use [V3, V3] and whether `offers` returns `open: true`. Fix: also require `p.to` installed in `offers`.

### C2: The background step takes over a manual GGUF download already running, so the user's own download stops switching them
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/model_move.rs:95-116, 120-129; src-tauri/src/lib.rs:180-181, 222-233
- evidence: by reading. No pick, no state; the user presses Download on GGUF v3 before 30 s. `in_background` computes `before` with GGUF not installed, `start`'s guard passes, `started` is committed; `model_download` returns "already downloading" (logged). When the user's download lands, `held` keeps the task on ONNX for the rest of the launch, against #490's switch-on-landing that AC6 keeps for "no state". Smaller edge: if the manual thread already left the map and is checking, a second no-op install and a second concurrent `runtime::check` of the 739 MB model double memory.
- experiment: no pick, no state; `in_background` with a download returning Err("already downloading"), then put(GGUF) and `downloaded(...)`; assert in_use [V3, V3]. Fix: skip a pair whose `to` is in the downloads map.
- precedent: P4 checked (AC5 covers Download during `started`, not before any state).

### C3: A state read outside the lock is written back without a condition in `downloaded`
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/model_move.rs:136-147
- evidence: by reading. State read under one lock, check unlocked for seconds, `ready` written under a second lock with no `WHERE value='started'`. The user can delete GGUF v3 during the check; the check then writes `ready` with no files. `switch` (model_move.rs:82-83) catches it at the next launch and goes back to `started`, so no wrong switch was found; the guard sits in another function.
- experiment: none. Fix: conditional write.
- precedent: P6

### C20: Going back to v0.0.2-beta.28 after the switch moves meeting notes off ONNX v3 and onto voice typing's model, though ONNX v3 is still on disk
- prosecutor: compatibility
- class: compatibility
- where: src-tauri/src/model_move.rs:90 (the `UPDATE active_model` covers `meeting_stt` too); beta.28 `models::list`: `usable(saved).or(fallback)`, fallback = voice typing's active for MEETING_STT
- evidence: by reading. Voice typing saved `whisper-small`, meeting notes saved `parakeet-tdt-v3`. After `at_launch`, meeting_stt = `parakeet-tdt-v3-gguf`; beta.28 doesn't know it and returns voice typing's `whisper-small`, never ONNX v3. Nothing locks out or errors (not a breach of AGENTS *Compatibility*), but verify.md AC29 records "falls back to voice typing's pick" as a pass without saying it's a different model, and spec item 3 and the wiki leave it unstated. #490 can already reach this state by a manual pick; #491 writes it with no user action.
- experiment: beta.28's `list` on rows (stt, whisper-small), (meeting_stt, parakeet-tdt-v3-gguf) with ONNX v3, runtime and whisper-small on disk; expect whisper-small.
- precedent: P4 (AC26 allows the rewrite; low severity; fix is a line in wiki or verify)

### C21: The Dev build, sharing `Myna/models`, can download GGUF v3 there, and an installed #491 build with an empty state then switches a no-pick user mid-launch with no check
- prosecutor: compatibility
- class: compatibility
- where: src-tauri/src/lib.rs:1751-1757; src-tauri/src/models.rs:181/217
- evidence: by reading. Dev (own data folder, shared models) writes `started` in its DB and downloads GGUF into the shared folder. The installed app's DB has state None (launched < 30 s ago, or `start` rolled back), so no hold: its next session load goes to `default && installed` = GGUF, mid-launch, never checked by this DB, and it never gets an offer. Developer-only, narrow window.
- experiment: two DBs sharing one models dir; A state None, no pick, ONNX v3 + runtime; run `in_background` with an installing fake on B; `list` on A returns GGUF with A's `held` false.

### C40: The hold rule is split across two modules that depend on each other; `held` ignores the `pairs` seam, so the hold is the one part a second pair can't use (adds to E1)
- prosecutor: architecture
- class: quality
- where: src-tauri/src/model_move.rs:63-66, 120-129; src-tauri/src/models.rs:181
- evidence: model_move.rs:3 claims to be "the only file that knows the move's rules", but `models::list` decides which id is held and where the hold ranks. `held` reads the global `PAIRS`; every other function takes `pairs`. Dependency runs both ways (models → `held`, model_move → `list`). `start`'s rollback guard works only because `list` reads the uncommitted `started` back through `held`. AC24's second-pair test passes only because its task has a saved pick.
- experiment: in `a_second_pair_moves_the_same_way_under_its_own_key`, drop the saved pick, state `started`, `to` installed and the default; assert in_use stays on `from` (expect fail). Fix: `held_ids(conn)` from model_move; `list` names no id.

### C41: The test fake for the download copies `model_download`'s install-then-hook sequence instead of calling it, so the real wiring is untested
- prosecutor: architecture
- class: quality
- where: src-tauri/src/model_move.rs:303-330 (fake); src-tauri/src/lib.rs:216-228 (real)
- evidence: the fake differs: the real thread returns early on cancel; runs the engine check; is async (returns `Ok(())` before installing); returns `Err` when already downloading (L5), so `in_background`'s error branch never runs in a test. Removing the hook line in lib.rs leaves every model_move test green.
- experiment: delete the `model_move::downloaded` call in lib.rs and run `cargo test model_move`; expect all green.

### C42: The tests for lib.rs's `delete_model` live in model_move.rs
- prosecutor: architecture
- class: standards
- rule: R7 (must) — coordinator's note: R7's severity in CODE_STANDARDS.md is `should`
- where: src-tauri/src/model_move.rs:699-735; src-tauri/src/lib.rs:277-289
- evidence: the two tests call `crate::delete_model` and the close inside lib.rs's `forget_model`; R7 puts a test in the `mod tests` of the file it tests. Optionally call `close` from `delete_model` rather than `forget_model`.
- experiment: none

### C70: The line's Delete error goes into a live region created with its text in it, so screen readers may not announce it, and the list jumps when it appears
- prosecutor: ui
- class: quality
- where: src/lib/ModelList.svelte:109, 199-201
- evidence: exhibits settings-models-delete-error-*.png: the list moves down ~14px. The other `.err` lines here and in Traces, History, AiLog, Correct are always in the DOM with a reserved min-height. AC21 met visually.
- experiment: none (optional VoiceOver)

### C71: In a narrow window the offer size breaks across lines ("710" / "MB?")
- prosecutor: ui
- class: quality
- where: src/lib/ModelList.svelte:109; src/lib/models.ts:20
- evidence: exhibits/settings-move-offer-light.png. Fix in the line only: a non-breaking space or a nowrap span.
- experiment: none

### C72: The line's Delete button is announced only as "Delete", unlike the row's
- prosecutor: ui
- class: quality
- where: src/lib/ModelList.svelte:110 (compare :143)
- evidence: by reading; suggests an aria-label naming the model and size, visible text unchanged (P4).
- experiment: none

### C80: The list's footer says "A model downloads only when you ask", which this change makes false
- prosecutor: ux
- class: quality
- where: src/lib/ModelList.svelte:162 (unchanged line)
- evidence: exhibits show the footer under the list; during the unattended 739 MB download the GGUF row shows progress and Cancel above it, with nothing saying why. Fix: copy only.
- experiment: screenshot the voice typing list while the download runs (state `started`).

### C81: The user's Cancel of the unattended download is never respected: it starts again, from zero, at every later launch
- prosecutor: ux
- class: quality
- where: src-tauri/src/model_move.rs:321, 406
- evidence: AC3 and the failure model retry a cancelled download with no limit; no resume. A user who cancels (metered link, full disk) gets it again 30 s into every launch; the only way out is another model for both tasks. Q6 is an open default, not an owner answer.
- experiment: none
- spec-change: yes

### C82: The line's Delete removes files that can't be downloaded again, with no confirm, and its buttons sit in the opposite order from the row's confirm
- prosecutor: ux
- class: quality
- where: src/lib/ModelList.svelte:110-111
- evidence: the line reads [Delete][Keep]; the row's confirm reads [Keep][Delete]. The copy never says the files can't be downloaded again. Q8's "the line needs no second step" is an open default.
- experiment: none
- spec-change: yes

### C83: The line's name and size don't match the rows it is about
- prosecutor: ux
- class: quality
- where: src-tauri/src/model_move.rs:20; src/lib/ModelList.svelte:109, 126, 143
- evidence: the line says "Parakeet v3 … free 710 MB"; the rows say "Parakeet TDT v3" and "Parakeet TDT v3 (ONNX) · Older version · 670 MB", and the row's Delete frees the same 710 MB.
- experiment: none
- spec-change: yes

### C84: The line's buttons have no accessible names, and focus is lost after either press
- prosecutor: ux
- class: quality
- where: src/lib/ModelList.svelte:110-111
- evidence: row buttons name their model; the line's are bare. After Keep or a working Delete the focused button is removed and focus goes to the body.
- experiment: tab to Keep, press Space, read `document.activeElement`; list the page's button names.

### C90: The tests of the new `delete_model` in lib.rs live in model_move.rs, not in lib.rs's `mod tests`
- prosecutor: standards
- class: standards
- rule: R7 (should)
- where: src-tauri/src/model_move.rs:699, 720 (calls at :710, :729)
- evidence: lib.rs has its own `mod tests` (:1913) that already tests `forget_model`. Two readings: the code under test is in lib.rs (A), or the behaviour pinned is the move's close (B). The AC6 test at model_move.rs:475 exercising the hold in `models::list` is the same kind of case.
- experiment: none

### Leads not charged

- L3 (two lists): ui, ux and architecture each found only one list is mounted at a time and each mount reloads offers, so a choice in one closes the line in both. No charge.
- L4 (`delete_model` partial failure): correctness found no wrong state; a second Delete recovers. No charge.
- L6 (`.btn.danger`): ui found the removed scoped rule made the confirm Delete red text on a red fill (about 1.1:1); removing it is a fix. No charge. (Meeting.svelte:769 has the same rule, outside this diff.)
- L9 (Session mid-launch): correctness found Session asks `list` on every use and nothing changes a no-pick model mid-launch apart from C2. No charge.
- L2, L8: untested real-model behaviour; the file is sha256-checked at download; no charge.

### E2: The line's buttons are named only "Delete" and "Keep", and the line's arrival isn't announced
- prosecutor: evidence
- class: quality
- where: src/lib/ModelList.svelte, the `.move` line's buttons
- evidence: the page's button names: Back, Forward, Understand, Delete [line], Keep [line], Remove Parakeet TDT v3, Delete Parakeet TDT v3 (ONNX), Download Whisper large-v3-turbo, Add model. `.move` has role=null aria-live=null label=null (its error span has role=status).
- experiment: run (Playwright, see C84)

## Experiments (phase two)

Run by Evidence in its worktree `trial-491` at the job branch's `94a0ceb`, with throwaway tests removed afterwards.

| Charge | Result | Output |
|---|---|---|
| C1 | proved | `in_use=[parakeet-tdt-v3, parakeet-tdt-v3] offers=[Offer { from: "parakeet-tdt-v3", …, open: true, frees: 709825110 }] state=moved` after `delete_model(GGUF)`. `forget_model` calls `close` by `from`, so deleting the GGUF never closes the line; `offers` doesn't check `to`. |
| C2 | proved | `state=ready in_use=[parakeet-tdt-v3, parakeet-tdt-v3]` after a background ask that returned "already downloading" and the user's own download landing. `started` isn't rolled back when the ask fails. |
| C20 | proved (reading) | beta.28 `models.rs:194-209`: meeting_stt's unknown saved id gives `None`, then `.or(fallback)` = voice typing's `whisper-small` (line 203) before the default (205). AC29 holds as written; the meeting model changes in the older build. |
| C21 | proved | `B state=ready A state=None A held=Ok(false) A in_use=[parakeet-tdt-v3-gguf, parakeet-tdt-v3-gguf]`: DB A switched during its launch. (A first run hung on a bug in the scratch test itself, which held DB A's lock inside `eprintln!` args; killed, fixed, reran in 0.03 s.) |
| C40 | proved | `held(second pair, started)=Ok(false)`. No catalog model other than ONNX v3 is a no-pick fallback, so this shows the hold missing, not a model in use changing (same finding as E1). |
| C41 | proved | With the `model_move::downloaded` call removed from `model_download`: `cargo test --lib model_move` → `ok. 23 passed; 0 failed`. Restored. |
| C80 | screenshot | `exhibits/settings-models-move-downloading-{light,dark}.png`: state `started`, ONNX picked, the GGUF row at 37 % with Cancel, no line and no other sign of the move; the footer says a model downloads only when you ask. |
| C84 | proved | After Space on the line's Keep: `activeElement: BODY`, line count 0. |

## Rebuttal

By the author witness (the builder), with evidence only.

- **E1:** partial. design.md:34: "The hold applies to the v3 pair only, because only ONNX v3 has a fallback in `list` (#490, Q21)". AC24 (spec.md:96) asks the second-pair test to cover launch, background, check and offer, not the hold. Concedes #503 would need an edit at models.rs:181.
- **C1:** no rebuttal (proved by the experiment).
- **C2:** no rebuttal (proved by the experiment).
- **C3:** partial. A stale `ready` with no GGUF files goes back to `started` at the next launch and changes no pick (model_move.rs:82-83); test `the_launch_step_changes_no_pick_unless_ready_with_the_gguf_files` (model_move.rs:544, case `(Some("ready"), false, Some("started"))` at :547): `test result: ok. 1 passed`. Concedes the write has no condition.
- **C20:** partial. AC26 (spec.md:103) allows rewriting `active_model.model_id` "from one catalog id to another that #490 already saves"; AC29 (spec.md:106) asks only that beta.28 "returns no error", confirmed. Concedes the meeting fallback and that the wiki and verify.md don't say so.
- **C21:** no rebuttal (AGENTS.md:87 confirms Dev shares `Myna/models`).
- **C40:** partial, as E1 (design.md:34); the experiment notes no model in use changes. Concedes the two-way dependency and that `held` ignores `pairs`.
- **C41:** no rebuttal (proved).
- **C42:** severity only: R7 is `should` (CODE_STANDARDS.md:45-46). No rebuttal on placement.
- **C70, C71, C72, C80:** no rebuttal.
- **C81:** the spec requires it: failure model (spec.md:48) retries "a download the user cancels" at a later launch; AC3 (spec.md:60) asks again at the next launch, also after 5 failed launches; Q6's recommendation (questions.md:51), taken as a default, "once per launch, with no limit". Q6 is an open default the owner can change.
- **C82:** the order is in the spec (spec.md:35, `[Delete] [Keep]`); the missing confirm is Q8's recommendation (questions.md:79), taken as a default. No rebuttal on the copy not saying the files can't be downloaded again.
- **C83:** the wording is in the spec (spec.md:35, tested by AC18, spec.md:85); 710 MB follows Q7 (a), taken as a default; AC22 (spec.md:89) requires "Older version · 670 MB".
- **C84:** no rebuttal (proved).
- **C90:** severity only, as C42.
- **E2:** no rebuttal.

## Ruling

By the judge agent (opus), from the charge blocks, experiments and rebuttals only. Verbatim in substance:

- **E1: acquitted.** No wrong output in the build that ships: the charge itself says "harmless for the one pair that ships now", and design.md:34 limits the hold to the v3 pair. The maintainability concern is ruled under C40.
- **C1: guilty (correctness).** The experiment proves it: after `delete_model(GGUF)`, in_use is [V3, V3] and `offers` still returns `open: true`. `offers` (model_move.rs:163-176) checks only `p.from`, and `close` is keyed by `from`, so the line claims a move that no longer holds, and its Delete, with no confirm, removes the only Parakeet left, a legacy entry that can't be downloaded again. Next: also require `p.to` installed in `offers`; test no open offer after the GGUF is deleted in state `moved`. AC17 gains a no-offer case; not a spec change.
- **C2: guilty (correctness).** The experiment proves it: `state=ready in_use=[V3, V3]` after the user's own no-state download lands. `in_background` (model_move.rs:95-116) writes `started` over a download the user started, so the hold overrides #490's switch-on-landing for the rest of the launch; it also breaks the spirit of AC5. Next: skip a pair whose `to` is already in the downloads map, or installed, before `start`; test no state written and the user on GGUF on landing.
- **C3: acquitted.** The rebuttal has evidence: a stale `ready` with no GGUF files goes back to `started` at the next launch (model_move.rs:82-83), test passes; within the launch `held` treats `ready` as `started` and `offers` ignores both. Next (optional): `WHERE value='started'`.
- **C20: escalated (compatibility, guilty on the evidence).** beta.28 models.rs:194-209 falls back to voice typing's pick before the catalog default, so AC29's wording is false for meeting notes when voice typing has another saved pick. Nothing locks out or errors. spec-change: yes. Recommended: accept; reword AC29, verify.md and the wiki.
- **C21: escalated (compatibility, guilty on the evidence).** `A state=None A held=false A in_use=[gguf, gguf]`: a Dev build sharing `Myna/models` can make the installed app switch a no-pick user mid-launch to a model its database never checked (*Must never happen* 2), developers only; #490 has the same exposure through a manual download in Dev. Recommended: accept and document; no code change.
- **C40: guilty (quality, not blocking).** `held(second pair, started)=Ok(false)`; `held` reads the global `PAIRS`, models.rs:181 hard-codes the id; scoped on purpose by design.md:34. Next: `model_move::held_ids(conn, pairs)`, `list` names no id; with #503 at the latest.
- **C41: guilty (quality, not blocking).** With the hook call removed, all 23 tests pass; the "already downloading" branch is never exercised. Next: a test that fails when lib.rs's call to `model_move::downloaded` is removed, or a fake returning Err("already downloading").
- **C42: guilty (standards R7, `should`, not `must` as cited).** Same finding as C90. Next: move the two tests to lib.rs's `mod tests`.
- **C90: guilty (standards R7, should, not blocking).** R7's "the file it tests" points to lib.rs. Next: as C42.
- **C70: guilty (quality, not blocking).** The list jumps ~14px; the status span is created with its text. Next: keep it in the DOM, reserve its height, set only its text.
- **C71: guilty (quality, not blocking).** "710" / "MB?" split. Next: non-breaking space or a nowrap span.
- **C72: guilty (quality, not blocking).** Bare "Delete". Next: an aria-label naming the model.
- **C80: escalated (quality; the copy change alters what the user sees).** The footer "A model downloads only when you ask" sits under a 739 MB download the user didn't ask for. spec-change: yes. Recommended: change the footer, one line of copy.
- **C81: escalated (spec-change: yes).** Matches the spec (spec.md:48, AC3, the Q6 default; P4), but Q6 was a default, not an owner answer. Recommended: treat a Cancel as a no: stop asking automatically, the row's Download stays the way back; failed and cut downloads keep retrying. Change AC3 and Q6.
- **C82: escalated (spec-change: yes).** Order pinned at spec.md:35, no confirm from the Q8 default (P4); the rebuttal doesn't answer that the copy never says the files can't be downloaded again. Recommended: [Keep][Delete], and say so in the copy; still no second step. Update AC18 and spec.md:35.
- **C83: escalated (spec-change: yes).** Wording pinned by AC18 and spec.md:35, 710 MB from Q7 (P4). Recommended: say "Parakeet TDT v3"; keep 710 MB (what Delete frees). Update AC18.
- **C84: guilty (quality, not blocking).** `activeElement: BODY` after Keep. Next: aria-labels; move focus to the list's heading or first radio after Keep or Delete.
- **E2: guilty (quality, not blocking).** Same finding as C72 and C84. Next: plus `role="status"` or a label on the line container.

Blocking under the verdict rule: C1, C2 (guilty correctness); C20, C21 (guilty compatibility, escalated, block until the owner rules). No unproven charge, no guilty `must` standards charge.

Precedents: P4 applied to C81, C82, C83 (3 hits). Proposed **P9** (from C1): a notice or offer shown from a stored "done" state never checks that the thing the state is about is still there, so it claims something false and its action works on the wrong premise. detect: a UI offer or line derived from a persisted state alone; check it re-checks the target's presence as well as the source's. paths: `src-tauri/src/**`, `src/lib/**`.

