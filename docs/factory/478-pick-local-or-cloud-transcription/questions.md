## Open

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
