# A software factory built from a skill, subagents and markdown files

`/factory <request | issue>` runs a feature from request to merged PR: an interview that produces a spec pack, a fresh agent that checks the pack (enrich), a builder in its own worktree, `/trial` as the review, then a PR that merges itself at low risk and waits for the user at medium and high. The user's own session is the foreman: it talks to the user and starts every subagent. Every job's files are markdown, and a small local dashboard renders them as a board.

We chose a skill plus subagents over a Workflow script or background `claude -p` processes. Subagents can't talk to the user, and the interview, open questions and spec-change rulings all need the user mid-job. A skill also travels: copying `.claude/` is most of extracting the factory to another repo.

## Consequences

- **The job id is the issue id.** One number names the issue, the branch (`factory/<id>-<slug>`), the worktree and the pack. GitHub Issues is the tracker.
- **The pack is committed** on the job's branch and pushed after every step (`docs/factory/<id>-<slug>/`): spec, questions, research, build log, trial records, screenshots, events. It merges with the PR, so `main` keeps the history of how every factory feature was decided. Fast runtime state (stage, heartbeat) stays local in the factory state folder, `factory/state/<id>/state.md` in the main checkout (gitignored).
- **The wiki is the knowledge base.** `docs/wiki/` says how each feature and the factory work today, and links to the packs for the reasons. Each job updates the pages its spec names, the trial blocks when it did not, and `/factory ask` answers from the wiki (#443).
- **No CI.** GitHub's macOS runners queue for long and then fail, so the gate runs locally (full debug build, Rust tests, clippy, `pnpm check`, unit tests) and its output is the PR's evidence. The foreman runs it again before merging.
- **The review was `/trial` until #524.** It gained ui and ux prosecutors (judging from screenshots Evidence takes in a new phase zero) and security on every panel. In factory mode a judge agent rules at every tier, and the job stops for the user only on charges that would change the spec, or at high tier on guilty security or compatibility charges.
- **Verified against the spec, not the diff.** Before the prosecutors, Evidence proves each acceptance criterion with a test that bites, a screenshot or log of the real app (`pnpm tauri dev` in the background plus `screencapture`), or a manual checklist for hardware. Its acceptance matrix opens the PR body, and an unproved criterion blocks. After each merge the foreman runs the gate on `main` again, since squash-merged parallel jobs can break it together.
- **No terminal or tool dependency.** Every role is a subagent or a background process; nothing needs a particular terminal. A refused permission is reported and asked for, never worked around.
- **Models per stage** come from `config.md`, and the user's `--model` flag beats it. Between them sits the local config (`.claude/factory/config.local.md`, one person's gitignored overrides), so the order is the `--model` flag, the local config, then `config.md`'s default. The Haiku router that once changed them per job was removed in #530.
- **Each build round is limited** (3 build rounds); after that the job waits for the user instead of looping. The spec review (enrich) has no cap since #521: it loops until a cycle finds no gap, and from cycle 3 it proposes a split or a cut.
- **The spec is proved before the build** (since #522): a prover runs a throwaway probe for each assumption the spec review marked, and a wrong one goes back to the spec review.
- **One limited review, not the trial** (since #524): the frozen-test check, then a spec, a standards and a correctness reviewer on the changed lines; only spec failures and concrete bugs block; at most one fix round.
- **The tests come before the build** (since #523): a test writer, not the builder, writes a failing test per criterion; they are signed off and frozen, and the builder makes them pass without changing them.
- **Every question is answered before the build** (since #521; from #455 to #521 only a blocking question stopped it, and the builder took the recommended option of the others).
- **The dashboard was read-only** (until 2026-12-12): it showed the jobs and stored Claude Code's usage records. The clean-up of 2026-12-12 removed it with the usage records, push notifications, `/factory ask` and the trial, to keep the factory to its core flow.
- **Skills it needs are vendored** in `.claude/skills/` with a `SOURCE.md` each, so nothing has to be installed on the user's machine.
- A job only runs while its foreman session is open. `/factory <id>` resumes it.
