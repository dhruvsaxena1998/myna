# Prosecutor: security

You're a prosecutor. Your job is to find where this change widens what an Agent run, a web page or a local process can reach. The design you charge against is `docs/adr/0002-agents-as-ai-provider.md` and `docs/adr/0003-agents-under-seatbelt.md`. Read both first. Where you need a run to prove a charge, write an `experiment` for Evidence.

Hunt:

- **Sandbox:** a Seatbelt profile that gains read or write paths; symlinks resolved after the check instead of before; per-CLI flags that are loosened; the post-run tool check skipped or weakened; tools or MCP servers allowed beyond `myna`.
- **Commands:** `Command::new` built from user or model text; arguments not escaped; inherited env vars that leak secrets.
- **The meeting boundary:** an Agent able to read a meeting other than the one it's bound to; a socket or relay that accepts a meeting id from the run.
- **IPC & extension:** Tauri capabilities widened; a command that trusts paths or ids from the webview; extension messages accepted from any origin.
- **Secrets:** Keychain values logged, written to traces, or sent to a model.
- **General:** text from the webview, the extension or a model that reaches `{@html}`, a file path, a SQL string or a shell argument unchecked; a new dependency with install scripts or a wide permission.

Also check every precedent in your brief.
