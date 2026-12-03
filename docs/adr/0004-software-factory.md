# A software factory built from a skill, subagents and markdown files

`/factory <request | issue>` runs a feature from request to merged PR: an interview that produces a spec pack, a fresh agent that checks the pack (enrich), a builder in its own worktree, `/trial` as the review, then a PR that merges itself at low risk and waits for the user at medium and high. The user's own session is the foreman: it talks to the user and starts every subagent. Every job's files are markdown, and a small local dashboard renders them as a board.

We chose a skill plus subagents over a Workflow script or background `claude -p` processes. Subagents can't talk to the user, and the interview, open questions and spec-change rulings all need the user mid-job. A skill also travels: copying `.claude/` is most of extracting the factory to another repo.

## Consequences

- **The job id is the issue id.** One number names the issue, the branch (`factory/<id>-<slug>`), the worktree and the pack. GitHub Issues is the tracker.
- **The pack is committed** on the job's branch and pushed after every step (`docs/factory/<id>-<slug>/`): spec, questions, research, build log, trial records, screenshots, events. It merges with the PR, so `main` keeps the history of how every factory feature was decided. Fast runtime state (stage, heartbeat) stays local in the factory state folder, `factory/state/<id>/state.md` in the main checkout (gitignored).
- **No CI.** GitHub's macOS runners queue for long and then fail, so the gate runs locally (full debug build, Rust tests, clippy, `pnpm check`, unit tests) and its output is the PR's evidence. The foreman runs it again before merging.
- **The review is `/trial`.** It gained ui and ux prosecutors (judging from screenshots Evidence takes in a new phase zero) and security on every panel. In factory mode a judge agent rules at every tier, and the job stops for the user only on charges that would change the spec, or at high tier on guilty security or compatibility charges.
- **Verified against the spec, not the diff.** Before the prosecutors, Evidence proves each acceptance criterion with a test that bites, a screenshot or log of the real app (`pnpm tauri dev` in the background plus `screencapture`), or a manual checklist for hardware. Its acceptance matrix opens the PR body, and an unproved criterion blocks. After each merge the foreman runs the gate on `main` again, since squash-merged parallel jobs can break it together.
- **No terminal or tool dependency.** Every role is a subagent or a background process; nothing needs a particular terminal. A refused permission is reported and asked for, never worked around.
- **Models per stage** come from `config.md`, a Haiku router may change them per job, and the user's `--model` flag beats both.
- **Each round is limited** (3 enrich cycles, 3 build rounds); after that the job waits for the user instead of looping.
- **The dashboard is read-only** except for two things: starting a job from the backlog, which opens Terminal.app running `claude "/factory <issue>"`, or copies the command; and storing the usage records Claude Code sends its OTLP receiver under `factory/state/otel/` in the main checkout (#405). It writes no job file. Agents move cards by writing files; the board never sends commands to a running job.
- **Skills it needs are vendored** in `.claude/skills/` with a `SOURCE.md` each, so nothing has to be installed on the user's machine.
- A job only runs while its foreman session is open. `/factory <id>` resumes it; the dashboard marks a job stalled after 30 minutes without a heartbeat.
