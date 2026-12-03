## Open

## Answered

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
