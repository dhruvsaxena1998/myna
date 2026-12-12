# Test coverage

Measured on 2026-12-04, on commit `051310e` of the branch of factory job 437 (#440), after the command layer's tests (#441). Rust: 81.74% of lines run. UI: 95.28% of the lines that the UI tests load. Unit tests: 91.11% of the one `src/lib` file they import.

Of the modules that match a High row of the trial's risk list, the least covered are `agent.rs` (37%), `dictation.rs` (62%) and `meeting_session.rs` (83%). Most of the lines that no test runs need the app window, a macOS permission, the microphone or a downloaded model. Seven modules have lines that a test can run without them, the largest in `agent.rs`: how it builds an agent's sandbox and arguments.

## Measure again

Run `mise install` once: `mise.toml` pins `cargo-llvm-cov`. Then, from the repo root:

```sh
pnpm coverage:rust   # Rust tests, line coverage per .rs file of src-tauri/src
pnpm coverage:ui     # Playwright tests in WebKit, per .svelte and .ts file of src/ that a test loads
pnpm coverage:unit   # Node unit tests (pnpm test:unit), per src/lib file they import
```

Each command prints its table. The machine-readable output goes to `coverage/`, which git ignores. No coverage number fails the gate.

## Rust

`pnpm coverage:rust`, 474 tests passed, 10 ignored.

| File | Lines | Not run | Line coverage |
|---|--:|--:|--:|
| `addon.rs` | 580 | 10 | 98.28% |
| `agent.rs` | 368 | 232 | 36.96% |
| `agent_read.rs` | 352 | 23 | 93.47% |
| `ai.rs` | 1388 | 91 | 93.44% |
| `ai_log.rs` | 358 | 82 | 77.09% |
| `apple.rs` | 28 | 18 | 35.71% |
| `calls.rs` | 318 | 14 | 95.60% |
| `chat.rs` | 360 | 30 | 91.67% |
| `cleanup.rs` | 333 | 26 | 92.19% |
| `dictation.rs` | 321 | 122 | 61.99% |
| `download.rs` | 241 | 44 | 81.74% |
| `echo.rs` | 354 | 39 | 88.98% |
| `feedback.rs` | 301 | 7 | 97.67% |
| `fnkey.rs` | 65 | 45 | 30.77% |
| `folder.rs` | 21 | 21 | 0.00% |
| `folders.rs` | 207 | 18 | 91.30% |
| `follow_up.rs` | 155 | 17 | 89.03% |
| `lib.rs` | 1509 | 1230 | 18.49% |
| `look.rs` | 203 | 63 | 68.97% |
| `main.rs` | 10 | 10 | 0.00% |
| `markdown.rs` | 403 | 18 | 95.53% |
| `mcp.rs` | 177 | 32 | 81.92% |
| `meeting.rs` | 2248 | 124 | 94.48% |
| `meeting_session.rs` | 974 | 162 | 83.37% |
| `models.rs` | 695 | 42 | 93.96% |
| `notify.rs` | 37 | 12 | 67.57% |
| `permissions.rs` | 90 | 40 | 55.56% |
| `pill.rs` | 129 | 87 | 32.56% |
| `rules.rs` | 448 | 5 | 98.88% |
| `runtime.rs` | 263 | 115 | 56.27% |
| `session.rs` | 974 | 100 | 89.73% |
| `shortcuts.rs` | 371 | 12 | 96.77% |
| `speakers.rs` | 108 | 0 | 100.00% |
| `storage.rs` | 219 | 9 | 95.89% |
| `stt.rs` | 64 | 1 | 98.44% |
| `summary.rs` | 633 | 34 | 94.63% |
| `title.rs` | 96 | 12 | 87.50% |
| `trace.rs` | 240 | 8 | 96.67% |
| `transcript.rs` | 281 | 13 | 95.37% |
| `update.rs` | 460 | 33 | 92.83% |
| `voice.rs` | 169 | 2 | 98.82% |
| `voz.rs` | 48 | 20 | 58.33% |
| `who.rs` | 34 | 14 | 58.82% |
| **Total** | 16633 | 3037 | 81.74% |

## The command layer before and after #441

| File | Lines not run before | Line coverage before | Lines not run after | Line coverage after |
|---|--:|--:|--:|--:|
| `lib.rs` | 1274 of 1306 | 2.45% | 1230 of 1509 | 18.49% |
| `permissions.rs` | 45 of 45 | 0.00% | 40 of 90 | 55.56% |
| `mcp.rs` | 97 of 97 | 0.00% | 32 of 177 | 81.92% |
| `notify.rs` | 14 of 14 | 0.00% | 12 of 37 | 67.57% |

The line counts grow because the tests are in the same files. The lines that are still not run are in commands that only pass data on, or in code that needs the app window, the menu bar, a macOS permission, a notification or the Swift bridge. The pack's `build.md` lists them function by function.

## UI

`pnpm coverage:ui`: 407 tests, 406 passed and 1 skipped (the check that a normal run is not instrumented skips itself in a coverage run). The table has the files that a test loaded. A file that no test loads is not in it.

The last column is nyc's "Uncovered Line #s". It lists lines that never ran and also lines with a branch that never ran, so a file at 100% line coverage can still list lines there (`Pill.svelte`).

`tests/history.spec.ts` and `tests/traces.spec.ts` run on a fixed clock: the page's zone is pinned to UTC (`test.use({ timezoneId: "UTC" })`) and its clock to 2026-06-15 12:00 UTC (`page.clock.setFixedTime`), so the page sees 12:00 local time whatever the machine's zone or `TZ`. Their "Today" and "Yesterday" checks build dictations 1 and 30 hours before "now", and with the machine's clock they failed between 00:00 and 06:00 ([factory job 453](../../factory/453-three-ui-tests-fail-every/spec.md)).

| Folder or file | Line coverage | Uncovered lines (nyc) |
|---|--:|---|
| **All files** | 95.28% | |
| **`src/lib/`** | 95.52% | |
| &nbsp;&nbsp;`AgentsRead.svelte` | 93.75% | 18 |
| &nbsp;&nbsp;`AiLog.svelte` | 94.77% | 40,104,114,145-146,191,216 |
| &nbsp;&nbsp;`AiProviders.svelte` | 97.76% | 145,159-160,239,274-275,474 |
| &nbsp;&nbsp;`AskPanel.svelte` | 82.29% | 44,73-75,82-98,129-132 |
| &nbsp;&nbsp;`BrowserAddon.svelte` | 97.14% | 23 |
| &nbsp;&nbsp;`CleanupStyles.svelte` | 100% | 42,53-59,79,107-122 |
| &nbsp;&nbsp;`ClearAll.svelte` | 100% |  |
| &nbsp;&nbsp;`Correct.svelte` | 92.59% | 27,37 |
| &nbsp;&nbsp;`DebugSize.svelte` | 100% | 16 |
| &nbsp;&nbsp;`ErrorState.svelte` | 100% |  |
| &nbsp;&nbsp;`Experimental.svelte` | 100% | 35 |
| &nbsp;&nbsp;`FixRow.svelte` | 100% | 9 |
| &nbsp;&nbsp;`Fixes.svelte` | 94.44% | 16 |
| &nbsp;&nbsp;`FolderSuggest.svelte` | 72.22% | 20-25 |
| &nbsp;&nbsp;`General.svelte` | 100% | 76-96,113,118,126-127,133-134 |
| &nbsp;&nbsp;`History.svelte` | 97.56% | 37,55 |
| &nbsp;&nbsp;`HostPill.svelte` | 100% | 6 |
| &nbsp;&nbsp;`MarkdownFolder.svelte` | 55.55% | 13-18,36-43 |
| &nbsp;&nbsp;`Meeting.svelte` | 95.02% | …78,304,485-492,507,587,611 |
| &nbsp;&nbsp;`MeetingChat.svelte` | 47.36% | 19-28,36-37 |
| &nbsp;&nbsp;`MeetingNotes.svelte` | 100% | 62,95 |
| &nbsp;&nbsp;`MeetingStt.svelte` | 97.36% | 44,67 |
| &nbsp;&nbsp;`MeetingTitle.svelte` | 66.66% | 19-28 |
| &nbsp;&nbsp;`Meetings.svelte` | 99.37% | 30 |
| &nbsp;&nbsp;`ModelList.svelte` | 97.89% | 42,104 |
| &nbsp;&nbsp;`ModelRow.svelte` | 100% | 16,25,31,36-42,46,48-49 |
| &nbsp;&nbsp;`Overview.svelte` | 98.75% | 150 |
| &nbsp;&nbsp;`Permissions.svelte` | 90.32% | 68-71 |
| &nbsp;&nbsp;`Pill.svelte` | 100% | 35-38,45-52,59-64,78,97 |
| &nbsp;&nbsp;`PillLook.svelte` | 100% | 30-41 |
| &nbsp;&nbsp;`SelectMenu.svelte` | 88.34% | 87-94,126-130 |
| &nbsp;&nbsp;`ShortcutButton.svelte` | 100% |  |
| &nbsp;&nbsp;`StagePath.svelte` | 100% |  |
| &nbsp;&nbsp;`SummarySettings.svelte` | 96.15% | 36-37,48 |
| &nbsp;&nbsp;`Thumbs.svelte` | 100% |  |
| &nbsp;&nbsp;`Traces.svelte` | 98.02% | 50,64-65 |
| &nbsp;&nbsp;`TranscriptCleanup.svelte` | 95.12% | 27-28 |
| &nbsp;&nbsp;`UnloadAfter.svelte` | 100% | 29-30 |
| &nbsp;&nbsp;`VoiceShortcut.svelte` | 100% | 107-117,126 |
| &nbsp;&nbsp;`Words.svelte` | 100% | 78-79 |
| &nbsp;&nbsp;`Write.svelte` | 96.42% | 32-33 |
| &nbsp;&nbsp;`Yours.svelte` | 100% | 19-42,55 |
| &nbsp;&nbsp;`downloads.svelte.ts` | 95.65% | 27 |
| &nbsp;&nbsp;`feedback.ts` | 100% |  |
| &nbsp;&nbsp;`fuzzy.ts` | 100% | 20 |
| &nbsp;&nbsp;`look.ts` | 100% |  |
| &nbsp;&nbsp;`meetings.ts` | 100% | 61,90,108-125 |
| &nbsp;&nbsp;`models.ts` | 100% |  |
| &nbsp;&nbsp;`press.ts` | 100% | 5-10 |
| &nbsp;&nbsp;`recorder.svelte.ts` | 100% | 36 |
| &nbsp;&nbsp;`shortcut.ts` | 100% | 28 |
| &nbsp;&nbsp;`stats.ts` | 100% | 39-44,72,104-106,135,141-145 |
| &nbsp;&nbsp;`trace.ts` | 70% | 32-38 |
| &nbsp;&nbsp;`updates.svelte.ts` | 87.5% | 20 |
| &nbsp;&nbsp;`yours.ts` | 100% | 10,16,40 |
| **`src/routes/`** | 100% | |
| &nbsp;&nbsp;`+layout.svelte` | 100% |  |
| &nbsp;&nbsp;`+layout.ts` | 100% |  |
| **`src/routes/main/`** | 94.67% | |
| &nbsp;&nbsp;`+page.svelte` | 96.12% | 74,103,129-131,242,247 |
| &nbsp;&nbsp;`+page.ts` | 78.57% | 11,17,27 |
| **`src/routes/pill/`** | 95.62% | |
| &nbsp;&nbsp;`+page.svelte` | 95.62% | 151,153,167-168,171-172 |
| **`src/routes/settings/`** | 91.15% | |
| &nbsp;&nbsp;`+page.svelte` | 93.66% | …82,287,320,326,365,367,373 |
| &nbsp;&nbsp;`+page.ts` | 76.92% | 21,36,42,48,61,75,81,87,94 |
| **`src/routes/update/`** | 100% | |
| &nbsp;&nbsp;`+page.svelte` | 100% | 70,84-86,99 |
| &nbsp;&nbsp;`+page.ts` | 100% |  |

## Unit tests

`pnpm coverage:unit`: 49 tests passed. They import one file of `src/`:

| File | Line coverage | Lines not run |
|---|--:|---|
| `src/lib/meetings.ts` | 91.11% | 104-109, 115-117, 120-122 |

The UI tests also run `meetings.ts`: 100% of its lines in the UI table.

## Least covered modules that matter most

Ranked by the rows of `.claude/skills/factory-review/risk.md`: the modules that match a High row first, then those that match a Medium row, each group from the lowest line coverage. The four command layer files are left out: #441 tested what can run without the app.

| Module | Line coverage | Row | The lines no test runs |
|---|--:|---|---|
| `agent.rs` | 36.96% | High: Agent sandbox | Starting an agent needs its binary. **The version check, the arguments and the files each agent may read and write (`run`), and the Seatbelt profile text (`profile`), do not.** |
| `dictation.rs` | 61.99% | High: Concurrency (dictation lifecycle) | The microphone (`record`), the pasteboard and key events (`via_clipboard`, `type_out`, `cmd_v`, `paste`). |
| `meeting_session.rs` | 83.37% | High: Concurrency (meeting session lifecycle) | The `Mac` world: the menu bar, the pill, the microphone, notifications. **Also what the session tells the world when a start or a save fails, and `rename` and `delete`, which run against the tests' fake world.** |
| `session.rs` | 89.73% | High: Concurrency (dictation lifecycle) | The `Mac` world and diarization with a downloaded model. **Also `busy` and two error messages for a model that is not installed.** |
| `folders.rs` | 91.30% | High: User data loss | **Two "isn't there anymore" errors and `suggest_on`.** |
| `update.rs` | 92.83% | High: Permissions & signing (the update path) | The Tauri updater and the app handle, and two error formatters. |
| `ai.rs` | 93.44% | High: Names a build looks up (Keychain) | The real Keychain, and default methods of the provider trait. |
| `models.rs` | 93.96% | High: Names a build looks up (models folder) | The macOS version from `sw_vers`, a path under `HOME`, and a Hugging Face answer that does not parse. |
| `meeting.rs` | 94.48% | High: Concurrency, User data loss | Microphone capture (`Cpal`). |
| `markdown.rs` | 95.53% | High: User data loss | **The clean-up after a file write fails.** |
| `storage.rs` | 95.89% | High: Stored data | The summary counts 9 lines; the per-line report names none. |
| `pill.rs` | 32.56% | Medium: IPC (`pill_hit`) | The pill's window. |
| `apple.rs` | 35.71% | Medium: Background work (model loading) | Apple Speech through the Swift bridge, macOS 26+. |
| `runtime.rs` | 56.27% | Medium: Background work (model loading) | Downloaded models: their tests are `#[ignore]`. |
| `voz.rs` | 58.33% | Medium: Background work (model loading) | The Voz SDK through the Swift bridge, which downloads and loads the weights. |
| `who.rs` | 58.82% | Medium: Background work (model loading) | The Who SDK through the Swift bridge, like Voz. |
| `download.rs` | 81.74% | Medium: Background work (downloads) | The network (`fetch`, `get_text`). **Unpacking an archive (`unpack`) and the check of the unpacked file do not need it.** |
| `title.rs` | 87.50% | Medium: Background work (titles) | Default methods of the provider trait and two early returns. |
| `follow_up.rs` | 89.03% | Medium: Background work (summaries, folders) | **The events a folder suggestion sends, and Retry on a suggestion (`file_again`), which run against a fake app.** |
| `cleanup.rs` | 92.19% | Medium: Background work (cleanup) | The list of installed apps, read from `/Applications`, and one error message. |
| `summary.rs` | 94.63% | Medium: Background work (summaries) | Three early returns and default methods of the provider trait. |

The words in bold are gaps that a test can close without hardware or a model. The pack of job 437 proposes a ticket for each.

## What the numbers leave out

- **Tests that need downloaded models.** The `#[ignore]` tests in `runtime.rs` and the speech-to-text modules need models that `cargo test` does not download. `cargo llvm-cov` runs the same tests as `cargo test`, so their lines count as not run.
- **Code that needs hardware or a macOS permission.** The microphone, system audio, Accessibility, notifications, the menu bar and the app window. The trial's manual checklists cover them.
- **The browser extension** (`extension/`). Its tests (`pnpm test:extension`) are not measured.
- **The factory dashboard** (`factory/dashboard/`). Not measured, and its tests are not in the gate.
- **UI files that no test loads.** They are not in the UI table.
