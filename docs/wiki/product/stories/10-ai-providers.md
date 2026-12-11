# 10: AI providers and models

Tracked in GitHub: [milestone “10 · AI providers and models”](https://github.com/dhruvsaxena1998/myna/milestone/7) and [#108](https://github.com/dhruvsaxena1998/myna/issues/108); related: [milestone “Agents as an AI provider”](https://github.com/dhruvsaxena1998/myna/milestone/17) and [milestone “Meetings for your agents (MCP)”](https://github.com/dhruvsaxena1998/myna/milestone/25).
**Spec stories:** 40–42, 47, 49, 54
**Depends on:** 01

Where Myna sends text for an LLM to answer, and which model each feature uses. Myna runs no LLM itself ([ADR 0001](../../../adr/0001-no-bundled-llm-phase-1.md)). Nothing is set on a fresh install; AI features stay off until the user adds a provider. Summary is story 16, Chat is story 17. This story is the core that LLM cleanup, Summary, Chat and the Decision tasks build on.

> Amended 2026-11-06: **Agents are deferred** out of this story. They come back later as an Experimental feature, as their own effort: Agents as an AI provider (deferred) (the issue “Agents as an AI provider (deferred, Experimental first)” (milestone Agents as an AI provider)). Direct Jev and OpenAI Decisions also wait; OpenRouter's decision models cover the Decision provider for now.

## How it works today

- A fresh install has no [AI provider](../../../../GLOSSARY.md#ai), and every AI feature stays off until the user adds one. ([ADR 0001](../../../adr/0001-no-bundled-llm-phase-1.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/0714462b5b8dfc166f67233c98f0df845760040b))
- Settings › AI providers adds an [Endpoint](../../../../GLOSSARY.md#ai) of one of two kinds, OpenAI-compatible (Ollama, LM Studio, oMLX or any other address) or OpenRouter, and keeps its key in the macOS Keychain. ([commit](https://github.com/dhruvsaxena1998/myna/commit/0714462b5b8dfc166f67233c98f0df845760040b), [commit](https://github.com/dhruvsaxena1998/myna/commit/fccbe62fa7b74e9ceac36eaf5d42776e62f4598c))
- Test on an Endpoint checks its address and key without spending tokens: OpenRouter shows the key's usage and limit, other Endpoints show their model count, and both show the time taken. ([commit](https://github.com/dhruvsaxena1998/myna/commit/fccbe62fa7b74e9ceac36eaf5d42776e62f4598c))
- The user picks a [Main model](../../../../GLOSSARY.md#ai) and a [Fast model](../../../../GLOSSARY.md#ai) from each provider's model list, which shows the saved list at once and refreshes it in the background. ([commit](https://github.com/dhruvsaxena1998/myna/commit/0714462b5b8dfc166f67233c98f0df845760040b), [commit](https://github.com/dhruvsaxena1998/myna/commit/fccbe62fa7b74e9ceac36eaf5d42776e62f4598c))
- The model list shows price, context window and image support for OpenRouter models, "Free · runs on your server" for a model on this Mac, and "Cost unknown" for any other. ([commit](https://github.com/dhruvsaxena1998/myna/commit/0714462b5b8dfc166f67233c98f0df845760040b))
- Each provider and each model row has a "Stays on this Mac" or "Sends text off this Mac" pill, and only a loopback address counts as this Mac ([off-device](../../../../GLOSSARY.md#ai)). ([commit](https://github.com/dhruvsaxena1998/myna/commit/fccbe62fa7b74e9ceac36eaf5d42776e62f4598c))
- The pill is an icon only: a laptop when the text or audio stays on this Mac, an amber cloud when it leaves. Its words are its tooltip and screen-reader label, and the Providers help on AI providers says what each icon means. ([PR #513](https://github.com/dhruvsaxena1998/myna/pull/513))
- Each AI feature (Summary, Chat, Title, transcript cleanup, Decision) has its own model row, which uses Main or Fast until the user picks a different model. ([commit](https://github.com/dhruvsaxena1998/myna/commit/f42369460249a3d9824780ee0993f4efbc426ef8), [PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- The Decision model, Myna's [Decision provider](../../../../GLOSSARY.md#ai), is one of OpenRouter's decision models or else the Fast model, and Test decision model shows the pick, how sure it is, the time and the cost. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d3950f423103fc0ad7cecd775d5922bae97f9e62))
- A picked model that its provider no longer lists shows "No longer offered" and is not used, and Myna does not pick another model in its place. ([commit](https://github.com/dhruvsaxena1998/myna/commit/6a14358515c497a8ebde1c3d272946bbb4265d86))
- Remove asks first, deletes the provider and its key, and names each model that is now Not set. ([commit](https://github.com/dhruvsaxena1998/myna/commit/0714462b5b8dfc166f67233c98f0df845760040b), [commit](https://github.com/dhruvsaxena1998/myna/commit/74ca35456fb90b9966eaca3849680f0cff7f93f1))
- The user drags a provider row, or uses the arrow keys on it, to set the order in which every model picker lists the providers. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2d625bb899e99587efdfc338f12d20b30dc3fa3f), [commit](https://github.com/dhruvsaxena1998/myna/commit/8abda64feb1016a2753bef072a11fa422a5af58f))
- With [Agents](../../../../GLOSSARY.md#ai) on in Experimental, Add a provider offers Claude Code and Codex: the CLI signed in on this Mac does the work on the user's plan, with its tools off. ([commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95), [commit](https://github.com/dhruvsaxena1998/myna/commit/c03a60092f827731e6c942925b6f817a90b39522))
- Test on an Agent does one short run to check that the CLI is installed and signed in, and dictation cleanup on an Agent waits up to 15 s before it pastes. ([commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95), [ADR 0002](../../../adr/0002-agents-as-ai-provider.md))
- With "Let your coding agents read your meetings" on (Settings › Meeting notes, off by default), the user's own agents can list, search and read their meetings through Myna's read-only MCP server, also while Myna is closed. ([PR #253](https://github.com/dhruvsaxena1998/myna/pull/253), [commit](https://github.com/dhruvsaxena1998/myna/commit/eb04bcdde19f4bea7db561b64fa1d031a68176bb))
- The `myna` command answers the same four questions as the MCP tools, `myna list`, `myna search`, `myna transcript` and `myna summary`, with the same text, or as one JSON object with `--json`; `myna help` lists them. After `--`, every word is part of the query, so `myna search -- the --json flag` searches for those three words. ([spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md), [Q41](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))
- `myna skill setup` writes the Myna skill, which teaches an agent the `myna` command, to `~/.agents/skills/myna/SKILL.md` (Codex, OpenCode and Pi read it), and to Claude Code's `skills/myna/SKILL.md` when its folder exists. A `CLAUDE_CONFIG_DIR` that isn't a full path counts as Claude Code not found. ([spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md), [Q33](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))

### Requirements

- Myna refuses an Agent's reply when the run shows that any tool or MCP server loaded or ran. ([ADR 0003](../../../adr/0003-agents-under-seatbelt.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95))
- Myna refuses an Agent whose CLI is older than the version that was checked live. ([ADR 0002](../../../adr/0002-agents-as-ai-provider.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95))
- An Agent run can read only its CLI's own files and sign-in, and can write only to a folder for that run (Codex also to its own state folder). ([ADR 0003](../../../adr/0003-agents-under-seatbelt.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95))
- The MCP server for the user's agents opens the database read-only and never returns a line that the user left out of their notes. ([PR #253](https://github.com/dhruvsaxena1998/myna/pull/253))
- The `myna` command opens the database read-only and refuses while "Let your coding agents read your meetings" is off, with the same sentence as the MCP server. ([spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md), [Q7](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))
- The MCP tools and the `myna` commands are written from one abilities list, and a test fails when one side has an ability the other lacks. ([spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md), [Q5](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))
- `myna skill setup` writes only `myna/SKILL.md` in the skills folders, and deletes nothing. ([spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md), [Q15](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))

### Decisions

- **The on-device pill is an icon, not a sentence.** Why: "Sends text off this Mac" shows in nine places and read long and odd beside buttons. Like macOS's orange mic dot, an icon you learn once is enough. Why not a word like "Cloud": the owner picked the icon. ([PR #513](https://github.com/dhruvsaxena1998/myna/pull/513))
- **Myna ships no LLM; AI features need an Endpoint that the user points it at.** Why: the user can already run any model, Gemma included, behind a local Endpoint. Why not bundle Gemma through MLX: it meant a download of 3 to 17 GB, an unproven Swift bridge and a helper process to manage. ([ADR 0001](../../../adr/0001-no-bundled-llm-phase-1.md))
- **An Agent is the user's own CLI in its headless mode, with its tools off.** Why: the work runs on the plan the user already has, with no API key. Why not ACP: its permission requests are only advice, so Myna could not stop a hostile transcript from making the agent read files or run commands. ([ADR 0002](../../../adr/0002-agents-as-ai-provider.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95))
- **Each Agent run is sandboxed with macOS Seatbelt.** Why: it keeps the CLI the user installed and its Keychain sign-in. Why not a Linux microVM (shuru): the macOS CLI doesn't run inside one and the Keychain sign-in is out of its reach, which would leave Myna installing every CLI itself and holding tokens that last. ([ADR 0003](../../../adr/0003-agents-under-seatbelt.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95))
- **When Agents are off or an Agent fails, the feature says so and Myna does not switch to another provider.** Why: the other provider could be a cloud service that the user did not pick for that feature. ([commit](https://github.com/dhruvsaxena1998/myna/commit/a53c9353d1b7773086c12ed0a54bda337e04bb95), [note](../../local-ai/issues/15-acp-provider.md))
- **Claude Code ships as an Agent, with a note that the terms of the user's plan apply.** Why: T3 Code and Conductor ship it in the same way. ([ADR 0002](../../../adr/0002-agents-as-ai-provider.md), [commit](https://github.com/dhruvsaxena1998/myna/commit/c03a60092f827731e6c942925b6f817a90b39522))
- **The MCP server builds its search index in memory from the kept lines, and the database gets no index table.** Why: no migration is needed, and a line left out of the notes can't get into the index. Why not an FTS5 table kept current by triggers: its update trigger breaks the rule that migrations only add. ([PR #253](https://github.com/dhruvsaxena1998/myna/pull/253))
- **The MCP server and the `myna` command are two ways in to one set of abilities.** Why: the user picks the way in, and an ability added to one side must not be forgotten on the other. ([Q5](../../../factory/472-agents-drive-myna-mcp-cli/questions.md), [spec](../../../factory/472-agents-drive-myna-mcp-cli/spec.md))
- **Myna has no one-click MCP setup, so it never starts an agent's binary.** Why: the owner doubts one-click setup works well across agents. Why not run `claude mcp add` and `codex mcp add`: Myna would start the user's agents itself. ([Q31](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))
- **The skill is installed by `myna skill setup`, into `~/.agents/skills` always and Claude Code's folder when found, with no folder of its own for Pi or Hermes.** Why: `~/.agents/skills` already reaches Codex, OpenCode and Pi. Why not a Pi folder: Pi would find the skill twice and warn on each start. Why not a Hermes folder: Hermes reads it only when set up to, and its frontmatter is unchecked. ([Q32](../../../factory/472-agents-drive-myna-mcp-cli/questions.md), [Q33](../../../factory/472-agents-drive-myna-mcp-cli/questions.md), [Q34](../../../factory/472-agents-drive-myna-mcp-cli/questions.md))

## Plan (history)

### Stories
- As a user, I want to add AI providers once: an **Endpoint** (two kinds: OpenRouter, or OpenAI-compatible for any server such as Ollama, LM Studio or oMLX), with keys in the Keychain.
- As a user, I want a **Main model** and a **Fast model** (provider plus model each) that every feature inherits, with a per-feature override under Customize.
- As a user, I want to pick models from live lists with price, context window and image support shown, never typed by me.
- As a user, I want one **Decision provider** for Decision tasks, falling back to the Fast model.
- As a user, I want a "sends text off this Mac" pill on every feature routed off this Mac, and cost shown wherever AI ran.

### Decisions (detail in the linked tickets)
- Provider records, Main/Fast/Customize, broken provider shows "Not set" and stops, never rebound: [Provider configuration](../../local-ai/issues/09-provider-configuration.md).
- Live model lists, picker greys out models missing a feature's needs: [Live model lists for Agents and OpenRouter](../../local-ai/issues/29-live-model-lists.md). For now, model details come from OpenRouter's own list; loopback Endpoints show "Free · runs on your server"; any other Endpoint shows "cost unknown". models.dev waits for the first Endpoint that needs it.
- Decision provider: three Decision tasks, two wire adapters planned (Jev shape for Jev and OpenRouter's `/api/alpha/decisions`, OpenAI Decisions shape), every question carries `instructions`, failed calls skip with Retry: [Decision provider shape](../../local-ai/issues/08-decision-provider-shape.md), [Decision endpoints](../../local-ai/issues/31-decision-wire-formats.md), [OpenRouter key for testing](../../local-ai/issues/12-openrouter-key.md). Only the Jev shape through OpenRouter is built now, reusing the OpenRouter Endpoint's key; no separate "Decision API" provider kind until direct Jev or OpenAI Decisions arrives.
- Cost: response cost, else price × tokens, else estimate (≈), else "cost unknown"; local is "Free · runs on your server": [Cost and context-window display](../../local-ai/issues/10-cost-and-context-display.md).
- Off-device: any host other than loopback, LAN included.
- Every provider call and every key lives in Rust behind one provider interface (send a request, get text, usage and cost back), with one adapter per wire format (OpenAI-compatible chat, Jev-shape decisions) and a Fake for tests, like `runtime::transcriber`. A new provider is a new adapter, nothing else changes.
- Request/response only; streaming is added by story 17.
- Customize rows and per-feature off-device pills ship with each feature's own ticket (04 ticket 7, story 16, …), not here.

### Tickets
1. **Design.** Update `docs/index.html` to match this story: the AI provider page (provider list, add an Endpoint, Main and Fast, off-device pill, Test) and the Decision provider page. Built with the prototype skill; reviewed before ticket 2 starts.
2. **Endpoints.** Add OpenRouter and OpenAI-compatible Endpoints (two kinds; Ollama, LM Studio and oMLX are just OpenAI-compatible addresses), key in the Keychain, all calls from Rust. Models picked from each provider's `/v1/models` list, with OpenRouter's price, window and image support; the last list is kept and shown at once, then refreshed in the background. Set Main and Fast. **Test** button per Endpoint: checks the address and key (OpenRouter: key, usage and limit; others: model count) and the time taken, no tokens spent. Deleting a provider turns Main/Fast routed to it "Not set" with a notice. Fake provider plus a local HTTP stub for tests; a routing-lookup unit test with a fake feature.
3. **Decision provider on OpenRouter.** OpenRouter's decision models through `/api/alpha/decisions` (Jev shape), using the OpenRouter Endpoint's key. With no Decision provider set, falls back to a JSON-schema call on the Fast model's Endpoint. **Test** button: a fixed sample question with 5 options, showing the pick, confidence, time taken and cost. Failed calls skip with Retry.
4. **Fresh-install check (human).** Real OpenRouter key and a local Ollama, on the real app from a fresh install.

Later, not in this story's build: direct Jev and OpenAI Decisions (the "Decision API" kind), models.dev details, streaming (story 17), Agents (deferred map (the issue “Agents as an AI provider (deferred, Experimental first)” (milestone Agents as an AI provider))).

### Built app vs. the design (fix while building)
Ticket 1's mockup (`docs/index.html`, PR #107) is the target; approved 2026-11-06. Where the app or the older mockup parts differ:
- **Settings pages.** The app has one "AI & privacy" page (id `ai`, `src/routes/settings/+page.svelte`) holding speech-to-text, Unload after, telling voices apart and a "will live here too" note. The design splits it: **Speech models** (id `models`: speech-to-text, telling voices apart), **AI provider** (id `ai`), **Decision provider** (id `decide`), in that order after Meeting notes. Ticket 2 renames the page and adds AI provider; ticket 3 adds Decision provider. Drop the "will live here too" note. Keep the page comment that says the pages match `SET_PAGES`.
- **Unload after** is in the app but not in the mockup. Keep it on Speech models; the mockup is behind here.
- **Caution colour.** The mockup draws "Sends text off this Mac", "Not set" and the delete notice with its old `--alert` (red-ish). Build them with `--caution`, `--caution-text`, `--caution-soft` from `design/tokens.css` (amber), per DESIGN.md.
- **"Stays on this Mac" pill** for loopback providers is new in the design; build it as the status pill.
- **Onboarding.** The mockup's onboarding still has a "Summaries and answers" step (local Qwen/Llama download, OpenAI/OpenRouter key). The app doesn't, and shouldn't: a fresh install has no providers (ADR 0001). The mockup is stale there.
- **Feature surfaces in the mockup** (Summary line, Chat footer and cost, folder suggestion, Experimental "Tidy up with AI" and the picture rows) still read the old local-or-online setting and say "Sends your words online". None are built yet. When each feature's ticket builds them (04 ticket 7, stories 16, 17), route through Main or Fast and use "Sends text off this Mac".
- **Experimental "Decide on muted speech"** now says it uses the Decision provider (was "quick decisions (in AI & privacy)").

### Done when
- [ ] Fresh install: no providers, Main and Fast "Not set", AI features off
- [ ] Add an OpenAI-compatible (Ollama) Endpoint and an OpenRouter Endpoint (key in Keychain); pick Main and Fast from live lists; Test checks the address and key (OpenRouter: key, usage and limit; others: model count) and the time taken, no tokens spent
- [ ] Decision provider Test returns a pick with confidence through OpenRouter; with none set, the same Test runs on the Fast model
- [ ] Deleting a provider turns Main, Fast and the Decision provider routed to it "Not set" with a notice naming them
- [ ] Off-device pill matches routing (tested against a local HTTP stub)
- [ ] Checked with the real OpenRouter key and a local Ollama, on the real app from a fresh install

### Open questions for you
- none
