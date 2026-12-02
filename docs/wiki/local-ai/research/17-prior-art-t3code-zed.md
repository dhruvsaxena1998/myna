# Prior art: T3 Code and Zed

> Superseded in part by `37-t3code-providers-and-acp.md` (2026-11-06): see its "Corrections to earlier research" before building from this note.

Ticket: [`docs/wiki/local-ai/issues/17-prior-art-t3code-zed.md`](../issues/17-prior-art-t3code-zed.md). Researched 2026-10-31. Builds on `14-acp-research.md`, which is not repeated here.

Sources are each repo's source and docs, cloned at the commits below, plus vendor docs fetched the same day. Code links point at those commits. Nothing was run, so every behavior is read from text and code, not observed.

- T3 Code, commit [b823dcf](https://github.com/pingdotgg/t3code/commit/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39) (2026-10-30).
- Zed, commit [ba63a02](https://github.com/zed-industries/zed/commit/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d) (2026-10-31).

## Summary

Both apps let users bring a subscription, and neither bills the user for AI itself. They differ in how.

T3 Code drives each vendor's own tool. For Claude it uses the Agent SDK pointed at the user's installed `claude` binary, and for one-shot text jobs it spawns `claude -p` with tools off. For Codex it spawns `codex app-server`, and it also offers a second sign-in that uses OpenAI's documented ChatGPT plan-usage route. It supports OpenCode and Pi through their own protocols. T3 Code's FAQ says it is within the terms of Claude Code and Codex. I found no Anthropic text that confirms that.

Zed hosts agents through ACP and says billing and terms are "between you and the agent provider". For Claude it uses the ACP adapter, which wraps the Agent SDK. For ChatGPT it has its own provider that signs in with the Codex CLI's OAuth client ID and calls `chatgpt.com/backend-api/codex` directly. That is not the route OpenAI documents for third-party apps. Zed names no approval from Anthropic or OpenAI.

A fact the prior note missed. Anthropic's support page now says that when a user signs in with a plan, "the Claude Agent SDK and `claude -p` still draw from your subscription limits." That is about billing and limits, not about whether third-party apps may offer plan sign-in. The legal page quoted in note 14 is the text on permission.

## App by agent table

| | Claude | Codex | OpenCode | Pi |
|---|---|---|---|---|
| T3 Code, route | Claude Agent SDK `query()` with `pathToClaudeCodeExecutable` set to the `claude` binary setting, default `claude`. One-shot text jobs spawn `claude -p`. Also the ACP adapter for registry use | `codex app-server` over stdio (`effect-codex-app-server`). Text jobs spawn `codex exec`. Second path, "managed", runs Codex against OpenAI's plan-usage OAuth | Spawns `opencode serve`, talks to its HTTP server | Spawns `pi --mode rpc`, its own RPC protocol |
| T3 Code, sign-in | User runs `claude auth login`. T3 reads the result, adds no login | User runs `codex login`, or signs in on OpenAI inside T3 and allows plan sharing | User runs `opencode auth login` | User runs `pi` then `/login` |
| T3 Code, plan billed | The user's own Claude plan or key | The user's own ChatGPT plan, or whatever `codex login` set up | Whatever the user configured in OpenCode | Whatever the user configured in Pi |
| T3 Code, permissions | Maps its modes onto SDK `permissionMode`. Text jobs use `--tools ""` and `dontAsk` | Maps modes onto Codex approval and sandbox policy. Text jobs use `-s read-only`, `--ephemeral`, MCP off | Asks, because OpenCode has no automatic review. `OPENCODE_CONFIG_CONTENT` is set at launch | Not found in its docs beyond the shared mode table. Its MCP bridge launches Pi with `--no-builtin-tools` and similar flags |
| Zed, route | ACP registry adapter `@agentclientprotocol/claude-agent-acp@0.99.1`, run with `npx` | ACP registry adapter `@agentclientprotocol/codex-acp@2.5.0`. Separately a built-in "ChatGPT Subscription" model provider | ACP registry binary, `opencode acp`. Separately an API-key model provider | ACP registry adapter `pi-acp@0.0.34` |
| Zed, sign-in | In-thread `/login`, API key or Claude Code login | Native Codex login in the thread. For the built-in provider, browser OAuth in Zed | OpenCode's own. The provider needs an API key | Pi's own, "Configure provider auth in Pi" |
| Zed, plan billed | "Owned by Claude/Anthropic" | "Owned by Codex/OpenAI". Built-in provider uses the user's ChatGPT plan | "Owned by OpenCode" | "Owned by Pi" |
| Zed, permissions | ACP permission requests shown in Zed. Native rules are the agent's | Same | Same | Same |

## T3 Code

**What it is.** An MIT-licensed "agent harness control surface". The README says it "Works with your subscriptions on Claude Code, Codex, Cursor, Grok Build, OpenCode, and Google Antigravity." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/README.md The FAQ also lists Pi and Muse Code. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/faq.md#L9

### Claude

**Agent SDK, with the user's binary.** The server depends on `@anthropic-ai/claude-agent-sdk` and calls it from `ClaudeAdapterV2.ts`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/package.json#L36 It sets `pathToClaudeCodeExecutable` from the provider's `binaryPath`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts#L1583-L1585 That setting defaults to the string `claude`, so the SDK runs whatever `claude` is on the user's PATH. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/packages/contracts/src/settings.ts#L544-L554 The FAQ confirms it: "T3 Code drives Claude through Anthropic's Agent SDK." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/faq.md#L36

**Sign-in.** T3 adds no Claude login. The docs say "T3 Code uses Claude Code's login and configuration." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/providers-claude.md#L1-L3 When the probe finds no auth it says "Run `claude auth login` and try again." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/provider/ClaudeProvider.ts#L626 Extra accounts use separate `CLAUDE_CONFIG_DIR` directories, each with its own `claude auth login`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/providers-claude.md#L8-L38

**Text-only jobs.** Thread titles, commit messages and similar run as a separate subprocess, not the SDK. The command is `claude -p --output-format json --json-schema ... --tools "" --disable-slash-commands --strict-mcp-config --permission-mode dontAsk`. An "investigate" variant allows a short list of read tools instead of `--tools ""`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/textGeneration/ClaudeTextGeneration.ts#L196-L226 This is the closest prior art to what Myna wants.

**Permissions for chat threads.** T3 maps its own modes (Supervised, Auto-accept edits, Auto, Full access) to SDK permission modes. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts#L2488-L2530 and https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/permission-modes.md The default for new threads is "Full access". (permission-modes.md, line 12)

### Codex

**App server.** T3 ships its own client for `codex app-server`, the package `effect-codex-app-server`, and the adapter spawns the configured `codex` binary. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts#L1490-L1510 Turns carry an approval policy and sandbox policy per mode. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/orchestration-v2/Adapters/CodexAdapterV2.ts#L686-L720

**Two sign-in paths.** The docs say "Use your ChatGPT plan or an existing Codex CLI login to code in T3 Code." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/providers-codex.md#L1-L3

1. Existing login. "T3 Code can use your installed Codex and its existing login. Run `codex login`." (same page)
2. ChatGPT sharing. "T3 Code handles Codex installation; sign in on OpenAI and allow sharing of your ChatGPT plan." (same page)

**Path 2 is OpenAI's plan-usage route.** The code requests the scope `chatgpt.tokens.use.direct`, discovers `auth.openai.com`, and runs PKCE with a loopback callback on `127.0.0.1`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/provider/CodexChatGptAuth.ts#L36-L39 It starts with `client_id=dynamic_agent_client`, then stores the issued `oaiapp_...` client ID, and sends `ext_agent_host_id`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/provider/CodexChatGptAuth.ts#L521 and https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/provider/CodexChatGptAuth.ts#L532 That matches OpenAI's documented flow, where each user registers a "user-defined agent" and the docs say "Before the first sign-in, choose and persist the required `ext_agent_host_id`." https://developers.openai.com/siwc/token-sharing-open-source.md Codex is then launched with a custom model provider named `openai_token_sharing` whose auth is a command that returns the token. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/provider/CodexManagedRuntime.ts#L22-L33 The UI shows "Using ChatGPT plan" and a usage button. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/web/src/components/chat/ChatGptSharingControl.tsx#L12 The Codex docs warn that "If a request uses a feature that ChatGPT sharing does not support, use another provider for that request." (providers-codex.md)

I did not find a statement from OpenAI that T3 Code is an approved app. The code follows the documented flow, which is evidence of intent, not of approval.

**Text-only jobs.** `codex exec --ephemeral --skip-git-repo-check -s read-only --output-schema ... --output-last-message ...`, with plugins and MCP servers turned off. A code comment says "A user's MCP server could act on the text-generation prompt." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/apps/server/src/textGeneration/CodexTextGeneration.ts#L279-L300

### OpenCode and Pi

**OpenCode.** T3 starts `opencode serve --hostname --port` and sets `OPENCODE_CONFIG_CONTENT`. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/packages/provider-opencode/src/server/OpenCodeRuntime.ts#L510-L540 Sign-in is the user's `opencode auth login`. Auto review is not available, so it "fall[s] back to asking". https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/permission-modes.md#L33-L36

**Pi.** T3 has its own `provider-pi` package. It spawns `pi --mode rpc` and speaks Pi's RPC protocol, not ACP. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/packages/provider-pi/src/server/rpc.ts#L173-L190 The docs say "T3 Code can use your existing Pi coding agent installation while keeping Pi's models, auth, extensions, skills, context files, and native session history." They also say T3 rejects launch arguments that change Pi's mode, because "T3 owns those parts of the process lifecycle." https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/providers-pi.md Pi text jobs run through the same RPC connection. The MCP bridge launches Pi with `--no-builtin-tools`, `--no-extensions`, `--no-skills` and related flags. https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/packages/provider-pi/src/server/mcpInjection.ts#L60-L74 I did not read whether the plain text path uses the same flags.

### What T3 says about terms

The FAQ entry "Will I get banned for using my subscription?" reads:

> "No. We work with all of the labs and T3 Code is within the TOS of Claude Code, Codex, and Google Antigravity. We worked directly with SpaceXAI to collaborate on the Grok Build and Cursor integrations. Everything else uses official ACP bindings."

> "If it works in T3 Code, you can trust it is safe."

https://github.com/pingdotgg/t3code/blob/b823dcf5c6dab2fe489bc7ac4d448436acc6fa39/docs/user/faq.md#L50-L54

"Can I use T3 Code with my Claude Code subscription?" is answered "Yes." (same file, line 22). The same FAQ says that for several accounts per provider, "If we add an auto-switcher, we are risking TOS bans for our users." (same file, "Can I add a bunch of accounts" entry)

This is T3's claim. I found no Anthropic or OpenAI page that names T3 Code, and no Anthropic text that says the Agent SDK path is allowed. The Anthropic sentence in note 14 says third-party developers may not "route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users." T3's design differs from a hosted router in one way that matters. The user installs and signs in to the real `claude` themselves, and T3 only points the SDK at that binary. Whether Anthropic treats that as inside the "unmodified Claude Code binary" sentence is not stated in the text.

## Zed

### Claude

**Route.** Zed installs Claude from the ACP registry. The registry entry `claude-acp` is `@agentclientprotocol/claude-agent-acp@0.99.1`, run through `npx`, authors "Anthropic, Zed Industries, JetBrains". https://raw.githubusercontent.com/agentclientprotocol/registry/main/claude-acp/agent.json Zed's own test launches the same package. https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/crates/agent_servers/src/acp.rs#L1424 That adapter wraps the Agent SDK (note 14).

**Sign-in and billing.** The docs say "Claude Agent owns its own authentication and billing." and "To choose your billing method, open a Claude Agent thread, run `/login`, and authenticate with an API key or with Claude Code where supported." https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/external-agents.md#L36-L40 The subscription table says Claude Pro and Max have "No direct Zed LLM provider path" and are used through "Claude Agent" or the Claude Code terminal. https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/use-an-existing-subscription.md

**Terminal Threads.** Zed also runs the real `claude` CLI in a terminal thread. Its blog says "When the official `claude` CLI runs in the terminal, it uses your subscription's limits." https://zed.dev/blog/anthropic-subscription-changes

### Codex

**Route one, ACP.** Registry entry `codex-acp` is `@agentclientprotocol/codex-acp@2.5.0`, authors "OpenAI, JetBrains s.r.o, Zed Industries". https://raw.githubusercontent.com/agentclientprotocol/registry/main/codex-acp/agent.json The docs say "Codex owns its own authentication and billing" and that Codex "may support ChatGPT login, Codex API keys, OpenAI API keys, or Codex-native configuration". https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/external-agents.md#L44-L50

**Route two, built-in "ChatGPT Subscription" provider.** This is a Zed model provider, not an ACP agent. The docs say "Sign in with OpenAI in Zed; no separate OpenAI API key is required." https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/use-an-existing-subscription.md#L21-L25 The source shows how. It authorizes against `auth.openai.com` using `CLIENT_ID = "app_EMoamEEZ73f0CkXaXp7hrann"`, sends requests to `https://chatgpt.com/backend-api/codex`, and sets the header `originator: zed`. https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/crates/openai_subscribed/src/openai_subscribed.rs#L35-L38 A source comment says the client ID is "the Codex CLI's client" and that the redirect URIs must match the Codex CLI's allow list. https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/crates/openai_subscribed/src/openai_subscribed.rs#L1046-L1051 So Zed signs in as the Codex CLI and calls the Codex backend itself. That is a different route from the `ChatGPT plan usage` capability OpenAI documents for open-source apps, which uses a per-user registered client. I found no OpenAI statement about Zed's route, for or against.

### OpenCode and Pi

Both come from the ACP registry. OpenCode ships a binary run as `opencode acp`. https://raw.githubusercontent.com/agentclientprotocol/registry/main/opencode/agent.json Pi uses `pi-acp@0.0.34`. https://raw.githubusercontent.com/agentclientprotocol/registry/main/pi-acp/agent.json Zed's docs say "OpenCode owns its own auth, model selection, and subscription behavior" and "Pi is an agent harness, not a Zed LLM subscription. Configure any provider auth, subscriptions, tools, or model choices in Pi." https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/external-agents.md#L62-L84 For OpenCode as a model provider, "Zed does not sign in to OpenCode with OAuth or detect your subscription directly." (use-an-existing-subscription.md)

### Permissions

Zed tells the ACP agent it supports file read and write and terminal, and shows the agent's permission requests in its UI. https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/crates/agent_servers/src/acp/v1.rs#L508-L512 The docs table says "Tool permissions: Zed ACP/tool forwarding permissions may apply; native tool permissions depend on the agent." https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/external-agents.md#L136 Zed has no equivalent of T3's one-shot read-only text job for external agents. I did not find one.

### What Zed says about terms

> "External Agents run through their own process and provider relationship. Billing, legal terms, retention, and data handling are between you and the agent provider."

https://github.com/zed-industries/zed/blob/ba63a022c9a22ca66d68ef2a8f0bb9b5b0a9984d/docs/src/ai/external-agents.md#L14

Zed's May 14 blog, with a June 16 update, says Anthropic planned to move ACP and `claude -p` usage onto a separate "Agent SDK credit". The update says "ACP usage, `claude -p`, the Claude Agent SDK, and third-party apps built on the Agent SDK continue to work with Claude subscriptions exactly as they did before." https://zed.dev/blog/anthropic-subscription-changes The post does not discuss terms of service. It names no partnership or approval. The registry lists Anthropic as an author of the Claude adapter, which shows Anthropic staff contribute to the adapter. It does not say Anthropic approves plan use inside Zed.

## What Anthropic and OpenAI say now

Anthropic's support page "Use the Claude Agent SDK with your Claude plan", fetched 2026-10-31, says:

> "Update June 15, 2026: We've paused the previously-announced changes to Claude Agent SDK usage. For now, nothing has changed: Claude Agent SDK, `claude -p`, and third-party app usage still draw from your subscription limits."

> "Update October 7, 2026: ... when you're signed in with your Claude plan, the Claude Agent SDK and `claude -p` still draw from your subscription limits."

https://support.claude.com/en/articles/15036540-use-the-claude-agent-sdk-with-your-claude-plan

That page is about which pool gets billed. The legal page, re-read the same day, still says "Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users." It also says "Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription." https://code.claude.com/docs/en/legal-and-compliance.md The two pages are not reconciled in the text. I did not find a page that says third-party apps may drive the user's own `claude` binary.

OpenAI's text is as in note 14. The plan-usage page covers "open-source and locally hosted apps", and "paid or remotely hosted" apps go through an interest form. https://developers.openai.com/siwc/token-sharing-open-source.md

## Not verified

- No app was run. All behavior is read from source on the dates above.
- Whether T3 Code's Claude Agent SDK path counts as an unmodified-binary use under Anthropic's wording. T3's FAQ claims compliance, and no Anthropic text confirms it.
- Whether OpenAI approved T3 Code or Zed in any way. Neither project cites such an approval.
- Whether T3's registration, which uses the `dynamic_agent_client` ID and a stored `oaiapp_` ID, fits OpenAI's open-source conditions in every case. I did not read the full OpenAI flow page beyond the overview.
- Whether T3's plain Pi text path disables Pi's tools. Only the MCP bridge launch flags were read.
- The Anthropic support page was fetched once with a summarizing tool and once as raw HTML. The quotes above come from the raw HTML.

## What this means for Myna

- The closest working pattern for Claude is T3's text job. Spawn the user's own `claude` with `-p`, `--tools ""`, `--strict-mcp-config`, `--disable-slash-commands`, `--permission-mode dontAsk`, and a JSON schema. It avoids the SDK, ACP and `npx`. It is still the same kind of use Anthropic's legal page covers, so the terms risk from note 14 remains.
- For Codex, copy T3's two options. `codex exec --ephemeral -s read-only` with MCP and plugins off for text jobs, and the documented ChatGPT plan-usage sign-in if Myna qualifies as an open-source local app. Do not copy Zed's route of borrowing the Codex CLI's client ID, since OpenAI documents a different one.
- Pi and OpenCode can be driven natively without ACP. T3 spawns `pi --mode rpc` and `opencode serve`. Both then depend on whatever provider the user signed in to, so the Claude terms question can reappear through them.
- Both apps put sign-in on the vendor's tool and keep Myna out of credentials. Myna should do the same: show detection and a "run `claude auth login`" hint, never ask for or store a token.
- Both apps rely on the user's installed agent and its own login. Neither route needs Myna to ship a model or an API key.
- Neither app is evidence that a subscription route is allowed. T3 asserts compliance in its FAQ, Zed says terms are between the user and the provider, and neither names a vendor approval. Treat both as precedent for what is common, not as clearance. An email to Anthropic's contact for "permitted authentication methods for your use case" is still the way to get a real answer.
- Billing news is better than in note 14. Anthropic's own support page says SDK and `claude -p` use still draws from plan limits. It is dated, and Anthropic said earlier it may revise the plan, so Myna should not hard-code a promise of "no API cost".
- Default to read-only. T3's chat threads default to "Full access". Myna's tasks are plain text, so it should follow T3's text-job flags, not its chat defaults.
