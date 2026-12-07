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
