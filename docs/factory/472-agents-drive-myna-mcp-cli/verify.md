---
proved: 38/38
failing: []
---

38/38 proved. No criterion fails. `cargo test --lib`: 539 passed, 0 failed, 11 ignored, in the trial worktree at e70bfc4. Weak spots, none a failing criterion: `lines_by_meeting` has two behaviors no test pins (the order of a meeting's lines, and the per-meeting keep setting, see the mutations below), and the `!l.hidden` filter in `Index::fresh` is covered only by the blanking in `line` (AC17 holds by two guards that back each other up).

## Round 2

Checked in `myna.trial-472-r2` at e70bfc4, one mutation at a time with the whole lib suite, each restored. Round 1's rows for criteria the fixes don't touch are repeated with their round 1 proof, and pass in the 539-test run; they were not mutated again. Mutations on code `meeting.rs` now holds:

| Mutation | Result |
|---|---|
| `hidden = false` in `line` | 16 red |
| `keeps_muted` always true | 13 red |
| echo term removed from `hidden` | 3 red |
| `clean` forced `None` | 7 red |
| text not blanked | 2 red |
| speaker without the label | 4 red |
| `lines_by_meeting` ORDER BY without `start_ms` | 539 green: not pinned |
| `lines_by_meeting` one keep value for every meeting (cache key 0) | 539 green: not pinned |
| the `!l.hidden` filter in `Index::fresh` removed | 539 green: covered by the blanking |

A test left a file behind: with `is_absolute()` removed, `a_relative_claude_config_dir_is_not_found` writes `src-tauri/src/skills/myna/SKILL.md` and leaves it, which fails the next run until it is deleted. Only a failing run does it.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `mcp::tests::the_tools_and_the_commands_are_the_abilities_list`, `mcp::tests::the_tools_are_as_before_the_cli` | `ID.kind` -> "string": 10 tests red incl. the snapshot, restored: green; an edited description: the snapshot red. The snapshot (literal `tools/list` from 1c78416) now makes the comparison more than true-by-construction | pass |
| AC2 | `mcp::tests::a_tool_and_its_command_take_the_same_arguments`, `the_tools_are_as_before_the_cli` | `search`'s `limit` required: false -> true: 4 tests red (this one, `four_read_only_tools...`, the snapshot, AC38's), restored: green | pass |
| AC3 | `mcp::tests::the_cli_prints_what_the_tool_answers`, `a_query_with_a_dash_dash_word_gets_the_tools_answer` | `ID.kind` mutation: red; CLI and MCP answer `the --json flag`, `--force`, `--json reservations` after `--` the same | pass |
| AC4 | `ability.rs` 46-92 (`LIST`, `run`), `mcp.rs` | reading: each `LIST` entry holds its `answer` fn; `run` looks the entry up by tool name; a fifth entry without `answer` fails to compile (`E0063 missing field answer`) | pass |
| AC5 | `ability::tests::the_list_has_four_abilities_and_no_setup_action` | red under the `ID.kind` mutation and a fifth entry only fails to build; unchanged otherwise | pass |
| AC6 | `mcp::tests::four_read_only_tools_with_their_required_arguments` | round 1 `read_only(true)` -> false: red; round 2 `limit` required -> true: red; restored: green | pass |
| AC7 | `ability::tests::list_with_a_limit_prints_that_many_meetings` | round 1: limit mutated: this test and `mcp::...never_more_than_a_hundred` red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC8 | `ability::tests::the_words_after_search_are_one_query` | round 1 query reduced to first word: red; `Index::fresh` now reads `lines_by_meeting`: the search tests (`search_ranks_stems...`) went red under the hidden/keep mutations, so the index build is tested | pass |
| AC9 | `ability::tests::transcript_takes_a_range_and_the_original_words` | round 1 `original` forced false: red; round 2 `clean: None` in `line`: red; restored: green | pass |
| AC10 | `ability::tests::with_the_switch_off_no_command_answers` | round 1: `agent_read::allowed` call removed: this test and `mcp::...switch_off...` red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC11 | `ability::tests::an_error_is_one_sentence_or_one_json_object` | round 1: passes; four error sentences with and without `--json`; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC12 | `ability::tests::help_lists_each_command_then_json_then_skill_setup_with_no_data_folder` | round 1: passes; both `help` and `--help`, with a data folder that does not exist; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC13 | `ability::tests::the_first_argument_picks_what_starts` | round 1: `-` rule removed: red, restored: green; `main.rs` acts on `ability::start`, so the app does not start for `lst`; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC14 | `ability::tests::list_json_has_an_entry_per_meeting_line` | passes; `list` does not use `meeting::lines` | pass |
| AC15 | `ability::tests::search_transcript_and_summary_json`, `a_cut_transcript_says_where_to_carry_on_in_json` | `clean` forced `None` in `meeting::line`: `search_transcript_and_summary_json` and six more red, restored: green | pass |
| AC16 | `ability::tests::an_error_is_one_sentence_or_one_json_object`, `a_wrong_argument_names_itself_and_runs_nothing`, `with_the_switch_off_no_command_answers` | round 1: JSON error sent to stderr: three tests red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC17 | `ability::tests::a_left_out_line_never_leaves`, `agent_read` left-out tests, `ability::tests::every_meetings_lines_in_one_read_are_each_meetings_lines` | in `line`: `hidden = false`: 16 tests red incl. these; `keeps_muted` forced true: 13 red incl. `a_left_out_line_never_leaves`; echo term dropped: 3 red (`list_shows_each_meeting...`, the echo test, `title`); text no longer blanked: 2 red (`meeting::` tests only, the AC17 tests stay green because the `!hidden` filters cover it). Removing the `!l.hidden` filter in `Index::fresh` alone: 539 green (the blanking covers it, as in round 1). Restored each: green | pass |
| AC18 | `ability.rs` 62-70 (`open`) | round 1: reading: `SQLITE_OPEN_READ_ONLY`; `cli` and `act` write no file and use no Tauri; `main.rs` calls `ability::terminal` only; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC19 | `ability::tests::a_wrong_argument_names_itself_and_runs_nothing` | round 1: passes with the switch off, so no ability ran; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC20 | `skill::tests::an_empty_home_gets_only_the_agents_skill` | round 1: passes; also red under the AC21 and AC22 mutations; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC21 | `skill::tests::claude_code_gets_the_same_skill_when_its_folder_exists`, `claude_config_dir_takes_the_place_of_dot_claude`, `no_claude_folder_is_made` | round 1: `found = true`: three tests red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC22 | `skill::tests::pi_and_hermes_get_no_folder_of_their_own` | round 1: a Pi folder added: three tests red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC23 | `skill::tests::other_files_in_the_skills_folder_stay` | round 1: passes; code only calls `create_dir_all` and `write`; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC24 | `skill::tests::a_second_run_replaces_the_skill_with_the_same_bytes` | round 1: write skipped when the file exists: red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC25 | `skill::tests::the_skill_teaches_the_commands_and_names_the_binary` | round 1: the never-run-bare rule removed from the text: red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC26 | `skill::tests::an_empty_home_gets_only_the_agents_skill`, `no_claude_folder_is_made`, `a_relative_claude_config_dir_is_not_found` | `is_absolute() &&` removed: the new test red, restored: green; by hand `CLAUDE_CONFIG_DIR=rel` with a `rel/` folder: exit 0, not-found line, only `~/.agents/skills/myna/SKILL.md` written | pass |
| AC27 | `skill::tests::setup_needs_no_data_folder_and_prints_no_meeting` | round 1: passes; `skill::run` takes no database; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC28 | `skill::tests::a_folder_that_fails_is_named_and_the_others_are_still_written` | round 1: exit code 1 -> 0: red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC29 | `skill::tests::anything_but_setup_says_how_and_writes_nothing` | round 1: `rest != ["setup"]` loosened to first word: red, restored: green; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC30 | `skill.rs` 10-47 | round 1: reading: only `create_dir_all` and `fs::write` of `<folder>/SKILL.md` in a folder named `myna`; no remove, no rename, no `Command`, no database; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC31 | `main.rs` 6-20, `mcp.rs` diff | round 1: reading: `Start::Mcp` runs `myna_lib::mcp::run()` only; `HOW`, the server name and the tool names and descriptions are the same strings, now held in `LIST` (the old `mcp` tests on them pass); round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC32 | diff of `src-tauri/src`; `storage::tests::migrations_only_add` | round 1: reading: no change to `storage.rs`, no settings key, no saved type; `migrations_only_add` untouched and passing in the full run; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC33 | `mcp.rs` diff, `ability.rs` `terminal` | round 1: reading: `data_dir` only gains `pub(crate)`; `dir_from` untouched; `terminal` calls `crate::mcp::data_dir()`; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC34 | `git diff` of the `tests` modules of `agent_read.rs`, `mcp.rs`; full run | round 1: reading: every hunk is above the `mod tests` line; `chat.rs` unchanged; 534 passed, 0 failed; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC35 | `git diff 1c78416..HEAD` | round 1: reading: no `Command::new`, no `#[tauri::command]`, no event; no `.svelte`, plist, capabilities or `docs/connect-your-agent.md` change; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC36 | `README.md` line 15 | round 1: reading: names MCP and `myna`, the four commands, `--json`, the full-path line; no Hermes; *Planned* unchanged; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC37 | `docs/wiki/product/stories/10-ai-providers.md` | round 1: reading: two entries under *How it works today*, three under *Requirements*, three under *Decisions*, each with spec or Q links that resolve; the page is a feature page in the page format; round 2: unchanged by the fixes, passes in the 539-test run | pass |
| AC38 | `ability::tests::after_the_separator_every_word_is_the_argument`, `mcp::tests::a_query_with_a_dash_dash_word_gets_the_tools_answer` | separator ignored (`end` = all words): the mcp test red; words after `--` not made positional: both red; restored: green. By hand on the release binary: `search -- --force` exit 0 "Nothing found for \"--force\".", `search -- the --json flag --json` JSON with hits, `search --force` exit 1 "no option --force" (AC19 holds), `myna help` ends with the `--` paragraph | pass |

## Round 1

Checked in `myna.trial-472-agents-drive-myna` at 4c4bd94: `cargo test --lib` 534 passed, 0 failed, 11 ignored; clippy shows no warning in a file this job changed. Mutations were applied one at a time with the ability, skill, mcp and agent_read tests, then restored.

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `mcp::tests::the_tools_and_the_commands_are_the_abilities_list` | passes; the tool side is built from `LIST` by construction, the help side is parsed from `myna help`; no mutation tried | pass |
| AC2 | `mcp::tests::a_tool_and_its_command_take_the_same_arguments` | passes; same note as AC1, no mutation tried | pass |
| AC3 | `mcp::tests::the_cli_prints_what_the_tool_answers` | passes; compares CLI stdout with `Server::answer` for all four | pass |
| AC4 | `mcp.rs` 48-56, 63-71; `ability.rs` 118-131, 173-190 | reading: `tools()` maps `LIST`; `Server::answer` calls `ability::open` and `ability::run`; the CLI calls the same `run`; no ability text left in `mcp.rs` | pass |
| AC5 | `ability::tests::the_list_has_four_abilities_and_no_setup_action` | passes; `_ =>` arm answers `Myna has no tool called skill.` | pass |
| AC6 | `mcp::tests::four_read_only_tools_with_their_required_arguments` | `read_only(true)` -> `false`: red, restored: green | pass |
| AC7 | `ability::tests::list_with_a_limit_prints_that_many_meetings` | limit mutated: this test and `mcp::...never_more_than_a_hundred` red, restored: green | pass |
| AC8 | `ability::tests::the_words_after_search_are_one_query` | query reduced to first word: red, restored: green | pass |
| AC9 | `ability::tests::transcript_takes_a_range_and_the_original_words` | `original` forced false: red, restored: green | pass |
| AC10 | `ability::tests::with_the_switch_off_no_command_answers` | `agent_read::allowed` call removed: this test and `mcp::...switch_off...` red, restored: green | pass |
| AC11 | `ability::tests::an_error_is_one_sentence_or_one_json_object` | passes; four error sentences with and without `--json` | pass |
| AC12 | `ability::tests::help_lists_each_command_then_json_then_skill_setup_with_no_data_folder` | passes; both `help` and `--help`, with a data folder that does not exist | pass |
| AC13 | `ability::tests::the_first_argument_picks_what_starts` | `-` rule removed: red, restored: green; `main.rs` acts on `ability::start`, so the app does not start for `lst` | pass |
| AC14 | `ability::tests::list_json_has_an_entry_per_meeting_line` | passes; entries, states, nulls, empty list | pass |
| AC15 | `ability::tests::search_transcript_and_summary_json`, `a_cut_transcript_says_where_to_carry_on_in_json` | pass; every field of the three shapes, `more_from`, empty lists | pass |
| AC16 | `ability::tests::an_error_is_one_sentence_or_one_json_object`, `a_wrong_argument_names_itself_and_runs_nothing`, `with_the_switch_off_no_command_answers` | JSON error sent to stderr: three tests red, restored: green | pass |
| AC17 | `ability::tests::a_left_out_line_never_leaves` | `hidden` forced false in `meeting::lines`: this test and four `agent_read` tests red, restored: green. Removing only one of the two guards (the blanking in `meeting::lines`, the `!l.hidden` filters in `agent_read`) leaves it green: they back each other up | pass |
| AC18 | `ability.rs` 62-70 (`open`) | reading: `SQLITE_OPEN_READ_ONLY`; `cli` and `act` write no file and use no Tauri; `main.rs` calls `ability::terminal` only | pass |
| AC19 | `ability::tests::a_wrong_argument_names_itself_and_runs_nothing` | passes with the switch off, so no ability ran | pass |
| AC20 | `skill::tests::an_empty_home_gets_only_the_agents_skill` | passes; also red under the AC21 and AC22 mutations | pass |
| AC21 | `skill::tests::claude_code_gets_the_same_skill_when_its_folder_exists`, `claude_config_dir_takes_the_place_of_dot_claude`, `no_claude_folder_is_made` | `found = true`: three tests red, restored: green | pass |
| AC22 | `skill::tests::pi_and_hermes_get_no_folder_of_their_own` | a Pi folder added: three tests red, restored: green | pass |
| AC23 | `skill::tests::other_files_in_the_skills_folder_stay` | passes; code only calls `create_dir_all` and `write` | pass |
| AC24 | `skill::tests::a_second_run_replaces_the_skill_with_the_same_bytes` | write skipped when the file exists: red, restored: green | pass |
| AC25 | `skill::tests::the_skill_teaches_the_commands_and_names_the_binary` | the never-run-bare rule removed from the text: red, restored: green | pass |
| AC26 | `skill::tests::an_empty_home_gets_only_the_agents_skill`, `no_claude_folder_is_made` | pass; the not-found line goes to stdout, stderr is checked empty; no separate mutation | pass |
| AC27 | `skill::tests::setup_needs_no_data_folder_and_prints_no_meeting` | passes; `skill::run` takes no database | pass |
| AC28 | `skill::tests::a_folder_that_fails_is_named_and_the_others_are_still_written` | exit code 1 -> 0: red, restored: green | pass |
| AC29 | `skill::tests::anything_but_setup_says_how_and_writes_nothing` | `rest != ["setup"]` loosened to first word: red, restored: green | pass |
| AC30 | `skill.rs` 10-47 | reading: only `create_dir_all` and `fs::write` of `<folder>/SKILL.md` in a folder named `myna`; no remove, no rename, no `Command`, no database | pass |
| AC31 | `main.rs` 6-20, `mcp.rs` diff | reading: `Start::Mcp` runs `myna_lib::mcp::run()` only; `HOW`, the server name and the tool names and descriptions are the same strings, now held in `LIST` (the old `mcp` tests on them pass) | pass |
| AC32 | diff of `src-tauri/src`; `storage::tests::migrations_only_add` | reading: no change to `storage.rs`, no settings key, no saved type; `migrations_only_add` untouched and passing in the full run | pass |
| AC33 | `mcp.rs` diff, `ability.rs` `terminal` | reading: `data_dir` only gains `pub(crate)`; `dir_from` untouched; `terminal` calls `crate::mcp::data_dir()` | pass |
| AC34 | `git diff` of the `tests` modules of `agent_read.rs`, `mcp.rs`; full run | reading: every hunk is above the `mod tests` line; `chat.rs` unchanged; 534 passed, 0 failed | pass |
| AC35 | `git diff 1c78416..HEAD` | reading: no `Command::new`, no `#[tauri::command]`, no event; no `.svelte`, plist, capabilities or `docs/connect-your-agent.md` change | pass |
| AC36 | `README.md` line 15 | reading: names MCP and `myna`, the four commands, `--json`, the full-path line; no Hermes; *Planned* unchanged | pass |
| AC37 | `docs/wiki/product/stories/10-ai-providers.md` | reading: two entries under *How it works today*, three under *Requirements*, three under *Decisions*, each with spec or Q links that resolve; the page is a feature page in the page format | pass |

No manual checklist: every criterion has a test or a reading.
