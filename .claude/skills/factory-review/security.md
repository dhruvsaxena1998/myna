# Security

Read when the diff touches the Agent sandbox, permissions, IPC or the extension, or lets outside input reach HTML, a path, SQL or a command. Read `docs/adr/0002-agents-as-ai-provider.md` and `docs/adr/0003-agents-under-seatbelt.md` first: they are the design you check against. A full audit of the app is the user-invoked `security-audit` skill, not this file.

## The bar

A security finding names three things: the trust boundary crossed (a web page, another app, a model's output or an Agent run reaching what it should not), the principal or resource affected, and the outcome. Missing one, it is a follow-up, not a blocking finding. These are not findings: a missing best practice with no path to it, harm to yourself inside your own authority, and prompt injection with no code that grants the injected text a capability.

- These are untrusted input: model output, tool arguments a model writes, MCP responses, text from the webview, the extension and any web page.
- A prompt that tells the model to behave is not a control. Controls are deterministic checks, the Seatbelt profile, Tauri capabilities, entitlements, Svelte's escaping and the Keychain's access rules.
- A path, a process name or an id the caller sends is not proof of who the caller is.
- A fact the repo can't show (OS behaviour, a browser policy) makes the finding a follow-up that names the fact to check.
- Prove it with local fixtures and dummy data only. Probe no deployed service, real account or other user's data.
- Name the rule the code must keep and the place it should check it, so the builder fixes it once.

## Hunt

- **Sandbox:** a Seatbelt profile that gains read or write paths; a symlink resolved after the check instead of before; per-CLI flags loosened; the tool check after an Agent run skipped or weakened; tools or MCP servers allowed beyond `myna`.
- **Meeting boundary:** an Agent that can read a meeting other than its own; a socket or relay that takes a meeting id from the run instead of from its binding; an approval for one action that runs with changed arguments, another target or a later turn.
- **Commands:** `Command::new` built from user or model text; arguments not escaped; inherited environment variables that leak secrets.
- **IPC:** Tauri capabilities widened; a `#[tauri::command]` that trusts a path or id from the webview, or returns more than the caller needs; a check made once at first load and not after a navigation.
- **Files:** path traversal through `..`, symlinks or encoded names; a check, then a use of a path someone can swap between the two; temp files others can read.
- **Webview:** outside text into `{@html}`, an `innerHTML`, a `javascript:` or `data:` URL, or a Markdown render; a deep merge of untrusted keys.
- **Extension and local listeners:** a message accepted from any origin or sender; `postMessage` to `*`; a localhost listener with no `Host` allow-list (DNS rebinding) or no check of who connects; a response body built from `e.message` or `String(e)`.
- **Secrets:** Keychain values in logs, traces, error text or a prompt; hard-coded keys or tokens.
- **Supply chain:** a new dependency with install scripts or wide permissions; a change to the update or signing path.
