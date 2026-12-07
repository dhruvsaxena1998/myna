---
tier: high
blocking: [C18, C19, C22]
charges:
  C18: guilty
  C19: guilty
  C20: guilty
  C21: guilty
  C22: guilty
  C23: acquitted
  C24: acquitted
  C25: guilty
  C26: guilty
  C27: guilty
  C28: guilty
  C29: guilty
  C30: guilty
  C31: guilty
  C32: guilty
  C33: guilty
  C34: acquitted
---

## Verdict

Tier high. Blocking: C18, C19, C22. Trial 1's C1 to C5 are fixed. C18, C19, C30 and C31 carry `spec-change: yes` and go to the owner.

- C18: a Local pick that couldn't be saved is lost on Try again and at launch, and the Endpoint default writes the meeting up (correctness).
- C19: the same, proved by experiment (correctness).
- C22: `give_way` clears the pill after a newer meeting's question was shown (correctness).

## Tier

**High** (retrial of trial 1). Target: the round 2 diff, `6f8eb43..HEAD`, with trial 1's blocking charges C1 to C5. Rows of `risk.md` the new lines match:

- Stored data (high): `stt::picked` now returns a `Result`; `ai.rs` serializer shared for `meeting_stt_endpoint` and `meeting_stt_offer`.
- Concurrency (high): `MeetingSession::ask` (was `offer`), `choose` and the call-offer path that ends the pending question, in the meeting session lifecycle.
- IPC (medium): the renamed command for the saved Endpoint, and the main window's countdown row.
- Browser extension (medium): `extension/tokens.css`.

Panel: correctness, compatibility, architecture, security, evidence, ui, ux, standards.

## Testimony

### Author witness (build.md Round 2, oath)

1. **Architecture:** Before, `choose` wrote the pick with `stt::keep`, logged a failure, and called `write_up(id, None, true)`. `write_up` then read `stt::picked` (`.ok().flatten()`) and fell back to the default. Now `choose` calls `write_up(id, With::Pick(pick), true)`, and the write-up thread resolves that pick with `stt::resolve` under the database lock (a Keychain read for an Endpoint). If `keep` fails, `World::pick_unsaved` emits `meeting-stt-unsaved` `{ id, error }`, which `main/+page.svelte` keeps in `unsaved[id]` and passes to `Meeting.svelte`. `retry`, `resume` and the countdown's end use `With::Own`: `stt::picked` returns `Err` on a read error, which becomes `Transcriber::Unavailable(reason)`. `retry_local` and `again` use `With::Ready`. In `watch_calls` (lib.rs), `Do::Offer` calls `MeetingSession::give_way`, which takes `pending`, emits `meeting-stt-ask` null and writes the meeting up with `With::Own`. `Mac::ask` uses `emit` (every window). The main window stores the payload in `asking`, refreshes the list when it isn't null, and `Meetings.svelte` and `Meeting.svelte` count down from `asking.at`.
2. **Why this approach:** I followed the judge's `next:` for C1 to C3: the pick is resolved on the write-up thread, because `meeting_stt_choose` is a sync command and would otherwise read the Keychain on the main thread. I chose `With` over a closure argument, and over resolving in `choose`, for that reason. Rejected for AC64: writing the warning to the meeting's `note` column. The write that just failed would probably fail too. Rejected for AC62: a new `meeting-notes` state such as "waiting". That would break AC18 ("no transcribing progress is sent") in spirit, and every `meeting-notes` listener would need to learn it. Rejected for C12: the dark theme's `--caution-*` tokens. They measure 3.75:1 over the HUD on a white desktop.
3. **Assumptions:** That `emit` to every window costs nothing extra for windows that don't listen. If it did, the cost is one small event per stop. That the main window stays loaded while hidden (it does today, `onFocusChanged`), so it hears `meeting-stt-ask`. A main window opened fresh during the countdown shows "Writing up your notes… 0%" until the pick, because nothing asks the backend for the pending question. That the HUD behind the badge is at its lightest as `--hud-bg` over white. Vibrancy and blur over a bright wallpaper weren't measured on a real Mac. That a call offer during the countdown always means a new call. `give_way` ends the question on any offer.
4. **Races & failure:** `give_way`, `take` (pick or countdown) and `ask` all take the question under the `pending` lock, so exactly one of them writes the meeting up. AC63's test checks that a later `choose` is refused. If `keep` fails, the write-up still uses the pick (AC64 test). A Try again or launch after that uses the default, which the page warns about. That warning is in memory only and is lost on relaunch (`shortcut:` comment). A read error of `stt_pick` fails the write-up and sends nothing (AC65 test); the meeting offers Try again. An older build is unaffected: no stored data changed in this round. The new tokens are CSS only.
5. **Proof:** `cargo test --manifest-path src-tauri/Cargo.toml --lib -- meeting_session:: stt::` passes. With round 1's code put back (`With::Own` in `choose`, `.ok()` on the read in `picked`, `use_local` without its `feature_set`), six tests fail: the AC64, AC65 and AC31 tests among them. `pnpm exec playwright test tests/calls.spec.ts tests/meetings.spec.ts tests/meeting-stt.spec.ts` passes. `node design/check-contrast.mjs` gives "all contrast checks pass". `pnpm gate` gives `gate passed`, recorded for tree 180010d. Screenshots: `test-results/main-stt-waiting.png`, `meeting-stt-waiting.png`, `pill-stt-badge.png` and `settings-meeting-stt-local-offdevice-{light,dark}.png`.
6. **Blast radius:** `write_up`'s callers: `ask`, `give_way`, `choose`, `retry`, `retry_local`, `again` and `resume`. `stt::picked`'s callers: `write_up` and tests. Every call offer from the watcher now calls `give_way`, which does nothing when no question is pending. `meeting-stt-ask` now reaches the main window and the Settings window too; Settings doesn't listen. The command `meeting_stt_saved` was renamed `meeting_stt_endpoint_get`; its only caller, `MeetingStt.svelte`, and the test fake are updated. The new `--hud-caution-*` tokens are used only by the pill page. `extension/tokens.css` is a copy, as its test requires.
7. **Not tested:** Not test-first. The new tests and the code went in together, because the tests call new API (`give_way`, `pick_unsaved`). I showed that they bite by putting round 1's fallbacks back (6 failing). Not run in the real app: a full disk, a broken `stt_pick` column, a real call during the countdown, or the badge over a real light wallpaper with vibrancy. A main window opened fresh during the countdown doesn't show the waiting text (assumption 3). AC62's list card counts down on a 1 s tick, so it can lag the pill by up to a second. The pill's neutral "Stays on this Mac" badge (`--hud-2` on `--hud-fill`) wasn't changed; C12 charged only the caution badge.

### Fresh witness (from the code alone)

1. **Architecture:** `meeting_session.rs`: a new `enum With { Own, Pick(stt::Pick), Ready(Transcriber) }` replaces `Option<Transcriber>` as `write_up`'s argument. `choose()` calls `write_up(id, With::Pick(pick))`; before, `write_up(id, None)` re-read `stt::picked` and got the setting when `stt::keep` failed. When `stt::keep` fails, `choose()` calls the new `World::pick_unsaved(id, why)`, which `Mac` emits globally as `meeting-stt-unsaved {id, error}`. `write_up`'s thread resolves `With::Pick` or `With::Own` under the db lock; for `Own`, a `stt::picked` `Err` becomes `Transcriber::Unavailable`, so the write-up fails and nothing falls back. `offer()` is renamed `ask()`. New `give_way()` takes `pending`, emits `ask(None)` and writes the meeting up with `With::Own`. `Mac::ask` switched from `emit_to("pill", …)` to a global `emit`. `stt.rs`: `picked()` returns `Result<Option<Pick>, String>` with `.optional()`: no row and a value that doesn't parse are `Ok(None)`, a SQL error is `Err("Couldn't read the meeting's pick: …")`. `lib.rs`: `watch_calls` (500 ms poll) calls `s.give_way()` on `Do::Offer` before emitting `call` to the pill; `meeting_stt_saved` renamed `meeting_stt_endpoint_get`. `ai.rs`: `feature_set` delegates to `save_endpoint`. Frontend: `main/+page.svelte` holds `asking` and `unsaved` (per id, in memory); `Meetings.svelte` shows "Waiting for your pick on the pill · N s" on the busy card with a 1 s tick; `Meeting.svelte` the same with a 250 ms tick plus the unsaved note; the pill ranks `call.state === "offer"` above `choice` and the badge uses new `--hud-caution-text`/`--hud-caution-soft` tokens (design/tokens.css, extension/tokens.css), weight 600; `MeetingStt.svelte` shows a HostPill for the saved Endpoint whenever kept, uses the new command name, Remove is `btn quiet sm`. Also `design/check-contrast.mjs` (HUD over white), `CODE_STANDARDS.md` R4, the two wiki pages.
2. **Why this approach:** Carrying the pick into `write_up` makes the click decide this write-up even when the save fails (Q23, AC64); only Try again and a relaunch lose it, and the page says so. `picked` returning an error stops a failed read turning into the setting; an unparseable value still counts as no pick (AC65). `give_way` on the backend keeps pending state and the write-up consistent (Q21). A global emit is simplest. `unsaved` in memory, marked `shortcut:`. Other alternatives: don't know.
3. **Assumptions:** An unparseable `stt_pick` counts as no pick: a newer Myna that writes a new Pick kind, read by this build, falls back to the default, possibly a cloud Endpoint — the same hole AC65 closes for db errors, by another route. The main window is loaded when `meeting-stt-ask` fires; if it opens or reloads mid-countdown, `asking` stays null and the card says "Writing up your notes… 0%"; a `meeting-stt-unsaved` with no main window is lost. Backend and webview share a wall clock. `Do::Offer` only fires when a new call should win; otherwise the question is cut short silently (intended per Q21). `emit` to all windows is harmless; listeners in Settings and onboarding not checked.
4. **Races & failure:** `give_way` emits `ask(None)` after releasing `pending`, while `ask()` and `take()` emit under the lock (and `ask()`'s comment says that is deliberate). If a stop's `ask(id2)` lands between `give_way`'s take and its `ask(None)`, the pill and main window hide id2's question while its pending entry and countdown live on; the countdown writes id2 up with the default and the user never saw the choice. Narrow window, but it breaks the invariant `ask()` documents. `choose`, the countdown and `give_way` all go through `take()`, so one write-up per meeting (test `a_call_offer_ends_the_question…`). `give_way` runs on the `watch_calls` thread, takes `pending` not the db lock: no deadlock. Crash or quit mid-countdown: `resume` with `With::Own`, the setting. After a failed keep: Try again or launch use the setting (the page warned, in memory only). A failed read fails the write-up and sends nothing. Older builds: no schema change this round; command rename internal; new CSS tokens only.
5. **Proof:** `cargo test` with `meeting_session`: `a_pick_that_cant_be_saved_still_decides_the_write_up_and_the_page_is_told`, `a_pick_that_cant_be_read_fails_try_again_and_launch_and_sends_nothing`, `a_call_offer_ends_the_question_and_the_default_writes_the_meeting_up`, `a_stop_with_nothing_recording_or_whose_save_fails_asks_nothing`; `stt`: the rewritten rule test and the `picked` test. clippy: no new warnings. `pnpm check`. `pnpm test:ui`: meetings.spec "while the pill asks…", calls.spec "a call detected while the question shows wins…", the badge contrast test, meeting-stt.spec HostPill and quiet Remove. `node design/check-contrast.mjs`: no FAIL (not in `package.json` or the gate). `pnpm gate`: not run.
6. **Blast radius:** `stt::picked` signature (callers `write_up`, a test helper). `Mac::ask` reaches every window. `ai::feature_set` is shared by the summary, chat and title setters: behaviour-identical. `meeting_stt_saved` → `meeting_stt_endpoint_get`: only `MeetingStt.svelte` and its fixture. `watch_calls` `Do::Offer` now writes up a pending meeting with the default, maybe to the Endpoint: intended (AC63). Pill ranking change: intended (Q21). `Meetings.svelte`'s tick runs while `asking`. New tokens in both token files; the extension doesn't use them yet.
7. **Not tested:** The `give_way` ask(None)-outside-the-lock race. The real `watch_calls` → `give_way` path. The main window opening or reloading mid-countdown, and `meeting-stt-unsaved` with no main window open. An unparseable or future-kind `stt_pick` falling back to a cloud default. The real global `emit` reaching the main window. `check-contrast.mjs` in no gate row. On-screen look not compared. Whether the trigger and the column rename are faithful stand-ins for a full disk or a real read error: don't know.

## Leads

| Oath | Result |
|---|---|
| 1 Architecture | agree |
| 2 Why | agree (author adds the rejected alternatives) |
| 3 Assumptions | **T2L2:** an unparseable or future-kind `stt_pick` counts as no pick and falls back to the default, possibly the Endpoint (fresh only). **T2L3:** a main window opened mid-countdown shows "Writing up your notes… 0%" (both; AC62). **T2L4:** `give_way` ends the question on any call offer, silently (both). **T2L7:** the global emit reaches Settings and onboarding; listeners unchecked (fresh). |
| 4 Races | **T2L1:** the author says `give_way`, `take` and `ask` all work under the `pending` lock; the fresh witness says `give_way` emits `ask(None)` after releasing it, so a stop's `ask(id2)` in between hides id2's question while its countdown runs. |
| 5 Proof | **T2L6:** the author's gate pass is recorded for tree 180010d; the fresh witness didn't run it. |
| 6 Blast radius | agree |
| 7 Not tested | **T2L5:** the real `watch_calls` → `give_way` path; `check-contrast.mjs` in no gate row. **T2L8:** the pill's neutral "Stays on this Mac" badge (`--hud-2`, 4.14:1 in trial 1) unchanged. Plus T2L1, T2L2, T2L3 untested. |

## Charges

Ids continue after trial 1 (C1 to C17). The prosecutor's own id is in brackets. Charges that two prosecutors filed on the same defect stay separate charges.

Trial 1's blocking charges: C1 to C3 fixed for the write-up the click starts (the rest of the same fallback is C18/C19); C4 and C5 fixed (Evidence, phase zero: each new test red on the old behaviour, green now).

### C18: [COR1] A Local pick that couldn't be saved is lost on Try again and at launch, so the audio goes to the Endpoint default after all (Must never 2, P5)
- prosecutor: correctness
- class: correctness
- where: src-tauri/src/meeting_session.rs:262-266 (`choose`: on a failed `keep` it only calls `pick_unsaved`), with :275 (`retry`, `With::Own`), :323 (`resume`, `With::Own`) and :427-430 (`write_up` resolves `Own` through `stt::picked`, which is `Ok(None)` for the NULL that was never written, so `resolve(.., None)` gives the setting)
- evidence: Found by reading the code. Round 2 fixes the first write-up (`With::Pick`), but the pick lives only in that call. Here is the path. The default is on the Endpoint. The user clicks Local and `keep` fails, so `stt_pick` stays NULL. The Local write-up then fails (model missing or crashed, say), or the app quits partway through a long Local write-up. On Try again (`retry`), or at the next launch (`resume`), the code reads `stt::picked`, gets `Ok(None)`, falls back to the default and sends the meeting's audio to the Endpoint. Must never 2 says in so many words: "Try again on that meeting, and a launch that finishes it, send nothing to the Endpoint either." AC64 and Q23 cover only "these notes". The page's warning string ("Try again and a relaunch would use the default for new meetings") describes the fallback rather than preventing it. That warning is in memory only, so after a relaunch nothing warns at all. P4 doesn't acquit this: no AC or answer in questions.md says Try again may send a Local-picked meeting to the cloud. This is the case P5 asks about first. Possible fixes: keep unsaved picks in an in-memory `id → Pick` map that `With::Own` reads before `picked`, which covers Try again; and/or call `keep` again on the write-up thread once the database works, which covers the launch case. Another option: when the pick wasn't kept, Try again for that meeting offers Local only.
- experiment: Use the `offering(true, LONG, heard)` rig (default on Endpoint). Run `fail.store(true)`, then `let id = stopped(&s); refuse(&s, "stt_pick"); s.choose(id, false).unwrap(); done(&saw_, id);`. Then run `fail.store(false)` and `DROP TRIGGER no_stt_pick`, clear `bodies`, call `s.retry(id).unwrap(); done(&saw_, id);` and assert `bodies` is empty. Expected on this tree: `bodies` is non-empty and `endpoint_of(&s, id) == Some("Cloud")`, so the charge holds. Variant for launch: instead of retry, `UPDATE meeting SET state='recorded'` and call `s.resume()`. Same expectation.
- precedent: P5
- spec-change: yes (what Try again and a launch do for a meeting whose pick wasn't saved, and the page's wording)
- experiment result: Evidence (phase two): confirmed. `T2 RETRY: bodies=1 endpoint=Some("Cloud") picked=None`; `T2 RESUME: bodies=1 endpoint=Some("Cloud") picked=None`. Filed again as C19.

### C19: [T2E1] An unsaved Local pick sends the meeting's audio off the Mac on Try again or relaunch
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs:262-266 (`choose`), :271-277 (`retry`), :321-324 (`resume`)
- evidence: `T2 first: failed=true bodies=0 unsaved=true` / `T2 RETRY: bodies=1 endpoint=Some("Cloud") picked=None` / `T2 RESUME: bodies=1 endpoint=Some("Cloud") picked=None`
- experiment: none
- spec-change: yes. A Local pick that couldn't be kept falls back to an off-device default with no new consent, and the AC64 note only warns about it.

### C20: [COR2] `give_way` emits `ask(None)` after it releases `pending`, so a stop in between can hide the next meeting's question while its countdown runs
- prosecutor: correctness
- class: quality
- where: src-tauri/src/meeting_session.rs:237-243 (`give_way`), against :207-208 (`ask` tells the pill under the lock "so two stops at once can't leave it showing the meeting that lost") and :248-253 (`take` does the same)
- evidence: Found by reading the code. `let p = self.pending.lock().unwrap().take();` drops the guard at the end of that statement, and `self.world.ask(None)` comes after. The order would be: `give_way` takes P1; a `stop` of meeting 2 runs `ask(2)`, which emits `Some(2)` and stores pending 2; then `give_way` emits `None`. The pill and the main window then show no question for meeting 2, and its countdown later writes it up with the default. This is very hard to reach. `watch_calls` only produces `Do::Offer` when `s.recording()` was false at the poll (calls.rs:152), so a recording would have to start and stop between that read and the emit. The outcome is the default, not a Must-never breach. The point is that the invariant `ask` documents is broken, and the fix is one line: emit inside the lock, as `take` does: `let p = { let mut g = self.pending.lock().unwrap(); g.take().inspect(|_| self.world.ask(None)) };`.
- experiment: none. A forced interleaving would only show what the reading already shows. Reachability is the open question, and the reading above answers it.
- experiment result: Evidence (phase two): confirmed by reading (meeting_session.rs:239-241) and a forced run: `asks=[Some(id 1), Some(id 2), None] last=Some(None) pending=Some(2)`. Filed again as C22.

### C21: [ARC1] `give_way` re-implements "end the pill's question" a third time, and its copy drifted: it emits `ask(None)` after releasing `pending`, unlike `take` and `ask`
- prosecutor: architecture
- class: quality
- where: src-tauri/src/meeting_session.rs:237-243 (`give_way`), compare :213-217 (`ask`, the None branch: `pending.take().inspect(|_| self.world.ask(None))` under the lock, with the comment "The pill is told under this lock, so two stops at once can't leave it showing the meeting that lost") and :246-253 (`take`, which emits `ask(None)` under the lock)
- evidence: Three places now take `pending` and tell the pill the question is over. Two follow the invariant that `ask` documents. The new one, `let p = self.pending.lock().unwrap().take(); if let Some(p) = p { self.world.ask(None); … }`, drops the guard at the end of the first statement and emits outside it. This is the structural cause of T2L1: a stop's `ask(id2)` can land between the two lines and be hidden by the stale `ask(None)`. The fix is one line that reuses the pattern already in `ask`: `let p = self.pending.lock().unwrap().take().inspect(|_| self.world.ask(None));`. A temporary's guard lives to the end of the statement, so the emit happens under the lock. Better still, one private `end(&self, id: Option<i64>) -> Option<Pending>` that `take`, `ask` and `give_way` all call, so the rule lives in one place.
- experiment: Correctness owns the race itself. If Evidence runs one: in a test World whose `ask` sleeps 50 ms on `None`, call `give_way` on one thread and `stop` for a second meeting on another, then assert that the last `Saw::Ask` is `Some({id: id2…})` while `pending` holds id2.
- experiment result: Evidence (phase two): as C20.

### C22: [T2E2] `give_way` clears the pill after a newer meeting's question has been shown, so that meeting gets the default without being asked
- prosecutor: evidence
- class: correctness
- where: src-tauri/src/meeting_session.rs:239-241
- evidence: `asks=[Some(id 1), Some(id 2), None] last=Some(None) pending=Some(2)` (forced: `ask(None)` delayed 300 ms)
- experiment: none

### C23: [T2E4] A main window opened while the pill is asking shows "Writing up your notes… 0%" instead of the wait
- prosecutor: evidence
- class: correctness
- where: src/routes/main/+page.svelte:35, :135
- evidence: `ARC4 list: ["Writing up your notes…\n0%"]`, `ARC4 page: "Writing up your notes… 0%"`
- experiment: none

### C24: [ARC4] The main window's `asking` has no initial read, unlike every other piece of live meeting state it shows
- prosecutor: architecture
- class: quality
- where: src/routes/main/+page.svelte:35 (`asking = null`, set only by the `meeting-stt-ask` listener); compare src/routes/main/+page.ts:30 (`meeting_running` loads `running`, which the `meeting-running` event then keeps up to date)
- evidence: The backend's `MeetingSession::pending` is the source of truth, and the codebase's pattern for live session state is a getter command plus an event (`meeting_running` + `meeting-running`). `asking` gets only the event, so a main window that loads or reloads during the countdown shows "Writing up your notes… 0%" for a meeting nothing is writing up. Both witnesses agree (T2L3). AC62 is written for a window that is already open, so this case is outside what the AC pins. Fix: a `meeting_stt_asking` command that returns the pending payload (or none), read in `+page.ts` next to `meeting_running`.
- experiment: In meetings.spec, have the fake `meeting_stt_asking` (once added) return a pending payload at load, emit no event, and assert that the list card says "Waiting for your pick". With today's code, show that a page loaded after the `meeting-stt-ask` emit says "Writing up your notes…".
- experiment result: Evidence (phase two): confirmed; a main window loaded after the emit reads "Writing up your notes… 0%" on the list and the page (exhibits/main-stt-loaded-after-ask-*, meeting-stt-loaded-after-ask-*). Filed again as C23.

### C25: [UI1] The pill's neutral "Stays on this Mac" badge still falls below AA over a light desktop. Round 2 fixed only the caution variant (T2L8).
- prosecutor: ui
- class: quality
- where: src/routes/pill/+page.svelte:276 (`.host :global(.pill)`: `background: var(--hud-fill); color: var(--hud-2)`), rendered at :247 when `choice.off` is false (an on-device Endpoint, such as a local Whisper server)
- evidence: none yet. My own arithmetic from the tokens, not a measurement: `--hud-bg` (rgba(28,28,30,.74)) over white is about #575758. Adding `--hud-fill` (white at .14) gives about #6E6E6F. `--hud-2` (rgba(245,245,247,.72)) over that is about #CFCFD0. That works out to about 3.3:1 for 11px caption text. DESIGN.md asks for 4.5:1. Trial 1 measured `--hud-2` on the bare HUD at 4.14:1. The badge sits on the extra `--hud-fill`, so it is worse. Round 2 edited this same rule (it added `font-weight: 600`) and added a white-desktop check for the caution badge only. `check-contrast.mjs` still doesn't check `hud-2` on `hud-fill`. No exhibit shows the neutral badge on the pill: every pill-stt exhibit uses an off-device Endpoint.
- experiment: Capture the pill's Local-or-Endpoint choice with an on-device Endpoint saved (`off: false`), over a white desktop, light and dark. Measure the "Stays on this Mac" text against its badge background.
- experiment result: Evidence (phase two): 3.26:1 over a white desktop, 6.65:1 over black, 6.15:1 on solid `#1C1C1E` (exhibits/pill-stt-onmac-{light,dark}.png). Filed again as C26.

### C26: [T2E3] The neutral "Stays on this Mac" badge on the pill is 3.26:1 over a white desktop
- prosecutor: evidence
- class: quality
- where: src/routes/pill/+page.svelte:276
- evidence: `{"hud":"rgba(28, 28, 30, 0.74)","bg":"rgba(255, 255, 255, 0.14)","color":"rgba(245, 245, 247, 0.72)","size":"11px","weight":"600","white":"3.26","black":"6.65"}`
- experiment: none

### C27: [UI2] Both new countdowns sit inside `role="status"` and change their text every second, so a screen reader announces "Waiting for your pick on the pill · N s" up to 10 times.
- prosecutor: ui
- class: quality
- where: src/lib/Meeting.svelte:597 (`<p class="say" role="status">`, `now` ticks every 250 ms); src/lib/Meetings.svelte:191-194 (the `section.card role="status"` wrapping the countdown, `now` ticks every 1 s)
- evidence: the markup above. The tests (tests/meetings.spec.ts:182-189) find the countdown by its status role. Existing "Writing up your notes… N%" rows share the pattern, but their text changes with progress, not on a fixed one-second timer.
- experiment: With VoiceOver on, open the Meetings list and then a meeting's page while the pill's choice is showing. Count how many announcements the 10 s countdown makes. Fix idea: keep the live region to the static text ("Waiting for your pick on the pill") and mark the seconds `aria-hidden`, or put them outside the region.
- experiment result: Evidence (phase two): confirmed from the markup on the list, the page and the pill; VoiceOver not run (manual checklist). Filed again as C29.

### C28: [UX1] The new pick countdown sits inside a `role="status"` live region, so VoiceOver reads "Waiting for your pick on the pill · 9 s", "· 8 s" and so on every second, from both the list and the page
- prosecutor: ux
- class: quality
- where: src/lib/Meetings.svelte:192-194 (`<section class="card" role="status">` around the countdown), src/lib/Meeting.svelte:597 (`<p class="say" role="status">Waiting for your pick on the pill · {…} s</p>`)
- evidence: diff lines above; exhibits main-stt-waiting-list-light.png and meeting-stt-waiting-light.png show the ticking number. The app's other live timer, the recording card's clock (Meetings.svelte:180-181), is kept out of a live region on purpose: it uses `aria-label` on the section and no `role="status"`. With the page open, a screen reader user hears up to 10 announcements that interrupt the pill's question they are trying to answer. Expected: announce "Waiting for your pick on the pill" once, and keep the seconds out of the live region (for example `aria-hidden` on the number, or the status text without the count).
- experiment: With VoiceOver on, stop a recording with the main window on the Meetings list and then on the meeting's page, and record how many times the countdown is spoken in the 10 s.
- experiment result: Evidence (phase two): as C27.

### C29: [T2E5] The countdown seconds tick inside `role="status"` live regions on the list, the page and the pill
- prosecutor: evidence
- class: quality
- where: src/lib/Meetings.svelte:192-194, src/lib/Meeting.svelte:597, src/routes/pill/+page.svelte:231 with src/lib/Pill.svelte:92
- evidence: Meetings.svelte:192 `<section class="card" role="status">` wraps line 194 "Waiting for your pick on the pill · {N} s"; Meeting.svelte:597 `<p class="say" role="status">Waiting for your pick on the pill · {N} s</p>`; pill/+page.svelte:231 `<div class="spot" role="status">` wraps Pill.svelte:92 `<time>{pill.left} s</time>`. VoiceOver not run.
- experiment: none

### C30: [UX2] The note "Try again and a relaunch would use the default for new meetings" stays on the page after the notes are written, and makes it sound as if relaunching would change notes that are already done
- prosecutor: ux
- class: quality
- where: src-tauri/src/meeting_session.rs:264 (text), src/lib/Meeting.svelte:505 (`{#if unsaved}`, never cleared), src/routes/main/+page.svelte:136
- evidence: exhibits/meeting-stt-unsaved-light.png: "Your pick couldn't be saved (disk full). These notes use it, but Try again and a relaunch would use the default for new meetings." A relaunch only matters if the write-up is cut off, but the note stays for the rest of the session, including after the write-up finishes and after a Try again that already used the default. It also never names which transcriber the default is, though that is the thing that decides whether the audio leaves the Mac. Expected: name the risk in the person's terms, for example "Your pick (Local) couldn't be saved (…). These notes use it. Try again would use OpenRouter, your setting for new meetings." Drop "relaunch" once the write-up is done. Q23 (b) pins that the page says this, but not the words, so P4 doesn't acquit.
- experiment: Using the AC64 setup (default on Endpoint, click Local, save fails), capture the meeting's page after the write-up finishes and again after a Try again.
- experiment result: Evidence (phase two): confirmed; the note still shows after `meeting-notes` done (exhibits/meeting-stt-unsaved-after-done-*). Filed again as C31.

### C31: [T2E6] The "couldn't be saved" note stays on a finished meeting and still points to Try again, which isn't offered there
- prosecutor: evidence
- class: quality
- where: src/lib/Meeting.svelte:505, src/routes/main/+page.svelte:36
- evidence: `UX2: ["Your pick couldn’t be saved (disk full). These notes use it, but Try again and a relaunch would use the default for new meetings."]`, shown after `meeting-notes` done
- experiment: none

### C32: [ARC2] The C7 rename swapped one name clash for two: `meeting_stt_endpoint_get` reads as the getter of the sibling command `meeting_stt_endpoint` and of the setting key `meeting_stt_endpoint`, but returns neither
- prosecutor: architecture
- class: quality
- where: src-tauri/src/lib.rs:370 (`meeting_stt_endpoint_get` returns `stt::offered`, which reads the key `meeting_stt_offer`); lib.rs:381 (`meeting_stt_endpoint` = make the Endpoint the default); src/lib/MeetingStt.svelte:44
- evidence: The codebase pairs commands as `X_get`/`X_set` on the same thing (`stt_unload_get/_set`, `pill_look_get/_set`, `history_keep_get/_set`, `title_prefs_get/_set`). Here `meeting_stt_endpoint` sets the default and stores `meeting_stt_endpoint` (ai::STT), while `meeting_stt_endpoint_get` returns the saved Endpoint from `meeting_stt_offer`. The default is read by `meeting_stt_get`. A reader who follows the convention gets the wrong key. Trial 1's C7 `next:` asked for a name that "doesn't reuse `saved`". It also wanted the names to stop crossing. Since `MeetingSession::offer` became `ask` (done), "offer" now names only the saved Endpoint on the Rust side: the stored key `meeting_stt_offer` and `stt::offer`/`offered`. `meeting_stt_offered` (or `meeting_stt_offer_get`) would line up command, function and key. The rename is cheap: one command, one caller, one test fake.
- experiment: none

### C33: [ARC3] The countdown of the pill's question is computed in three places and its words are written in two, with two different ticks
- prosecutor: architecture
- class: quality
- where: src/lib/Meetings.svelte:194 and :84-91 (1 s tick); src/lib/Meeting.svelte:597 and :58-65 (250 ms tick); src/routes/pill/+page.svelte:45
- evidence: `Math.max(0, Math.ceil((x.at - now) / 1000))` appears three times. "Waiting for your pick on the pill · N s" appears twice. The list and the page tick at different rates, so at the same moment they can show different seconds (the author's oath point 7: "can lag the pill by up to a second"). `src/lib/meetings.ts` is the shared module that already holds `SttAsk`, `writing` and `clock`. A `left(at, now)` helper there, plus one tick rate, keeps the main window, the page and the pill in step.
- experiment: none

### C34: [ARC5] `design/check-contrast.mjs` runs in no gate row and no script, yet this job adds a rule to it
- prosecutor: architecture
- class: architecture-debt
- where: design/check-contrast.mjs:47-49; package.json and .claude/factory/config.md *Gate* (no reference to it)
- evidence: `grep check-contrast package.json .claude/factory/config.md scripts .githooks` finds nothing. The new rule for the HUD caution badge over a white desktop only runs when someone remembers to run it. This job's badge is also covered in the gate by calls.spec "the off-device badge on the pill uses the HUD caution tokens…", so the job itself isn't exposed. The gap is older than the job. Deeper fix: add `node design/check-contrast.mjs` as a gate row (or to `pnpm test:unit`), so every token change is checked.
- experiment: none

### Leads covered

- T2L1: C20, C21, C22. T2L3: C23, C24. T2L5 (contrast half): C34. T2L8: C25, C26.
- standards: no charges. R4's new text matches Q22 (a) (AC66); R1–R9 hold on the round 2 lines.
- compatibility: no charges. No schema, key or stored-value change in round 2; `feature_set` writes the same JSON through `save_endpoint`; the command rename is in-bundle. T2L2 no charge, P4 (AC53 and the enrich answer pin an unparseable pick as no pick).
- ui: trial 1's C12, C13, C14 fixed; AC62–AC64 render as specified. UI1 (neutral badge contrast, T2L8), UI2 (live region announces every second).
- security: no charges; trial 1's C3 fixed (`choose` passes `With::Pick`, meeting_session.rs:259-268; `picked` returns `Result`, stt.rs:82-88; only production caller at meeting_session.rs:429). No `{@html}`, the Endpoint comes from the backend's `Pending`. T2L1 no security charge (id2 gets the default, no pick overridden; correctness lead). T2L2 no charge, P4 (AC53). T2L4 no charge, P4 (Q21, AC63). T2L7 no charge (local windows only, no secret in payloads). Residual: after a failed save, a later Try again or launch uses the default; owner-accepted (Q23 b), the page warns, in memory only.
- ux: trial 1's C6/C9 (Q20), C10 (Q21), C11 met. UX1 (same as UI2), UX2 (unsaved note wording and lifetime). T2L3 no charge (main window is created at launch and only hidden, tauri.conf.json, lib.rs:1853-1856). T2L4 no charge, P4 (Q21 a).
- architecture: trial 1's C7 half done (`ask` renamed; the command rename crosses names, ARC2), C8 done (ai.rs:871). ARC1 covers T2L1's cause, ARC4 covers T2L3, ARC5 covers T2L5's contrast half. T2L2, T2L4 no charge, P4. T2L6 Evidence's. T2L7 no charge (matches `meeting-notes`, `meeting-running`; no Settings or onboarding listener). T2L8 ui's. P5: `picked` now returns `Err`, the fix P5 asks for.
- correctness: trial 1's C1–C3 fixed for the write-up the click starts (the rest is COR1), C4 and C5 fixed. COR2 covers T2L1. T2L2, T2L4 no charge, P4 (AC53; Q21 a; calls.rs:159-209 marks the recorded call). T2L3 no charge (lib.rs:1853-1856 keeps the main window loaded). T2L5 no charge (`give_way` takes only `pending`, lib.rs:1056-1059). T2L7 no charge (only main and pill listen).

### Evidence, phase two

- Done-checks (phase zero, same tree): `cargo test` 532 passed, 0 failed, 11 ignored; `pnpm check` clean; `test:unit` 66/66; `test:ui` 426/427, the one failure `meeting.spec.ts` "the recording pill shows Recording…" passed 3/3 alone (load flakiness, not charged); clippy no new warnings; `check-contrast.mjs` pass.
- Experiment code reverted; no processes left running.

## Rebuttal

By the fresh witness (no author witness in factory mode), read-only.

#### C18 rebuttal
Partial. I concede the main point.
- What narrows it: the path needs the database to refuse the `stt_pick` write and then work again before Try again or the relaunch. While the database is still failing, `stt::picked` returns `Err` (stt.rs:84-88, "A read that fails is an error, never no pick"). `write_up` then makes that `Transcriber::Unavailable` (meeting_session.rs:427-430), so nothing is sent, as AC65 and Q23 require. The experiment only reached the cloud after it ran `DROP TRIGGER no_stt_pick` to make the database work again.
- Is there an owner ruling? The security witness calls the remainder "owner-accepted (Q23 b)", and the page warns about it (meeting_session.rs:264). But Q23's answer only says "the click passes the pick to the write-up" and "the page also says when the pick couldn't be saved". No AC or answer allows Try again or a launch to send a Local-picked meeting to the Endpoint.
- Why I can't rebut it: Must never 2 (spec.md:41) says in so many words that "Try again on that meeting, and a launch that finishes it, send nothing to the Endpoint either". So P4 does not acquit, and the charge holds.

#### C19 rebuttal
Same as C18. The only narrowing is that the database must recover in between (stt.rs:84-88 returns `Err` while it is still failing). Otherwise the charge stands against Must never 2 (spec.md:41).

#### C20 rebuttal
I rebut the effect, not the defect.
- How hard it is to reach: `give_way` is called only for `Do::Offer` (lib.rs:1056-1058). `Do::Offer` happens only when `s.recording()` was false at that poll (calls.rs:152 `offer && !recording`). So a whole recording of meeting 2 would have to start and stop between meeting_session.rs:239 and :241. The forced run needed a 300 ms delay injected into `ask(None)` to get there.
- The outcome is the owner's own ruling. If it happens, meeting 2's question disappears, the pill shows the call's "Start notes" (lib.rs:1059), and the default writes meeting 2 up. Q21 (a) asks for exactly that while the pill asks: "The call offer wins: the choice ends at once with the default, and the pill shows Start notes" (AC63). No Must-never is breached.
- What I concede: the emit happens outside the lock, unlike `ask` (:210-217) and `take` (:248-253), and the fix is one line.

#### C21 rebuttal
The effect is covered by C20 (Q21 (a) and AC63 give the same outcome, and calls.rs:152 makes the race nearly unreachable). I concede the structural point. Three call sites take `pending` and emit `ask(None)` (meeting_session.rs:217, :239-241, :252), and the new one breaks the invariant that the comment at :210 documents.

#### C22 rebuttal
As C20. This was only reproduced with a 300 ms delay injected into `ask(None)`. In production the window needs a whole recording to start and stop inside it (calls.rs:152, lib.rs:1056-1058). The resulting "default without being asked" is the outcome Q21 (a) and AC63 order when a call is detected during the question.

#### C23 rebuttal
The scenario can't happen in a shipped build.
- The main window is declared in tauri.conf.json:16-23 (`"label": "main"`, `"visible": false`), so it is created and loaded at launch.
- Closing it only hides it (lib.rs:1851-1858, `api.prevent_close(); w.hide()`).
- `grep -rn "WebviewWindowBuilder\|.reload()\|location.reload" src-tauri/src src` finds nothing, so the main window is never re-created or reloaded.
- No question is sent at launch: AC25 and AC50, and `resume` at meeting_session.rs:321-324 calls `write_up` with no `ask`. So every `meeting-stt-ask` reaches a main window whose listener is already registered (src/routes/main/+page.svelte:135). The ux and correctness witnesses dropped T2L3 on the same evidence.
- The exhibit simulates a page load after the emit, which in this app happens only on a dev-tools reload. AC62 covers what the window shows while the choice is showing, and it passes.

#### C24 rebuttal
Same evidence as C23: the main window loads at launch and is never reloaded (tauri.conf.json:16-23, lib.rs:1851-1858, no reload or builder in the code). The case a getter would cover therefore doesn't occur. I concede that adding a getter would follow the `meeting_running` pattern (+page.ts:30). It is a consistency point, not a user-visible defect.

#### C25 rebuttal
No rebuttal. The rule `.host :global(.pill)` (`--hud-2` on `--hud-fill`) is new in this job: it is absent from `git show 58d5030:src/routes/pill/+page.svelte`. The measured 3.26:1 stands. The only mitigation is reach: the neutral badge shows only when the saved Endpoint is on this Mac (`off: false`, meeting_session.rs:214).

#### C26 rebuttal
No rebuttal (as C25).

#### C27 rebuttal
Partial, for the pill only. The pill already ticked inside a live region before this job. At 58d5030, pill/+page.svelte:210 has `role="status"` on the meeting spot. Inside it, the recording clock (`<time>{clock}</time>`, 58d5030 Pill.svelte:79-80) and the call-ended countdown ("Stopping in <time>{pill.left}</time> s", 58d5030 Pill.svelte:90) tick every second. The new pill countdown follows that pattern. For the main window I concede. Meeting.svelte:597 adds a new ticking `role="status"`, and Meetings.svelte:192 puts the new countdown into an existing `role="status"` card. AC62 pins the text and the countdown, not the live region, so P4 does not acquit. VoiceOver was not run by either side.

#### C28 rebuttal
As C27. For the main window I concede: Meetings.svelte:192-194 and Meeting.svelte:597 tick inside live regions, while the recording card's clock stays out of one. AC62 pins only "both counting down".

#### C29 rebuttal
For the pill part, the precedent is pre-existing code. At 58d5030, pill/+page.svelte:210 (`role="status"`) wraps the second-by-second clock and the "Stopping in N s" countdown (Pill.svelte:79-80, :90). For the list and page parts I concede (see C27).

#### C30 rebuttal
Partial. Q23 (b) pins that the page says when the pick couldn't be saved, and AC64's test checks for it (meeting_session.rs:1675). The wording and how long it stays are not pinned. The note being in memory and never cleared is a declared shortcut (src/routes/main/+page.svelte:36, "shortcut: in memory, gone after a relaunch"). That covers losing it, not showing it after the write-up is done. Naming the default and dropping "relaunch" once the notes are done is not something any AC or answer rules out. I concede the wording and lifetime point.

#### C31 rebuttal
No rebuttal beyond C30. The note is never cleared (src/lib/Meeting.svelte:505, src/routes/main/+page.svelte:36), and its wording is not pinned by Q23 (b).

#### C32 rebuttal
Partial. Trial 1 C7's `next:` asked to "Rename the `meeting_stt_saved` command so it doesn't reuse `saved`, together with C16's ruling". That was done: the command is `meeting_stt_endpoint_get` (lib.rs:370), and `saved` is gone from it. Q22 (a) and AC66 allow any last part. So the round met the ruling as written. I concede the new crossing: `meeting_stt_endpoint` (lib.rs:381) sets the default and the `meeting_stt_endpoint` key, while `meeting_stt_endpoint_get` returns `stt::offered`, and the codebase pairs `X_get`/`X_set` on the same thing (lib.rs:477, 489, 608, 1098). No precedent acquits it.

#### C33 rebuttal
Partial. The list's 1 s tick is not new: `setInterval(..., 1000)` was already in 58d5030 Meetings.svelte:87 (the recording clock), so the new countdown reuses it. The page's 250 ms tick is new (Meeting.svelte:58-65 in the diff). The three copies of `Math.max(0, Math.ceil((x.at - now) / 1000))` and the two copies of the string are real. AC5 and AC62 pin the behaviour, not where it lives. I concede the duplication.

#### C34 rebuttal
This is not this job's debt.
- The gate rows in .claude/factory/config.md:45-53 have never included `check-contrast.mjs`, and it has no package.json script. That gap is older than the job: the script dates from 0d185b1 "docs(design): design system, tokens and flow mocks".
- This job adds 3 lines to it (`git diff 58d5030..HEAD --stat`).
- The job's own badge is checked in the gate by tests/calls.spec.ts:162 ("the off-device badge on the pill uses the HUD caution tokens at 600 and reads at 4.5:1 over a white or a black desktop"), which runs under `pnpm test:ui`.
- Evidence phase two records `check-contrast.mjs` passing on this tree.
- The prosecutor's own record says "The gap is older than the job."

## Rulings

By the judge agent (opus), verbatim.

C18: guilty
- why: meeting_session.rs:262-266 records a failed `keep` only through `pick_unsaved`. `retry` (:275) and `resume` (:323) pass `With::Own`, and `write_up` (:427-430) then turns `picked` = `Ok(None)` into the setting for new meetings. The experiment printed `T2 RETRY/RESUME: bodies=1 endpoint=Some("Cloud")`. That breaks Must never 2 (spec.md:41, "Try again on that meeting, and a launch that finishes it, send nothing to the Endpoint either"). Q23 (b) does not allow it, so P4 does not acquit. P5 applies.
- next: Make Try again and a launch honour an unsaved pick. For example, keep an in-memory `id → Pick` map that `With::Own` reads before `picked`, and call `keep` again once the database works. For the case a relaunch loses, fail with the reason instead of falling back. Add the T2 RETRY and RESUME runs as regression tests. Reword the page's note to match.
- spec-change: yes

C19: guilty
- why: Same defect as C18, with the same evidence (`T2 RETRY: bodies=1 endpoint=Some("Cloud") picked=None`, and the same for RESUME). The witness only narrows it: the database has to recover in between (stt.rs:84-88).
- next: As C18.
- spec-change: yes

C20: guilty
- why: At meeting_session.rs:239-241, `let p = self.pending.lock().unwrap().take();` drops the guard before `self.world.ask(None)`. That breaks the invariant the comment at :210 documents and that `ask` (:217) and `take` (:248-253) keep. The forced run showed `asks=[Some(1), Some(2), None] pending=Some(2)`. Reaching it is nearly impossible (calls.rs:152), and the result is the default, not a Must-never breach. The defect is still shown.
- next: Emit under the lock: `let p = self.pending.lock().unwrap().take().inspect(|_| self.world.ask(None));`.

C21: guilty
- why: The cited lines confirm a third copy of "take pending and tell the pill", and it drifted from the other two (meeting_session.rs:217, :239-241, :252). The forced run is the same as C20's.
- next: The C20 one-liner, or a single private helper that `ask`, `take` and `give_way` all call.

C22: guilty
- why: Same defect as C20 (meeting_session.rs:239-241), reproduced with a forced delay.
- next: As C20.

C23: acquitted
- why: The rebuttal shows the case can't happen in a build. The main window is created at launch (tauri.conf.json:16-23, `visible: false`), closing it only hides it (lib.rs:1854 `prevent_close`), and nothing re-creates or reloads it (the grep is empty). No question is sent at launch (`resume` at :321-324 has no `ask`). The exhibit simulates a reload that only dev tools can do.
- next: none

C24: acquitted
- why: The user-visible effect is C23's, and C23 is unreachable (same evidence). What remains is a consistency point with the `meeting_running` pattern, not a defect.
- next: none

C25: guilty
- why: The measured contrast is 3.26:1 over a white desktop (exhibits/pill-stt-onmac-light.png), below the 4.5:1 that DESIGN.md asks for. The rule `.host :global(.pill)` (`--hud-2` on `--hud-fill`, pill/+page.svelte:276) is added by this diff.
- next: Give the neutral badge tokens that reach 4.5:1 over a white and a black desktop, as round 2 did for the caution badge. Add the same white and black assertion to calls.spec and to check-contrast.mjs.

C26: guilty
- why: The same measurement as C25 (`white: 3.26`) on the same line, pill/+page.svelte:276.
- next: As C25.

C27: guilty
- why: The new main-window countdowns tick inside live regions: Meeting.svelte:597 (`<p class="say" role="status">… · N s`) and Meetings.svelte:192-194. The recording clock in the same file stays out of a live region. The pill part follows code older than the job (58d5030 pill/+page.svelte:210, Pill.svelte:79-90), so this ruling covers only the list and the page. VoiceOver was not run, but a polite live region whose text changes every second is announced by design.
- next: Keep the seconds out of the live region on the list and the page, with `aria-hidden` on the number or the count placed outside the `role="status"`. Assert it in meetings.spec.

C28: guilty
- why: As C27, Meetings.svelte:192-194 and Meeting.svelte:597. AC62 pins only that both count down.
- next: As C27.

C29: guilty
- why: Guilty for the list and page parts (as C27). The pill part (pill/+page.svelte:231 with Pill.svelte:92) follows a live-region pattern that predates the job, so it does not count here.
- next: As C27. The pill stays as it is in this job.

C30: guilty
- why: The exhibit (meeting-stt-unsaved-after-done-*) shows the note after the write-up is done. Meeting.svelte:505 `{#if unsaved}` is never cleared, and the text at meeting_session.rs:264 neither names the default nor stops mentioning relaunch. Q23 (b) pins that the note appears, not its words or how long it stays.
- next: Clear the note when the write-up ends, or reword it for a finished meeting. Write the words to match how C18 is resolved, since the current wording describes the fallback C18 removes.
- spec-change: yes

C31: guilty
- why: As C30. The output `UX2: ["Your pick couldn’t be saved …"]` appears after `meeting-notes` done, at Meeting.svelte:505.
- next: As C30.
- spec-change: yes

C32: guilty
- why: lib.rs:370 `meeting_stt_endpoint_get` returns `stt::offered` (the key `meeting_stt_offer`). lib.rs:381 `meeting_stt_endpoint` sets the default. That breaks the codebase's `X_get`/`X_set` pairing on the same thing. AC66 allows any last part, so the spec does not pin this name.
- next: Rename the command to `meeting_stt_offered` (or `meeting_stt_offer_get`), along with its caller in MeetingStt.svelte:44 and the test fake.

C33: guilty
- why: The cited lines show the countdown arithmetic three times (Meetings.svelte:194, Meeting.svelte:597, pill/+page.svelte:45) and the string twice. The page's 250 ms tick (Meeting.svelte:58-65) is new and differs from the list's 1 s tick. AC5 and AC62 pin the behaviour, not where it lives.
- next: Add a `left(at, now)` helper in src/lib/meetings.ts, use it in all three places, and give the main window one tick rate.

C34: acquitted
- why: This is architecture debt older than the job. check-contrast.mjs has never been in a gate row or a script (since 0d185b1), and the prosecutor says so. The job's own caution badge is gated by calls.spec.ts:162.
- next: none

Remarks
- C18 and C30 should be fixed together: once Try again honours the pick, the note's current wording is wrong.
- C24's getter would matter only if the main window ever gets re-created or reloaded. Revisit it then.
- C34 is worth its own ticket: run `node design/check-contrast.mjs` in the gate.
- I checked every cited line against the round 2 tree. I re-ran none of the experiments; the rulings rest on the recorded outputs and exhibits. Nothing was left running.

Architecture debt filed: [#493](https://github.com/dhruvsaxena1998/myna/issues/493) (C34, the contrast check in no gate row).

Precedent proposed (owner to approve): **P6: an event that mirrors state held under a lock is emitted after the lock is released**, so a newer change can be overwritten by a stale event (from C20 to C22). detect: a `.lock()` taken in one statement and an emit or notify about what it held in the next; paths: `src-tauri/src/**`.

## Retro

### R12: A countdown or clock that changes every second stays out of a `role="status"` live region: the live region holds the words, and the seconds are `aria-hidden` or outside it
- severity: should
- paths: src/**/*.svelte
- why: a live region whose text changes every second is announced every second, which drowns the screen reader; the recording card's clock in Meetings.svelte already follows this.
- from: C27
- decision: pending

### R13: A `<thing>_get` command returns what `<thing>` or `<thing>_set` writes, and nothing else
- severity: should
- paths: src-tauri/src/lib.rs
- why: commands are paired `X_get`/`X_set` on one value (`pill_look_get/_set`, `history_keep_get/_set`), so a getter named after another command or key misleads the reader.
- from: C32
- decision: pending

Skipped: C20, C21 (a race: proposed as precedent P6, not a rule); C25, C26 (a contrast value, which `check-contrast.mjs` can enforce, #493); C33 (one duplicated computation); trial 1's R10 and R11 are still pending.
