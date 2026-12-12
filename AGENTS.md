# AGENTS.md

## Agent skills

### Issue tracker

Issues live in this repo's GitHub Issues: a feature is a milestone, its spec or map is the parent issue, a ticket is an issue. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: root `GLOSSARY.md` + `docs/adr/`. See `docs/agents/domain.md`.

`docs/wiki/` is the knowledge base of the app and the dev tooling: feature pages, factory pages and research notes (index and page format: `docs/wiki/README.md`).

### Writing

- Write every text with `.claude/skills/factory-write/SKILL.md`: for people, `README.md`, PR bodies, release notes, wiki pages, GitHub issues, factory pack files, commit messages, ADRs, `GLOSSARY.md` and `CODE_STANDARDS.md`; for agents, a skill, `AGENTS.md`, `CLAUDE.md` or an agent definition.

### Code standards

Code you write or change follows `CODE_STANDARDS.md`. The review's standards reviewer checks the lines a change adds or changes against it.

### Worktrees

- Manage worktrees only with worktrunk: `wt switch --create <branch> -y`. Its `pre-start` hook (`.config/wt.toml`) runs `scripts/worktree-setup.sh`, which trusts `mise.toml` and sets up the gitignored local files from the main checkout. Don't use plain `git worktree add`. These are the copy rules, written only here:
  - `.env.local` is copied.
  - The `[env]` section of `mise.local.toml` (the usage export, `.claude/skills/factory/SKILL.md` *Usage*) is copied, once.
  - The cmake pin in `mise.local.toml` and `node_modules/` (`pnpm install`) are made fresh.
  - `.scratch/`, `.impeccable/`, `factory/state/` (the factory's job state, main checkout only), `.claude/factory/config.local.md` (the factory's local config, read from the main checkout only) and `.secrets/` (signing keys, releases only) are not copied.
  - The push hook is installed (`scripts/install-hook.sh`): an untracked `pre-push` in the hooks folder shared by the main checkout and every worktree, which runs `.githooks/pre-push` as committed on the local `main`. `pnpm install` installs it as well. Never set `core.hooksPath`: a relative one runs hooks from whatever branch is checked out. Setup and `pnpm install` remove a `core.hooksPath` of `.githooks` from the repo's own config only. They fail when any other `core.hooksPath` is set, a global or system `.githooks` included, because git would skip the hook.
  - `.scratch/` and `.impeccable/` are tmp: each checkout makes its own when something writes there, nothing is copied back on `wt remove`, and they are lost with the worktree. Put nothing there that must last.
- A worktree is done when its work is on `main` (PR merged, or ad-hoc commit pushed). Remove it in the same turn: `wt remove <branch> -y --reap --foreground` from the main checkout. `--reap` kills its leftover test runs, dev servers and watchers. Each worktree has its own `src-tauri/target/` (10+ GB), so a forgotten one fills the disk.
- Before ending a session that used worktrees, and before every release: run `wt list`, then `wt step prune -y --foreground` to remove merged ones older than a day (the default `--min-age`; a younger one may be another session's fresh worktree). Report any worktree you leave behind, and why.
- Work with no GitHub ticket (ad-hoc fixes): commit and push straight to `main`, no PR. A code push runs the gate first (*Tests*).

### Toolchain

- `mise.toml` pins Node to `lts` and pnpm to an exact version. pnpm is its own mise tool, so it works under any Node. Run `pnpm` from the repo (or `mise exec -- pnpm …`); never `mise exec node@<version>` to work around a missing pnpm. Fix `mise.toml` instead.
- cmake is pinned per checkout in `mise.local.toml` (made by `worktree-setup.sh`). `release.sh` runs the build under `mise exec cmake@…`.

### Tests

- Run Rust tests with a time limit: the Bash tool's `timeout` (10 min max), or in the background watched by Monitor with a deadline (macOS has no `timeout` command). If it hits the limit, a test is hung. That's a bug to find, not a slow run to wait out.
- A test must never hold the database `Mutex` (or any lock) while calling code that takes the same lock, such as `markdown::sync`. That deadlocks `cargo test` forever.
- A subagent's report lists every process it leaves running (test runs, dev servers, release panes). When asked what is still running, check with `ps` before answering.
- Before saying work is done: Rust tests, `pnpm check` (svelte-check) and clippy with no new warnings.
- Before a code push to `main` (any changed file not under `docs/` and not ending in `.md`), run every check of the gate with `pnpm gate`. The checks are the rows of `.claude/factory/config.md` *Gate*, all of them. Run it on the commit you push, with a clean tree, so it records the pass for that tree.
- The `pre-push` hook (`.githooks/pre-push`) enforces this: with no recorded pass for the pushed tree, it runs the gate itself, 15 to 30 minutes. Run `pnpm gate`, and any push to `main` that can run the gate, in the background watched by Monitor. Never push to `main` with `--no-verify`.

### Review

- Review a change with `.claude/skills/factory-review/SKILL.md`: the frozen-test check when the change has frozen tests, then the spec, standards and correctness reviewers on the changed lines, in parallel. It sets the risk tier from what the diff touches (`risk.md` there).
- A high-risk change needs a review with no blocking findings before it merges or is pushed to `main`. A medium-risk change should get one.
- A PR body states the review's tier and verdict, or that the change is low risk. A review by hand keeps its report in `.scratch/reviews/` of the checkout that ran it, which is tmp; the PR body is the lasting record. A factory job's reviews are committed with its pack (`docs/factory/<id>-<slug>/review-<n>.md`).
- `/trial` (`.claude/skills/trial/SKILL.md`) still works by hand for a second opinion. No rule requires it.

### Factory

- `/factory <request | issue>` takes a job through spec (interviewing the user), enrich (the spec review), proof, tests first, build, one limited review, PR and merge (`.claude/skills/factory/SKILL.md`, `docs/adr/0004-software-factory.md`). Low risk merges itself, unless the builder took defaults for open questions: such a job waits for `/factory approve <id>` too, as medium and high do.
- Project settings (tracker, models per stage, the local gate, merge rules) live in `.claude/factory/config.md`.
- One person's overrides of `config.md` for their machine go in `.claude/factory/config.local.md`: local, gitignored, read from the main checkout (rules: `config.md`, *Local overrides*).
- The job files the dashboard reads are defined in `.claude/skills/factory/format.md` and its `formats/` folder, one file per pack file.
- `/factory ask <query>` answers "what", "why" and "why not" from the wiki and its links, with sources, and changes nothing.
- `pnpm factory:dash` serves the board on `localhost:4317`.
- Skills under `.claude/skills/` with a `SOURCE.md` are vendored: change them only as that file records, and reapply its changes on update.
- A skill with a `SOURCES.md` is ours, built from other skills. A change to one of its rules updates the rule's row in the coverage table of `SOURCES.md`.

### Shipping

- A user-visible feature, or a change to one, updates `README.md` in the same commit: what works today, and what's planned.
- A change to what a feature or the dev tooling does, or to a decision a wiki page records, updates that page in the same commit. Find the page through `docs/wiki/README.md` and write it in its *Page format*. When no page fits, add a new page and add it to the index. A factory job's pages are the ones its `context.md` names under `## Wiki pages`. The review blocks on a wiki update that is missing or wrong.
- Independent features get one PR each, based on `main`. Stack PRs only when one really needs another's code. Stacks plus squash merges mean rebasing every branch above.
- Release with the `/release` skill (`.claude/skills/release/SKILL.md`). Check success against the published GitHub release and the `beta.json` feed, never against a wrapper's exit code.

### Compatibility: a user's data outlives the build

An older Myna must keep working on data a newer Myna wrote (an update, a dev build on the same folder, a user going back a version). Never ship a change that locks a build out or breaks it. When you add or change anything Myna stores, keep these:

- **Database (`src-tauri/src/storage.rs`):** migrations only add: new tables, new columns that are nullable or have a `DEFAULT`. Never drop, rename, retype or rewrite what an older build reads or writes. The `migrations_only_add` test enforces the common cases; don't edit it to get a change through. To retire something, stop using it in one release and remove it a release or two later, if ever. `open` still opens a database with a higher `user_version`.
- **Settings keys and JSON blobs (the `setting` table, trace step `settings`, styles):** add keys and fields, never rename or reuse one for something else. A new field gets `#[serde(default)]`, so data written before it still loads. Don't use `deny_unknown_fields`.
- **Other names a build looks up:** the Keychain service and account names, the models folder layout and the data folder path stay as they are.
- **The update feed (`beta.json`, `stable.json`):** add fields only; an installed app reads the ones it knows.

Dev builds (`pnpm tauri dev`) use their own data folder, `~/Library/Application Support/Myna Dev`, copied once from `Myna` on first launch, so trying a migration never touches the installed app's data. Models stay shared in `Myna/models`.

Builds before the one that added this rule (up to 0.0.2-beta.7) still refuse a newer database, so a user on one of them who opens a newer data file sees "written by a newer Myna". Updating fixes it.
