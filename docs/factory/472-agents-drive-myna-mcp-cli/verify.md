---
proved: 37/37
failing: []
---

37/37 proved. No criterion fails. AC1 and AC2 hold by construction more than by a mutation (the tool side is built from the list), and AC17 is guarded twice, so a test on one guard alone would not catch its removal.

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
