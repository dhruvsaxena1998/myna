## Decisions

- [Issue #437](https://github.com/dhruvsaxena1998/myna/issues/437): the parent, milestone *Test coverage*. Its four gaps are the four tickets.
- [#438](https://github.com/dhruvsaxena1998/myna/issues/438), [#439](https://github.com/dhruvsaxena1998/myna/issues/439), [#440](https://github.com/dhruvsaxena1998/myna/issues/440), [#441](https://github.com/dhruvsaxena1998/myna/issues/441): the tickets this job carries. Each is one group of acceptance criteria.
- [`questions.md`](questions.md): the authority. Q1: a failing gate at step 6.1 or 7.1 goes back to build and counts as a round. Q2: an `AGENTS.md` rule and a `pre-push` hook; pack pushes skip it. Q3: the #439 check covers fakes, default answers, app calls and registration. Q4: `vite-plugin-istanbul`, tests stay in WebKit. Q5: the foreman files only approved tickets, at `waiting: apply`. Q6: the build order. Q7: no command changes; which branches get a test. Q8: the release's push runs the gate like any other code push. Q9: the seven choices of `design.md` stand. Q10 to Q15: what enrich fixed.
- [ADR 0004: software factory](../../adr/0004-software-factory.md): "No CI", the gate runs locally and its output is the PR's evidence. This job makes that gate hold before every merge and push, and adds no CI.
- [ADR 0003: agents under Seatbelt](../../adr/0003-agents-under-seatbelt.md): defines the MCP relay and socket of an Agent run. `mcp.rs` is a different server, which is why the *Agent sandbox* row of `risk.md` does not match.
- [`AGENTS.md`](../../../AGENTS.md): *Tests* holds the rule #438 changes, the time limits, and the rule about the database `Mutex`. *Worktrees* holds the copy rules, "written only here", and gains the hooks path. *Toolchain* says tools go through mise. *Compatibility* binds #441: nothing a build stores or looks up changes. *Shipping* asks for `README.md` in the same commit.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): gives the tier. The *Permissions & signing* row matches any change to `permissions.rs`, so the job is high. Its High and Medium rows are also the report's measure of which modules matter most.
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the pack format, the `[after apply]` tag and the `waiting: apply` value.

## Glossary

[`GLOSSARY.md`](../../../GLOSSARY.md) holds product terms and none of these. *Foreman*, *pack*, *gate* and *trial* come from ADR 0004 and the factory skill.

| Word | Meaning |
|---|---|
| Owner | The person who answers the factory's questions and approves its merges. |
| Foreman | The session that runs a factory job (`.claude/skills/factory/SKILL.md`). |
| Pack | A job's committed folder, `docs/factory/<id>-<slug>/`. |
| Gate | The checks of `.claude/factory/config.md` *Gate*, run in order, stopping at the first failure. |
| Check | One row of the *Gate* table: a name, a command and a deadline. In #439, "the check" is the test in `tests/commands.node-test.mjs`. |
| Code change | A changed file that is not under `docs/` and does not end in `.md`. |
| Code push to `main` | A `git push` that updates `refs/heads/main` on the remote with at least one code change. |
| Pack push | A push to `main` that changes only files under `docs/factory/`. It is never a code push. |
| Hook | The git `pre-push` hook in `.githooks/pre-push`. |
| Hooks path | Git's `core.hooksPath` setting. Git does not version `.git/hooks`, so the repo keeps its hook in `.githooks/` and points this setting there. |
| Gate record | The tree hash that `scripts/gate.sh` saves after a pass on a clean tree. The hook lets a push through when the pushed commit's tree equals it. |
| Clean tree | A checkout where `git status --porcelain` prints nothing: no uncommitted change and no untracked file that git does not ignore. |
| Command | A Rust function marked `#[tauri::command]`. The UI calls it by name with named arguments. |
| Registered | Listed in `tauri::generate_handler![…]` in `src-tauri/src/lib.rs`. A command that is not registered cannot be called. |
| Argument | A parameter of a command that the caller passes. A parameter Tauri fills in (`tauri::State`, `AppHandle`, `tauri::Window`) is not an argument. |
| Required argument | An argument whose type is not `Option<…>`. |
| Fake | A handler a Playwright test passes to `fakeTauri` (`tests/tauri.ts`). It answers one command in place of the Rust backend. |
| Default answer | An answer built into `tests/tauri.ts` for a command the test did not fake. |
| App call | An `invoke(…)` call in `src/`. |
| Instrumented | Code with counters added so a run can report which lines ran. The counters live in `window.__coverage__`. |
| Coverage switch | The environment variable that turns instrumentation on. Only `pnpm coverage:ui` sets it. |
| Line coverage | The share of a file's lines that at least one test ran. |
| Module | One `.rs` file of `src-tauri/src`, or one folder of `src/`. |
| Important gap | A module that matches a High or Medium row of `risk.md` and has lines no test runs that a test could run without hardware. |
| Command layer | `lib.rs`, `permissions.rs`, `mcp.rs` and `notify.rs` in `src-tauri/src`: the code between the UI and the rest of the Rust code. |
| Branch of logic | A place where the file's own code decides something: an `if`, a `match` arm, an early return, a default value, an error it builds. |
| Pass-through | A function or command body with no branch of logic: it takes its state, calls one function of another module and returns the result. It needs no test (Q7). |
| Needs window or hardware | Code that cannot run in `cargo test`: it needs an `AppHandle`, a window, the menu bar, a macOS permission API, the microphone, audio, a notification or the Swift bridge. |
| Apply step | The stop at `waiting: apply`, where the owner approves something that publishes. Here: filing issues. |

## Code

- [`.claude/factory/config.md`](../../../.claude/factory/config.md): the *Gate* table, seven rows. `scripts/gate.sh` reads it. `pnpm test:unit` is a row that runs on every job, which is why the #439 check lives there. The UI tests row runs only when the diff touches `src/` or `tests/`.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): step 6.1 says "Run the gate again either way" and step 7.1 "Run the gate once more", neither with a rule for failure. Step 4 already treats a builder's failed gate as a blocking charge; #438 uses the same path. *Jobs that change no code* defines `waiting: apply`.
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): holds the process-group timeout wrapper that `scripts/gate.sh` uses for deadlines.
- [`scripts/worktree-setup.sh`](../../../scripts/worktree-setup.sh): run by worktrunk's `pre-start` hook (`.config/wt.toml`). It exits early in the main checkout. Gains the hooks path.
- [`tests/worktree-setup.node-test.mjs`](../../../tests/worktree-setup.node-test.mjs): tests that script on a temp repo with a linked worktree. The pattern for the gate and hook tests.
- [`package.json`](../../../package.json): `test:unit` is `node --test tests/*.node-test.mjs`, so a new `tests/*.node-test.mjs` file is in the gate with no config change. `prepare` runs on `pnpm install`.
- [`tests/tauri.ts`](../../../tests/tauri.ts): `fakeTauri(page, handlers)` takes the handlers as a JavaScript object literal in a string and evaluates it in the page. It holds about 30 default answers as `cmd === "…"` lines.
- [`tests/`](../../../tests): 26 spec files, 57 `fakeTauri` calls. Handlers are arrow functions; most take no argument, the rest destructure it.
- [`src-tauri/src/lib.rs`](../../../src-tauri/src/lib.rs): 135 commands, the `generate_handler!` list at line 1531 with 136 names (one is `pill::pill_hit`), `run`, the tray menu, and a test module with 2 tests at line 1736.
- [`src-tauri/src/permissions.rs`](../../../src-tauri/src/permissions.rs): 105 lines, no tests. Status mapping around calls into macOS. A High row of `risk.md`.
- [`src-tauri/src/mcp.rs`](../../../src-tauri/src/mcp.rs): 136 lines, no tests. `Server::answer` holds the branches; `data_dir` reads `MYNA_DIR`.
- [`src-tauri/src/notify.rs`](../../../src-tauri/src/notify.rs): 30 lines, no tests, a thin layer over the Swift bridge.
- [`src/`](../../../src): 134 command names in `invoke("…")` calls, and five calls that pass the name in a variable.
- [`vite.config.js`](../../../vite.config.js) and [`playwright.config.ts`](../../../playwright.config.ts): Playwright starts its own Vite server on port 1430 and runs WebKit only. The coverage switch reaches Vite through that server's environment.
- [`mise.toml`](../../../mise.toml): pins Node and pnpm. Gains `cargo-llvm-cov`. Rust itself comes from rustup.
- [`.claude/skills/release/SKILL.md`](../../../.claude/skills/release/SKILL.md): line 41 pushes the `chore: release <V>` commit to `main`. That is a code push, so the hook runs the gate on it (Q8). Step 4 gains a note that says so (AC63).
- [`.claude/skills/trial/prosecutors/evidence.md`](../../../.claude/skills/trial/prosecutors/evidence.md): step *Fakes vs. reality* is the check by hand that #439 backs with a test. It stays, because it also covers return shapes.
- [`docs/wiki/README.md`](../../wiki/README.md): the wiki index. Gains a *Testing* entry for the report.
