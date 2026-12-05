Nine tickets proposed: seven for the important gaps left after #441's tests, and two bugs found while building and gating this job. Each is a module that matches a High or Medium row of `.claude/skills/trial/risk.md` and has lines that a test can run without hardware or a downloaded model. The foreman files only the ones the owner approves, in the milestone *Test coverage*.

## Test how agent.rs builds an agent's sandbox and arguments

**Filed:** #445

**Report line:** `agent.rs` | 36.96% | High: Agent sandbox (`docs/wiki/testing/coverage.md`, *Least covered modules that matter most*).

**Body:**

Part of #437.

`agent.rs` has 36.96% line coverage, the lowest of the modules on the *Agent sandbox* row of the trial's risk list. Starting an agent needs its binary, but these parts don't, and no test runs them:

- `Agent::run`: the version check against `Kind::min`, the arguments for Claude Code and Codex (the MCP config with no servers, `--model` or `-m` only for a model other than the default), the folders each agent may read and write, and the prompt with Codex's `<instructions>`.
- `Run::profile`: the Seatbelt profile text, with each read and write path and its canonical form.

Move the argument and path building out of `run` into a function that takes the kind, the home folder and the model and returns them, and test it and `profile` with a temporary folder. Leave the `Command::new` line where it is.

## Test what the meeting session tells the user when a start or a save fails

**Filed:** #446

**Report line:** `meeting_session.rs` | 83.37% | High: Concurrency (meeting session lifecycle).

**Body:**

Part of #437.

`meeting_session.rs` has tests that run against a fake world, but these paths don't run in any of them:

- a start that fails: the pill is cleared and the user gets the "Couldn't start meeting notes" notification;
- a save that fails: the "Couldn't save the recording" notification;
- `rename` and `delete`, which also tell the world to refresh the Recent menu.

Add the cases to the existing fake world tests. They need no microphone.

## Test Session::busy and the messages for a model that isn't installed

**Filed:** #447

**Report line:** `session.rs` | 89.73% | High: Concurrency (dictation lifecycle).

**Body:**

Part of #437.

`session.rs` has lines that the fake world tests could run but don't:

- `busy`, which the update restart and call detection read to never interrupt a dictation;
- the errors for a system model whose language is not downloaded, and for an unknown model id.

## Test the folder errors for a folder or meeting that is gone, and suggest_on

**Filed:** #448

**Report line:** `folders.rs` | 91.30% | High: User data loss.

**Body:**

Part of #437.

`folders.rs` moves meetings between folders. Three things no test runs:

- "That folder isn't there anymore." and "That meeting isn't there anymore." when the row was deleted meanwhile;
- `suggest_on`, the *Suggest a folder* switch, which defaults to on.

## Test the clean-up after a Markdown file write fails

**Filed:** #449

**Report line:** `markdown.rs` | 95.53% | High: User data loss.

**Body:**

Part of #437.

When writing a meeting's Markdown file fails, `markdown.rs` removes its partial file. No test makes the write fail. A test can do it with a target folder that it makes read-only, and check that no partial file is left.

## Test unpacking a downloaded archive

**Filed:** #450

**Report line:** `download.rs` | 81.74% | Medium: Background work (downloads).

**Body:**

Part of #437.

`download::unpack` and the check of the unpacked file's size and SHA-256 have no test. They need no network: a test can build a small `.tar.gz` in a temporary folder, then check that the member lands at its path, that the archive and the extracted folder are removed, and that a file with the wrong checksum says "didn't unpack correctly".

## Test what a folder suggestion tells the windows

**Filed:** #451

**Report line:** `follow_up.rs` | 89.03% | Medium: Background work (summaries, folders).

**Body:**

Part of #437.

`follow_up.rs` sends `meeting-folder` after a folder suggestion, also when the suggestion fails, and `file_again` is Retry on a failed suggestion. No test runs them. `FollowUp` takes its app as a trait object, so a test can pass a fake that records the events.

## Cancel can't stop a model download started twice

**Filed:** #452

**Report line:** found while building #441 (`build.md` Round 1, *Not tested*; trial 1, lead L11). Not a coverage gap.

**Body:**

Part of #437.

`model_download` in `src-tauri/src/lib.rs` stores a new cancel flag for the model before it checks whether that model is already downloading. A second start of the same download therefore replaces the running download's flag, and Cancel then sets a flag the running download never reads, so the download carries on.

Check for a running download first and keep its flag, then add a test that starts the same download twice and cancels it.

## Three UI tests fail every night between midnight and 6 a.m.

**Filed:** #453

**Report line:** found by the gate in build round 4 (`build.md` Round 4). Not a coverage gap.

**Body:**

Part of #437.

`tests/history.spec.ts:34` and `tests/traces.spec.ts:76` and `:98` build their fixtures relative to now and expect "Today" for 1 hour ago and "Yesterday" for 30 hours ago. Between 00:00 and 06:00 local time those dates fall on a different day, so the tests fail and the gate fails with them. The browser ignores `TZ`, so setting it doesn't help.

Fix the clock in these tests (Playwright's `page.clock`) to a time of day where the labels are certain, and check they pass when the machine's clock is between midnight and 6 a.m.
