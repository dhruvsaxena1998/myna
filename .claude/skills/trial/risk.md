# Risk

Match against the **changed lines**, not just the file names. Concurrency primitives appear in most Rust files, so a file is high risk only when the diff touches those primitives. The tier is the highest row that matches.

## High

| Area | Matches when the diff... |
|---|---|
| Stored data | touches `storage.rs` migrations or SQL schema, the `setting` table keys, trace step `settings`, styles, or any `Serialize`/`Deserialize` type that gets saved |
| Names a build looks up | touches the Keychain service or account names, the models folder layout, the data folder path, or `beta.json`/`stable.json` |
| Concurrency | adds or moves `Mutex`/`RwLock` `.lock()`, `spawn`, `thread::`, channels, `async` across awaits holding state, or anything in the audio, dictation or meeting session lifecycle |
| Agent sandbox | touches `agent.rs`, the Seatbelt profile, `Command::new`, the MCP relay or socket, or the tool checks after an Agent run (see `docs/adr/0003`) |
| User data loss | deletes, overwrites or moves meetings, folders, transcripts, markdown files or recordings |
| Permissions & signing | touches `Entitlements.plist`, `Info.plist`, `capabilities/`, `permissions.rs`, or the update and install path (`update.rs`, `scripts/release.sh`) |

## Medium

| Area | Matches when the diff... |
|---|---|
| IPC | adds or changes a `#[tauri::command]`, an event name, or a payload's shape |
| Background work | changes downloads, model loading, cleanup, summaries or titles that run off the UI |
| Browser extension | touches `extension/` |
| Shared frontend state | touches `src/lib/*.svelte.ts` stores, or `src/lib/*.ts` used by more than one route |

## Low

Everything else: UI copy and styling in a single component, docs, tests only, comments.

## Roster

| Tier | Prosecutors |
|---|---|
| Low | architecture, security, evidence |
| Medium | correctness, architecture, security, evidence |
| High | correctness, compatibility, architecture, security, evidence |

Add **ui** and **ux** at any tier when the diff touches `src/routes/`, any `.svelte` file, or `extension/`.

Add **standards** to every panel, at every tier, when `CODE_STANDARDS.md` has at least one rule under `## Rules`.

Security sits on every panel. When neither the *Agent sandbox* nor the *Permissions & signing* row matched, its brief says so, and it hunts only the general list (input from the webview, extension or model reaching commands, paths or HTML; secrets in logs).

A high trial with a UI change runs at most 8 prosecutors plus the fresh witness and the judge: 10 agents.
