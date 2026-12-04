## Open

## Answered

### Q19: What does the hook installer do with a `core.hooksPath=.githooks` set in the global or system git config?

**Answer:** (a) It leaves it alone and fails with the scope-and-value message, as for any other value. It removes `.githooks` only at the worktree and local scopes. The owner allowed a fourth build round for this and for C60. AC20 says so. (user)

Trial 3, C61: following Q18, `pnpm install` silently deleted a global `core.hooksPath=.githooks` from `~/.gitconfig`, which changes how every other repo on the machine runs hooks.

- (a) Remove at worktree and local scope only; fail on global or system.
- (b) Keep Q18 and accept C61.

### Q18: What does the hook installer do when another `core.hooksPath` would stop the hook from running? [superseded by Q19]

**Answer:** (a) It removes a `.githooks` value at every scope it can be set in, `--worktree` included. If `git config core.hooksPath` still prints anything, it fails with a message naming the scope and the value, and never prints "installed". AC20 says so. (user)

Trial 2, C53: with a global `core.hooksPath`, or a different local value, git skips the installed hook, the script still said "installed", and a code push to `main` with a failing gate went through. A `.githooks` value at worktree scope was left in place and still ran branch hooks. No `core.hooksPath` is set on the owner's machine today.

- (a) Remove `.githooks` everywhere; fail on any other value.
- (b) Same removal; warn only.
- (c) No change.

### Q17: Does the command check also check the arguments of calls made through a helper, such as `act("folder_rename", { id, name })`?

**Answer:** (a) Yes. The check treats the app's helpers that pass a command name and an arguments object on to `invoke` like `invoke` itself, so a renamed argument behind a helper fails the test. AC64 is new. (user)

Trial 1, C4: renaming `folder_rename`'s `name` argument in `lib.rs` left the check passing, because `Meetings.svelte` and `Meeting.svelte` call it through a helper. *What changes* item 4 promised that case fails.

- (a) Check helper calls like `invoke` calls.
- (b) Narrow item 4 to direct `invoke` calls.

### Q16: How is the push hook installed, so that no branch can change what runs?

**Answer:** (a) An untracked hook file in the repo's shared hooks folder (`$(git rev-parse --git-common-dir)/hooks/pre-push`) that runs the `.githooks/pre-push` committed on the local `main`. `core.hooksPath` is no longer set. A change to the hook takes effect once it merges to `main`. AC20 and AC21 changed. (user)

Trial 1, C40: a relative `core.hooksPath=.githooks` runs hook files from whatever branch is checked out, so a PR branch of this public repo could add `.githooks/post-checkout` and run it on the owner's Mac. Even with (a), a push still runs the pushed branch's own `scripts/gate.sh` and tests: running the tests means running the branch's code. Don't push a branch you haven't read.

- (a) Untracked hook that runs `main`'s committed hook.
- (b) Copy `.githooks/pre-push` into `.git/hooks` at install or worktree setup: a worktree set up on a PR branch would copy that branch's hook.
- (c) No hook; the `AGENTS.md` rule only.

### Q15: Does the *Agent sandbox* row of `risk.md` match?

**Answer:** Only if the diff changes the `Command::new` line of `open_pane` in `permissions.rs`. The *Risk* table of `spec.md` now has that row, and `design.md` tells the builder to move only the URL text out of the function. The tier stays high either way. (enrich)

The row names `Command::new`, and `risk.md` matches changed lines. `permissions.rs` is the only one of the four files with such a line that #441 works near.

### Q14: What does the hook do when it cannot list the changed files?

**Answer:** It treats the push as a code push. `design.md`, hook step 2, says so. (enrich)

`git diff <remote sha> <local sha>` fails when the remote's commit is not in the local repo, as on a forced push over commits never fetched. Skipping the gate there would break *Must never happen* 1.

### Q13: Which functions do the tables of AC53 list?

**Answer:** Every function and command body of the four files, not only those with a branch of logic. AC53 and `design.md` now say so. (enrich)

AC55 needs every line that no test runs to sit in a function the tables mark `pass-through` or `needs window or hardware`. The Glossary defines pass-through as a function with no branch of logic, so a table of only the functions with a branch could never hold one.

### Q12: Does the release skill say that its push now runs the gate?

**Answer:** Yes. AC63 is new: step 4 of `.claude/skills/release/SKILL.md` says the push of the release commit runs the gate, and to run it in the background watched by Monitor. The push command and the hook stay as they are. (enrich)

Q8 (a) puts a 15 to 30 minute gate inside that push. The skill runs it as a plain command today, and the Bash tool stops a command after 10 minutes at most, which would end the push partway through a release.

### Q11: What does `pnpm gate` do when it finds no check to run?

**Answer:** It fails. AC62 is new: with `config.md` missing, no *Gate* table, or a row it cannot read, `scripts/gate.sh` runs nothing, writes no gate record and exits non-zero. (enrich)

A script that passes after it ran zero checks would let the hook push code that nothing tested, which is *Must never happen* 1.

### Q10: Does the pack reflect the answers to Q8 and Q9?

**Answer:** Now it does. `spec.md`, `context.md` and `design.md` no longer call Q8 open: the release push is a code push that runs the gate, with no special case, and that special case is in *Out of scope*. `design.md` *Choices made here* says the owner confirmed all seven. The spec's count is 63 criteria. (enrich)

### Q9: Accept the seven choices in `design.md`, *Choices made here*?

**Answer:** Yes, all seven: a code change is a changed file not under `docs/` and not ending in `.md`; a gate record so the hook doesn't rerun a passed gate; `pnpm gate` and the hook read `config.md` only; `nyc` as a second dev dependency; the follow-up tickets are filed before the PR opens; #441 stays inside its four files; never `--no-verify` on a push to `main`. (user)

The spec writer made these choices where the interview left a gap; the user confirmed them as written.

### Q8: Does the release's version-bump push to `main` run the gate?

**Answer:** (a) Yes. The release push runs the gate like any other code push. Nothing special is built. (user)

The `/release` skill commits `chore: release <V>` and pushes it to `main` (`.claude/skills/release/SKILL.md`, line 41). That commit changes the version files, so the hook of Q2 sees a code push. No gate record matches it, because the version bump makes a new tree. The hook then runs the whole gate, 15 to 30 minutes, inside every release.

- (a) Yes. The release push runs the gate like any other code push. Nothing special is built.
- (b) The hook skips a push whose changed files are only the version files (`package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`).
- (c) The release skill pushes that commit with `--no-verify`.

Recommendation: (a). A release is the push where a broken `main` costs most, and the spec is written for it. (b) and (c) each add one criterion to the #438 group.

### Q1: When the gate fails right before the PR or the merge, does it go back to build?

**Answer:** Yes. A gate failure at factory step 6.1 (after the rebase) or step 7.1 (before the merge) goes back to build (step 4) as a blocking charge and counts as a build round, up to `max_rounds`; then the job goes to the user. No PR opens and nothing merges while a check fails. (#438) (user)

### Q2: How do we make sure work outside the factory runs the tests before a push to `main`?

**Answer:** (b) A rule in `AGENTS.md` to run the whole gate before pushing code to `main`, and a git `pre-push` hook that runs the gate when a push to `main` changes code. Pushes that change only the factory's job files (`docs/factory/`) skip it. (#438) (user)

- (a) The `AGENTS.md` rule only. Nothing enforces it.
- (b) (a) and a `pre-push` hook. Enforced; a push can take 15-30 minutes.
- (c) Ad-hoc code changes go through a PR instead of straight to `main`.

Recommendation: (b), the only option that holds when an agent forgets the rule.

### Q3: Does the #439 check cover more than the UI tests' fakes?

**Answer:** Yes. It checks four things against the real `#[tauri::command]`s: the handlers each Playwright test passes to `fakeTauri`, the default answers in `tests/tauri.ts`, the app's own `invoke("…")` calls in `src/`, and that each command is registered in `lib.rs`'s `generate_handler!`. (user)

A wrong command name in the app's own code breaks the real app directly. Today `lib.rs` registers 136 commands and `src/` calls 134 command names.

### Q4: How do we measure UI coverage?

**Answer:** (b) Add `vite-plugin-istanbul` as a dev dependency. It instruments the Svelte code during test runs, and the WebKit Playwright tests collect the coverage. (#440) (user)

- (a) Rust and the Node unit tests only; the UI marked not measured.
- (b) `vite-plugin-istanbul`, keeping the tests in WebKit.
- (c) A second run of the UI tests in Chromium for coverage only. Playwright's built-in JavaScript coverage works only in Chromium.

### Q5: Who files the follow-up tickets from the coverage report?

**Answer:** The foreman, and only those the user approves. The report lists the gaps; filing issues is publishing, so it waits for the user as `waiting: apply`. (#440) (user)

### Q6: In which order are the four tickets built?

**Answer:** #438, #439, #440, #441, so #441 can test the gaps #440's report finds, not only the files picked by hand. (user)

### Q7: May #441 change a command's name, arguments or return value?

**Answer:** No. Logic may move out of a command body into a function that can be tested; the app sees no change. Commands that only pass data on need no test. Each branch of logic in `lib.rs`, `permissions.rs`, `mcp.rs` and `notify.rs` that runs without the app window or hardware gets a test. (user)
