Built: 2026-12-02 17:00 UTC

# Migration table: #258

Approve, change or drop any row before apply. Row ids are stable within a build; `{{R…}}` becomes `#<number>` when apply writes back. A folder row covers every file below it that has no row of its own. Texts under [migration/](migration/) are exactly what apply sends; a closing comment is the row's evidence, built by apply as "Done: <evidence>".

Counts: merge 48, create-closed 70, create-open 51, wiki 36, keep 12, drop 18; GitHub closes: close 2, stays open 29.

## Files

| Row | Path | Action | Title | Target | Labels | Evidence | Text | Notes |
|---|---|---|---|---|---|---|---|---|
| R001 | addon-protocol/issues/01-stop-tab-reaches-the-addon.md | merge |  | #172 |  |  | nothing newer | matches twin body |
| R002 | addon-protocol/issues/02-one-fixture-both-sides-check.md | merge |  | #173 |  |  | nothing newer | matches twin body |
| R003 | addon-protocol/issues/03-one-addon-event.md | merge |  | #174 |  |  | nothing newer | matches twin body |
| R004 | addon-protocol/spec.md | merge |  | #171 |  |  | nothing newer | only a GitHub milestone header line differs |
| R005 | agents-provider/issues/01-agent-backend.md | create-closed | Agent backend: the shared part | Agents as an AI provider · #285 | wayfinder:task | #244; src-tauri/src/agent.rs::Agent | [migration/R005.md](migration/R005.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R006 | agents-provider/issues/02-claude-code.md | create-closed | Claude Code recipe | Agents as an AI provider · #286 | wayfinder:task | #244; src-tauri/src/agent.rs::claude_answers_only_with_no_tools_and_no_mcp_servers | [migration/R006.md](migration/R006.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R007 | agents-provider/issues/03-codex.md | create-closed | Codex recipe | Agents as an AI provider · #287 | wayfinder:task | #244; src-tauri/src/agent.rs::codex_answers_only_with_messages_and_reasoning | [migration/R007.md](migration/R007.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R008 | agents-provider/issues/04-routing.md | create-closed | Features that can use an Agent | Agents as an AI provider · #288 | wayfinder:task | #244; src-tauri/src/cleanup.rs::AGENT_BUDGET | [migration/R008.md](migration/R008.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R009 | agents-provider/issues/05-settings-ui.md | create-closed | Settings: the Agents switch and the provider card | Agents as an AI provider · #289 | wayfinder:task | #244; src/lib/AiProviders.svelte::agentDesc; src-tauri/src/ai.rs::agents_on | [migration/R009.md](migration/R009.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R010 | agents-provider/issues/06-adr.md | create-closed | Amend ADR 0002 and 0003 | Agents as an AI provider · #290 | wayfinder:task | #244; 2c0d056 | [migration/R010.md](migration/R010.md) | Status: ready-for-agent; verdict done; closed, so no triage label |
| R011 | agents-provider/map.md | create-closed | Agents as an AI provider (deferred, Experimental first) | Agents as an AI provider · #259 | wayfinder:map | #244; src-tauri/src/agent.rs::Agent | [migration/R011.md](migration/R011.md) | Status: building; verdict done; Status: building, so no triage label; references rewritten: 12 |
| R012 | architecture/issues/01-meeting-settings-defects.md | create-open | Meeting notes settings: two one-line defects | Architecture follow-ups · #291 | needs-triage |  | [migration/R012.md](migration/R012.md) | left: disable the Folder suggest switch without a model; show the local model row under Endpoint |
| R013 | architecture/issues/02-settings-prefs-in-page-load.md | create-open | Settings: load meeting feature prefs in +page.ts | Architecture follow-ups · #292 | needs-triage |  | [migration/R013.md](migration/R013.md) | left: load the five meeting feature prefs in settings +page.ts |
| R014 | architecture/issues/03-glossary-agent-read-access.md | create-open | GLOSSARY: name for agents reading your meetings | Architecture follow-ups · #293 | needs-triage |  | [migration/R014.md](migration/R014.md) | left: add a GLOSSARY term for agents reading meetings and use it in AgentsRead and the doc |
| R015 | architecture/issues/04-settings-spec-meetings-drift.md | create-open | docs/settings.html: VIEWS.meetings is behind the app | Architecture follow-ups · #294 | needs-triage |  | [migration/R015.md](migration/R015.md) | left: bring docs/settings.html VIEWS.meetings up to date with the app; references rewritten: 1 |
| R016 | ask-meeting/issues/01-tool-calling.md | create-closed | Tool calling on Backend | Ask this meeting · #295 | wayfinder:task | #255; src-tauri/src/ai.rs::chat_turn | [migration/R016.md](migration/R016.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R017 | ask-meeting/issues/02-chat-core.md | create-closed | Chat core | Ask this meeting · #296 | wayfinder:task | #255; src-tauri/src/chat.rs::ask | [migration/R017.md](migration/R017.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R018 | ask-meeting/issues/03-ask-panel.md | create-closed | Ask panel | Ask this meeting · #297 | wayfinder:task | #255; src/lib/AskPanel.svelte | [migration/R018.md](migration/R018.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R019 | ask-meeting/issues/04-real-check.md | create-open | Real check · Ask this meeting | Ask this meeting · #298 | ready-for-human, wayfinder:task |  | [migration/R019.md](migration/R019.md) | left: real-app check by the owner; title gets " · Ask this meeting" to tell it apart; references rewritten: 1 |
| R020 | ask-meeting/issues/05-ask-as-a-chat-and-ui-polish.md | create-closed | Ask as a chat, and polish its UI | Ask this meeting · #299 | wayfinder:task | ca21ff8; src/lib/AskPanel.svelte::chat-step | [migration/R020.md](migration/R020.md) | Status: resolved, so no triage label; references rewritten: 2 |
| R021 | ask-meeting/spec.md | merge |  | #252 |  |  | nothing newer | header line links .scratch/myna/stories/17-chat.md and .scratch/local-ai/issues/24-chat-transcript-tools.md, not newer |
| R022 | auto-update/issues/01-update-ui-prototype.md | create-closed | Update UI prototype | 14 · Release and auto-update · #300 | wayfinder:prototype | answer in body | [migration/R022.md](migration/R022.md) | Status: resolved, so no triage label |
| R023 | auto-update/issues/02-updater-facts.md | create-closed | Updater and signing facts | 14 · Release and auto-update · #301 | wayfinder:research | answer in body | [migration/R023.md](migration/R023.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R024 | auto-update/issues/03-signing-keys.md | merge |  | #75 |  |  | nothing newer | scratch only says it moved to #75, twin comment is further along |
| R025 | auto-update/issues/04-slice-story-14.md | create-closed | Rewrite story 14 into build tickets | 14 · Release and auto-update · #302 | wayfinder:grilling | answer in body | [migration/R025.md](migration/R025.md) | Status: resolved, so no triage label; references rewritten: 2 |
| R026 | auto-update/map.md | merge |  | #70 |  |  | nothing newer | decisions already in #70 Decisions, ticket outcomes in #75-#80 |
| R027 | auto-update/research/02-updater-facts.md | wiki |  | docs/wiki/research/auto-update/02-updater-facts.md |  |  |  | research note (Q9); references rewritten: 1 |
| R028 | deepgram-stt/spec.md | merge |  | #243 |  |  | nothing newer | ticket list already in twin as DG.1-DG.4 |
| R029 | dictation-session/issues/01-session-behind-one-port.md | merge |  | #64 |  |  | nothing newer | same text, scratch status ready-for-agent is older than closed twin |
| R030 | dictation-session/issues/02-what-user-sees-after-release.md | merge |  | #65 |  |  | nothing newer | same text, scratch status older than closed twin |
| R031 | dictation-session/issues/03-unload-timer-and-tap-limit.md | merge |  | #66 |  |  | nothing newer | same text, scratch status older than closed twin |
| R032 | dictation-session/spec.md | merge |  | #63 |  |  | nothing newer | only a GitHub header line differs |
| R033 | dictation-sounds/ | keep |  |  |  |  |  | sound prototypes (HTML) |
| R034 | echo-bleed/fixtures/ | keep |  |  |  |  |  | test fixtures an ignored test in src-tauri/src/echo.rs reads |
| R035 | echo-bleed/issues/01-echo-detection.md | create-closed | 01: Tell echo lines from the user's own, checked against a real meeting | Echo bleed · #303 |  | #231; src-tauri/src/echo.rs::judge | [migration/R035.md](migration/R035.md) | Status: done, so no triage label; references rewritten: 1 |
| R036 | echo-bleed/issues/02-leave-echo-out.md | create-closed | 02: New meetings leave the echo out, with Include to bring it back | Echo bleed · #304 |  | #231; src-tauri/src/echo.rs::judge | [migration/R036.md](migration/R036.md) | Status: done, so no triage label |
| R037 | echo-bleed/issues/03-check-existing-meetings.md | create-open | 03: Meetings already recorded get checked once, without transcribing again | Echo bleed · #305 |  |  | [migration/R037.md](migration/R037.md) | Status: done; verdict open; Status: done, so no triage label; left: real-app check by the owner |
| R038 | echo-bleed/map.md | create-closed | Echo bleed: keep the other side out of "you" | Echo bleed · #306 |  | #231 | [migration/R038.md](migration/R038.md) | map beside the parent spec: a closed child of it (Q21); what is left stays on the parent; Status: resolved, so no triage label; references rewritten: 2 |
| R039 | echo-bleed/probe/ | keep |  |  |  |  |  | probe scripts echo.rs names |
| R040 | echo-bleed/spec.md | create-open | Echo handling: keep the call out of "Me" | Echo bleed · #260 | ready-for-agent |  | [migration/R040.md](migration/R040.md) | left: owner check that an old speaker-mode meeting loses its echo lines after updating (ticket 03) |
| R041 | fast-dictation/map.md | create-open | Make dictation fast | 04 · Dictation · #261 | wayfinder:map |  | [migration/R041.md](migration/R041.md) | left: warm model, pre-roll, faster engine and streaming maps all unbuilt; references rewritten: 12 |
| R042 | faster-engine/map.md | create-open | A faster speech-to-text engine (ggml on Metal) | 03 · Models · #262 | wayfinder:map |  | [migration/R042.md](migration/R042.md) | left: measure ggml on Metal against ONNX and decide; nothing built; references rewritten: 4 |
| R043 | glass-ui/research.md | wiki |  | docs/wiki/research/glass-ui/research.md |  |  |  | research note (Q9) |
| R044 | hallucination-filters/map.md | create-open | Drop text the model made up | 04 · Dictation · #263 | wayfinder:map |  | [migration/R044.md](migration/R044.md) | left: decide prompt-echo, credits and silence-gate rules; nothing built; references rewritten: 2 |
| R045 | hex-ideas.md | wiki |  | docs/wiki/research/hex-ideas.md |  |  |  | research note (Q9); references rewritten: 20 |
| R046 | hotkey-reliability/map.md | create-open | Hotkey that never gets stuck | 04 · Dictation · #264 | wayfinder:map |  | [migration/R046.md](migration/R046.md) | left: reset fn pressed state when the tap is re-enabled; decide double-tap lock; references rewritten: 1 |
| R047 | learn-from-dictations/issues/01-read-back-across-apps.md | create-closed | Read-back across apps | Learn from bad dictations · #307 | wayfinder:research | answer in body | [migration/R047.md](migration/R047.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R048 | learn-from-dictations/issues/02-learn-from-this-flows.md | create-open | Manual Correction flows | Learn from bad dictations · #308 | wayfinder:prototype |  | [migration/R048.md](migration/R048.md) | Status: open, so no triage label; left: prototype the three manual Correction flows and pick |
| R049 | learn-from-dictations/issues/03-capturing-a-correction.md | create-open | Capturing a Correction by read-back | Learn from bad dictations · #309 | wayfinder:grilling |  | [migration/R049.md](migration/R049.md) | Status: open, so no triage label; left: grill when and how read-back captures a Correction |
| R050 | learn-from-dictations/issues/04-notes-shape.md | create-open | What the notes are | Learn from bad dictations · #310 | wayfinder:grilling |  | [migration/R050.md](migration/R050.md) | Status: open, so no triage label; left: decide the notes shape and name it in the glossary |
| R051 | learn-from-dictations/issues/05-prompt-budget.md | create-open | Notes in the 3 s cleanup budget | Learn from bad dictations · #311 | wayfinder:research |  | [migration/R051.md](migration/R051.md) | Status: open, so no triage label; left: measure notes token and latency cost against the 3 s budget |
| R052 | learn-from-dictations/issues/06-rollback-rule.md | create-open | When a notes version rolls back | Learn from bad dictations · #312 | wayfinder:grilling |  | [migration/R052.md](migration/R052.md) | Status: open, so no triage label; left: decide when a notes version rolls back |
| R053 | learn-from-dictations/issues/07-swap-suggestions.md | create-open | Words to remember suggestions without an LLM | Learn from bad dictations · #313 | wayfinder:grilling |  | [migration/R053.md](migration/R053.md) | Status: open, so no triage label; left: decide how repeated swaps become Words to remember suggestions |
| R054 | learn-from-dictations/issues/08-settings-and-consent.md | create-open | Settings and consent | Learn from bad dictations · #314 | wayfinder:grilling |  | [migration/R054.md](migration/R054.md) | Status: open, so no triage label; left: decide Experimental settings and read-back consent |
| R055 | learn-from-dictations/issues/09-read-back-probe.md | create-open | Read-back probe | Learn from bad dictations · #315 | wayfinder:prototype |  | [migration/R055.md](migration/R055.md) | Status: claimed, so no triage label; left: owner runs the probe in each app and records the table; references rewritten: 1 |
| R056 | learn-from-dictations/map.md | create-open | Learn from bad dictations | Learn from bad dictations · #265 | wayfinder:map |  | [migration/R056.md](migration/R056.md) | left: thumbs and suggested fixes built (9de672d); read-back learning tickets 02-09 open; references rewritten: 1 |
| R057 | learn-from-dictations/prototype/ | keep |  |  |  |  |  | read-back probe prototype (Swift) |
| R058 | learn-from-dictations/research/01-read-back-across-apps.md | wiki |  | docs/wiki/research/learn-from-dictations/01-read-back-across-apps.md |  |  |  | research note (Q9); references rewritten: 1 |
| R059 | live-chapters/map.md | create-open | Live chapters (experimental) | 16 · Summary · #266 | wayfinder:map |  | [migration/R059.md](migration/R059.md) | left: spec and build live chapters; needs live meeting text first; references rewritten: 2 |
| R060 | live-text/map.md | create-open | Live text: dictation and meeting transcription as you talk | 05 · Meetings · #267 | wayfinder:map |  | [migration/R060.md](migration/R060.md) | left: settle open questions, then build live dictation and meeting text; references rewritten: 3 |
| R061 | local-ai/ | wiki |  | docs/wiki/local-ai/ |  |  |  | committed folder (Q8): `git mv` by the PR; its local research/ notes are copied; issues/06-gemma-runtime.md: references rewritten: 1; issues/15-acp-provider.md: references rewritten: 1; issues/18-ask-anthropic.md: references rewritten: 1; issues/24-chat-transcript-tools.md: references rewritten: 1; issues/35-final-rewrite.md: references rewritten: 6; map.md: references rewritten: 8 |
| R062 | local-ai/research/01-gemma-on-apple-silicon.md | wiki |  | docs/wiki/local-ai/research/01-gemma-on-apple-silicon.md |  |  |  | references rewritten: 1 |
| R063 | local-ai/research/02-apple-on-device-model.md | wiki |  | docs/wiki/local-ai/research/02-apple-on-device-model.md |  |  |  | references rewritten: 1 |
| R064 | local-ai/research/03-decision-apis.md | wiki |  | docs/wiki/local-ai/research/03-decision-apis.md |  |  |  |  |
| R065 | local-ai/research/04-per-response-usage.md | wiki |  | docs/wiki/local-ai/research/04-per-response-usage.md |  |  |  | references rewritten: 1 |
| R066 | local-ai/research/05-stt-models-and-endpoints.md | wiki |  | docs/wiki/local-ai/research/05-stt-models-and-endpoints.md |  |  |  | references rewritten: 1; leak removed: class 2 ×1 |
| R067 | local-ai/research/14-acp-research.md | wiki |  | docs/wiki/local-ai/research/14-acp-research.md |  |  |  | references rewritten: 1 |
| R068 | local-ai/research/17-prior-art-t3code-zed.md | wiki |  | docs/wiki/local-ai/research/17-prior-art-t3code-zed.md |  |  |  | references rewritten: 1 |
| R069 | local-ai/research/19-agent-image-input.md | wiki |  | docs/wiki/local-ai/research/19-agent-image-input.md |  |  |  | references rewritten: 1 |
| R070 | local-ai/research/22-live-pricing-source.md | wiki |  | docs/wiki/local-ai/research/22-live-pricing-source.md |  |  |  | references rewritten: 1 |
| R071 | local-ai/research/25-agent-single-mcp.md | wiki |  | docs/wiki/local-ai/research/25-agent-single-mcp.md |  |  |  | references rewritten: 1 |
| R072 | local-ai/research/26-sandboxed-agent-runs.md | wiki |  | docs/wiki/local-ai/research/26-sandboxed-agent-runs.md |  |  |  | references rewritten: 1 |
| R073 | local-ai/research/30-t3-model-discovery.md | wiki |  | docs/wiki/local-ai/research/30-t3-model-discovery.md |  |  |  | references rewritten: 1 |
| R074 | local-ai/research/31-decision-wire-formats.md | wiki |  | docs/wiki/local-ai/research/31-decision-wire-formats.md |  |  |  |  |
| R075 | local-ai/research/34-t3-chat-compaction-handoff.md | wiki |  | docs/wiki/local-ai/research/34-t3-chat-compaction-handoff.md |  |  |  | references rewritten: 1 |
| R076 | local-ai/research/36-cursor-cli.md | wiki |  | docs/wiki/local-ai/research/36-cursor-cli.md |  |  |  |  |
| R077 | local-ai/research/37-t3code-providers-and-acp.md | wiki |  | docs/wiki/local-ai/research/37-t3code-providers-and-acp.md |  |  |  |  |
| R078 | markdown-to-folder/issues/01-folder-picker.md | create-closed | Folder picker and settings keys | Save meetings as Markdown · #316 | wayfinder:task | #254; src-tauri/src/lib.rs::markdown_pick | [migration/R078.md](migration/R078.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R079 | markdown-to-folder/issues/02-markdown-module.md | create-closed | markdown module | Save meetings as Markdown · #317 | wayfinder:task | #254; src-tauri/src/markdown.rs::sync | [migration/R079.md](migration/R079.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R080 | markdown-to-folder/issues/03-wiring.md | create-closed | Wiring | Save meetings as Markdown · #318 | wayfinder:task | #254; src-tauri/src/lib.rs::markdown_sync | [migration/R080.md](migration/R080.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R081 | markdown-to-folder/issues/04-settings-row.md | create-closed | Settings row · Save meetings as Markdown | Save meetings as Markdown · #319 | wayfinder:task | #254; src/lib/MarkdownFolder.svelte | [migration/R081.md](migration/R081.md) | Status: resolved, so no triage label; title gets " · Save meetings as Markdown" to tell it apart; references rewritten: 1 |
| R082 | markdown-to-folder/issues/05-real-check.md | create-open | Real check · Save meetings as Markdown | Save meetings as Markdown · #320 | ready-for-human, wayfinder:task |  | [migration/R082.md](migration/R082.md) | left: real-app check by the owner; title gets " · Save meetings as Markdown" to tell it apart; references rewritten: 1 |
| R083 | markdown-to-folder/issues/06-myna-folders-as-subfolders.md | create-closed | Myna folders as subfolders on disk | Save meetings as Markdown · #321 | wayfinder:task | 9d4a879; src-tauri/src/markdown.rs::sync | [migration/R083.md](migration/R083.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R084 | markdown-to-folder/map.md | create-closed | Save each meeting as Markdown in a folder | Save meetings as Markdown · #322 |  | #254 | [migration/R084.md](migration/R084.md) | map beside the parent spec: a closed child of it (Q21); what is left stays on the parent; references rewritten: 2 |
| R085 | markdown-to-folder/spec.md | merge |  | #251 |  |  | nothing newer | only status and map.md link header lines differ |
| R086 | meeting-playback/issues/01-transcript-paragraphs.md | create-closed | 01: Transcript reads in paragraphs, not fragments | Meeting playback · #323 |  | #229; src/lib/meetings.ts::groups | [migration/R086.md](migration/R086.md) | Status: done, so no triage label |
| R087 | meeting-playback/issues/02-play-meeting-audio.md | create-closed | 02: Play a meeting's audio on its page, with the transcript following | Meeting playback · #324 |  | #229; src-tauri/src/meeting.rs::mix | [migration/R087.md](migration/R087.md) | Status: done, so no triage label |
| R088 | meeting-playback/issues/03-summary-streams.md | create-closed | 03: The Summary writes itself out on the page as the model answers | Meeting playback · #325 |  | #229; src-tauri/src/summary.rs::run | [migration/R088.md](migration/R088.md) | Status: done, so no triage label |
| R089 | meeting-session/issues/01-session-behind-one-port.md | merge |  | #176 |  |  | nothing newer | matches twin body |
| R090 | meeting-session/issues/02-clock-warning-and-write-up.md | merge |  | #177 |  |  | nothing newer | matches twin body |
| R091 | meeting-session/issues/03-addon-reports.md | merge |  | #178 |  |  | nothing newer | matches twin body |
| R092 | meeting-session/issues/04-mic-words-in-one-place.md | merge |  | #179 |  |  | nothing newer | matches twin body |
| R093 | meeting-session/spec.md | merge |  | #175 |  |  | nothing newer | only a GitHub milestone header line differs |
| R094 | meeting-settings-ux/ | keep |  |  |  |  |  | prototype, trial data and generated report pages (non-markdown files only) |
| R095 | meeting-settings-ux/inventory.md | wiki |  | docs/wiki/research/meeting-settings-ux/inventory.md |  |  |  | other markdown; builder's proposal: a dated inventory of the page from code; proposed wiki so the drill-in tickets can still point at it |
| R096 | meeting-settings-ux/issues/01-fix-folder-suggest-and-local-model-under-endpoint.md | create-open | 01: Fix Folder suggest and the local model under Endpoint | Meeting notes settings overview · #326 | ready-for-agent |  | [migration/R096.md](migration/R096.md) | left: disable Folder suggest without a model; show local model under Endpoint; references rewritten: 3 |
| R097 | meeting-settings-ux/issues/02-meeting-prefs-in-route-load.md | create-open | 02: Meeting prefs load before the first frame | Meeting notes settings overview · #327 | ready-for-agent |  | [migration/R097.md](migration/R097.md) | left: load meeting prefs in the settings route load; references rewritten: 3 |
| R098 | meeting-settings-ux/issues/03-page-owns-permissions-state.md | create-open | 03: The page owns permissions state | Meeting notes settings overview · #328 | ready-for-agent |  | [migration/R098.md](migration/R098.md) | left: lift permissions state to the settings page |
| R099 | meeting-settings-ux/issues/04-overview-with-calls-and-markdown-drill-ins.md | create-open | 04: The overview, with the Calls and Markdown folder drill-ins | Meeting notes settings overview · #329 | ready-for-agent |  | [migration/R099.md](migration/R099.md) | left: build the overview with Calls and Markdown folder drill-ins; references rewritten: 2 |
| R100 | meeting-settings-ux/issues/05-transcript-drill-in.md | create-open | 05: Transcript drill-in | Meeting notes settings overview · #330 | ready-for-agent |  | [migration/R100.md](migration/R100.md) | left: build the Transcript drill-in; references rewritten: 2 |
| R101 | meeting-settings-ux/issues/06-names-summary-and-ask-drill-in.md | create-open | 06: Names, summary and Ask drill-in | Meeting notes settings overview · #331 | ready-for-agent |  | [migration/R101.md](migration/R101.md) | left: build the Names, summary and Ask drill-in; references rewritten: 2 |
| R102 | meeting-settings-ux/issues/07-ready-to-record-count-and-models-to-download.md | create-open | 07: "N to do before your first recording" and Models to download | Meeting notes settings overview · #332 | ready-for-agent |  | [migration/R102.md](migration/R102.md) | left: manual muted-stretch check, then the readiness count and Models to download; references rewritten: 2 |
| R103 | meeting-settings-ux/issues/08-set-up-opens-the-drill-in.md | create-open | 08: "Set up" opens the drill-in | Meeting notes settings overview · #333 | ready-for-agent |  | [migration/R103.md](migration/R103.md) | left: Set up opens the Names, summary and Ask drill-in; references rewritten: 2 |
| R104 | meeting-settings-ux/issues/09-settings-spec-and-readme.md | create-open | 09: Settings spec and README | Meeting notes settings overview · #334 | ready-for-agent |  | [migration/R104.md](migration/R104.md) | left: update docs/settings.html and README, then trial; references rewritten: 3 |
| R105 | meeting-settings-ux/judge-brief.md | drop |  |  |  |  |  | other markdown; builder's proposal: brief for the trial of the UX maps; finished working note |
| R106 | meeting-settings-ux/outline-A.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R107 | meeting-settings-ux/outline-B.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R108 | meeting-settings-ux/outline-C.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R109 | meeting-settings-ux/outline-current.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R110 | meeting-settings-ux/outlines.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R111 | meeting-settings-ux/research.md | wiki |  | docs/wiki/research/meeting-settings-ux/research.md |  |  |  | research note (Q9) |
| R112 | meeting-settings-ux/retrial-brief.md | drop |  |  |  |  |  | other markdown; builder's proposal: brief for the retrial of two maps; finished working note |
| R113 | meeting-settings-ux/spec.md | create-open | Settings › Meeting notes: an overview with four drill-ins | Meeting notes settings overview · #268 | ready-for-agent |  | [migration/R113.md](migration/R113.md) | left: build tickets 01-09 (overview with four drill-ins); references rewritten: 5 |
| R114 | meeting-settings-ux/walk-A.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R115 | meeting-settings-ux/walk-A2.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R116 | meeting-settings-ux/walk-B.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R117 | meeting-settings-ux/walk-C.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R118 | meeting-settings-ux/walk-D.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R119 | meeting-settings-ux/walk-current.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R120 | meeting-settings-ux/walks.md | drop |  |  |  |  |  | walk or outline: finished working note (Q6) |
| R121 | meeting-title/map.md | create-closed | Name the meeting while it records | 05 · Meetings · #269 | wayfinder:map | #233; src-tauri/src/title.rs::Prefs | [migration/R121.md](migration/R121.md) | references rewritten: 1 |
| R122 | meetings-mcp/issues/01-wal.md | create-closed | Database in WAL mode, busy timeout | Meetings for your agents (MCP) · #335 | wayfinder:task | #253; src-tauri/src/storage.rs::busy_timeout | [migration/R122.md](migration/R122.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R123 | meetings-mcp/issues/02-fts.md | create-closed | FTS5 search index | Meetings for your agents (MCP) · #336 | wayfinder:task | #253; src-tauri/src/agent_read.rs::search_ranks_stems_and_never_finds_a_left_out_line | [migration/R123.md](migration/R123.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R124 | meetings-mcp/issues/03-query-layer.md | create-closed | The query layer | Meetings for your agents (MCP) · #337 | wayfinder:task | #253; src-tauri/src/agent_read.rs::list | [migration/R124.md](migration/R124.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R125 | meetings-mcp/issues/04-mcp-server.md | create-closed | myna mcp | Meetings for your agents (MCP) · #338 | wayfinder:task | #253; src-tauri/src/mcp.rs::run | [migration/R125.md](migration/R125.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R126 | meetings-mcp/issues/05-settings-row.md | create-closed | Settings row · Meetings for your agents (MCP) | Meetings for your agents (MCP) · #339 | wayfinder:task | #253; src/lib/AgentsRead.svelte | [migration/R126.md](migration/R126.md) | Status: resolved, so no triage label; title gets " · Meetings for your agents (MCP)" to tell it apart; references rewritten: 1 |
| R127 | meetings-mcp/issues/06-real-check.md | create-open | Real check · Meetings for your agents (MCP) | Meetings for your agents (MCP) · #340 | ready-for-human, wayfinder:task |  | [migration/R127.md](migration/R127.md) | left: real-app check by the owner; title gets " · Meetings for your agents (MCP)" to tell it apart; references rewritten: 1 |
| R128 | meetings-mcp/issues/07-settings-switch-and-a-link.md | create-closed | Settings: just the switch and a link to the setup guide | Meetings for your agents (MCP) · #341 | wayfinder:task | eb04bcd; docs/connect-your-agent.md | [migration/R128.md](migration/R128.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R129 | meetings-mcp/map.md | create-closed | Meetings for the user's own agents (MCP / CLI) | Meetings for your agents (MCP) · #342 |  | #253 | [migration/R129.md](migration/R129.md) | map beside the parent spec: a closed child of it (Q21); what is left stays on the parent; references rewritten: 3 |
| R130 | meetings-mcp/spec.md | merge |  | #250 |  |  | [migration/R130.md](migration/R130.md) | Changed while building (merged PR #253): FTS5 replaced by in-memory index, no migration |
| R131 | mic-picker/map.md | create-open | Choose the microphone, with a live level | 04 · Dictation · #270 | wayfinder:map |  | [migration/R131.md](migration/R131.md) | left: spec and build a microphone row with a level meter |
| R132 | model-list/map.md | create-closed | Find a model in a long list: group by provider, sort, filter, search | 03 · Models · #271 | wayfinder:map | #140; src/lib/ModelList.svelte::fuzzy | [migration/R132.md](migration/R132.md) | references rewritten: 1 |
| R133 | myna/ | wiki |  | docs/wiki/product/ |  |  |  | committed folder (Q8): `git mv` by the PR; tickets and prototype included; handoffs have their own rows; spec.md: references rewritten: 9; stories/01-app-shell.md: references rewritten: 1; stories/03-models.md: references rewritten: 2; stories/04-dictation.md: references rewritten: 9; stories/09-transcript-and-speakers.md: references rewritten: 2; stories/10-ai-providers.md: references rewritten: 3; stories/12-experimental.md: references rewritten: 1; stories/14-release-and-updates.md: references rewritten: 2; stories/16-summary-and-cleanup.md: references rewritten: 1; stories/17-chat.md: references rewritten: 1; stories/README.md: references rewritten: 1 |
| R134 | myna/handoffs/03-models-ticket-3.md | drop |  |  |  |  |  | handoff note (Q6, Q12); tracked, so the PR removes it with `git rm` and git history keeps it |
| R135 | myna/handoffs/04-dictation-ticket-2.md | drop |  |  |  |  |  | handoff note (Q6, Q12); tracked, so the PR removes it with `git rm` and git history keeps it |
| R136 | myna/handoffs/04-dictation-ticket-3.md | drop |  |  |  |  |  | handoff note (Q6, Q12); tracked, so the PR removes it with `git rm` and git history keeps it |
| R137 | myna/handoffs/04-dictation-ticket-7-llm-cleanup.md | drop |  |  |  |  |  | handoff note (Q6, Q12); tracked, so the PR removes it with `git rm` and git history keeps it |
| R138 | paste-last/issues/01-copy-last-dictation-from-the-menu-bar.md | create-open | Copy the last dictation from the menu bar | Paste last dictation · #343 | wayfinder:task |  | [migration/R138.md](migration/R138.md) | Status: resolved; verdict open (built in 27ebb4f, menu not checked in the running app); Status: resolved, so no triage label; left: real-app check by the owner; references rewritten: 1 |
| R139 | paste-last/map.md | create-open | Paste last dictation and copy recent ones | Paste last dictation · #272 | wayfinder:map |  | [migration/R139.md](migration/R139.md) | left: Paste last dictation hotkey and Copy recent submenu; references rewritten: 2 |
| R140 | paste-meeting-since/map.md | create-open | Paste what was said since my last press | 05 · Meetings · #273 | wayfinder:map |  | [migration/R140.md](migration/R140.md) | left: spec and build the paste-since-last-press hotkey; needs live meeting text; references rewritten: 1 |
| R141 | paste-or-copy/map.md | create-open | Paste or copy: where dictated text goes | 04 · Dictation · #274 | wayfinder:map |  | [migration/R141.md](migration/R141.md) | left: decide and build a copy-only choice and clipboard restore behaviour; references rewritten: 1 |
| R142 | pause-media/map.md | create-open | Pause media while dictating (experimental) | 04 · Dictation · #275 | wayfinder:map |  | [migration/R142.md](migration/R142.md) | left: research a playback control path, then spec and build the switch |
| R143 | pre-roll/map.md | create-open | Don't clip the first and last words | 04 · Dictation · #276 | wayfinder:map |  | [migration/R143.md](migration/R143.md) | left: decide release tail and pre-roll lengths, then build; references rewritten: 2 |
| R144 | qol/issues/01-research.md | create-closed | 01: Research quality-of-life gaps across the app | Quality of life · #344 | wayfinder:research | answer in body | [migration/R144.md](migration/R144.md) | Status: resolved, so no triage label |
| R145 | qol/issues/02-meeting-page-errors-show-on-the-page.md | create-closed | 02: Meeting page errors show on the page | Quality of life · #345 |  | #232; e0d9493 | [migration/R145.md](migration/R145.md) | Status: done, so no triage label |
| R146 | qol/issues/03-confirm-before-deleting-a-summary-versio.md | create-closed | 03: Confirm before deleting a Summary version | Quality of life · #346 |  | #232; 3890dc7 | [migration/R146.md](migration/R146.md) | Status: done, so no triage label |
| R147 | qol/issues/04-confirm-before-removing-a-downloaded-mod.md | create-closed | 04: Confirm before removing a downloaded model | Quality of life · #347 |  | #232; c8c3c09 | [migration/R147.md](migration/R147.md) | Status: done, so no triage label |
| R148 | qol/issues/05-meeting-page-esc-goes-back-space-plays-a.md | create-closed | 05: Meeting page: Esc goes back, Space plays and pauses | Quality of life · #348 |  | #232; 9897787 | [migration/R148.md](migration/R148.md) | Status: done, so no triage label |
| R149 | qol/issues/06-summary-editor-cmdenter-saves-esc-cancel.md | create-closed | 06: Summary editor: Cmd+Enter saves, Esc cancels | Quality of life · #349 |  | #232; ddb66dc | [migration/R149.md](migration/R149.md) | Status: done, so no triage label |
| R150 | qol/issues/07-keep-an-unsaved-summary-edit-when-leavin.md | create-open | 07: Keep an unsaved Summary edit when leaving the page | Quality of life · #350 | needs-triage |  | [migration/R150.md](migration/R150.md) | left: decide keep drafts or ask before leaving, then build |
| R151 | qol/issues/08-summary-area-says-why-when-ai-providers-.md | create-closed | 08: Summary area says why when AI providers can't be read | Quality of life · #351 |  | #232; 3f40540 | [migration/R151.md](migration/R151.md) | Status: done, so no triage label |
| R152 | qol/issues/09-dismiss-writing-up-your-notes-on-the-pil.md | create-open | 09: Dismiss Writing up your notes on the pill | Quality of life · #352 | needs-triage |  | [migration/R152.md](migration/R152.md) | left: design and add Dismiss to the writing-up pill |
| R153 | qol/issues/10-stop-button-on-the-recording-pill.md | create-closed | 10: Stop button on the recording pill | Quality of life · #353 |  | #241; 2eed623; src/routes/pill/+page.svelte::stop | [migration/R153.md](migration/R153.md) | Status: needs-triage; verdict done; closed, so no triage label |
| R154 | qol/issues/11-meetings-list-delete-confirm-keeps-focus.md | create-closed | 11: Meetings list: delete confirm keeps focus and Esc cancels | Quality of life · #354 |  | #232; 7689538 | [migration/R154.md](migration/R154.md) | Status: done, so no triage label |
| R155 | qol/issues/12-say-why-start-notes-is-greyed-out.md | create-closed | 12: Say why Start notes is greyed out | Quality of life · #355 |  | #232; ae235b0 | [migration/R155.md](migration/R155.md) | Status: done, so no triage label |
| R156 | qol/issues/13-rename-a-meeting-from-its-page.md | create-closed | 13: Rename a meeting from its page | Quality of life · #356 |  | 6862609; src-tauri/src/lib.rs::meeting_rename | [migration/R156.md](migration/R156.md) | Status: resolved, so no triage label |
| R157 | qol/issues/14-history-cmdf-focuses-search.md | create-closed | 14: History: Cmd+F focuses search | Quality of life · #357 |  | #232; 92365e8 | [migration/R157.md](migration/R157.md) | Status: done, so no triage label |
| R158 | qol/issues/15-arrow-keys-seek-the-meeting-audio-cmd1-3.md | create-open | 15: Arrow keys seek the meeting audio, Cmd+1-3 for the sidebar | Quality of life · #358 | needs-triage |  | [migration/R158.md](migration/R158.md) | left: plan an app-wide shortcut map, then arrow seek and Cmd+1-3 |
| R159 | qol/issues/16-settings-model-drill-in-says-why-when-it.md | create-closed | 16: Settings model drill-in says why when it can't load | Quality of life · #359 |  | #232; 4767d4d | [migration/R159.md](migration/R159.md) | Status: done, so no triage label |
| R160 | qol/issues/17-search-the-meetings-list.md | create-closed | 17: Search the Meetings list | Quality of life · #360 |  | #232; c3da400; src-tauri/src/meeting.rs::search | [migration/R160.md](migration/R160.md) | Status: done, so no triage label |
| R161 | qol/issues/18-delete-a-meeting-from-its-page.md | create-closed | 18: Delete a meeting from its page | Quality of life · #361 |  | #232; ee6af91 | [migration/R161.md](migration/R161.md) | Status: done, so no triage label |
| R162 | qol/issues/19-regenerate-as-a-modal-dialog.md | create-closed | 19: Regenerate as a modal dialog | Quality of life · #362 |  | #232; 17a3591 | [migration/R162.md](migration/R162.md) | Status: done, so no triage label |
| R163 | qol/issues/20-dropdowns-jitter-when-clicked-while-open.md | create-closed | 20: Dropdowns jitter when clicked again while open | Quality of life · #363 |  | ca21ff8; src/lib/press.ts::press | [migration/R163.md](migration/R163.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R164 | research/hex/01-engine-speed.md | wiki |  | docs/wiki/research/hex/01-engine-speed.md |  |  |  | research note (Q9) |
| R165 | research/hex/02-accuracy.md | wiki |  | docs/wiki/research/hex/02-accuracy.md |  |  |  | research note (Q9); references rewritten: 1 |
| R166 | research/hex/03-audio.md | wiki |  | docs/wiki/research/hex/03-audio.md |  |  |  | research note (Q9) |
| R167 | research/hex/04-output-ux.md | wiki |  | docs/wiki/research/hex/04-output-ux.md |  |  |  | research note (Q9) |
| R168 | research/hex/05-call-detection.md | wiki |  | docs/wiki/research/hex/05-call-detection.md |  |  |  | research note (Q9); references rewritten: 2 |
| R169 | research/hex/06-meeting-audio.md | wiki |  | docs/wiki/research/hex/06-meeting-audio.md |  |  |  | research note (Q9) |
| R170 | research/hinglish-stt-models.md | wiki |  | docs/wiki/research/hinglish-stt-models.md |  |  |  | research note (Q9) |
| R171 | research/hinglish-stt.md | wiki |  | docs/wiki/research/hinglish-stt.md |  |  |  | research note (Q9) |
| R172 | rules-cleanup/fixtures/ | keep |  |  |  |  |  | test fixtures |
| R173 | rules-cleanup/issues/01-raw-model-output.md | create-closed | What the models actually write | Rules cleanup · #364 | wayfinder:task | answer in body | [migration/R173.md](migration/R173.md) | Status: resolved, so no triage label |
| R174 | rules-cleanup/issues/02-model-biasing.md | create-closed | Steering speech-to-text toward the user's words | Rules cleanup · #365 | wayfinder:research | answer in body | [migration/R174.md](migration/R174.md) | Status: resolved, so no triage label; references rewritten: 2 |
| R175 | rules-cleanup/issues/03-filler-list.md | create-closed | Filler list | Rules cleanup · #366 | wayfinder:grilling | answer in body; #67; src-tauri/src/rules.rs::fillers | [migration/R175.md](migration/R175.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R176 | rules-cleanup/issues/04-repeats-and-stutters.md | create-closed | Repeats and stutters | Rules cleanup · #367 | wayfinder:grilling | answer in body; #67 | [migration/R176.md](migration/R176.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R177 | rules-cleanup/issues/05-words-to-remember.md | create-closed | What a word to remember does | Rules cleanup · #368 | wayfinder:grilling | answer in body; #67 | [migration/R177.md](migration/R177.md) | Status: resolved, so no triage label; references rewritten: 2 |
| R178 | rules-cleanup/issues/06-non-english.md | create-closed | Rules on non-English dictation | Rules cleanup · #369 | wayfinder:grilling | answer in body | [migration/R178.md](migration/R178.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R179 | rules-cleanup/issues/07-rules-switch.md | create-closed | Rules cleanup switch | Rules cleanup · #370 | wayfinder:grilling | answer in body; #97 | [migration/R179.md](migration/R179.md) | Status: resolved, so no triage label; references rewritten: 3 |
| R180 | rules-cleanup/issues/08-final-rewrite.md | create-closed | Rewrite ticket 04.5, the spec and the glossary | Rules cleanup · #371 | wayfinder:task | #59 | [migration/R180.md](migration/R180.md) | Status: resolved, so no triage label; references rewritten: 7 |
| R181 | rules-cleanup/issues/09-how-rules-work.md | create-closed | How the rules work | Rules cleanup · #372 | wayfinder:grilling | answer in body; #67 | [migration/R181.md](migration/R181.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R182 | rules-cleanup/issues/10-apple-speech.md | create-closed | Apple's built-in speech-to-text | Rules cleanup · #373 | wayfinder:research | answer in body | [migration/R182.md](migration/R182.md) | Status: resolved, so no triage label; references rewritten: 2 |
| R183 | rules-cleanup/issues/11-spoken-numbers.md | create-closed | Spoken numbers | Rules cleanup · #374 | wayfinder:grilling | answer in body; #67 | [migration/R183.md](migration/R183.md) | Status: resolved, so no triage label; references rewritten: 4 |
| R184 | rules-cleanup/map.md | create-closed | Rules cleanup for dictation | Rules cleanup · #277 | wayfinder:map | #67; src-tauri/src/rules.rs::clean | [migration/R184.md](migration/R184.md) | references rewritten: 18 |
| R185 | rules-cleanup/research/02-model-biasing.md | wiki |  | docs/wiki/research/rules-cleanup/02-model-biasing.md |  |  |  | research note (Q9); references rewritten: 1 |
| R186 | rules-cleanup/research/10-apple-speech.md | wiki |  | docs/wiki/research/rules-cleanup/10-apple-speech.md |  |  |  | research note (Q9) |
| R187 | rules-cleanup/research/11-text2num.md | wiki |  | docs/wiki/research/rules-cleanup/11-text2num.md |  |  |  | research note (Q9) |
| R188 | sarvam-stt/issues/01-sarvam-provider.md | merge |  | #235 |  |  | nothing newer | status and header lines only |
| R189 | sarvam-stt/issues/02-sarvam-batch-client.md | merge |  | #236 |  |  | nothing newer | status and header lines only |
| R190 | sarvam-stt/issues/03-meetings-through-sarvam.md | merge |  | #237 |  |  | nothing newer | status and header lines only |
| R191 | sarvam-stt/issues/04-mode-language-keyterms.md | merge |  | #238 |  |  | nothing newer | status and header lines only |
| R192 | sarvam-stt/spec.md | merge |  | #234 |  |  | nothing newer | status and ticket-file list only, twin lists #235-#238 |
| R193 | setting-reader/issues/01-typed-readers-and-the-modules-no-sibling-touches.md | merge |  | #169 |  |  | nothing newer | matches twin body |
| R194 | setting-reader/issues/02-voice-meeting-and-addon-on-the-readers.md | merge |  | #170 |  |  | nothing newer | matches twin body |
| R195 | setting-reader/spec.md | merge |  | #168 |  |  | nothing newer | only title and milestone header lines differ |
| R196 | settings-prototype/ | keep |  |  |  |  |  | settings prototype and its screenshots |
| R197 | shortcuts/issues/01-voice-keys-behind-a-registrar.md | merge |  | #181 |  |  | nothing newer | matches twin body |
| R198 | shortcuts/issues/02-meeting-key-joins.md | merge |  | #182 |  |  | nothing newer | matches twin body |
| R199 | shortcuts/issues/03-one-key-one-action.md | merge |  | #183 |  |  | nothing newer | matches twin body |
| R200 | shortcuts/issues/04-meeting-key-choices-once.md | merge |  | #184 |  |  | nothing newer | matches twin body |
| R201 | shortcuts/spec.md | merge |  | #180 |  |  | nothing newer | only a GitHub milestone header line differs |
| R202 | shots/ | keep |  |  |  |  |  | screenshots |
| R203 | smart-spacing/map.md | create-open | Smart spacing when pasting next to a word | 04 · Dictation · #278 | wayfinder:map |  | [migration/R203.md](migration/R203.md) | left: spec and build the leading space after a word; references rewritten: 1 |
| R204 | speaker-editing/issues/01-rename-a-speaker.md | create-closed | 01: Rename a speaker once and the whole meeting follows | Speaker editing · #375 |  | #230; src-tauri/src/meeting.rs::rename_speaker | [migration/R204.md](migration/R204.md) | Status: done, so no triage label |
| R205 | speaker-editing/issues/02-hear-a-speakers-clips.md | create-closed | 02: Hear a speaker's longest clips while renaming | Speaker editing · #376 |  | #230; src/lib/meetings.ts::clips | [migration/R205.md](migration/R205.md) | Status: done, so no triage label |
| R206 | speaker-editing/issues/03-merge-split-speakers.md | create-closed | 03: Merge two speakers the diarizer split | Speaker editing · #377 |  | #230; src-tauri/src/meeting.rs::rename_speaker | [migration/R206.md](migration/R206.md) | Status: done, so no triage label |
| R207 | speaker-editing/issues/04-remember-voices.md | create-open | 04: Remember a named voice and suggest it in later meetings | Speaker editing · #378 | needs-triage |  | [migration/R207.md](migration/R207.md) | left: per-speaker embeddings, a voice table and a suggest-confirm UI |
| R208 | spoken-formatting/map.md | create-open | Spoken formatting and symbols | 04 · Dictation · #279 | wayfinder:map |  | [migration/R208.md](migration/R208.md) | left: decide word list and escaping, then add the rules; references rewritten: 4 |
| R209 | stats-dashboard/issues/01-trace-contents.md | merge |  | #71 |  |  | nothing newer | answer already in twin comment (twin adds #81) |
| R210 | stats-dashboard/issues/02-rule-edits.md | merge |  | #72 |  |  | nothing newer | scratch status open is older than closed twin |
| R211 | stats-dashboard/issues/03-numbers-and-filters.md | merge |  | #73 |  |  | nothing newer | scratch status open is older than closed twin |
| R212 | stats-dashboard/issues/04-page-prototype.md | merge |  | #74 |  |  | nothing newer | scratch status open is older than closed twin |
| R213 | stats-dashboard/map.md | merge |  | #82 |  |  | nothing newer | twin body and comment are newer (2026-11-05 change, #73 decision) |
| R214 | stop-when-call-ends/map.md | merge |  | #214 |  |  | nothing newer | the map says it was resolved by #214 itself; nothing to add |
| R215 | story-18/ | keep |  |  |  |  |  | screenshot harness, scripts and outputs for story 18 |
| R216 | stream-while-held/map.md | create-open | Transcribe while the key is held | 04 · Dictation · #280 | wayfinder:map |  | [migration/R216.md](migration/R216.md) | left: decide streamed vs full pass, then build chunked transcription during the hold; references rewritten: 5 |
| R217 | stt-catalog/issues/01-stt-model-candidates.md | create-closed | Which public STT models Myna could offer | Speech-to-text catalog · #379 | wayfinder:research | answer in body | [migration/R217.md](migration/R217.md) | Status: resolved, so no triage label; references rewritten: 1 |
| R218 | stt-catalog/map.md | create-closed | Curated speech-to-text models | Speech-to-text catalog · #281 | wayfinder:map | #126; #127; #128 | [migration/R218.md](migration/R218.md) | references rewritten: 5 |
| R219 | stt-catalog/research/01-stt-model-candidates.md | wiki |  | docs/wiki/research/stt-catalog/01-stt-model-candidates.md |  |  |  | research note (Q9); references rewritten: 1 |
| R220 | subtitle-export/map.md | create-open | Export a meeting as subtitles (SRT / VTT) | 05 · Meetings · #282 | wayfinder:map |  | [migration/R220.md](migration/R220.md) | left: spec and build SRT and VTT meeting export; references rewritten: 1 |
| R221 | transcribe-again/map.md | create-open | Keep the audio and transcribe again with another model | 04 · Dictation · #283 | wayfinder:map |  | [migration/R221.md](migration/R221.md) | left: keep dictation audio and add Transcribe again to Voice typing history (meetings have it); references rewritten: 1 |
| R222 | unslop-ui/settings-v2/ | keep |  |  |  |  |  | screenshots (non-markdown files only) |
| R223 | unslop-ui/settings-v2/about/issue.md | merge |  | #197 |  |  | nothing newer | identical to twin |
| R224 | unslop-ui/settings-v2/ai/issue.md | merge |  | #194 |  |  | nothing newer | identical to twin |
| R225 | unslop-ui/settings-v2/decide/issue.md | merge |  | #195 |  |  | nothing newer | identical to twin |
| R226 | unslop-ui/settings-v2/dictation/issue.md | merge |  | #191 |  |  | nothing newer | identical to twin |
| R227 | unslop-ui/settings-v2/experimental/issue.md | merge |  | #196 |  |  | nothing newer | identical to twin |
| R228 | unslop-ui/settings-v2/look/issue.md | merge |  | #190 |  |  | nothing newer | identical to twin |
| R229 | unslop-ui/settings-v2/meetings/issue.md | merge |  | #192 |  |  | nothing newer | identical to twin |
| R230 | unslop-ui/settings-v2/models/issue.md | merge |  | #193 |  |  | nothing newer | identical to twin |
| R231 | unslop-ui/settings-v2/shared-issue.md | merge |  | #198 |  |  | nothing newer | identical to twin |
| R232 | unslop-ui/shots/ | keep |  |  |  |  |  | screenshots |
| R233 | unslop-ui/spec.md | merge |  | #139 |  |  | nothing newer | audit details already published in #129-#138, twin says all merged in #141 |
| R234 | unslop-ui/story/ | keep |  |  |  |  |  | story page and video |
| R235 | warm-model/map.md | create-open | Keep the speech model loaded and warm | 04 · Dictation · #284 | wayfinder:map |  | [migration/R235.md](migration/R235.md) | left: load at launch, warm-up pass and unload default; nothing built; references rewritten: 1 |

## GitHub closes

Open issues at build time (`gh issue list --state open --limit 500`), except #258.

| Row | Issue | Title | Action | Evidence | Left to do |
|---|---|---|---|---|---|
| C30 | #30 | Story 01: App shell and menubar | stays open |  | child #36 fresh-install check still open |
| C36 | #36 | 01.6 Fresh-install check on macOS 26 and 14/15 | stays open |  | fresh-install check on macOS 26 and 14/15 by the owner |
| C39 | #39 | Story 03: Model catalog and downloads | stays open |  | children #45 and #46 still open |
| C45 | #45 | 03.6 Meeting speech-to-text on an Endpoint (OpenRouter), local by default | stays open |  | built in #227; real-app check by the owner (real meeting through OpenRouter) |
| C46 | #46 | 03.7 Fresh-install check of the models page | stays open |  | fresh-install check of the models page by the owner |
| C70 | #70 | Story 14: Release and auto-update | stays open |  | child #80 fresh-install and update check still open |
| C80 | #80 | 14.6 Fresh-install and update check | stays open |  | fresh-install and update check on a clean Mac by the owner |
| C108 | #108 | Story 10: AI providers and models | stays open |  | child #112 fresh-install check still open |
| C112 | #112 | 10.4 Fresh-install check | stays open |  | fresh-install check by the owner |
| C145 | #145 | Story 05: Meeting recording | stays open |  | child #150 real meeting check still open |
| C150 | #150 | 05.5 Real meeting check | stays open |  | real meeting check by the owner |
| C155 | #155 | Story 07: Browser extension (Teams, then Meet) | stays open |  | children #161 and #162 still open |
| C161 | #161 | 07.6 Meet: mute, tab audio and captions | stays open |  | built in #227; real-app check by the owner on a real Meet call |
| C162 | #162 | 07.7 Real Teams call check | stays open |  | real Teams call check by the owner |
| C189 | #189 | Settings unslop, pass 2: a clean, minimal settings panel | close | #227 (closed #194, #197); f71f291 (closed #192); 0287cb2 (closed #196) |  |
| C199 | #199 | Story 18: Settings v2 | stays open |  | child #210 real-app check still open |
| C210 | #210 | 18.11 Real app check | stays open |  | real-app check by the owner (fixes so far in 037702a) |
| C218 | #218 | Story 16: Summary and transcript cleanup | stays open |  | child #223 fresh-install check still open |
| C223 | #223 | 16.7 Fresh-install check with a local Endpoint and OpenRouter | stays open |  | fresh-install check with a local Endpoint and OpenRouter by the owner |
| C234 | #234 | Sarvam speech-to-text for Hindi-English meeting notes (spec) | stays open |  | Sarvam provider not built (SV.1-SV.4) and open questions undecided |
| C235 | #235 | SV.1 Sarvam as a provider kind | stays open |  | not built: no Sarvam provider kind in the code |
| C236 | #236 | SV.2 Sarvam batch job client | stays open |  | not built: no Sarvam batch job client |
| C237 | #237 | SV.3 Meeting write-ups through Sarvam | stays open |  | not built: meeting write-ups through Sarvam |
| C238 | #238 | SV.4 Choosing Sarvam's mode and language, and Words to remember as keyterms | stays open |  | not built: Sarvam mode, language and keyterms |
| C239 | #239 | Stop when the call ends never stops the recording | stays open |  | fix in 5b9f8ee; real-app check by the owner on real Slack, Teams and Meet calls |
| C240 | #240 | Settings scrolls back to the top when you return to a page | close | 3adb191; src/routes/settings/+page.svelte::scrolled |  |
| C243 | #243 | Deepgram speech-to-text for cloud meeting transcription (spec) | stays open |  | Deepgram speech-to-text not built |
| C250 | #250 | Meetings for your agents: a read-only MCP server (spec) | stays open |  | built in #253 (FTS5 index in memory, not a table); real-app check by the owner in Claude Code and Codex |
| C251 | #251 | Save each meeting as Markdown in a folder (spec) | stays open |  | built in #254; real-app check by the owner (folder picker, Obsidian vault, unplugged drive) |
| C252 | #252 | Ask this meeting: Chat first build (spec) | stays open |  | built in #255; real-app check by the owner with a tools model and a no-tools model |
| C256 | #256 | Trial: beta.25 → beta.26 charge sheet and rulings (first /trial run) | stays open |  | no charge fixed yet (C1, C2, C6, C12, C16, C17 blocking; quality charges and manual checks too) |

## Names

Every person or company name found in a public text, and where it is already public. `kept` means it appears in no tracked file or issue yet and the builder proposes to keep it (see *Calls for the owner*).

| Name | Where public |
|---|---|
| 0kzh (GitHub user, Glisse author) | kept: public company, product or account; first named in the repo by this job |
| Acme (fictional sample company) | docs/index.html, docs/settings.html, #256 |
| addyo07 (HF user) | kept: public company, product or account; first named in the repo by this job |
| AI4Bharat | kept: public company, product or account; first named in the repo by this job |
| Alibaba Qwen | src-tauri/src/ai.rs; docs/index.html |
| altunenes (GitHub user, parakeet-rs author) | models/local.json; src-tauri/src/models.rs |
| altunenes (person handle, parakeet-rs author) | src-tauri/src/models.rs |
| Ana | kept: public company, product or account; first named in the repo by this job |
| anomalyco (OpenCode) | #250, GLOSSARY.md |
| Anthropic | GLOSSARY.md; docs/adr/0002-agents-as-ai-provider.md; GLOSSARY.md, docs/adr/0002-agents-as-ai-provider.md, #138; #138, GLOSSARY.md |
| Apple | #246, #214, README.md; #246 #214 #193; README.md; PRODUCT.md, README.md, #214; #246, #214, #193, #68, PRODUCT.md |
| Arc browser | #239 #214 |
| Argmax | kept: public company, product or account; first named in the repo by this job |
| ARTPARK | kept: public company, product or account; first named in the repo by this job |
| AssemblyAI | kept: public company, product or account; first named in the repo by this job |
| Azure | #234 |
| Baseten | kept: public company, product or account; first named in the repo by this job |
| Blaizzy (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| bodhan-ai (HF org) | kept: public company, product or account; first named in the repo by this job |
| Brave | #214; docs/index.html |
| Brendonovich (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| Chromium | #156 #155; #156, #155 |
| Claude | #256 #250 #138; #256, #250, #138 |
| Claude Code | #256, #250, #138, .claude/agents/factory-builder.md |
| Cloudflare | .claude/skills/security-audit/SOURCE.md |
| Codex | #250, GLOSSARY.md |
| Codex / Claude Code / Gemini CLI | #250, GLOSSARY.md |
| Cohere | kept: public company, product or account; first named in the repo by this job |
| Conductor | docs/adr/0002-agents-as-ai-provider.md |
| cstr (person handle, HF GGUF publisher) | kept: public company, product or account; first named in the repo by this job |
| Cursor | #198, #197, #191, #63, design/prototype-logo.html |
| Cursor (Anysphere) | docs/adr/0002-agents-as-ai-provider.md |
| Debian / Xcode / Homebrew / Docker | kept: public company, product or account; first named in the repo by this job |
| Deepgram | #243 |
| Desert Ant | #208 #197 #193; PRODUCT.md; PRODUCT.md, design/specimen.html, #208 |
| Desert Ant Labs | #208, #197, PRODUCT.md; #208, #197, #193, #46, PRODUCT.md |
| Dhruv (repo owner's first name, used as a sample person name) | README.md, docs/index.html, #248 |
| Discord | #214 |
| E2B | kept: public company, product or account; first named in the repo by this job |
| earendil-works (Pi) | kept: public company, product or account; first named in the repo by this job |
| Electron | #56 (comment); #56 |
| ElevenLabs | #234 |
| FaceTime | #214 |
| Factory Droid / Devin / Amp (agent products) | kept: public company, product or account; first named in the repo by this job |
| Fathom | #150 |
| Fathom (product) | #150 |
| Fireflies (product) | kept: public company, product or account; first named in the repo by this job |
| Firefox | #214; src-tauri/src/calls.rs |
| Fireworks | kept: public company, product or account; first named in the repo by this job |
| FluidInference / FluidAudio | kept: public company, product or account; first named in the repo by this job |
| FunAudioLLM (SenseVoice) | kept: public company, product or account; first named in the repo by this job |
| Gemini | docs/index.html |
| ggerganov (person handle, whisper.cpp author) | src-tauri/src/models.rs, #124 |
| ggml-org (llama.cpp) | #124, #44 |
| GitHub | #258, #256; #258, #256, #248, #210, .claude/factory/config.md |
| GitHub / GitLab / Copilot | #258 (GitHub only) |
| GitHub Copilot | kept: public company, product or account; first named in the repo by this job |
| Glisse | kept: public company, product or account; first named in the repo by this job |
| Gmail | src-tauri/src/agent.rs |
| Google | #251, #250, README.md; #251 #250 #214; README.md; #251, #250, #214, #161, PRODUCT.md |
| Google (Google Meet) | PRODUCT.md, README.md, #214 |
| Google Chrome | #251 #250 #239; DESIGN.md; #251, #250, #239, #214, src-tauri/src/agent_read.rs |
| Google Docs | kept: public company, product or account; first named in the repo by this job |
| Google Gemini | docs/index.html; docs/settings.html |
| Google Gemini / Antigravity | docs/index.html (Gemini) |
| Google Meet | #214, #147, PRODUCT.md |
| Granola | #214 #150 |
| Granola (product) | #214, #150 |
| Groq | #243, #45, #39; #243 #45 #39; #243, #45, #39, tests/ai-log.spec.ts |
| handy-computer (HF/GitHub account) | kept: public company, product or account; first named in the repo by this job |
| Hex | #136, #214, PRODUCT.md |
| Hex (dictation app) | #214 #136 |
| Hex Labs | #214, #136 |
| Hugging Face | #63, #44, PRODUCT.md; #63 #44 #41; PRODUCT.md; PRODUCT.md, src-tauri/src/download.rs, #63; #63, #44, #41, #40, PRODUCT.md |
| IBM (Granite) | kept: public company, product or account; first named in the repo by this job |
| IBM Granite | kept: public company, product or account; first named in the repo by this job |
| IIT Madras | kept: public company, product or account; first named in the repo by this job |
| Intel | kept: public company, product or account; first named in the repo by this job |
| istupakov (person handle, HF model publisher) | src-tauri/src/models.rs |
| Jamie (meeting recorder product) | kept: public company, product or account; first named in the repo by this job |
| jatsharma (HF user) | kept: public company, product or account; first named in the repo by this job |
| JetBrains | kept: public company, product or account; first named in the repo by this job |
| john-rocky (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| Josh Talks | kept: public company, product or account; first named in the repo by this job |
| jundot (oMLX author handle) | kept: public company, product or account; first named in the repo by this job |
| k2-fsa (sherpa-onnx) | kept: public company, product or account; first named in the repo by this job |
| Kiro | kept: public company, product or account; first named in the repo by this job |
| Krisp (product) | kept: public company, product or account; first named in the repo by this job |
| Kubernetes | #105 |
| Kyutai | kept: public company, product or account; first named in the repo by this job |
| Laya | kept: public company, product or account; first named in the repo by this job |
| Liquid (AI) | #210, #208 |
| LiteLLM / BerriAI | kept: public company, product or account; first named in the repo by this job |
| LM Studio | #223, #194, GLOSSARY.md; #223 #194 #110; GLOSSARY.md |
| MacWhisper (product) | kept: public company, product or account; first named in the repo by this job |
| mayank-dubey-ai (HF user) | kept: public company, product or account; first named in the repo by this job |
| Mercury / Clef / Longcat / MiniMax / Kimi / DeepSeek / GLM / Qwen / Grok / OpenClaw (model or vendor names) | kept: public company, product or account; first named in the repo by this job |
| Meta | kept: public company, product or account; first named in the repo by this job |
| Meta (Muse Code) | kept: public company, product or account; first named in the repo by this job |
| Microsoft | #214 #68; docs/index.html; docs/index.html, #214 |
| Microsoft (Teams) | #214, #68 |
| Microsoft Edge | #214 |
| Microsoft Teams | docs/index.html, #214; #239, #214, #207, #192, docs/index.html |
| Mistral | kept: public company, product or account; first named in the repo by this job |
| ml-explore (MLX) | kept: public company, product or account; first named in the repo by this job |
| models.dev | kept: public company, product or account; first named in the repo by this job |
| Moonshine | kept: public company, product or account; first named in the repo by this job |
| Moonshine AI / Useful Sensors | kept: public company, product or account; first named in the repo by this job |
| Mozilla Common Voice | src-tauri/src/calls.rs (Mozilla only) |
| mtr1920 (HF user) | kept: public company, product or account; first named in the repo by this job |
| NEAR | kept: public company, product or account; first named in the repo by this job |
| Notion | docs/index.html |
| Notion (product) | docs/index.html |
| NVIDIA | #193, #125; #193 #125; docs/index.html; design/specimen.html, docs/index.html, #193; #193, #125, design/specimen.html |
| Obsidian | #251, src-tauri/src/folders.rs |
| Ollama | #223, #195, GLOSSARY.md; #223 #195 #194; GLOSSARY.md; GLOSSARY.md, PRODUCT.md, #223; #223, #195, #194, #191, GLOSSARY.md |
| OpenAI | #252, #243, #194, GLOSSARY.md; #252 #243 #237; #252, #243; #252, #243, #237, #236, .claude/skills/codebase-design/SOURCE.md |
| OpenCode | #250; GLOSSARY.md; #250, GLOSSARY.md |
| OpenRouter | #252, #243, #194, GLOSSARY.md; #252 #243 #234; GLOSSARY.md; GLOSSARY.md, PRODUCT.md, #252; #252, #243, #234, #223, GLOSSARY.md |
| Oriserve | models/local.json; src-tauri/src/runtime.rs |
| oruk (person handle, HF model publisher) | kept: public company, product or account; first named in the repo by this job |
| Otter (product) | kept: public company, product or account; first named in the repo by this job |
| oxiglade (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| Parakeet | #193, #148, #125, #105, PRODUCT.md |
| Parakeet / Whisper / Voz / Uhm / Jev | #193, #39, PRODUCT.md |
| Perplexity | kept: public company, product or account; first named in the repo by this job |
| Photon / moondream | kept: public company, product or account; first named in the repo by this job |
| Pi | #250, GLOSSARY.md |
| Pi (agent, Pi RPC) | #250, GLOSSARY.md |
| Pi (coding agent) | #250; GLOSSARY.md |
| pingdotgg (T3 Code) | docs/adr/0002-agents-as-ai-provider.md |
| Pipecat | kept: public company, product or account; first named in the repo by this job |
| Playwright | #256, #248; #256, #248, #246, #206, .claude/skills/diagnosing-bugs/SKILL.md |
| PostgreSQL | kept: public company, product or account; first named in the repo by this job |
| prithivMLmods (person handle, HF publisher) | kept: public company, product or account; first named in the repo by this job |
| Priya | #251, #250, design/specimen.html |
| Qwen | docs/index.html |
| Qwen / Alibaba | docs/index.html, #195 |
| Raycast | kept: public company, product or account; first named in the repo by this job |
| Read.ai (product) | kept: public company, product or account; first named in the repo by this job |
| Rectangle | kept: public company, product or account; first named in the repo by this job |
| Requesty | kept: public company, product or account; first named in the repo by this job |
| Safari | #214; docs/index.html; #214, design/specimen.html |
| Sarvam | #243 #238 #237; #243, #238, #237, #236 |
| selfup (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| Shuru / superhq-ai | docs/adr/0003-agents-under-seatbelt.md |
| Silero | kept: public company, product or account; first named in the repo by this job |
| Slack | #250 #246 #239; docs/index.html; docs/index.html, #250; #250, #246, #239, #214, docs/index.html |
| SpaceXAI | kept: public company, product or account; first named in the repo by this job |
| Spotify | kept: public company, product or account; first named in the repo by this job |
| Superwhisper (product) | kept: public company, product or account; first named in the repo by this job |
| SvelteKit | README.md, docs/settings.html |
| svkozak (GitHub handle, person) | kept: public company, product or account; first named in the repo by this job |
| T3 Code | docs/adr/0002-agents-as-ai-provider.md |
| Tauri | #256 #251 #250; .claude/skills/release/SKILL.md; README.md, #256; #256, #251, #250, #248, .claude/factory/config.md |
| Together (Together AI) | #45, #39 |
| Trelis | kept: public company, product or account; first named in the repo by this job |
| TypeSafe | src-tauri/src/ai.rs, docs/index.html |
| utilityai (GitHub org, llama-cpp-2) | kept: public company, product or account; first named in the repo by this job |
| Vercel | kept: public company, product or account; first named in the repo by this job |
| Voice Arena | kept: public company, product or account; first named in the repo by this job |
| Voxtral (Mistral) | kept: public company, product or account; first named in the repo by this job |
| Webex | #214 |
| WhatsApp | #214; docs/index.html; #214, docs/index.html |
| Whisper | #246, #243, #238, #234, PRODUCT.md |
| Windows | #251, #193, #190, #133, .claude/skills/diagnosing-bugs/SKILL.md |
| Wispr Flow | kept: public company, product or account; first named in the repo by this job |
| YouTube | kept: public company, product or account; first named in the repo by this job |
| Zackriya (Meetily) | kept: public company, product or account; first named in the repo by this job |
| Zed Industries | #256, #243 |
| Zoom | #214 #150 #147; PRODUCT.md, #214; #214, #150, #147, PRODUCT.md |

## Calls for the owner

| Row | Path | Call (builder's proposal) |
|---|---|---|
| R016 | ask-meeting/issues/01-tool-calling.md | parent is the existing issue #252; apply sets its milestone with one `issue edit --milestone`, its only edit to an existing issue (Q21) |
| R022 | auto-update/issues/01-update-ui-prototype.md | evidence is the `## Answer` section in the body |
| R023 | auto-update/issues/02-updater-facts.md | evidence is the `## Answer` section in the body |
| R025 | auto-update/issues/04-slice-story-14.md | evidence is the `## Answer` section in the body |
| R033 | dictation-sounds/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R034 | echo-bleed/fixtures/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R038 | echo-bleed/map.md | folder has spec and map: spec is the parent; the map is a closed child, `Part of` it, with no `wayfinder:map` label (Q21) |
| R039 | echo-bleed/probe/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R047 | learn-from-dictations/issues/01-read-back-across-apps.md | evidence is the `## Answer` section in the body |
| R057 | learn-from-dictations/prototype/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R078 | markdown-to-folder/issues/01-folder-picker.md | parent is the existing issue #251; apply sets its milestone with one `issue edit --milestone`, its only edit to an existing issue (Q21) |
| R084 | markdown-to-folder/map.md | folder has spec and map: the spec's twin #251 is the parent; the map is a closed child, `Part of` it, with no `wayfinder:map` label (Q21) |
| R094 | meeting-settings-ux/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R095 | meeting-settings-ux/inventory.md | other markdown: proposed wiki |
| R105 | meeting-settings-ux/judge-brief.md | other markdown: proposed drop |
| R112 | meeting-settings-ux/retrial-brief.md | other markdown: proposed drop |
| R122 | meetings-mcp/issues/01-wal.md | parent is the existing issue #250; apply sets its milestone with one `issue edit --milestone`, its only edit to an existing issue (Q21) |
| R129 | meetings-mcp/map.md | folder has spec and map: the spec's twin #250 is the parent; the map is a closed child, `Part of` it, with no `wayfinder:map` label (Q21) |
| R134 | myna/handoffs/03-models-ticket-3.md | handoff dropped (Q12) |
| R135 | myna/handoffs/04-dictation-ticket-2.md | handoff dropped (Q12) |
| R136 | myna/handoffs/04-dictation-ticket-3.md | handoff dropped (Q12) |
| R137 | myna/handoffs/04-dictation-ticket-7-llm-cleanup.md | handoff dropped (Q12) |
| R144 | qol/issues/01-research.md | evidence is the `## Answer` section in the body |
| R172 | rules-cleanup/fixtures/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R173 | rules-cleanup/issues/01-raw-model-output.md | evidence is the `## Answer` section in the body |
| R174 | rules-cleanup/issues/02-model-biasing.md | evidence is the `## Answer` section in the body |
| R175 | rules-cleanup/issues/03-filler-list.md | evidence is the `## Answer` section in the body |
| R176 | rules-cleanup/issues/04-repeats-and-stutters.md | evidence is the `## Answer` section in the body |
| R177 | rules-cleanup/issues/05-words-to-remember.md | evidence is the `## Answer` section in the body |
| R178 | rules-cleanup/issues/06-non-english.md | evidence is the `## Answer` section in the body |
| R179 | rules-cleanup/issues/07-rules-switch.md | evidence is the `## Answer` section in the body |
| R181 | rules-cleanup/issues/09-how-rules-work.md | evidence is the `## Answer` section in the body |
| R182 | rules-cleanup/issues/10-apple-speech.md | evidence is the `## Answer` section in the body |
| R183 | rules-cleanup/issues/11-spoken-numbers.md | evidence is the `## Answer` section in the body |
| R196 | settings-prototype/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R202 | shots/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R214 | stop-when-call-ends/map.md | nothing newer: the helper drafted a comment restating that #214 resolved the map; the builder judged it adds nothing to #214 |
| R215 | story-18/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R217 | stt-catalog/issues/01-stt-model-candidates.md | evidence is the `## Answer` section in the body |
| R222 | unslop-ui/settings-v2/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R232 | unslop-ui/shots/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| R234 | unslop-ui/story/ | keep (not tracker text; deleting a never-committed file cannot be undone); owner may switch to drop |
| — | Names table | company, product and account names no tracked file or issue names yet are kept (public vendors and publishers cited in research); none is removed |
| — | Names table | the example speaker name in speaker-editing ticket 03 is kept as an invented example |
| — | meeting text | the interview meeting title and participant name in the markdown-to-folder, meetings-mcp and ask-meeting specs are already public in #250 and #251; their merge rows send nothing of it |
| — | meeting text | local-ai ticket 27 (docs/wiki/local-ai/issues/27-live-seatbelt-run.md) holds sample meeting lines from a live test; they read as a test fixture and were already committed |
| — | leak-check.sh | pattern let through: `git@github.com` (an SSH remote, not an address) |
| — | single maps | story milestone picks: live-text in 05 · Meetings, live-chapters in 16 · Summary; maps with no fitting story go to Ideas (none today) |
| — | meeting-title/map.md | marked done: the built feature names the meeting after the write-up, not while recording as the map asks |
| — | real-app checks | every ticket or issue whose only remaining work is the owner's real-app check stays open |
| — | docs/wiki status (Q20) | each wiki `Status:` line now links its GitHub milestone and story issue; stories with no milestone (02, 06, 08, 09, 11, 12, 13, 15, 17) and the phase 1 spec link the milestones list; local-ai tickets link the milestone “10 · AI providers and models” |
| — | titles | repeated ticket titles (Real check, Settings row) get " · <milestone>" appended |
| — | Names table | a name marked `removed` is written as `sha256:<hash of the lowercased name>` so the table itself does not publish it; leak-check.sh matches the hash |

## To create

| Kind | Name |
|---|---|
| label | needs-triage |
| milestone | Agents as an AI provider |
| milestone | Architecture follow-ups |
| milestone | Ask this meeting |
| milestone | Echo bleed |
| milestone | Learn from bad dictations |
| milestone | Save meetings as Markdown |
| milestone | Meeting playback |
| milestone | Meeting notes settings overview |
| milestone | Meetings for your agents (MCP) |
| milestone | Paste last dictation |
| milestone | Quality of life |
| milestone | Rules cleanup |
| milestone | Speaker editing |
| milestone | Speech-to-text catalog |
