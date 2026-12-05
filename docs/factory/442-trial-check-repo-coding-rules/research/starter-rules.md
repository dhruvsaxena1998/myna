# Starter rules for CODE_STANDARDS.md

Eleven candidate rules, drawn from what the code already does and ranked by how consistent it is. Counts come from greps over the main checkout on 2026-12-04; "breaks" counts only lines a reader would call a real exception. Each rule needs a yes or no from the user.

## Ranked candidates

### R1: Svelte components use Svelte 5 runes and snippets only: no `export let`, `$:`, stores, `on:` handlers or `<slot>`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.svelte.ts`
- why: mixing the legacy and rune models in one app breaks reactivity in ways svelte-check does not flag.
- evidence: follows 51 of 51 files that hold state (`$state`/`$derived`/`$effect`/`$props`), 216 `onclick=` handlers, 119 `{@render}`; breaks 0 (no `export let`, `$:`, `svelte/store`, `on:x=`, `<slot>`, `createEventDispatcher`).

### R2: A Tauri command returns `Result<T, String>` when it can fail, never another error type
- severity: must
- paths: `src-tauri/src/**/*.rs`
- why: the frontend shows the error as text with `String(e)`; a typed error would arrive as an object and print as `[object Object]`.
- evidence: follows 114 of 114 fallible commands (`lib.rs:187` area, all in `lib.rs`); breaks 0. Infallible commands return a plain value or nothing (`pill.rs:118`, `lib.rs` `debug_on`).

### R3: The frontend turns an IPC error into text with `String(e)`, not `e.message`
- severity: must
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: a command's `Err(String)` rejects with a string, so `e.message` is `undefined` and the user sees nothing.
- evidence: follows 101 uses of `String(e)` / `String(err)` (e.g. `src/lib/MarkdownFolder.svelte:9`); breaks 1, `src/routes/update/+page.svelte:85` (`err.message`; check what `err` is there before charging it).

### R4: Tauri command names are `domain_verb` in snake_case; event names are kebab-case
- severity: must
- paths: `src-tauri/src/**/*.rs`, `src/**/*.{ts,svelte}`
- why: the name is the contract between Rust and the webview and the extension's fixtures; a one-off style makes it unsearchable and easy to mistype.
- evidence: follows 135 of 135 commands carry an underscore with a domain prefix (`meeting_*` 19, `ai_*` 14, `summary_*` 11, `model_cancel`); 14 of 14 emitted events are kebab-case (`meeting-summary`, `model-state`, `update-channel`); breaks 0.

### R5: A Mutex or RwLock is locked with `.lock().unwrap()` (or `.read()`/`.write()`), and `.unwrap()` on anything else in non-test code is a charge unless a comment says why it cannot fail
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: lock poisoning is treated as a bug everywhere, and other unwraps on fallible input are what crashes the app.
- evidence: follows 696 `lock().unwrap()` plus 15 `.expect("<why>")` with an invariant message (`addon.rs:235`, `models.rs:104`); breaks about 35 non-lock, non-test `.unwrap()` calls, many on known-good values (`markdown.rs:84` has the why comment; `session.rs:314`, `models.rs:178`, `rules.rs:152` do not). Lower confidence than the rest: the exception list is long, so the prosecutor should charge only new unwraps on input that can fail.

### R6: Fire-and-forget `invoke` calls end in `.catch(() => {})` (or a `then(ok, () => {})`), with a trailing comment saying where the failure shows up when it is not obvious
- severity: should
- paths: `src/**/*.svelte`, `src/**/*.ts`
- why: an unhandled rejection from a command is silent and leaves an unhandled-promise warning; the empty catch records that dropping it was chosen.
- evidence: follows 31 swallowed calls (`src/routes/update/+page.svelte:54`, `Meeting.svelte:293`, `AiProviders.svelte:127`), 5 of them with the why comment; breaks about 6 bare `onclick={() => invoke(...)}` (`General.svelte:163`, `General.svelte:180`, `look.ts:26`). Low-stakes; keep as `should`.

### R7: Every Rust test names the behavior as a sentence in snake_case, with no `test_` prefix, and lives in a `#[cfg(test)] mod tests` at the foot of the file it tests
- severity: should
- paths: `src-tauri/src/**/*.rs`
- why: the test list reads as a spec (`a_failed_write_doesnt_fail_the_caller`); a `test_x` name says nothing.
- evidence: follows 453 of 457 `#[test]` names (`ai_log.rs`: `it_keeps_the_newest_500_once_it_passes_600`); breaks 4 with `test_` prefix. 38 of 46 files hold `mod tests`; the rest (`folder.rs`, `main.rs`, `mcp.rs`, `notify.rs`, `permissions.rs`) have no tests.

### R8: Each Rust module and each Svelte component opens with a comment saying what it is for and the issue that asked for it
- severity: should
- paths: `src-tauri/src/**/*.rs` (`//!`), `src/lib/**/*.svelte` (`<!-- -->` on line 1)
- why: the files are large single-purpose units, and the header is the index of what is where.
- evidence: follows 43 of 46 Rust files start with `//!` (breaks: `lib.rs`, `main.rs`, `storage.rs`), and 44 of 48 Svelte files start with `<!--` (breaks: `SelectMenu.svelte`, `routes/settings/+page.svelte`, `routes/pill/+page.svelte`, `routes/+layout.svelte`). Example: `src/lib/MarkdownFolder.svelte:1`. For a new file only; do not charge old ones.

### R9: Svelte `<script>` blocks are TypeScript (`lang="ts"`) and props are typed inline on `$props()`, with no separate `interface Props`
- severity: should
- paths: `src/**/*.svelte`
- why: one props style keeps components readable at a glance.
- evidence: follows 48 of 48 scripts with `lang="ts"`; 43 `$props()` calls, 0 `interface Props` / `type Props`; breaks 0.

### R10: Component colors, spacing and sizes come from design tokens (`var(--...)`), not literal hex values
- severity: should
- paths: `src/**/*.svelte`, `extension/popup.html`
- why: the tokens drive light, dark and the glass look; a literal color stays wrong in one of them.
- evidence: follows 640 `var(--` uses; breaks 8 literal hex values (`Pill.svelte:124`, `:130`, `:151`, `AskPanel.svelte:177` as a `var(--on-accent, #fff)` fallback, which is fine). DESIGN.md covers the palette but not this code-level rule; confirm the trial's ui prosecutor does not already charge it (`prosecutors/ui.md`).

### R11: JavaScript and TypeScript use double quotes and end statements with semicolons, outside `src/` as well (`extension/`, `factory/dashboard/`, `scripts/`)
- severity: should
- paths: `**/*.{ts,js,mjs,svelte}`
- why: no formatter is configured, so this is the only thing holding the style.
- evidence: follows `src/` TypeScript at 228 double-quote lines to 42 with single quotes (the 42 are mostly apostrophes inside strings or template text); `extension/` and `factory/dashboard/*.mjs` lean double too (e.g. `pack.mjs` 113 to 13, `background.js` 38 to 4) with semicolons throughout (`server.test.mjs` 410 lines); `extension/audio.js` is the outlier (0 double, 4 single). Weakest evidence here because counts are by line, not by token.

## Skipped

- No `var`, no `any`, no `@ts-ignore`, no `console.*` in `src/`: 0 of each, but `strict` in tsconfig and svelte-check already cover `any` and `ts-ignore`, and `console` would show up in review anyway; drop it unless the user wants it written down.
- `#[serde(default)]` on new fields and no `deny_unknown_fields`: already in AGENTS.md, Compatibility (50 uses, 0 denies).
- Migrations only add: AGENTS.md and the `migrations_only_add` test enforce it.
- No `todo!`/`dbg!`: 0 found, and clippy covers `dbg!`.
- `#[allow(clippy::...)]` only with reason: 3 uses, too few to call a convention.
- `eprintln!` for logging: 22 uses with a feature prefix (`meeting {id}: `, `dictation: `), but 6 different shapes (`{e}` bare 4), and there is no logging crate; not consistent enough to charge.
- Curly vs straight apostrophe in user-facing strings: mixed (23 curly in Rust, 25 in Svelte, against about 300 straight in strings and comments); no clear majority.
- `$effect` vs `onMount`: 39 vs 24, split.
- Error copy "Couldn't X" vs "Failed to X": 9 "failed" vs many "couldn't", but sentence-case and tone are DESIGN.md and writing territory.
- Em dash in prose: 0 in UI sentences (the 3 hits are an empty-value placeholder); covered by the writing-for-humans skill.
- Playwright specs mock IPC through `tests/tauri.ts`: 26 of 26 specs do, but it is structure the specs would break visibly; not worth a rule.
- `page.waitForTimeout` in specs: 5 uses, not a convention.
- No integration `tests/` folder in Rust except fixtures: structural, not a line rule.
