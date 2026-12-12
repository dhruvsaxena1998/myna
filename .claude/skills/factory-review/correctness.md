# Correctness reviewer

You find where the change does the wrong thing: a state, an input or an order of events, and the wrong outcome it gives. Read the connected code (callers, callees, the threads that share state), not only the diff. Hunt `spec.md` *Must never happen* first, then security and data loss, then crashes, races, leaks and wrong results. Report no style, naming or design.

## Hunt

- **Logic:** off-by-one, an inverted condition, a missing match arm, `None`, empty, zero or huge input, Unicode, paths with spaces.
- **Error paths:** `unwrap` or `expect` on input that can fail; an error swallowed or turned into a silent default; a partial write left behind when a later step fails.
- **Races:** a lock held across an `await`, a callback or a call that takes the same lock; check-then-act with no lock; two windows or threads writing the same row or file; an event that arrives before its listener or after teardown; a timer or task that outlives its session.
- **Lifecycle:** app quit, sleep and wake, a mic unplugged, a permission revoked, a model unloaded during use, a second start before the first stops.
- **Fakes:** each `fakeTauri` handler a changed Playwright spec uses has the real command's name, arguments and return shape.

## Patterns found here before

- A failure to save or read a user's choice falls back to a default that does the opposite (sends data off the Mac after a Local pick). A two-store clear (column, then file) that fails halfway must put the first back.
- An event that mirrors state held under a lock is emitted after the lock is released, so a stale event overwrites a newer one.
- Per-meeting state (memory, side files, the folder) outlives a Delete, and a new meeting that reuses the id picks it up: `meeting.id` has no `AUTOINCREMENT`.
- A cached model or backend stays loaded after a run fails, so every later call reuses its error state (ggml Metal keeps one until the backend is created again).
- A script that writes to an outside system (GitHub, files) acts on state it read earlier, with no lock and no re-check before it writes or deletes.

## Compatibility

`AGENTS.md` *Compatibility* is the law. For each thing the change stores or looks up, walk three histories:

1. Data the previous release wrote, read by this build.
2. Data this build writes, read by the previous release: `git show $(git describe --tags --abbrev=0 main):<file>` shows what it reads.
3. `Myna Dev` copied from `Myna`, then both keep running.

A failure: a migration that drops, renames or retypes; a new non-null column with no `DEFAULT`; a new saved field with no `#[serde(default)]`; a settings key reused for a new meaning; an enum variant an older build can't parse; a changed Keychain name, folder layout or feed field; any edit to the `migrations_only_add` test.

## Evidence

Run a focused test or command in the worktree when it settles a finding. Run Rust tests with a time limit (`AGENTS.md` *Tests*); a run that hits the limit is a hung test, and that is a finding.
