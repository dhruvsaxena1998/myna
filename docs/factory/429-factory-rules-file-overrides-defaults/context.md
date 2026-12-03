# Context

## Decisions and rules

- [Issue #429](https://github.com/dhruvsaxena1998/myna/issues/429): the job. It asked for free-text rules that beat the skill and `config.md`; the interview narrowed that to a local override of `config.md`.
- [`questions.md`](questions.md): the authority. Q1, Q2, Q6: a local, gitignored `.claude/factory/config.local.md`. Q3, Q5: it overrides what `config.md` holds, in the same format. Q7: key by key, row by row. Q4, Q8: the model order, and a local row pins the stage. Q10: the four readers. Q11: the main checkout's copy only. Q9: `push_main` is left out. Q12-Q14 are open.
- [ADR 0004: software factory](../../adr/0004-software-factory.md): "Models per stage come from `config.md`, a Haiku router may change them per job, and the user's `--model` flag beats both." This job puts the local config between the flag and the router, so that line is updated. It also says the gate's output is the PR's evidence, which is why Q14 asks.
- [`AGENTS.md`](../../../AGENTS.md): *Factory* points to `config.md` for project settings and gains one line. *Worktrees* holds the copy rules, "written only here", so the not-copied list gains the local config. *Compatibility* covers the app's stored data, which this job doesn't touch. *Shipping* asks for a `README.md` update for a user-visible feature; `README.md` has no factory section, so it stays.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no row matches, so the expected tier is low. Security sits on every panel and gets the note at the end of the spec's *Expected risk*.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): `SKILL.md` and the agent definitions are read by agents. Keep the merge rules in one place (`config.md`, *Local overrides*) and point to it from the others (single source of truth).

## Glossary

[`GLOSSARY.md`](../../../GLOSSARY.md) holds product terms only and has no factory terms. *Foreman*, *pack*, *gate* and *router* come from ADR 0004 and the factory skill. The job's own words (local config, merged config, reader) are defined at the top of the spec's *Behaviour*.

## Code and config

- [`.claude/factory/config.md`](../../../.claude/factory/config.md): the file being overridden. Its keys are `tracker`, `port`, `otlp_port`, `auto_merge`, `merge`, `max_rounds` and `stall_minutes`; its tables are *Models* (first cell: the stage) and *Gate* (first cell: the check). Effort is written inside a cell, as `sonnet (effort high)`. Gains *Local overrides* and the model order.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): the foreman. *Read first, every time* names `config.md`; step 1.4 and step 3 give `config.md` to the router and then apply `--model` flags; step 4 briefs the builder; step 6.4 reads `auto_merge`; steps 6 and 7 run the gate; *Every step* reads the port; *Usage* names `otlp_port`.
- [`.claude/agents/factory-router.md`](../../../.claude/agents/factory-router.md): picks from each stage's *Allowed* column and writes `state.md` `models` as `<stage>: { model, effort, reason }`. Its frontmatter sets `model: haiku`. Gains the pin rule.
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): reads `config.md` (*Gate*) from its worktree and works only inside the worktree, which is why the foreman passes it the main checkout's local config as an absolute path.
- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `readConfig(root)` (line 22) finds each key with a `^key:` regex and falls back to a built-in default. `start` (line 257) reads `config.md` from the server's own checkout and takes job state from `root`, which is `mainRoot()`, the first entry of `git worktree list`. `cfg.stallMinutes` feeds `loadJobs`; `port` and `otlpPort` options beat the config.
- [`factory/dashboard/server.test.mjs`](../../../factory/dashboard/server.test.mjs): `node --test` with temp folders. The test at line 136 already calls `readConfig` on a temp folder with a hand-written `config.md`, and `serve(tmpRoot())` starts the server on a temp root; the new tests follow both. Run with `pnpm --dir factory/dashboard test`, which `config.md`'s gate doesn't include.
- [`.gitignore`](../../../.gitignore): ignores `factory/state/` and `mise.local.toml` by name; no line covers `.claude/factory/config.local.md` yet.
- [`scripts/worktree-setup.sh`](../../../scripts/worktree-setup.sh): copies only what it names (`.env.local`, the `[env]` section of `mise.local.toml`), so the local config stays out of worktrees with no change to the script.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the job files contract. The local config is not a job file, so it doesn't change; `factory/state/` is the precedent for a local file kept only in the main checkout.
