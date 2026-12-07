## Open

### Q41: Transcribe again while the database refuses the pick

**Blocking:** no — a fault state only; both options send nothing against a Local pick, and changing it later is one line.

**Taken for the build:** (a) Transcribe again goes on, as a click on the pill does: the write-up runs with the choice, and the page shows the note of AC69.

Q40 (a) says Transcribe again fails when the pick file can't be written. It doesn't say what Transcribe again does when the file was written and the database then refuses the pick. On round 8's code it fails with the database's reason. After Q40 the new pick is already in the file and in memory at that point, so it holds for Try again and a launch either way.

- (a) Transcribe again goes on, as a click on the pill does (Q23): the write-up runs with the choice, and the page says "Your pick (…) couldn't be saved: <reason>. Myna still uses it for this meeting." (AC69).
- (b) Transcribe again fails with the database's reason and starts no write-up. Its choice is still the meeting's pick, so a later Try again uses it.

Recommendation: (a). The pill and Transcribe again then behave the same way through the one function, and the user gets the transcript they asked for. With (b), Transcribe again says it failed while its choice has taken effect.

## Answered

### Q1: What happens to the Transcribe with setting?

**Answer:** (b) Keep a "default for new meetings" choice (Local or Endpoint) beside the saved Endpoint; the pill pre-selects that default. (user)

Today Transcribe with is one setting, the Local model or a tested Endpoint, and every meeting uses it; picking Local deletes the saved Endpoint. Options were (a) the setting only sets up the Endpoint the pill offers and every meeting starts on Local, or (b) as answered. The foreman recommended (a).

### Q2: When nobody picks?

**Answer:** (a) The pill shows the choice with a 10 s countdown; a click starts the chosen transcriber at once. (user)

Auto-stop and a hidden pill can end a meeting with nobody watching, so the choice can't wait forever. What starts when the countdown runs out is Q6.

### Q3: Stops that don't go through the pill

**Answer:** (a) Every stop shows the choice on the pill (menu bar, shortcut, live card, the call-ended auto-stop), even with Show the recording pill off. A meeting resumed at launch after a crash shows no choice. (user)

Option (b) was to ask only on a stop from the pill. Transcribe again on the meeting page still moves a meeting to the cloud later. Which transcriber the launch resume uses is Q7.

### Q4: No Endpoint set up

**Answer:** (a) With no tested Endpoint, or one whose provider was removed, the pill shows no choice and the write-up starts at once, as today. (user)

Option (b) was a disabled cloud option with a "Set up in Settings" hint.

### Q5: What the choice says

**Answer:** (a) `Transcribe: [Local] [<provider name>] · 10 s`, the default highlighted, the cloud option with the existing HostPill for audio sent off this Mac. No cost estimate. (user)

Option (b) added an estimated cost, which needs per-model pricing Myna doesn't always have.

### Q6: When the countdown runs out

**Answer:** (a) The pre-selected default starts. (user)

Follows from Q1 (b): the default is what the user chose for meetings they don't think about. Option (b) was Local always.

### Q7: A meeting resumed at launch after a crash

**Answer:** (a) The default for new meetings writes it up, as today. (user)

No choice is shown at launch (Q3). Option (b) was Local always.

### Q8: How it's stored, so older builds stay safe

**Answer:** (a) `meeting_stt_endpoint` keeps meaning "the default": it holds the Endpoint only while the default is Endpoint. The Endpoint the pill offers is saved under a new setting key, so an older build only ever sees the default. (user)

Older builds read `meeting_stt_endpoint` as the transcriber for every meeting; an Endpoint left there while the default is Local would send every meeting to the cloud on an older build (AGENTS.md, *Compatibility*). Option (b), the Endpoint kept in the old key with a new default key, fails that rule.

### Q9: Try again, and a launch, on a meeting whose transcriber was picked on the pill

**Answer:** (a) The meeting keeps its pick: Try again and a launch use it, stored with the meeting in a new nullable column that older builds ignore. (user)

Today Try again on a failed meeting, and a launch that finishes a meeting, both use the setting. After this job the setting is only the default, and a meeting can have a pick that differs from it. Two cases follow:

- The default is Endpoint and the user picks `Local` on the pill. The local write-up fails, or the app dies in the middle of it. Try again, or the next launch, sends the meeting's audio to the Endpoint.
- The default is Local and the user picks the Endpoint. The upload fails. Try again transcribes locally, and the user gets the transcript they wanted to avoid. The chunks the Endpoint already did are kept.

Q7 says the default writes up a meeting resumed at launch, but it was asked about a meeting that never had a pick.

- (a) The meeting keeps its pick: Try again and a launch use it. This needs the pick stored with the meeting (a new nullable column, which older builds ignore).
- (b) Both use the default, as today. Nothing new is stored. The first case above can send audio off this Mac against the pick.
- (c) Try again uses the pick while the app stays open (kept in memory); a launch uses the default, as Q7 says.

Recommendation: (a). It is the only option where a meeting picked as Local never leaves this Mac without a new action by the user.

### Q10: How Settings shows the default and the saved Endpoint

**Answer:** (a) Transcribe with is the default for new meetings; the Endpoint row shows whenever a provider exists, also while the default is Local model; a passing Test saves the Endpoint and leaves the default as the row says, and its words say which happened. (user)

Q1 says Settings keeps a default for new meetings beside the saved Endpoint. It doesn't say how the rows look, or whether a Test that passes changes the default.

- (a) The row Transcribe with stays and is the default for new meetings (Local model / Endpoint), and its description says so. The Endpoint row shows whenever a provider exists, also while the default is Local model, so an Endpoint can be set up only for the pill. A Test that passes saves the Endpoint and leaves the default as the row says: with the row on Endpoint the default becomes that Endpoint, as today; with the row on Local model only the pill offers it. The words after a passing Test say which of the two happened.
- (b) As (a), but a Test that passes always sets the default to Endpoint, as today.

Recommendation: (a). Nothing goes to the cloud by default unless the row says Endpoint.

### Q11: A way to remove the saved Endpoint

**Answer:** (a) A Remove button on the Endpoint row deletes the saved Endpoint and sets the default to Local model; the pill then shows no choice. (user)

Today choosing Local model forgets the Endpoint. After this job it is kept (Q1), so a user with a saved Endpoint gets the 10 s choice after every meeting. The only way to stop it would be to remove the provider, which other features may use.

- (a) A Remove button on the Endpoint row. It deletes the saved Endpoint and sets the default to Local model. The pill then shows no choice.
- (b) No button in this job.

Recommendation: (a).

### Q14: What the meeting's pick stores, and when it is written

**Answer:** The new nullable column is `meeting.stt_pick`. A pick on the pill writes it before the write-up starts, in the JSON form the code already has for `stt::Pick`: `{"kind":"local"}`, or `{"kind":"endpoint","provider":<id>,"model":"<model>"}`. It stays NULL when the countdown ends with no pick. NULL, or a value that doesn't parse, is no pick, and the default is used as today. (enrich)

Q9 (a) says the pick is stored with the meeting in a new nullable column. The Endpoint's provider and model are stored, not only the word "endpoint", so the meeting keeps the Endpoint it was picked with when the saved Endpoint changes later. Every meeting an older build recorded has NULL, so it behaves as today (Q7). An older build doesn't read the column: its Try again and its launch use its setting. Criteria: AC46, AC47, AC50, AC52, AC53, AC56.

### Q15: A pick whose Endpoint can't be used any more

**Answer:** Try again and a launch fail the write-up with the reason and send nothing. They don't fall back to the default, and the meeting offers Try again and Transcribe locally. (enrich)

This is what a default Endpoint that can't be used does today (`Transcriber::Unavailable`), and what AC19 says for a pick on the pill. A fallback to the default could send a meeting somewhere the user didn't pick, which Q9 (a) rules out. Criterion: AC51.

### Q16: The spec said the job adds no migration

**Answer:** Q9 (a) needs one. The job adds one migration step, which only adds the nullable column `meeting.stt_pick`, and the `migrations_only_add` test passes without an edit. AC35, *Must never happen* 6, the *Stored data* row of *Risk* and `design.md` now say so. (enrich)

The spec was written before Q9 was answered. `AGENTS.md`, *Compatibility*, allows a new nullable column, and `storage::open` still opens a database with a higher `user_version`. Builds up to 0.0.2-beta.7 refuse a newer database, as that section already says for every migration. The tier stays high.

### Q17: A default that is Not set while another Endpoint is saved

**Answer:** No choice shows. The write-up starts at once and fails with "Meeting speech-to-text: Not set", as today. (enrich)

It can happen when an older build tested an Endpoint whose provider was then removed, while `meeting_stt_offer` still holds one of another provider (AC33). The choice's payload has only `local` and `endpoint` for the default, so the spec had no answer. Q4 gives it: with an Endpoint whose provider was removed, the pill shows no choice and the write-up starts as today. Criterion: AC45.

### Q18: The design dropped the choice on any `meeting-notes` event

**Answer:** The pill drops the choice only on a `meeting-notes` event for the choice's own meeting. Another meeting's progress leaves it showing, and a new recording covers it for good. (enrich)

A short meeting can stop while an earlier, long one is still being written up. Its progress events would have removed the choice at once, and the user could never pick (Q2, Q3). Criteria: AC42, AC43.

### Q19: Q10 and Q11 had no criteria

**Answer:** Added, as the user answered them: AC57 and AC60 for a passing Test that leaves the default as the row says and for its words, AC59 for the Endpoint row beside the Local model row, AC58 and AC61 for Remove. AC31 now counts Remove among its actions. (enrich)

The spec was written while Q10 and Q11 were open. Remove asks for no confirmation, because one Test brings the Endpoint back; it changes no meeting's pick.

### Q12: Transcribe again and Transcribe locally on a meeting that has a pick [superseded by Q40]

**Answer:** (a) Transcribe again clears the pick when it starts; Transcribe locally leaves it as it is. (user)

Q9 keeps a pick with the meeting for Try again and a launch. It doesn't say what the two other ways to start a write-up do with it. If nothing touches the pick, a Transcribe again with the Local model on a meeting once picked as Endpoint, cut short by a quit, is finished at launch by the Endpoint. Today the default finishes it.

- (a) Transcribe again clears the pick when it starts, so a launch or a Try again after it uses the default, as before this job. Transcribe locally leaves the pick as it is. The criteria are written for this option (AC54, AC55).
- (b) Both record what the user chose there as the meeting's pick, so Try again and a launch always follow the last choice made for that meeting. This changes what happens after a Transcribe again that failed or was cut short, which the spec keeps out of scope.
- (c) Neither touches the pick. A launch can then finish a Transcribe again with an old pick.

Recommendation: (a).

### Q13: The saved Endpoint changes while the choice shows

**Answer:** (a) A pick of the provider's button uses the Endpoint the choice named when the recording stopped. (user)

The choice names a provider. In the 10 s it shows, another Test can pass in Settings and replace the saved Endpoint, or Remove can delete it.

- (a) A pick of the provider's button uses the Endpoint the choice named when the recording stopped. The criterion is written for this option (AC44).
- (b) A pick uses the Endpoint saved at the moment of the click, and is refused when there is none any more.

Recommendation: (a). The user gets the provider whose name is on the button they clicked.

### Q23: The fix for the Local pick that can reach the cloud (trial 1, C1 to C3)

**Answer:** (b) The click passes the pick to the write-up, so it holds whether or not it was saved; a failed read of the pick fails the write-up with the reason instead of falling back; tests for both; and the meeting's page also says when the pick couldn't be saved. (user)

If saving the pick fails, a click on Local is written up with the default, and with the default on Endpoint the audio goes to the cloud. A failed read of the pick on Try again or at launch does the same.

- (a) Fix as the judge says: `choose` passes the pick it holds to the write-up, and a failed read of the pick fails the write-up with the reason instead of falling back. Tests for both.
- (b) As (a), and a failed save of the pick also shows on the meeting's page.

Recommendation: (a). The pick is honoured whether or not it was saved, and nothing falls back.

### Q20: What the main window shows while the pill asks (trial 1, C6 and C9)

**Answer:** (a) The Meetings list shows a row for the meeting and its page says "Waiting for your pick on the pill · N s", both counting down, with no progress bar. (user)

During the 10 s choice the meeting stays `recorded` (AC18). The Meetings list then shows nothing for it (the live card goes, no row replaces it), and its page says "Writing up your notes… 0%" though nothing is being written.

- (a) The list shows a row for the meeting and its page says "Waiting for your pick on the pill · N s", both counting down, with no progress bar.
- (b) As (a), and the page also shows the two buttons (Local, the Endpoint).
- (c) Leave it as built.

Recommendation: (a). It tells the truth without a second place to pick.

### Q21: A call offer while the pill asks (trial 1, C10)

**Answer:** (a) The call offer wins: the choice ends at once with the default, and the pill shows "Start notes". (user)

A call detected during the 10 s countdown has its "Start notes" hidden until the pick or the countdown's end, so back-to-back calls can lose their first seconds.

- (a) The call offer wins: the choice ends at once with the default, and the pill shows "Start notes".
- (b) The choice stays and the call offer waits, as built.
- (c) Both show together on the pill.

Recommendation: (a). Recording the next call matters more than the few seconds left to pick, and the default is what the user set for meetings they don't think about (Q6).

### Q22: What rule R4 means by "domain_verb" (trial 1, C16 and C17)

**Answer:** (a) Reading B: domain first, snake_case; the last part need not be a verb. R4's text says so, and no command is renamed. (user)

R4 says Tauri command names are "`domain_verb` in snake_case". The new commands `meeting_stt_saved` and `meeting_stt_endpoint` end in no verb. Existing commands do the same (`meeting_stt_local`, `meeting_audio`, `summary_model`, `meeting_page`).

- (a) Reading B: domain first, snake_case; the last part need not be a verb. R4's text says so, and no command is renamed.
- (b) Reading A: the name ends in a verb. R4's text says so, the two new commands are renamed (e.g. `meeting_stt_saved_get`, `meeting_stt_use_endpoint`), and existing ones stay until touched.

Recommendation: (a). It is how the codebase already reads the rule, and renaming the old commands is churn for no user.

### Q24: Try again and a launch after a pick that couldn't be saved (trial 2, C18 and C19)

**Answer:** (b) Keep an unsaved pick in memory for Try again and try to save it again at each write-up, and also write it to a small file beside the meeting's recording when the database refuses it; a launch reads that file, so the pick survives a relaunch. (user)

If the database refuses to save a Local pick and then works again, Try again on that meeting, or a launch that finishes it, reads no pick and uses the default. With the default on Endpoint, the audio goes to the cloud, which *Must never happen* 2 forbids. After a relaunch, "no pick" looks the same as "the countdown ran out", so Myna can't tell the pick was lost unless it is kept somewhere else.

- (a) Keep an unsaved pick in memory for Try again, and try to save it again at each write-up. After a relaunch that lost it, the default writes the meeting up, and *Must never happen* 2 gets that one exception.
- (b) As (a), and also write the pick to a small file beside the meeting's recording when the database refuses it. A launch reads that file, so the pick survives a relaunch too. Only a disk that refuses both writes loses it.
- (c) After a pick that couldn't be saved, Try again and a launch fail that meeting's write-up with the reason and send nothing; the owner then uses Transcribe again or Transcribe locally.

Recommendation: (b). It keeps *Must never happen* 2 whole, and the recording's folder is already written by every meeting.

### Q25: The note when a pick couldn't be saved (trial 2, C30 and C31)

**Answer:** (a) While the write-up runs, the page says "Your pick (<Local or the provider's name>) couldn't be saved: <reason>. Myna still uses it for this meeting." The note goes when the write-up ends. (user)

The note "Your pick couldn't be saved (disk full). These notes use it, but Try again and a relaunch would use the default for new meetings." stays on the page after the notes are done, names no transcriber, and describes the fallback that Q24 removes.

- (a) While the write-up runs, the page says "Your pick (<Local or the provider's name>) couldn't be saved: <reason>. Myna still uses it for this meeting." The note goes when the write-up ends.
- (b) As (a), but the note stays until Myna quits.

Recommendation: (a). Once the notes are written, the note has nothing left to warn about.

### Q26: What the page offers when a meeting's saved pick can't be read (trial 3, C36)

**Answer:** (a) The page says "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up." and shows Transcribe again where Try again was. (user)

When the pick file beside the recording can't be read, the write-up fails and nothing is sent, as AC65 requires. The page shows the raw parser error ("EOF while parsing an object at line 1 column 1") and only Try again, which fails the same way every time. The only way out is Transcribe again in the Transcript panel, and nothing points there.

- (a) The page says "Myna couldn't read your pick for this meeting. Use Transcribe again to choose how to write it up." and shows Transcribe again where Try again was.
- (b) Keep Try again, and replace the raw error with the sentence in (a).
- (c) Leave it as it is.

Recommendation: (a). Try again can never work in this state, so it shouldn't be the button on offer.

### Q27: A leftover pick file used by the next meeting with the same id (trial 3, C42, security)

**Answer:** (a) When a meeting starts and its folder already exists, Myna empties it first; if it can't, the recording still starts but the write-up ignores any pick file older than the meeting. (user)

When Delete can't remove a meeting's folder, the pick file stays. Meeting ids get reused, so the next meeting gets the old pick, and with the default on Local its audio went to the Endpoint in the trial. #494 is the same cause for older data (kept Endpoint answers).

- (a) When a meeting starts and its folder already exists, Myna empties it first; if it can't, the recording still starts but the write-up ignores any pick file older than the meeting.
- (b) Only remove `stt_pick.json` at start, and leave #494 for later.
- (c) The pick file records when its meeting started, and Myna ignores a file that doesn't match.

Recommendation: (a). It closes this charge and #494 together, and it never stops a recording from starting.

### Q28: The rounds are used up with 4 blocking charges (trial 3)

**Answer:** (a) One more build round for C37, C42, C43, C44, plus C35, C39, C41, C45, then trial 4. (user)

C37 (launch note lost), C42 (Q27), C43 (a cleared pick comes back when its file can't be removed) and C44 (a recording started during a slow Delete inherits the deleted meeting's pick) are blocking after 3 build rounds. Each has a small proposed fix in trial-3.md.

- (a) One more build round for the four, plus the cheap quality fixes (C35, C39, C41, C45), then trial 4.
- (b) Stop the job here.

Recommendation: (a). The fixes are small, and C42 to C44 can send audio to the cloud against your default.

### Q29: A Local pick ignored when the Mac's clock steps back (trial 4, C48)

**Answer:** (a) The pick file records the start time of the meeting it belongs to, read from the database when the file is written; the write-up ignores the file only when that does not match. The kept Endpoint answers keep the date check. (user)

Q27 (a) made the write-up ignore a pick file older than the meeting, judged by the file's date. If the clock steps back between the meeting's start and the pick being saved, the meeting's own Local pick looks older and is ignored, and the cloud default writes the meeting up. Evidence showed it: one upload to the cloud, none before round 4.

- (a) The pick file records which meeting it belongs to (its start time, read from the database when the file is written), and the write-up ignores a file only when that doesn't match. The kept cloud answers keep the date check: at worst they are sent again.
- (b) Keep the date check, accept the clock case.

Recommendation: (a). It is Q27 (c) for the pick file only, and it makes the rule independent of the clock.

### Q30: The unread-pick row on the Meetings list (trial 4, C53, C54)

**Answer:** (a) The row gets a Transcribe again button that opens the meeting's page with the dialog open. (user)

On the list, a meeting whose pick can't be read shows "… Use Transcribe again to choose how to write it up." and no button. Clicking its title opens the page, which has Transcribe again.

- (a) The row gets a Transcribe again button that opens the meeting's page with the dialog open.
- (b) The row gets an Open button.
- (c) Leave it: the title opens the page.

Recommendation: (a). The row then offers what its sentence says.

### Q31: Leftover files a new meeting can't clear (trial 4, C68)

**Answer:** (a) Playback ignores a play file older than the meeting. A leftover track that can't be cleared fails the start with "Couldn't start the recording: an older meeting's file is in the way", and AC72 says so. (user)

When a deleted meeting's files can't be removed, a leftover playback file plays as the new meeting's audio, and a leftover track file stops the new recording from starting, though AC72 says recording still starts.

- (a) Playback ignores a play file older than the meeting. A leftover track that can't be cleared fails the start with "Couldn't start the recording: an older meeting's file is in the way", and AC72 says so instead of "recording still starts".
- (b) Record under new track names so recording always starts.

Recommendation: (a). (b) changes the recording layout every older build reads.

### Q32: Delete removes folders after the rows (trial 4, C64)

**Answer:** (b) Leave it to #495. (user)

Keeping a reused id's folder clean now rests on three best-effort steps. The root fix is for Delete to remove each folder before its row, under the lock, so no id is reused while its folder exists. That also closes #495 (Delete can remove a new meeting's recording).

- (a) Do it in this job.
- (b) Leave it to #495.

Recommendation: (b). This job is already in its fifth round, and #495 is the place for it.

### Q33: One more build round (trial 4)

**Answer:** (a) Build round 5 for every charge still open from trial 4: the blocking C66/C67 (required, a major finding), C51, C58, C48 and C68 with the Q29 and Q31 rulings, the Q30 row button, and the quality fixes C50, C52/C56, C59, C60, C61, C63, C65. Then trial 5. The fixes land on the job branch, in draft PR #498. (user)

After the extra fourth round, these block:
- C66/C67: Transcribe again loses an unsaved Local pick when the database still refuses, a regression from round 3.
- C51: a database error is shown as an unreadable pick.
- C58: the unread-pick state is matched on the whole sentence.
- C48 and C68 (Q29, Q31).

Each fix is small and needs no other spec change.

- (a) Build round 5 for the blocking charges and Q29 to Q31, plus the quality fixes C50, C52/C56, C59, C60, C61, C63, C65, then trial 5.
- (b) Stop the job here.

Recommendation: (a). C66 is a regression that sends audio to the cloud against your pick, and it must not ship.

### Q34: No pick file when the database refuses the pick and can't read the meeting's start (trial 5, C69)

**Answer:** (b) Write the file anyway, with the start time the session already holds for the meeting; AC76 says the start comes from the session. (user)

AC76 (Q29 (a)) says the pick file records the meeting's start, read from the database when the file is written. If that read fails at the same moment the database refuses the pick, no file is written. The pick in memory still covers the rest of the session, but after a relaunch Try again uses the default, and with the default on the Endpoint the audio goes there. Round 4 wrote the file in that state.

- (a) Accept it: it needs two database failures at once, and the pick holds until Myna quits.
- (b) Still write the file, with the start time the session already holds for the meeting. AC76 changes to say the start comes from the session, not the database.
- (c) When the file can't be written, fail the write-up with the reason instead of going on with a pick only in memory.

Recommendation: (b). The session knows the start without asking the database, so the file is written in exactly the state it exists for.

### Q35: One more build round (trial 5)

**Answer:** (a) Build round 6 for C69 to C71 with the Q34 ruling, plus the quality fixes C72, C73/C77 and C76, then trial 6. (user)

After round 5, three charges block, each a narrow failure state where audio reaches the Endpoint against a Local pick:
- C69 (Q34).
- C70: Transcribe again clears a saved Local pick when another meeting's leftover pick file can't be removed, then Try again uploads. Fix: put the column pick back when the file removal fails, or skip a file that isn't this meeting's.
- C71: a Try again racing a Transcribe again writes the cleared pick back. Fix: read the pick under the database lock again (with C72).

- (a) Build round 6 for C69 to C71 with the Q34 ruling, plus the quality fixes C72, C73/C77 (focus after the dialog) and C76 (plain words instead of the parser error), then trial 6.
- (b) Stop the job here.

Recommendation: (a). C70 and C71 are regressions from round 4 that send audio to the cloud against a Local pick, and each fix is small.

### Q36: One more build round (trial 6)

**Answer:** (a) Build round 7 for C78, C79 and C80, then trial 7. ("go ahead and fix them") (user)

After round 6, two charges block, each a small fix:
- C79: when Transcribe again can't remove the pick file, it puts the old pick back with a second write; if that write also fails it is only logged, and Try again sends the audio to the default Endpoint. It also wipes a pick value it can't parse (C80). Fix: do the clear inside one database transaction and commit only when the file is gone, the pattern stt.rs already uses. Phase two ran this fix: both cases fixed, 65/65 tests.
- C78: the new "Couldn't open the file" branch has no test. Fix: one test with a folder where the pick file should be.

- (a) Build round 7 for C78, C79 and C80, then trial 7.
- (b) Stop the job here.

Recommendation: (a). Both are a few lines, and C79 is again a path where audio reaches the cloud against a Local pick.

### Q37: One more build round (trial 7)

**Answer:** (a) Build round 8 for C81/C82, then trial 8. ("go ahead fix the issue") (user)

Round 7's transaction fixed C79 and C80, but it lets the database refuse at commit (a full disk), after the pick file and the in-memory pick are already gone. A Local pick the database refused is then lost, and Try again uploads the audio to the cloud. Round 6 kept the pick (C81, C82, proven). Fix: hold the pick before the transaction and put it back in memory and the file when the commit fails, plus a test that fails the commit. Phase two ran this fix as a throwaway: green, 67/67.

- (a) Build round 8 for C81/C82, then trial 8.
- (b) Stop the job here.

Recommendation: (a). It is about ten lines, already shown to work, and it closes the last path found where audio reaches the cloud against a Local pick.

### Q38: One more build round (trial 8)

**Answer:** Neither as asked: stop patching one failure ordering per round. Diagnose the root cause with the diagnosing-bugs skill, write a detailed spec for how a meeting's pick is stored and cleared, run enrich on it, then build. ("get the things correct do a enrich first … create a detailed spec on these you have been trying to solve the same bug from past 4 trials. use /diagnosing-bugs and fix it") (user)

Round 8 put the pick back when the commit fails, but only a pick Myna can read. If the pick file is damaged (a full disk can leave it empty) or can't be opened, and the commit of Transcribe again is also refused, the file is deleted and not put back. Then the pill's Try again uploads the audio to the cloud after your Local pick (C84, proven, one click). Fix: move the file aside instead of deleting it, and move it back if the commit fails; plus C83 (one shared helper for holding an unsaved pick). Phase two ran this fix: green, 69/69, and it covers both a damaged file and one it can't open.

- (a) Build round 9 for C84 and C83, then trial 9.
- (b) Stop the job here.

Recommendation: (a). It is about a dozen lines, already shown to work.

### Q39: The pill offers Try again for a meeting whose pick can't be read (trial 8)

**Answer:** (a): on an unread-pick failure the pill shows Open, opening the meeting's page, instead of Try again. ("do it", accepting the recommendations) (user)

**Blocking:** yes

The meeting's page shows only Transcribe again when the pick can't be read (Q26), because Try again can never work there. The pill still shows Try again for that failure. After C84's fix it fails safely every time, but it is a dead button, and it was the click that made C84 reachable.

- (a) In this job: on an unread-pick failure, the pill shows Open (opening the meeting's page, where Transcribe again is) instead of Try again. A new criterion pins it.
- (b) A follow-up ticket; the pill stays as it is in this job.

Recommendation: (a). It keeps the pill in line with the page and removes the click behind C84, and it is a small change.

### Q40: Transcribe again keeps its choice as the meeting's pick, rather than clearing it (diagnosis)

**Answer:** (a): Transcribe again saves its choice as the meeting's pick, through one function that sets a pick for both it and the pill. ("do it", accepting the recommendations) (user)

**Blocking:** yes

A fault-matrix test (every choice Local, default the Endpoint, the Local model failing) runs Transcribe again on Local under each way the database and the pick file can fail, then clicks Try again. On round 8's code, 7 of 36 cells upload audio to the Endpoint. 6 of them need no fault at all: Transcribe again on Local, Local fails, Try again sends the audio to the cloud. That is AC55 working as written ("a Try again after it failed uses the default"), and it breaks *Must never happen* 2. Rounds 4 to 8 patched the faults around the clear. The clear itself makes "no pick, so the default" reachable after a click on Local.

- (a) Transcribe again saves its choice as the meeting's pick, the way a click on the pill does. Try again and a launch then use that choice. AC55 and AC26 change. One function sets a pick for both: it writes the new pick to the file beside the recording in one step (written aside, then renamed over the old one), then the column, then removes the file. If the file can't be written, nothing changes and Transcribe again fails with why. Whichever later step fails, every place the pick is kept names either the old pick or the new one, never none.
- (b) Keep the clear, and make a meeting with no pick never use an Endpoint after Transcribe again: Try again asks, or uses Local. That adds a state and a question, and the three ways of keeping a pick still have to agree on "none".

Recommendation: (a). It removes the cause, deletes the put-back code and its special cases (C83), and the 36-cell matrix becomes the regression test.

### Q42: The order of *Setting a pick* in every failure state

**Answer:** The order of Q40 (a) stays: file, column, remove the file, memory. Six rules are added to it, and AC85. (enrich)

Checked against `again`, `save_pick`, `drop_unsaved`, `unsaved`, `write_up` and `choose` in `meeting_session.rs`, `file_pick` and `keep_pick_file` in `meeting.rs`, and trial 8. A rename on macOS was tried: over a locked file it fails with "Operation not permitted", over a folder with "Is a directory", and over a file Myna can't open it succeeds.

1. **A click on the pill goes on past a failed step 1.** If every caller stopped there, a click on Local with another meeting's locked pick file in the folder (the state of AC80) would save nothing. Try again would then use the default, against *Must never happen* 2. So only Transcribe again stops at step 1. A click on the pill and a write-up that saves a pick again go on to the column and memory, as `save_pick` does today. That meeting has no older pick the file could bring back: AC72 empties the folder at the start, and a leftover file names another start (AC76). AC85 pins it.
2. **The whole function runs under the database lock,** which its three callers already hold. Two calls never share the temporary file, and AC81 holds.
3. **The temporary file is synced before the rename.** Without it, a power cut can leave an empty `stt_pick.json`, which Myna reads as a pick it can't read. Because the pick is written to the temporary file, a full disk no longer empties `stt_pick.json` (the damage Q26 quotes).
4. **A leftover temporary file** is never read as a pick, the next call writes over it, and Delete and the next start of that id remove it with the folder.
5. **Transcribe again checks its choice and reads the meeting's start before step 1.** A choice that can't be used is refused before anything is written, as today. The session holds no start for an old meeting, so AC76's "what the session holds" applies to the pill and to a pick saved again.
6. **The column is one statement with no transaction.** A refused commit is then the same case as a refused write (AC79), and the code of rounds 7 and 8 for it goes.

The states of the brief, after these rules: a rename over a locked file or a folder leaves everything as it was (AC73); a refused column or commit leaves the new pick in the file and memory (AC79); a file that can't be removed after the column took the pick names the same pick; a launch reads the file first, then the column, and finds the new pick or the old one; a meeting whose start can't be read fails its write-up with the reason, as today (AC65). One limit stays, which trial 8 accepted (L3): a click on the pill that can write neither the file nor the column is in memory only.

### Q43: Wording that still described the clear, and criteria that couldn't be checked as written

**Answer:** Fixed in the pack; no behaviour beyond Q39 and Q40 changes. (enrich)

- AC55's given was "a written-up meeting with a pick". Q40 (a) saves the choice on every Transcribe again, so it now says "with a pick or with none", and gives the stored form for a Local model picked by name.
- AC73 names the error, "Couldn't save this meeting's pick: <reason>". The old text was "Couldn't clear this meeting's pick", and nothing is cleared now.
- AC83 is checked by reading. A test can't show that no second write path exists; `design.md` gives the grep.
- AC84 says what the pill is told, what it shows and which command the click sends, and that another failure keeps Try again. `design.md` has the backend say the pick can't be read, so the pill matches no sentence (trial 4, C58).
- *Must never happen* 2 links AC55, AC79 to AC82 and AC85.
- *Out of scope* said a pick is never changed on the meeting's page, and that a meeting with no pick never gets one. Transcribe again does both now.
- Q12 is tagged superseded by Q40. Its second half stands: Transcribe locally leaves the pick (AC54).
- `context.md`: the glossary rows *Transcribe again* and *Pick*, and the wiki entry for `05-meeting-capture.md`, whose lines 25 and 29 still describe the clear.
- `design.md`: its lines about `again` clearing the pick, a new section *The pick setter (round 9)*, and the list of the eight tests that pin the old clear.
- *Summary*: 85 criteria, 78 by test, 5 by reading, 2 by screenshot.
- AC26, AC31, AC72, AC74, AC76, Q26 and Q29 were checked against the change and need no edit.
