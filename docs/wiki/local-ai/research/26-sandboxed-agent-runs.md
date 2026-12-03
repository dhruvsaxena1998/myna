# Sandboxed Agent runs: shuru and Seatbelt

Ticket: [`docs/wiki/local-ai/issues/26-sandboxed-agent-runs.md`](../issues/26-sandboxed-agent-runs.md). Researched 2026-10-31. Builds on `25-agent-single-mcp.md` and ADR 0002.

Sources are the projects' own repos and docs, cloned or fetched the same day. Code links point at these commits.

- shuru, [473ffe6](https://github.com/superhq-ai/shuru/commit/473ffe6898336d0ced4b668817397c91bb8ea79a) (main, 2026-10-31), release v0.11.0. Site: https://shuru.run.
- OpenAI Codex, [67f0994](https://github.com/openai/codex/commit/67f0994b532b8740f14b5b738af7b7b2a915b1d6).
- Claude Code docs at code.claude.com. Installed `2.1.316`.
- Apple developer docs (Virtualization framework), `sandbox-exec(1)` man page on this Mac.

Test machine: Apple Silicon, macOS 27.0 (Darwin 27.0). I installed shuru v0.11.0 from its GitHub release into a new temp dir, with `SHURU_DATA_DIR` in the same dir. No sudo, no Homebrew, no sign-in, no API key. The only real secret-shaped value I used was a dummy string. Everything marked "measured" was run here. Everything else is read from text.

## Summary

Shuru works and is fast, but it does not fit Myna's premise. It boots a Linux VM, so the user's installed `claude` (a macOS binary) cannot run in it, and the macOS Keychain login is not there. Myna would have to install a Linux build of each CLI into a shuru checkpoint and feed it credentials some other way. For Claude Code that means asking the user to run `claude setup-token`. That breaks "use the CLI the user is already signed in with".

Seatbelt (`sandbox-exec`) keeps the host binary and the host login. I ran the host `claude --version` under a profile that denies reading the home directory and all network. It worked. It is weaker than a VM and Apple marks the tool deprecated, but Codex and Claude Code both use it.

Recommendation: Seatbelt as the isolation layer, with a trimmed set of per-CLI flags kept as a second layer. Treat shuru as a later opt-in, not the base. Details at the end.

## What shuru is

- "Local-first microVM sandbox for AI agents on macOS, with experimental Linux support." Rust, Apache-2.0. https://github.com/superhq-ai/shuru (README, `LICENSE`)
- Latest release v0.11.0 (2026-10-28). Crates are `shuru-sdk` 0.9.0 and others on crates.io, first published 2026-03-15, 12 versions, about 215 total downloads. https://crates.io/crates/shuru-sdk
- Pre-1.0, one main author, changelog notes breaking changes between versions. Linux support is labelled experimental. I judge the project young, not abandoned: the last commit is the day I read it.

## Isolation mechanism

- Apple's Virtualization.framework on macOS, KVM on Linux ARM64. Each run boots a Linux guest (Debian 13, kernel 6.12.114, measured via `uname -a` and `/etc/os-release`). The rootfs resets on every run. https://github.com/superhq-ai/shuru/blob/473ffe6/README.md
- The host is separate at the hypervisor level, with its own kernel. A guest cannot see `/Users` (measured: `ls /Users` failed inside).
- The embedding binary needs the `com.apple.security.virtualization` entitlement. shuru's release binary is ad-hoc signed with exactly that entitlement (measured with `codesign -d --entitlements -`), see also `shuru.entitlements` in the repo. Apple: "A Boolean value that indicates whether your app can use the Virtualization framework." https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.virtualization
- The guest root user can write its own rootfs (measured: `touch /etc/foo` worked). That is fine, the disk is a throwaway clone.

## macOS version and hardware

- README: "macOS 14 (Sonoma) or later on Apple Silicon." Intel Macs are refused by the install script (`install.sh` checks `arm64`). This matches Myna's floor of macOS 14.2 on Apple Silicon.
- Apple's framework pieces shuru uses date from macOS 11 (memory balloon, entitlement) and macOS 12 (VirtioFS: `VZVirtioFileSystemDeviceConfiguration`, "introducedAt 12.0"). https://developer.apple.com/documentation/virtualization/vzvirtiofilesystemdeviceconfiguration
- Disk: the OS image is a 175 MB download, 1.0 GB in the data dir after unpack (measured). A Claude Code checkpoint took 693 MB more (measured, sparse 4 GB file).

## Start-up latency and memory

Measured, warm, 2 vCPU, 2 GB guest, 5 runs of `shuru run -- true`: 0.16 to 0.17 s wall (one 0.24 s). `SHURU_BOOT_TRACE=1` showed disk clone 0.3 ms, VM running at 88 ms, guest agent ready at 152 ms, command done at 157 ms. The shuru changelog states about 160 ms for v0.11.0. https://github.com/superhq-ai/shuru/blob/473ffe6/CHANGELOG.md

| What | Time (measured) |
|---|---|
| First ever run, includes 175 MB image download | 18.5 s |
| `shuru run -- true` warm | 0.16 s |
| `claude --version` inside a checkpoint with Claude Code installed | 0.21 s total, second and third run (0.57 s the first) |
| Installing Claude Code into a checkpoint (one time, needs network) | about 21 s |

Memory:

- Default guest RAM is 2048 MB. The host shuru process held 25 MB RSS while a guest idled (measured with `ps`). The guest reported 32 MB used of 1998 MB.
- That is idle, not under load. I did not run an Agent, so I have no number for Claude Code at work. Expect hundreds of MB of guest memory for a real run. Not measured.
- A virtio balloon is attached to every VM, and the SDK has `set_memory_target`. https://github.com/superhq-ai/shuru/blob/473ffe6/docs/rfcs/0006-memory-balloon.md
- Host-side bounds are documented (backpressure on streams, 64 MiB cap on buffered exec output). https://github.com/superhq-ai/shuru/blob/473ffe6/docs/rfcs/0011-host-memory-bounds.md

## How host files enter

- `--mount HOST:GUEST[:ro|:rw]`, VirtioFS. Default read-only at the share level, and the guest overlays a tmpfs so guest writes never reach the host. `:rw` needs `--allow-host-writes`. https://github.com/superhq-ai/shuru/blob/473ffe6/README.md#directory-mounts
- Measured: mounted a dir with `t.txt`, guest read it, guest wrote `new.txt` (rc 0, visible in guest), host dir still held only `t.txt` afterwards.
- Mounts are directories only. `MountConfig { host_path, guest_path, read_only }` takes a directory. The Apple API behind it is `VZSharedDirectory`, built with a read-only flag. https://github.com/superhq-ai/shuru/blob/473ffe6/crates/shuru-darwin/src/directory_sharing.rs
- The CLI refuses a mount outside the current directory: "mount host path ... is outside the current working directory" (measured, and in `crates/shuru-cli/src/vm.rs` line 487). That check lives in the CLI. The SDK takes any path.
- No copy happens. VirtioFS passes through the host file, so a mount costs nothing per run.

## Network policy

- Off by default. The guest has only loopback (measured: `getent hosts example.com` failed). `--allow-net` turns on a user-space proxy. `--allow-host` restricts to a domain list, wildcards like `*.openai.com` allowed. https://github.com/superhq-ai/shuru/blob/473ffe6/crates/shuru-proxy/src/config.rs
- Enforcement is two checks: the destination IP must come from a DNS answer for an allowed name, and for TLS the SNI must match. No SNI means refusal. https://github.com/superhq-ai/shuru/blob/473ffe6/crates/shuru-proxy/src/proxy.rs#L200-L275
- Measured: with `--allow-host example.com`, `https://example.com` returned 200 and `https://api.anthropic.com` failed.
- Allow-listing the vendor API hosts is therefore one flag each. TLS is a blind tunnel unless a secret is bound to that host.
- Secrets: `--secret NAME=HOSTVAR@host`. The guest sees a placeholder, measured as `shuru_tok_18e3a8d695449970...`. The proxy swaps in the real value only on HTTPS requests to the listed hosts. It rewrites the request head only (request line and header values), never bodies. https://github.com/superhq-ai/shuru/blob/473ffe6/crates/shuru-proxy/src/substitute.rs
- The proxy generates its own CA and terminates TLS for secret hosts, so the guest needs to trust that CA (the CA PEM is exposed in `ca_cert_pem`). I did not test an Agent through this path.
- `--expose-host` (hidden flag; `expose_host` field in the SDK) maps `host.shuru.internal:PORT` to host `127.0.0.1:PORT`. Measured: guest fetched a file from a Python server bound to host loopback. It works even while an allowlist is on. It goes through the proxy, so `--allow-net` is on. `public_only` turns it off.

## The dealbreaker: the user's CLI and its login

**The host binary cannot run.** The guest is Linux. `~/.local/share/claude/versions/2.1.316` is a Mach-O arm64 file. I copied it into a dir, mounted it and ran it in the guest: `Exec format error`, rc 126 (measured). The same holds for the other three CLIs.

**A Linux build can be installed.** In a throwaway guest with `--allow-net`, the official installer (`curl -fsSL https://claude.ai/install.sh | bash`) worked, and `claude --version` printed `2.1.316 (Claude Code)` (measured). Claude Code lists Linux ARM64 as supported. https://code.claude.com/docs/en/setup.md That Linux copy sits in a checkpoint, 693 MB on disk. Auto-update, version drift and checkpoint rebuilds become Myna's job. Four CLIs mean four recipes and four checkpoints.

**Credentials are on the wrong side of the VM boundary.**

- Claude Code on macOS: "credentials are stored in the encrypted macOS Keychain." The file `~/.claude/.credentials.json` is used only when the Keychain write fails, and always on Linux. https://code.claude.com/docs/en/authentication.md
- The guest has no Keychain, and no Claude login. Options, none verified end to end:
  1. `claude setup-token` makes a one-year OAuth token, set as `CLAUDE_CODE_OAUTH_TOKEN`. The docs say it "authenticates with your Claude subscription", "can only make model requests", and is meant for "CI pipelines and scripts". The user must run an extra command and paste the token into Myna. With shuru's secret feature the guest could hold only a placeholder, since the token goes in a header. I did not test whether Claude Code accepts a `shuru_tok_...` placeholder. The docs' precedence list puts this variable fifth, below `ANTHROPIC_API_KEY` and `apiKeyHelper`.
  2. Read the Keychain item on the host and write `.credentials.json` into the guest. I did not find the item's service name in the docs I read. It would prompt the user. The file holds a short-lived access token plus a refresh token. A refresh in the guest posts the refresh token in a body, which shuru does not rewrite, and may rotate the token the host still holds. I could not check that, so treat it as a risk.
- Codex: credentials are in `~/.codex/auth.json` or the OS credential store, set by `cli_auth_credentials_store` (`file`, `keyring`, `auto`, `ephemeral`). https://learn.chatgpt.com/docs/auth On this machine `~/.codex/auth.json` exists. With `keyring` or `auto`, the same Keychain problem applies. Copying the file into the guest is the documented headless fallback.
- OpenCode and Pi: I saw `~/.local/share/opencode/auth.json` and `~/.pi/agent/auth.json` exist (names only, contents not read). A guest copy has the same refresh-rotation question. Research 25 already noted that OpenCode's auth location was unconfirmed.
- Mounts are directories, so a single auth file must be copied into a temp dir first, then mounted. Guest writes land in tmpfs, so a refreshed token would be lost on exit.

This is why shuru fails ADR 0002's premise, "run the user's signed-in Agent". It could be made to work for API-key users and for Codex with a copied `auth.json`. For the main Claude Code subscription case it needs a new onboarding step.

**Upside worth noting.** A fresh guest has no user config, no user MCP servers, no plugins and no `CLAUDE.md`. The research 25 problems (Pi connecting user MCP servers, OpenCode merging config, Codex `apply_patch`) go away by construction. Agent built-in tools can stay on, since they only see the mount. That is real value and Seatbelt does not give it.

## Licence

Apache-2.0 for the repo and for `shuru-sdk` (`license = "Apache-2.0"` in its `Cargo.toml`). The guest image is Debian with a Linux kernel, so redistributing it carries the usual GPL notices. I did not audit the image. https://github.com/superhq-ai/shuru/blob/473ffe6/LICENSE

## Driving it from Rust

- **Rust SDK**: `shuru-sdk` 0.9.0 on crates.io, "Async Rust SDK for Shuru microVMs", tokio based. `AsyncSandbox::boot(SandboxConfig)`, then `exec`, `exec_shell`, `open_shell`, `read_file`, `write_file`, `read_dir`, `checkpoint`, `stop`, `set_memory_target`. `SandboxConfig` holds `cpus`, `memory_mb`, `mounts`, `allow_net`, `allowed_hosts`, `secrets`, `expose_host`, `from` (checkpoint), `env`. https://github.com/superhq-ai/shuru/blob/473ffe6/crates/shuru-sdk/src/lib.rs
- The SDK links the VM code in-process, so Myna's own binary needs the virtualization entitlement and a Developer ID signature. It pulls in the proxy and VM crates, which grows the Myna binary. Output buffers cap at 64 MiB per stream.
- **CLI**: `shuru run ... -- cmd`, plus `shuru run --stdio` (JSON lines over stdin/stdout, used by the TypeScript SDK). As a sidecar, Myna must re-sign the binary with its own identity and the entitlement. The released binary is ad-hoc signed and not notarized (measured).
- There is no daemon and no network API on macOS. `shuru-node serve` (HTTP on a unix socket) exists but its RFC 0012 is marked Draft and targets hosted Linux. https://github.com/superhq-ai/shuru/blob/473ffe6/docs/rfcs/0012-guest-api.md
- The OS image downloads from GitHub Releases on first run (175 MB). Myna would need to ship it or fetch it itself.

## Cross-meeting Chat

Chat across all meetings does not need a copy per conversation. Options, with shuru and with Seatbelt:

1. **Read-only "agent view" directory.** Myna keeps one folder with text only: per meeting `transcript.md`, `summary.md`, maybe screenshot paths, no video, no SQLite. Mount it read-only (shuru) or allow reads on it (Seatbelt). Zero copies, nothing per conversation. The Agent sees every meeting, which is what cross-meeting Chat means. This is the simplest option and I would start here.
2. **Subset per conversation.** If Chat is scoped to chosen meetings, Myna builds a temp dir per run from APFS clones (`clonefile`, near-zero cost) or hard links, and mounts that. I did not test whether VirtioFS follows symlinks, so do not use symlinks to host paths.
3. **Query-only server on the host.** Myna runs its read-only MCP server (research 25) on host loopback. With shuru the guest reaches it through `expose_host`, measured working. With Seatbelt the process connects to a loopback port or a Unix socket the profile allows. The Agent then has no meeting files at all, only the tool results. This is the tightest, and it matches the single-MCP design in research 25. Cost: it needs a real MCP client in the guest and each Agent's tool recipe again.
4. **Index-only view.** An FTS index file plus the text dir, mounted read-only. It is option 1 with a faster search. It adds nothing to the sandbox.

For Summary, one meeting's files are mounted, as the ticket proposed.

## Seatbelt as the baseline

What it is:

- `sandbox-exec` man page: "The sandbox-exec command is DEPRECATED. Developers who wish to sandbox an app should instead adopt the App Sandbox feature". Page dated March 9, 2017. The binary still ships and works on macOS 27 (measured).
- Codex hard-codes `/usr/bin/sandbox-exec` and ships base policies, written deny-by-default. https://github.com/openai/codex/blob/67f0994/codex-rs/sandboxing/src/seatbelt.rs and `seatbelt_base_policy.sbpl` ("start with closed-by-default `(deny default)`").
- Claude Code: "macOS: uses Seatbelt for sandbox enforcement." It is built on the open-source `@anthropic-ai/sandbox-runtime`, Apache-2.0, a "research preview", Node library and `srt` CLI. https://code.claude.com/docs/en/sandboxing.md and https://github.com/anthropic-experimental/sandbox-runtime
- Since both vendors rely on it, Apple removal is a risk but not an imminent one. I found no Apple statement of a removal date.

What I measured: a profile of `(allow default) (deny network*) (deny file-read* (subpath "$HOME")) (deny file-write* (subpath "$HOME"))` plus an allow for the Claude install dir. Under it:

- A file in `/tmp/seat/meeting` read fine.
- `~/.codex/auth.json` read failed. `ls ~/Dev` failed with "Operation not permitted".
- The host `claude --version` ran and printed `2.1.316 (Claude Code)`.
- `curl https://example.com` failed to resolve.
- Whole command: 0.35 s, almost all of it `claude` itself. Seatbelt adds no boot cost.

What I did not test: a real Agent run under a deny-default profile. Keychain access under Seatbelt needs `mach-lookup` for `com.apple.SecurityServer`. Codex's network policy allows that name, and `com.apple.trustd.agent`, so it is likely workable. https://github.com/openai/codex/blob/67f0994/codex-rs/sandboxing/src/seatbelt_network_policy.sbpl Whether the Claude binary still reads its Keychain item under my profile, I did not verify.

Network under Seatbelt:

- Seatbelt filters by address, not by name. `srt` solves this with a local proxy: "The Seatbelt profile allows communication only to a specific localhost port", and the proxy checks domains. Tools that ignore `HTTPS_PROXY` cannot connect at all. https://github.com/anthropic-experimental/sandbox-runtime and the Claude sandboxing doc.
- For Myna that means either a small in-app CONNECT proxy with a vendor host allow-list, or opening outbound for the run. The proxy is the part shuru gives for free and Seatbelt does not.

Weaknesses against a VM:

- Shared kernel. A kernel or Seatbelt bug is an escape. A VM has a narrower attack surface.
- Reads are allow-everywhere unless the profile denies them (`srt` README: reads "allow-everywhere by default"). A deny-home profile is easy. A full deny-default profile needs the dyld cache, system frameworks and each CLI's own paths, and may need retuning per CLI release.
- Sandboxed processes inherit the user's identity. Anything reachable by mach services or the Keychain that the profile allows is reachable by the Agent.
- No fix for research 25's config problems. Pi still connects the user's MCP servers, since the profile blocks reads of `mcp.json` only if Myna says so, and then Pi breaks. Per-CLI flags stay as a second layer.

## Compare

| | shuru | Seatbelt |
|---|---|---|
| Isolation | VM, own kernel | Same kernel, policy filter |
| User's installed CLI | No (Linux guest needs its own install) | Yes |
| Keychain login | No | Probably (unverified under deny-default) |
| Start-up | 0.16 s boot, 21 s one-time install per CLI | about 0 |
| Disk | 1 GB image plus about 700 MB per CLI | none |
| Domain allow-list | Built in (SNI and DNS) | Needs a proxy (`srt` or own) |
| Files in | Read-only VirtioFS, tmpfs overlay | Path allow-rules, no copy |
| User config and MCP leak | Gone by construction | Remains, needs flags |
| Dependencies | Crate or sidecar, entitlement, pre-1.0 | None (`/usr/bin/sandbox-exec`) |
| Deprecation risk | Apple framework is current | Tool marked deprecated since 2017 |
| Licence | Apache-2.0 | Part of macOS |

## What I did not verify

- Any real Agent run, in shuru or under Seatbelt. No model request was made.
- Whether Claude Code accepts a placeholder in `CLAUDE_CODE_OAUTH_TOKEN`, or reads the proxy's CA bundle through `NODE_EXTRA_CA_CERTS` or the system store inside the guest.
- Refresh-token rotation when a guest refreshes a copied login, for all four CLIs.
- Whether Codex's own Linux sandbox (bwrap, landlock) works inside the shuru guest. `codex-rs` has both, but I did not run them.
- Memory of the guest under a real Agent run.
- Whether VirtioFS follows symlinks, and how the SDK's mount path check differs from the CLI's.
- Keychain access from a process under a deny-default Seatbelt profile.
- Whether Apple requires a provisioning profile for the virtualization entitlement on a Developer ID build. The Apple page lists the entitlement for macOS 11 and later and says nothing either way.
- The OS image contents and licences beyond Debian and the kernel.

## What this means for the decision

- Do not build on shuru now. It gives the strongest wall but breaks the "user's own signed-in CLI" design. The Claude Code subscription case needs `claude setup-token` and unverified placeholder handling. Every CLI needs a Linux install and a 700 MB checkpoint that Myna must keep current.
- Use Seatbelt for the isolation layer. Spawn each Agent under `/usr/bin/sandbox-exec` with a profile that denies reads of the home directory and other users' data, denies writes except a scratch dir, and allows reads of the meeting dir (Summary) or the text-only agent view (Chat). Start from `srt`'s config model and Codex's `seatbelt_base_policy.sbpl`, do not depend on them.
- Keep the per-CLI tools-off flags from research 25 as defence in depth. They still cover what a path profile does not, such as user MCP servers connecting at start.
- Open item for a follow-up ticket: the network. Prompt injection from transcript text is the realistic threat, and an open network lets an injected Agent send meeting text to a third party. A small local proxy with a vendor host allow-list is the missing piece. `srt` already does this in Node.
- If a stricter mode is wanted later, shuru is a fit for it: opt-in, API-key or Endpoint users, with `expose_host` serving Myna's MCP server. That is a separate product decision.
- Chat across meetings: one read-only text-only agent view, no per-conversation copies. For a tighter option, put the read-only MCP server on a loopback port or socket and give the Agent no files.
