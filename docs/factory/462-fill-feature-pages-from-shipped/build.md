# Build

## Round 2

### What changed

- `04-dictation.md`, the fn event tap decision (C2): the item now also links `fnkey.rs` at commit e55013d, lines 1 to 3. That commit's message gives the why (the tap's permission is Accessibility). The why-not (a listen-only tap needs Input Monitoring) is in the file header that the same commit adds, not in its message. `git log -S 'Input Monitoring' -- src-tauri/src/fnkey.rs` finds only e55013d, and no commit message, PR, issue or note records it. The new link points into that commit, so it doesn't add a code file as a source of its own.
- `04-dictation.md`, the rules cleanup requirement (C1): the second sentence is reworded so it no longer copies issue 372.
- `04-dictation.md`, the second key decision (C1): the why is reworded so it no longer copies commit 8107236.
- `10-ai-providers.md`, the Seatbelt decision (C1): the why-not is reworded so it no longer copies ADR 0003. The two short-phrase matches the charge called optional (`15-branding.md:22`, `10-ai-providers.md:42`) are left as they are.

### Defaults taken

- Q8: What does a page do with a decision whose reason no source records?: (a) Leave it out of `### Decisions`, and state the behaviour it led to as a "works today" line.
- Q9: What does the tracking line say when a feature has no milestone at all?: (a) Keep the line as it is: "no milestone yet; see the milestones".

### Oath

1. **Architecture:** No code changed. Four list items on two wiki pages changed.
2. **Why this approach:** For C2 I kept the why-not and linked the record of it in the commit, because e55013d is the commit that wrote it down. The other option was to drop the why-not, which would lose a reason the code records. For C1 I reworded only the three lines the charge names.
3. **Assumptions:** that a link to a file as one commit left it counts as that commit for AC17. If the reviewer rules it doesn't, the fix is to drop the why-not's sentence.
4. **Races & failure:** none. Docs only.
5. **Proof:** I ran every check in `design.md`, *Checks*, with `base=$(git merge-base origin/main HEAD)`. AC4 prints `ok` 18 times. AC5, AC7, AC8 and AC21 (with `blob/` shas also checked to be on `origin/main`), AC23 and the AC3 marker grep print nothing.
6. **Blast radius:** `/factory ask` answers from the two reworded pages. Nothing else reads them.
7. **Not tested:** I didn't run the app. I compared the reworded lines to their sources by reading, with no tool.

### Gate

gate skipped: no code changed. The diff is markdown under `docs/` only. Tests: not run (no code changed).

### Left running

None.

## Round 1

### What changed

- `docs/wiki/README.md`, *Page format*: the source rule names a commit next to a pack file, a PR, an ADR and an issue. That is the only line changed (AC1, AC2).
- `questions.md`: `**Taken for the build:**` on Q8 and Q9.
- The 18 feature pages: `## How it works today` filled in place of the not-filled marker, and the `Tracked in GitHub:` line rewritten where milestones apply. One line per page, with the shipped state, the milestones the tracking line links (AC22), and the code areas read to confirm the "works today" lines (AC12):
  - `01-app-shell.md`: shipped. Milestones: 01 · App shell; related 18 · Settings v2, UI polish (unslop). Code: `src-tauri/src/lib.rs` (setup, activation policy, `open_main`, `leave_dock`, the tray menu, `on_window_event`, `storage_reveal`), `look.rs`, `storage.rs`, `src/routes/+layout.ts`, `src/lib/General.svelte`, `Experimental.svelte`.
  - `02-onboarding.md`: shipped. Milestones: none (tracking line kept, Q9). Code: `src/routes/onboarding/+page.svelte`, `+page.ts`, `lib.rs` (`open_onboarding`, `onboarding_open`), `storage.rs` (`onboard` and its test), `General.svelte`.
  - `03-models.md`: shipped. Milestones: 03 · Models; related Speech-to-text catalog, Quality of life. Code: `models.rs`, `models/local.json`, `download.rs`, `stt.rs`, `apple.rs`, `runtime.rs`, `meeting.rs` (retries, `INCOMPLETE`), `session.rs`, `src/lib/ModelList.svelte`, `MeetingStt.svelte`, `Meeting.svelte`, `src/routes/settings/+page.svelte`.
  - `04-dictation.md`: shipped. Milestones: 04 · Dictation; related Rules cleanup, Stats for nerds, Learn from bad dictations, Paste last dictation, Quality of life. Code: `session.rs`, `voice.rs`, `dictation.rs`, `rules.rs`, `cleanup.rs`, `fnkey.rs`, `shortcuts.rs`, `pill.rs`, `feedback.rs`, `trace.rs`, `lib.rs`, `models.rs` (unload), `VoiceShortcut.svelte`, `Write.svelte`, `Words.svelte`, `Fixes.svelte`, `History.svelte`, `Pill.svelte`, `src/routes/main/+page.svelte`, `src/lib/yours.ts`.
  - `05-meeting-capture.md`: shipped. Milestones: 05 · Meetings; related Meeting playback, Save meetings as Markdown, Echo bleed, Meeting notes settings overview, Quality of life. Code: `meeting.rs`, `meeting_session.rs`, `calls.rs`, `Tap.swift`, `lib.rs` (Recent, stop prompt), `markdown.rs`, `MeetingNotes.svelte`, `Meetings.svelte`, `Meeting.svelte`, `MarkdownFolder.svelte`, `MeetingStt.svelte`, `src/routes/pill/+page.svelte`.
  - `06-mute-and-privacy.md`: partly shipped (the mute state mirrored by the add-on). Milestones: 07 · Browser extension, with #157. Code: `addon.rs`, `meeting.rs` (`mute`, `mark`, `lines`, `outgoing`), `meeting_session.rs` (`mic_words`), `Meeting.svelte`, `MeetingNotes.svelte`, `extension/content.js`, the `hidden` filter in `agent_read.rs`, `summary.rs`, `markdown.rs`, `title.rs`.
  - `07-browser-extension.md`: shipped. Milestones: 07 · Browser extension (no related one; the add-on protocol milestone is a refactor). Code: `extension/` (`manifest.json`, `selectors.json`, `background.js`, `popup.js`, `content.js`, `selectors.js`), `addon.rs`, `lib.rs`, `meeting_session.rs`, `meeting.rs`, `speakers.rs`, `BrowserAddon.svelte`.
  - `08-screenshots-and-video.md`: not shipped (AC14). Milestones: none (Q9). The feature has no milestone and no issue, so the not-shipped line links the milestones list. Code: grep of `src/`, `src-tauri/src/` and `extension/` for screenshot, screen capture, filmstrip, ScreenCaptureKit and window video finds nothing; `look.rs`, `look.ts` and `Thumbs.svelte` are about appearance.
  - `09-transcript-and-speakers.md`: partly shipped (voice labels, caption names, rename, clips, merge; remembered voices not). Milestones: Speaker editing. Code: `speakers.rs`, `meeting.rs` (`transcribe`, `rename_speaker`), `session.rs` (`diarize`), `runtime.rs`, `models.rs`, `lib.rs`, `Meeting.svelte`, `meetings.ts`, `extension/selectors.json`.
  - `10-ai-providers.md`: shipped (the fresh-install check #112 is open). Milestones: 10 · AI providers and models; related Agents as an AI provider, Meetings for your agents (MCP). Code: `ai.rs`, `agent.rs`, `agent_read.rs`, `mcp.rs`, `cleanup.rs`, `lib.rs`, `AiProviders.svelte`, `HostPill.svelte`, `ModelRow.svelte`, `AgentsRead.svelte`.
  - `11-folders.md`: partly shipped (a folder's own template and prompt not). Milestones: related Save meetings as Markdown, Meeting notes settings overview. Code: `folders.rs`, `follow_up.rs`, `markdown.rs`, `FolderSuggest.svelte`, `Meetings.svelte`, `Meeting.svelte`, `src/routes/main/+page.svelte`, `src/routes/settings/+page.svelte`.
  - `12-experimental.md`: partly shipped (the section, its switch, the AI log). Milestones: none (Q9). Code: `Experimental.svelte`, `General.svelte`, `src/routes/settings/+page.svelte`, `look.rs`, `ai_log.rs`, `AiLog.svelte`, `ai.rs`.
  - `13-data-and-retention.md`: partly shipped (data folder, delete, Clear all, Keep history; audio expiry not). Milestones: Quality of life. Code: `storage.rs`, `lib.rs`, `meeting.rs` (`delete`), `meeting_session.rs`, `trace.rs`, `markdown.rs`, `General.svelte`, `Meetings.svelte`, `Meeting.svelte`, `History.svelte`, `Traces.svelte`, `ClearAll.svelte`.
  - `14-release-and-updates.md`: shipped. Milestones: 14 · Release and auto-update. Code: `update.rs`, `lib.rs`, `src/routes/update/+page.svelte`, `General.svelte`, `updates.svelte.ts`, `scripts/release.sh`.
  - `15-branding.md`: shipped. Milestones: none (Q9). Code: `src-tauri/icons/`, `tauri.conf.json`, `lib.rs` (`icon_as_template`), `meeting_session.rs` (`menu_wave`), `General.svelte`.
  - `16-summary-and-cleanup.md`: partly shipped (per-folder templates and screenshots not). Milestones: 16 · Summary; related Quality of life, Meeting notes settings overview. Code: `summary.rs`, `transcript.rs`, `title.rs`, `follow_up.rs`, `SummarySettings.svelte`, `TranscriptCleanup.svelte`, `Meeting.svelte`.
  - `17-chat.md`: partly shipped (Ask this meeting; digests, Compact and the context meter not). Milestones: Ask this meeting. Code: `chat.rs`, `ai.rs` (`chat_turn`), `AskPanel.svelte`, `MeetingChat.svelte`, `Meeting.svelte`.
  - `18-settings-v2.md`: shipped (the real-app check #210 is open). Milestones: 18 · Settings v2; related UI polish (unslop), Quality of life, Meeting notes settings overview. Code: `src/routes/settings/+page.svelte`, `StagePath.svelte`, `General.svelte`, `Experimental.svelte`, `MeetingNotes.svelte`, `Write.svelte`, `VoiceShortcut.svelte`, `AiProviders.svelte`, `BrowserAddon.svelte`, `models.rs`, `design/tokens.css`.
- Pages not shipped (AC14): `08-screenshots-and-video.md`.
- Glossary links point at the section heading that holds the term (`#ai`, `#shortcuts`, `#stats`, `#updates`). `GLOSSARY.md` writes each term as a bold line, so a term has no anchor of its own.

### Defaults taken

- Q8: What does a page do with a decision whose reason no source records?: (a) Leave it out of `### Decisions`, and state the behaviour it led to as a "works today" line.
- Q9: What does the tracking line say when a feature has no milestone at all?: (a) Keep the line as it is: "no milestone yet; see the milestones".

### Oath

1. **Architecture:** No code changed. The wiki pages under `docs/wiki/product/stories/` and one rule in `docs/wiki/README.md` changed. `/factory ask` and the trial's wiki check read these pages; neither reads them through code that this change touches.
2. **Why this approach:** I followed `design.md`. Six subagents filled the pages in parallel, two to four pages each, with the design, the questions and the source lists pulled once into `.scratch/462/`. I read their reports, read pages 01, 02, 05, 06, 08 and 15 in full, and checked several lines myself in the code (accent list, close-hides, onboarding fn hint, the pronunciation line, cleanup budgets, the default key, the chat history limit, the AI log size, and that PR #165 added "Record this tab starts a meeting"). The other option was to fill all 18 pages myself, which takes several times as long for the same checks.
3. **Assumptions:** that a milestone is related when its issues change what the user sees in that feature. Pages 05, 16 and 18 link *Meeting notes settings overview*, which has only open issues, and pages 03, 04, 05, 13, 16 and 18 link *Quality of life* for single issues. A reviewer may judge some of these unrelated. That only lengthens a tracking line; it doesn't make a page wrong. I also assumed that a section heading in `GLOSSARY.md` is the right link target when a term has no anchor of its own.
4. **Races & failure:** none. Docs only, nothing stored, no older-build concern.
5. **Proof:** the checks in `design.md`, *Checks*, run on all 18 pages with `base=$(git merge-base origin/main HEAD)`. AC4 prints `ok` 18 times. AC5, AC7, the commit, PR, issue and milestone checks (AC8, AC21, titles included), the relative-link check and the marker grep (AC3) print nothing. Each page's headings between `## How it works today` and `## Plan (history)` are exactly `### Requirements`, `### Decisions`. Every commit link is a 40-character sha on `origin/main`.
6. **Blast radius:** `/factory ask` now answers from filled pages. The trial's wiki check now reads the pages against the page format, with a commit counted as a source.
7. **Not tested:** I read the code, but did not run the app to see each behaviour. I did not read every line of pages 03, 04, 07, 09 to 14 and 16 to 18 myself; I relied on the subagents' per-line confirmations and spot-checked a few. The subagents marked as least certain: page 09's decision that writing a meeting up again loses renames, which extends PR #230's reason to Transcribe again; page 16's "speaker names are sent" and page 18's "technical labels", whose why comes only from the plan; page 04's why-not on two shortcuts, which restates a local-ai note; and the colour "orange" on page 15, which comes from the commit and PR text rather than from the icon's pixels.

### Gate

gate skipped: no code changed. The diff is markdown under `docs/` only. Tests: not run (no code changed).

### Left running

None.
