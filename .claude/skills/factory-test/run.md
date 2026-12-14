# Running tests in this repo

The rules are in `AGENTS.md` *Tests*. The full list of checks is `.claude/factory/config.md` *Gate*. The script names and file patterns are in `package.json`. Read them there; this file names the traps.

## Where tests live

| Code | Tests | Run only some |
|---|---|---|
| Rust, `src-tauri/src/` | a `#[cfg(test)] mod tests` in the same file; fixtures in `src-tauri/tests/fixtures/` | `cargo test --manifest-path src-tauri/Cargo.toml <name filter>` |
| Scripts and other logic run by Node | `tests/*.node-test.mjs` (`pnpm test:unit`) | `node --test <file>` |
| Browser extension | `tests/extension/*.node-test.mjs` (`pnpm test:extension`) | `node --test <file>` |
| The app's UI | `tests/*.spec.ts`, Playwright (`pnpm test:ui`) | `pnpm test:ui <file>` |

## Traps

- **A time limit on every Rust run.** Use the Bash tool's `timeout`, or run in the background with Monitor and a deadline. macOS has no `timeout` command. A run that hits the limit has a hung test: find it, don't wait longer.
- **No lock held across a call that takes it.** A test that holds the database `Mutex` while it calls code that takes the same lock, such as `markdown::sync`, deadlocks `cargo test` forever.
- **Run the new tests first, then the rest.** Run only your new tests to see them red. Before you say the work is done, run the checks `AGENTS.md` *Tests* lists, and the full gate (`pnpm gate`) before a push to `main`.
- **A red test fails in seconds.** Playwright's `actionTimeout` is 5 s, so a click on an element the build hasn't made fails at once. Don't raise a test's timeout to wait for something that isn't built.
- **Report what still runs.** A test run, a dev server or a watcher you leave running goes in your report.
