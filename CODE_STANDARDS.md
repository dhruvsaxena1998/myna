# Code standards

These are the coding rules of this repo: how code is written here, where no formatter, linter or test checks it, so a person or an agent has to judge it. Code that any agent or session writes follows them. The trial's standards prosecutor checks each change against them.

- **Form of a rule:** `### R<n>: <rule>`, then `- severity: must | should`, `- paths: <globs>` (the files it applies to) and an optional `- why:`.
- **Severity:** a guilty charge against a `must` rule blocks the merge. A guilty charge against a `should` rule is recorded, fixed if it's cheap, and never blocks.
- **Which lines:** only the lines a change adds or changes are checked. Old lines in a touched file are left alone. A new or changed line follows the rule even when the code around it does not.
- **A disputed reading:** when the judge can't tell what a `must` rule means for a charge, the user decides, and the rule's text is made clearer in the same job.
- **New rules:** the user writes them, or keeps one that a trial's retro proposed.
- **Promote:** when a formatter, linter or test can enforce a rule, that tool takes it over and the rule leaves `## Rules`. The file has no cap on the number of rules.
- **Ids:** a rule id is never used again, so old trial records still point to the right rule. A rule that leaves `## Rules` keeps one line under `## Retired`: `- R<n>: <rule, short>. Now enforced by <tool or test>.` A new rule takes the id after the highest one in `## Rules` and `## Retired`.

## Rules

### R1: Svelte components use Svelte 5 runes and snippets only: no `export let`, `$:`, stores, `on:` handlers or `<slot>`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.svelte.ts`
- why: mixing the legacy and rune models in one app breaks reactivity in ways svelte-check does not flag.

### R2: A Tauri command returns `Result<T, String>` when it can fail, never another error type
- severity: must
- paths: `src-tauri/src/**/*.rs`
- why: the frontend shows the error as text with `String(e)`; a typed error would arrive as an object and print as `[object Object]`.

### R3: The frontend turns an IPC error into text with `String(e)`, not `e.message`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: a command's `Err(String)` rejects with a string, so `e.message` is `undefined` and the user sees nothing. An error that is not from a command (a thrown `Error`) may use `.message`.

### R4: Tauri command names are snake_case with the domain first, and their last part need not be a verb (`meeting_retry`, `meeting_stt_local`, `summary_model`); event names are kebab-case
- severity: must
- paths: `src-tauri/src/**/*.rs`, `src/**/*.{ts,svelte}`
- why: the name is the contract between Rust and the webview and the extension's fixtures; a one-off style makes it unsearchable and easy to mistype. The domain-first reading is the user's ([job 478, Q22](docs/factory/478-pick-local-or-cloud-transcription/questions.md)).

### R5: Non-test Rust code does not call `.unwrap()` on input that can fail
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: an unwrap on a file read, a parse, a command's result or input from the user, the webview or the network is what crashes the app. Not charged: `.lock().unwrap()`, `.read().unwrap()` and `.write().unwrap()` (lock poisoning is a bug), `.expect("<why>")`, and an `.unwrap()` with a comment that says why it cannot fail.

### R6: Fire-and-forget `invoke` calls end in `.catch(() => {})` (or a `then(ok, () => {})`), with a trailing comment saying where the failure shows up when it is not obvious
- severity: should
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: an unhandled rejection from a command is silent and leaves an unhandled-promise warning; the empty catch records that dropping it was chosen.

### R7: Every Rust test names the behavior as a sentence in snake_case, with no `test_` prefix, and lives in a `#[cfg(test)] mod tests` at the foot of the file it tests
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: the test list reads as a spec (`a_failed_write_doesnt_fail_the_caller`); a `test_x` name says nothing.

### R8: A new Rust module or Svelte component opens with a comment saying what it is for and the issue that asked for it
- severity: should
- paths: `src-tauri/src/**/*.rs` (`//!`), `src/lib/**/*.svelte` (`<!-- -->` on line 1)
- why: the files are large single-purpose units, and the header is the index of what is where.

### R9: Svelte `<script>` blocks are TypeScript (`lang="ts"`) and props are typed inline on `$props()`, with no separate `interface Props`
- severity: should
- paths: `src/**/*.svelte`
- why: one props style keeps components readable at a glance.

### R10: A test that pins an outside contract (an MCP schema, CLI output) compares against a literal, never against a value built from the same source as the code
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: a test that derives its expectation from the code under test passes by construction and pins nothing.

### R11: A test fake whose `Drop` takes a lock uses `lock().unwrap_or_else(|e| e.into_inner())`, never `lock().unwrap()`
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: a failed assert that held the lock poisons it, and an `unwrap()` in `Drop` then panics during the unwind, which aborts the whole test binary and hides every result.

### R12: A CSS value written in more than one rule of a file is set once as a custom property and read with `var()`
- severity: should
- paths: `src/**/*.svelte`, `design/**/*.css`
- why: a tuned value copied into two rules drifts when one copy is changed.

## Retired

None.
