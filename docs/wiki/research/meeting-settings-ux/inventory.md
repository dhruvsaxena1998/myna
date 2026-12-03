# Inventory: Settings › Meeting notes (from code, 2026-12-02)

P = src/routes/settings/+page.svelte, MN = MeetingNotes, SS = SummarySettings, TC = TranscriptCleanup, MT = MeetingTitle, MC = MeetingChat, FS = FolderSuggest, MD = MarkdownFolder, BA = BrowserAddon, AR = AgentsRead, STT = MeetingStt, PM = Permissions, ML = ModelList, MR = ModelRow (all in src/lib).

| id | group (as shown) | label | type | stored key / command | default | visible when | prerequisite | drill-in | file:line |
|---|---|---|---|---|---|---|---|---|---|
| M1 | (none) | Use meeting notes | switch | meeting_on / meeting_set | false | always | – | – | MN:55 |
| M2 | (none) | Recording shortcut | shortcut | meeting_key / meeting_set | Ctrl+Alt+M | on | – | – | MN:59 |
| M3 | (none) | Remove shortcut (×) | icon button | meeting_key="" | – | on && key | M2 | – | MN:64 |
| M4 | (none) | Offer to record calls (34 words desc) | switch | meeting_offer_calls | true | on | – | – | MN:69 |
| M5 | (none) | Stop when the call ends (56 words desc) | switch | meeting_stop_on_end | true | on | – | – | MN:73 |
| M6 | (none) | Show the recording pill (25 words) | switch | meeting_show_pill | true | on | – | – | MN:77 |
| M7 | Summary | Summarize when a meeting finishes | switch | summary_auto / summary_prefs_set | true | on | – | – | SS:77 |
| M8 | Summary | Summary model | ModelRow (base Main) | summary_model | main | on | AI provider; Main model | – | SS:81 |
| M9 | Summary | Template for new summaries | select | summary_template | recap | on | templates | – | SS:82 |
| M10 | Summary | Summary templates | drill-in | – | – | on | – | templates | SS:92 |
| M11 | Transcript cleanup | Clean up transcripts with AI | switch | transcript_cleanup | false | on | – | – | TC:43 |
| M12 | Transcript cleanup | Cleanup model | ModelRow (base Fast) | transcript_cleanup_model | fast | M11 | Fast model | – | TC:49 |
| M13 | Transcript cleanup | Cleanup instructions | drill-in | – | – | M11 | – | tclprompt | TC:51 |
| M14 | Meeting names | Name meetings with AI (27 words) | switch | meeting_title_auto | true | on | – | – | MT:36 |
| M15 | Meeting names | Title model | ModelRow (base Fast) | meeting_title_model | fast | M14 | Fast model | – | MT:41 |
| M16 | Ask | Chat model | ModelRow (base Main) | chat_model | main | on | Main model | – | MC:33 |
| M17 | Folders | Suggest a folder for new meetings (37 words) | switch | meeting_folder_suggest | true | on | Decision/Fast model; folders exist (not enforced) | – | FS:30 |
| M18 | Keep my voice when muted | Microsoft Teams on the web | switch | meeting_keep_teams | false | on | M23 connected (disabled until) | – | MN:88 |
| M19 | Keep my voice when muted | Google Meet | switch | meeting_keep_meet | false | on | M23 connected | – | MN:92 |
| M20 | Save as Markdown | Save each meeting as Markdown (37 words) | switch (+folder dialog) | meeting_md_on / markdown_set | false | on | – | – | MD:31 |
| M21a | Save as Markdown | Folder: Show in Finder | button | markdown_reveal | – | md on | M20 | – | MD:36 |
| M21b | Save as Markdown | Folder: Change… | button | markdown_pick | – | md on | M20 | – | MD:38 |
| M22 | Save as Markdown | Earlier meetings: Also save all N | button | markdown_backfill | – | md on && earlier>0 | M20 | – | MD:40 |
| M23 | Browser add-on | Connected / Not connected: Connect / Disconnect | button | addon_disconnect | not connected | on | – | – | BA:44 |
| M24 | Browser add-on | 3 steps + Show folder | button | addon_folder | – | steps open | M23 | – | BA:52 |
| M25 | Browser add-on | Pairing code: Copy | button | addon_code | – | on | – | – | BA:62 |
| M26 | Your coding agents | Let your coding agents read your meetings (33 words) | switch | meeting_agents_read | false | on | – | – | AR:27 |
| M27 | Your coding agents | Connect an agent: How to connect | external link | – | – | on | M26 | external | AR:31 |
| M28 | Models | Transcribe with (Local / Endpoint) | select | meeting_stt_local / meeting_stt_endpoint | Local | on | Endpoint needs a provider | – | STT:86 |
| M29 | Models | Speech-to-text model › All models | drill-in | active_model meeting_stt | voice typing's pick | M28=Local | – | mmodels | P:344 |
| M30a | Models | Endpoint: Provider | select | (draft) | – | M28=Endpoint | provider | – | STT:99 |
| M30b | Models | Endpoint: Transcription model | select/text | (draft) | – | M28=Endpoint | M30a | – | STT:112 |
| M30c | Models | Endpoint: Test (saves on success) | button | meeting_stt_test | – | M28=Endpoint | M30a, M30b | – | STT:120 |
| M31 | Models | Speaker diarization › All models | drill-in | active_model diar | catalog default | diar loaded | – | diar | P:352 |
| M32 | Permissions | Microphone | permission state | permission_ask mic | – | on | – | – | MN:106 |
| M33 | Permissions | Screen & System Audio Recording | permission state | permission_ask audio | – | on | – | – | PM:42 |

Sub-pages (unchanged by every map): **mmodels** (search, model radios, download/remove, Advanced: runtime, path, Add model), **diar** (same, no search), **templates** (template rows, Add template) → **template editor** (name, instructions, reset/delete, newer default), **tclprompt** (instructions, reset, newer default).

## Counts (meeting notes on)

- 12 sections, 26 rows by default and about 32 at most.
- 34 control rows at the top level (36 when M21 and M30 are split).
- 4 drill-ins; the template editor sits one level below Summary templates.
- Roughly 2,100–2,300 px of scroll, about 3.5–4 screens (an estimate).

## Ordering problems

- **Dependents before their prerequisite:**
  - The Keep my voice switches come before the Browser add-on, and their text says "Connect it below".
  - Permissions come last, though recording needs them first.
  - Models come after five AI groups, though the transcript exists before any of them.
- **AI model prerequisites live on another page:** the five model selects (M8, M12, M15, M16, M17) depend on AI providers, and the link to it is text only.
- **Folder suggest (M17) can be turned on** without a model or any folders.
- **The Speech-to-text model row (M29) hides when Transcribe with = Endpoint,** but that model still handles the muted stretches.
- **Groups are uneven:** Ask and Folders are one-row groups. Ask has no switch, but Names and Cleanup do.
- **How often each setting changes:**
  - Setup-once: M1–M3, M20–M27, M28–M33.
  - Tuned now and then: M4–M7, M11, M14, M17–M19.
  - Model plumbing: M8, M12, M15, M16.
  - Content: the templates and the cleanup prompt.
- **Overridden per meeting elsewhere:**
  - M9: the regenerate form (Meeting.svelte:413).
  - M18 and M19: Include on muted lines (Meeting.svelte:618).
  - M17: Move or Dismiss on the meeting (Meeting.svelte:485).

## Duplicates elsewhere

- **M1:** onboarding, the main window's "Turn on meeting notes", and the tray.
- **M2:** the tray accelerator.
- **M29 and M31:** the onboarding models step. Downloads are shared with Understand.
- **M23–M25:** the onboarding "Calls in Chrome" step.
- **M32:** Listen and onboarding.
- **M33:** onboarding.
- **Main, Fast and Decision models:** set on AI providers.
- **"Set up" links:** Meeting.svelte:310 and AskPanel.svelte:32 open Settings on the meetings or ai page.

## Spec drift

`docs/settings.html` VIEWS.meetings (lines 461-500) is missing:
- M4–M6, M14–M17, M19, M20–M22, M26–M27, M28 and M30.
- The current order.
