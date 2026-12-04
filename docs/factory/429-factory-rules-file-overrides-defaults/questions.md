## Open

## Answered

### Q30: Trial 3, C4: a stale `config.local.md overrides:` line

The line is written at step 6.2 and not refreshed if the local config changes while the PR waits. Refresh it at 7.1 (a 4th build round), write the limit down in the spec, or accept it as debt?

Answer: (b) write the limit down. Behaviour 12 and *Out of scope* say the line records the keys as of step 6.2. The C5 `none` wording is added to Behaviour 12 and AC23. No change to the skill. (user)

### Q27: Trial 2, C1: disclose a local `auto_merge`, `merge` or `max_rounds`

A local file can widen `auto_merge` and nothing records it. Change the spec so the PR body names the overridden keys, refuse widening values, or reject the charge?

Answer: change the spec. The PR body carries `config.local.md overrides: <keys>`, keys only (Behaviour 12, AC26, Out of scope). (user)

### Q28: Trial 2, C3: which gate run the PR's gate-rows line follows

The PR body copies the gate-rows line from `build.md`, but its gate results come from the foreman's run in step 6.1. Change AC23 so the line follows that run?

Answer: yes. Step 6.2 takes the line from the foreman's own 6.1 run, and a 7.1 run with a different set adds its line to the PR as a comment before merging (Behaviour 12, AC23). (user)

### Q29: Trial 2, C2: file the architecture debt

Should C2 (merge rules written as prose that each agent applies, no shared merge function) be filed as a `needs-triage` issue?

Answer: yes. (user)

### Q26: Rust tests fail on this Mac before any test runs

Build round 1's gate failed at Rust tests: the test binary links `@rpath/libswift_Concurrency.dylib` and has no rpath to find it, so dyld aborts. The job changes no Rust code, and `main` fails the same way; the toolchain on this machine changed after Dec 1. With `-Wl,-rpath,/usr/lib/swift` added, all 447 Rust tests pass. Should a separate ad-hoc commit on `main` add that rpath in `src-tauri/build.rs`, then this job rebase and run the gate again?

Answer: yes. Fixed on `main` in b99e425 (rpath line in `src-tauri/build.rs`); 447 Rust tests pass there. (user)

### Q21: The check of `main` after a merge, with local gate rows

After each merge the foreman runs the gate on `main` (step 7.3). When it fails, it files a `needs-triage` issue and writes `main.md` with `broken: true`, which the whole team sees. The spec has the foreman take that gate from the merged config (Behaviour 10). So a check that only one person's local config has, or a command they replaced, can fail and file an issue saying `main` is broken, when `config.md`'s gate would have passed. A local row that makes a check weaker can also hide a real break. Which gate should the check of `main` run?

- **A. The merged gate, and the issue says so.** As the spec has it. When a check of that run came from a local row, the issue carries the same line as `build.md` (`gate rows from config.local.md: <checks>`). The person's replaced commands are the ones that work on their machine, and a reader of the issue can tell the gate differed.
- **B. `config.md`'s gate only.** The check of `main` ignores local *Gate* rows. It says the same thing on every machine, but a person who replaced a command because the shared one fails on their machine gets a false break.
- **C. The merged gate, with no note.** As the spec has it today.

Recommended: A. It keeps one gate per machine, and follows Q14: wherever the gate's result is shown to others, it names the checks a local row changed.

Answer: A. The check of `main` runs the merged gate, and when a check came from a local row the issue carries `gate rows from config.local.md: <checks>`. (user)

### Q22: What `readConfig`'s second argument is

Behaviour 13 called the second argument "the folder that holds the local config", which reads as `.claude/factory/`. The first argument is a checkout root. Which is the second?

Answer: a checkout root too. `readConfig` reads `.claude/factory/config.local.md` under it, as `start` does with `root` (AC7), and a root without that file is not an error. Behaviour 13 and AC3 now say so. (enrich)

### Q23: A changed `otlp_port` in sessions and worktrees that already exist

Behaviour 14 had the person change the port in `OTEL_EXPORTER_OTLP_ENDPOINT`. Claude Code reads that variable only when it starts, and `scripts/worktree-setup.sh` copies the `[env]` section into a worktree once. What about open sessions and worktrees made before the change?

Answer: *Usage* says to restart open sessions, as it already does when the section is first added, and to change the endpoint in each worktree made before the change. Behaviour 14 and AC16 now say so. (enrich)

### Q24: ADR 0004's lines that give a setting's value

ADR 0004 says a PR "merges itself at low risk and waits for the user at medium and high", and gives 3 rounds and 30 minutes. A local `auto_merge`, `max_rounds` or `stall_minutes` can differ from those. Does the ADR change?

Answer: only its *Models per stage* line, as the spec had it. The other lines describe `config.md`'s values, which were settings before this job, and Q3 lets the local config change what `config.md` holds. Behaviour 16 now says so. (enrich)

### Q25: Folding Q21 into the spec

Q21's answer was not in `spec.md`. Where does it go, and what about a skipped gate?

Answer: Behaviour 12 gains the check of `main` and says the line is absent when the gate is skipped. AC25 checks `SKILL.md` step 7.3, AC21 checks that *Local overrides* names the issue, and Behaviour 4, *Out of scope*, *Expected risk* and `context.md` name Q21. `main.md` keeps its fields. (enrich)

### Q15: Checking AC2 without touching the real main checkout

AC2 asked for a main checkout that holds a `config.local.md`, then a run of `scripts/worktree-setup.sh` in a new worktree. The only main checkout at hand is the one the factory runs this job from, and every reader would read a file written there. How should AC2 be checked?

Answer: with `git diff --quiet main -- scripts/worktree-setup.sh` and a `grep` of the script for `config.local`. The script copies only the files it names, and AC1 shows git ignores the file. The spec now says no check of this job writes a local config into the real main checkout. (enrich)

### Q16: `readConfig` and the tests already on `main`

`start` reads `config.md` from its own checkout and the local config from `root`, so `readConfig` needs two folders. The test at `server.test.mjs` line 136 calls `readConfig(repo)` on the real repo and asserts ports 4317 and 4318. If one argument also read that folder's local config, the test would fail for a person whose main checkout has a local `port`. What does `readConfig` read when called with one argument?

Answer: no local config. The folder that holds the local config is a second argument. Behaviour 13 says so, AC3-AC6 name the calls, and AC24 checks the one-argument call. (enrich)

### Q17: Where the copy rule is written

AC9 had `config.md` say the local config is never copied into a worktree. `AGENTS.md` *Worktrees* says its copy rules are "written only here". Which file states the rule?

Answer: `AGENTS.md` *Worktrees* (AC19). `config.md`'s *Local overrides* points to it, as `format.md` and `SKILL.md` *Usage* do. Behaviour 4 and AC9 changed. (enrich)

### Q18: Behaviour that no criterion checked

Behaviour 5 has the foreman read the local config again before each gate run, and Behaviour 4 has *Local overrides* hold the `build.md` line of Behaviour 12. No criterion checked either. Which criteria cover them?

Answer: AC13 now checks that `SKILL.md` says the foreman reads the local config again before each gate run. AC21 now checks that *Local overrides* names the `build.md` and PR line. (enrich)

### Q19: A path to a file that doesn't exist

The foreman gives the router and the builder the local config's path. Most machines have no such file. What do they do then?

Answer: what Behaviour 3 already says for the merge: no file, no change. The router pins no stage and the builder runs `config.md`'s gate. Behaviours 7 and 11 and AC17 and AC18 now say so. (enrich)

### Q20: A changed `port` while the dashboard runs

The dashboard server reads the local config only when it starts (Behaviour 5), but the foreman checks the dashboard's health on the merged config's port at every command. What happens when a person changes `port` or `otlp_port` while the dashboard runs?

Answer: the running dashboard keeps its ports, as it does today when `config.md` changes. The person stops it, and the foreman's next command starts it on the new port. Behaviour 5 and AC9 now say so. (enrich)

### Q12: Rows that `config.md` doesn't have

Q7 settles a local row whose name matches a `config.md` row: it replaces that row. It doesn't settle two other cases in the Models and Gate tables. First, a local row whose name matches no `config.md` row (a new gate check, say): is it added, or not read? Second, should the local file be able to drop a gate check that `config.md` has, and how would it say so?

The spec is written for the smaller answer: an unmatched row is not read, and no row can be dropped. Recommended instead: an unmatched Gate row is added after `config.md`'s rows, an unmatched Models row is not read, and no row can be dropped (a check can be made trivial by replacing its command).

Answer: an unmatched Gate row is added after `config.md`'s rows; an unmatched Models row is not read; no row can be dropped (a check can be replaced with a different command). (user)

### Q13: A Models row changed while a job runs

The router writes a job's models into `state.md` twice: at intake (spec, enrich, research) and after enrich passes (builder, prosecutor, judge). Q11 says an edit to the local file reaches running jobs. For a key or a Gate row that holds, because each reader reads the file again when it runs. A model already written to `state.md` is different: if the user adds or changes a Models row after that stage was routed, should the running job switch to it?

The spec is written for the smaller answer: no. A pin applies when the router runs, and a model already in `state.md` stays. Switching would also let a later local edit undo a `--model` flag, since `state.md` doesn't record which models came from a flag.

Answer: no. A pin applies when the router runs, and a model already in `state.md` stays. (user)

### Q14: Saying that a local row changed the gate

The gate's output is the PR's evidence (ADR 0004), and reviewers read it as the team's gate from `config.md`. With a local Gate row, a job's gate can differ from that. Should `build.md` and the PR body say which checks ran with a local row?

The spec is written without it. Recommended: yes, one line in the round's gate results in `build.md`, naming the checks only (`gate rows from config.local.md: Rust tests`), which the PR body carries with the gate results.

Answer: yes. One line in the round's gate results in `build.md`, naming the checks only (`gate rows from config.local.md: Rust tests`), which the PR body carries with the gate results. (user)

### Q4: Order of precedence

Should the order be `--model` flag, then the local file, then the router's pick, then the `config.md` default?

Answer: yes (settled with Q8). (user)

### Q6: Name and format

Should the file be `.claude/factory/config.local.md`, gitignored, with the same sections and format as `config.md`, holding only what changes?

Answer: yes. (user)

### Q7: How it merges

Key by key, and row by row (matched by name) in the Models and Gate tables, or whole sections?

Answer: key by key, and row by row. Rows and keys the local file doesn't list stay as `config.md` has them. (user)

### Q8: Local models vs the router

Does a model set in the local file pin the stage, so the router can't change it?

Answer: yes, it pins the stage. Only a `--model` flag beats it. (user)

### Q9: "Don't push directly to main"

Add a `push_main` setting now, or leave it out?

Answer: leave it out of this job. The only push to `main` is a finished job's pack from `/factory status <id>`. A follow-up issue can add it. (user)

### Q10: What reads it

Should the foreman, `factory-router`, `factory-builder` and the dashboard server all read the local file on top of `config.md`?

Answer: yes, all four. (user)

### Q1: Who the rules are for

Should the override file be committed and shared, or local and gitignored?

Answer: local and gitignored. `.claude/factory/config.md` is committed and shared by the whole team, and changing it changes the factory for everyone. The new file overrides it for one person on one machine. (user)

### Q2: Which file

Should it be `CLAUDE.md` / `CLAUDE.local.md`, or a new file only the factory reads?

Answer: a new local config file next to `config.md`, read only by the factory. (user)

### Q3: What the local file may change

Should it be able to tighten anything but loosen only settings, or something else?

Answer: what the local file can change is about the same as what `config.md` holds. It overrides `config.md`, not the skill's other rules. (user)

### Q5: Rule format

Plain markdown sentences, or a structured format?

Answer: follows from Q3. The local file uses the same format as `config.md`. (user)

### Q11: Which copy worktrees read

Should every reader use the main checkout's `config.local.md`, or should `worktree-setup.sh` copy it into each worktree?

Answer: every reader uses the main checkout's copy, as with `factory/state/`. The foreman passes its absolute path to the builder. One copy, and an edit reaches running jobs. (user)
