# How T3 Code discovers available models

> Superseded in part by `37-t3code-providers-and-acp.md` (2026-11-06): see its "Corrections to earlier research" before building from this note.

Ticket: [`docs/wiki/local-ai/issues/30-t3-model-discovery.md`](../issues/30-t3-model-discovery.md). Researched 2026-11-01. Builds on `17-prior-art-t3code-zed.md`.

Source: `pingdotgg/t3code`, default branch `main`, cloned at commit [ce48e45](https://github.com/pingdotgg/t3code/commit/ce48e459001817092f45f70f334212bb2b973288) (2026-10-31). Note 17 used b823dcf (2026-10-30). All paths below are at ce48e45. Line numbers are from that checkout.

I also ran read-only commands on this Mac (Claude Code 2.1.316, Codex 0.164.0, OpenCode 2.1.4, Pi 0.85.0) in an empty temp dir. No model request was sent and no API key was used. Results are marked "observed".

## Summary

T3 Code uses a different mechanism for each agent.

| Agent | Where the list comes from | Metadata it keeps |
|---|---|---|
| Claude | Not discovered. A bundled JSON manifest in the repo, refreshed from GitHub raw | Name, aliases, effort levels, context window, min CLI version |
| Codex | `model/list` JSON-RPC on `codex app-server`, paged | Name, reasoning efforts, service tiers. No price or window |
| OpenCode | `opencode serve` HTTP API. v2: `model.list` plus `provider.list`. v1: `provider.list`, connected providers only | Name, provider name, reasoning variants, release date, deprecated flag |
| Pi | `pi --mode rpc`, request `get_available_models` | Name, provider, thinking levels. Context window read later at turn time |

T3 Code shows no price anywhere in its model list. It shows image support nowhere either. The agents do report these fields, and T3 drops them (details below).

## Claude

**No CLI call, no SDK call.** Claude's model list is a static manifest. `checkClaudeProviderStatus` runs only `claude --version`, then builds models from the catalog (`apps/server/src/provider/ClaudeProvider.ts:451-560`, models built at 469-473 and 560-563). I grepped for `supportedModels` and `initializationResult` (the SDK's own model list) and found no use.

**Manifest.** `apps/server/src/provider/model-manifest.json` (842 lines, `updatedAt` 2026-10-28) lists Claude models with `slug`, `name`, `aliases` (for example `opus`, `sonnet`), `status` (`current` or `legacy`), a capability profile and an `adapter.claudeCode.minVersion` (lines 683-700 for the first entries). Profiles carry `effortMap`, `modelSuffixes` and `contextWindowTokens` (lines 204-680). Context window is therefore hand-maintained in T3's repo. Price is not in it.

**Refresh.** `apps/server/src/provider/ModelManifest.ts`:
- Fetches `https://raw.githubusercontent.com/pingdotgg/t3code/main/apps/server/src/provider/model-manifest.json` (line 25-26).
- TTL 1 hour (line 28), retry backoff 5 minutes after a failed fetch (line 31), 10 s timeout (line 33).
- Skipped when the user turns off `enableProviderUpdateChecks` (line 233).
- Cached on disk at `<stateDir>/model-manifest.json` (line 199). A cache or fetch older than the bundled manifest's `updatedAt` is ignored (lines 207-219, 236-239), so the bundled copy is the floor.
- The refresh runs in the background and the provider check uses the in-memory copy, so a hung fetch never delays the check (`apps/server/src/provider/Drivers/ClaudeDriver.ts:258-259`, comment at `Drivers/CodexDriver.ts:218-220`).

**Version gating.** Models with a `minVersion` newer than the installed `claude` are hidden from the list and surfaced as "update required" (`ClaudeModelCatalog.ts:142-185`). `model-manifest.json` also carries a per-driver compatibility table with `supported`, `graceful`, `unsupported` and `broken` ranges (lines 4-115).

**Failure.** The manifest models stay in the list in every failure case, with an error status on the provider. `claude` missing gives "Claude Agent CLI (`claude`) was not found on PATH." (`ClaudeProvider.ts:497-513`). A timeout, or a non-zero exit from `--version`, each gives its own message (515-556).

## Codex

**Mechanism.** T3 spawns `codex app-server`, sends `initialize` (client name "T3 Code", `experimentalApi: true`), then `initialized` (`CodexProvider.ts:520-526`, probe at 528-612). `requestAllCodexModels` calls `model/list` and follows `nextCursor` until it is empty (lines 363-379). The result list is authoritative: T3 does not merge a bundled list into it.

**Observed.** On this Mac `model/list` returned 3 models (`gpt-6-luna`, `gpt-5.6-terra`, `gpt-5.6-luna`). With `includeHidden: true` it returned 5, the extra two being `gpt-reserve` and `codex-auto-review`, both `hidden: true`. `nextCursor` was null. The account was a ChatGPT free plan (`account/read`). The catalog depends on the account.

**Fields per model** (`packages/effect-codex-app-server/src/_generated/schema.gen.ts:31035-31055`): `model`, `displayName`, `description`, `hidden`, `isDefault`, `defaultReasoningEffort`, `supportedReasoningEfforts`, `inputModalities` (text, image), `serviceTiers`, `upgrade`. There is no context window and no price. T3 maps only name, default flag, reasoning efforts and service tiers (`CodexProvider.ts:178-260`). It ignores `inputModalities`.

**Shared-cache wrinkle.** Codex keeps its catalog in `$CODEX_HOME/models_cache.json` and tailors it to the client's "originator". For ChatGPT accounts T3 sets `CODEX_INTERNAL_ORIGINATOR_OVERRIDE` at spawn, lists, waits up to 3 s for `fetched_at` in that file to advance past spawn time, then lists again (`CodexProvider.ts:381-460`, env at 452-458). If the refresh does not land in time it uses the cached catalog and logs a warning.

**Second path, managed ChatGPT sign-in.** When the user signs in through T3's token-sharing flow, `CodexManagedProvider.ts:148` calls `chatGptModels`, which does `GET https://api.openai.com/v1/models` with the user's access token, keeps `visibility === "list"` and merges with the app-server list (`apps/server/src/provider/CodexChatGptModels.ts:33-74`, 15 s timeout). That call returns slugs, display names and reasoning levels only.

**Repo manifest role.** `model-manifest.json` has a `codex` entry but only to flag legacy models and find models newer than the installed CLI (`codexModelCatalog.ts:18-57`).

**Failure.** Auth missing gives "Codex CLI is not authenticated. Run `codex login` and try again." (`CodexProvider.ts:729`). If `model/list` does not answer in time, `models` is `undefined`, the status becomes `warning` and the message is "Codex did not return its model catalog in time." (lines 886-894). Discovery has a shared deadline of 20 s minus 250 ms (lines 82-85, 543). Binary-missing and timeout messages are at lines 814 and 836.

## OpenCode

**Two generations.** T3 probes the version, then branches (`packages/provider-opencode/src/server/status.ts:760`). My local OpenCode is 2.1.4, so it would take the v2 branch. The compatibility table in `model-manifest.json` marks OpenCode `>=2.0.18` as supported for T3 `>=0.0.46` (lines 65-74).

**v2 (current).** T3 starts `opencode serve` (or connects to a configured server URL), then calls `client.model.list` and `client.provider.list` from `@opencode/client` 2.0.28 (`openCode2Catalog.ts:12-47`). The provider names are optional and bounded to 3 s. A model-list failure fails the whole read. Results become `slug = "<providerID>/<modelID>"`, name, sub-provider label, reasoning variants, `released`, `deprecated` (`status.ts:605-682`). Models are sorted by name. Older releases of one family are marked legacy (`markOpenCodeLegacy`, status.ts:288-312). A cold server can return a partial catalog, so T3 re-reads every 250 ms until two reads match, with a 5 s cap, and keeps the last good list (`status.ts:483-512`).

**v1 (older).** `provider.list` returns `all` and `connected`. T3 keeps only models whose provider is in `connected` (`status.ts:315-355`, filter at 318-324; call at `OpenCodeRuntime.ts:771`, inventory at 805-826). If providers are connected but zero models come back, status is `warning`: "OpenCode upstream providers are connected, but it did not list any models yet." (`status.ts:840-863`).

**OpenRouter and other providers inside OpenCode.** They appear automatically. The list is the server's own, so any provider the user configured shows up with ids like `openrouter/anthropic/claude-...`.

**Observed (OpenCode 2.1.4).** `opencode api --standalone GET /api/model` returned 440 models: 351 `openrouter`, 40 `opencode`, 30 `opencode-go`, 19 `openai`. (`opencode models` prints 451 ids; the two counts differ by 11 and I did not find out why.) Each entry has `capabilities.input` (for example `["text","image","pdf"]`), `cost` (input, output, cache read/write, per million tokens), `limit.context` and `limit.output`, `variants`, `status`. 421 of 440 had `cost` and all 440 had `limit`. So the server holds price, window and image support, and T3 reads none of them: `OpenCode2Model` carries only id, name, provider, variants, family, released, deprecated (`status.ts:451-456`, mapping at `openCode2Catalog.ts:33-45`).

**Failure.** Missing or unreachable server, model-list error, or a too-old CLI each give a provider in `error` status with only the user's custom models in the list (`status.ts:693-770`, v2 failure at 617-638). Zero models gives `warning`: "OpenCode 2 is running, but it did not list any models yet." (`status.ts:677`). Existing threads keep their model even if it leaves the catalog (`docs/user/providers-opencode.md:65-66`).

## Pi

**Mechanism.** T3 spawns `pi --mode rpc --no-session`, then sends `get_state`, `get_available_models` and `get_commands` (`packages/provider-pi/src/server/status.ts:167-198`, launch args built in `mcpInjection.ts:240-274`). Whole discovery is capped at 30 s (`status.ts:60`). `parseDiscoveredModels` keeps `provider/id` as the slug, `name`, and provider as the sub-provider, de-duplicated by slug (98-138). Pi lists only models for providers it holds credentials for, so OpenRouter models appear when the user set an OpenRouter key in Pi (comment at 177-180).

**Observed (Pi 0.85.0).** `get_available_models` returned 386 models from two providers, `openai-codex` and `openrouter`. Each entry has `provider`, `id`, `name`, `reasoning`, `input` (`["text","image"]`), `cost` (per million tokens, with long-context `tiers`), `contextWindow`, `maxTokens`, `thinkingLevelMap`. So Pi's RPC also carries price, window and image support in the same call. T3 takes only thinking levels from it (`thinkingCapabilities.ts:19-40`).

**Context window.** T3 reads `contextWindow` from the model object at turn time, not at listing time (`packages/provider-pi/src/server/adapter.ts:628-640`, remembered from the model list at 2232).

**Failure.** `authenticated` is true only if at least one model came back (`status.ts:190`). If Pi's active model belongs to a provider with no listed models, T3 runs `pi auth check --provider X --json --no-refresh` (Pi 0.84.1 or newer) and tells the user either "no credentials configured for X... run `pi` and use /login" or a generic "no available models" message (`status.ts:111-153`). Pi older than 0.80.5 is marked unsupported (`status.ts:65`).

## Refresh and cache

- Provider health check, which includes model discovery for Codex, OpenCode and Pi: every 5 minutes by default (`packages/contracts/src/settings.ts:944`), configurable (`provider-core/src/server/managedProvider.ts:305-346`). A manual refresh exists in Settings (`docs/user/providers-opencode.md:52-60`).
- Each check respawns a short-lived process (`codex app-server`, `pi --mode rpc`) or uses the shared `opencode serve` process, and then closes it.
- The last result is cached on disk per provider instance and merged back at startup (`apps/server/src/provider/providerStatusCache.ts:18-27, 63-93`). Cached non-custom models fill in models a fresh fallback lacks.
- The Claude manifest has its own 1 hour TTL and disk cache (above).

## Custom models and search

- Custom models are user-entered slugs plus an optional name and options, stored per provider instance in settings (`packages/contracts/src/settings.ts:675, 730, 847`). `providerModelsFromSettings` appends them with `isCustom: true` and lets a custom entry rename a built-in slug (`packages/provider-core/src/server/snapshotProbe.ts:139-173`). Docs: `docs/user/composer.md:90-110`. Custom models get a generic or empty capability set.
- The Claude docs tell users to add OpenRouter model ids by hand as custom models when routing Claude Code through OpenRouter (`docs/user/providers-claude.md:105-125`).
- Picker search is client-side fuzzy ranking over name, short name, sub-provider and provider display name, with a favorite boost and an exact-name boost (`apps/web/src/components/chat/modelPickerSearch.ts:1-60`, `rankModelPickerSearch` at line 97, UI in `ModelPickerContent.tsx`). No pagination or server-side search.

## What Myna can reuse from Rust

- **Codex.** Spawn `codex app-server`, send `initialize`, `initialized`, then `model/list` and follow `nextCursor`. It is newline-delimited JSON-RPC and easy to do with `tokio::process`. Gives names, efforts and image support. No price or window. Do not copy T3's wait on `models_cache.json`.
- **Pi.** Spawn `pi --mode rpc --no-session`, send `{"id":"1","type":"get_available_models"}`, read one JSON line. It returns price, context window, max output and image input in one call, so Myna can skip a separate price table for Pi models. Add a timeout and require version 0.80.5 or newer.
- **OpenCode.** T3 uses `opencode serve` plus the SDK. On OpenCode 2 the CLI `opencode api --standalone GET /api/model` returns the same data as one JSON blob, with price, window and image support that T3 ignores. That route is observed on 2.1.4 only; I did not check whether it exists on 1.x. For 1.x, `opencode models` gives bare ids. Either way, Myna should read the `cost` and `limit` fields T3 drops.
- **OpenRouter models.** T3 gets them only as a side effect: they show up inside OpenCode and Pi when the user has an OpenRouter key there. T3 has no direct OpenRouter listing. Myna's "every OpenRouter model" goal needs its own call to OpenRouter's models endpoint, which I did not research here.
- **Claude.** Nothing to discover from the CLI. Copy the idea of a bundled JSON manifest of aliases, display names and context windows with a refresh from a hosted file and a bundled floor, or just ship an alias list (`opus`, `sonnet`, `haiku`) plus a free-text field. Gate by `claude --version`.
- **Pattern worth copying.** Keep the last good list on disk, show it while a refresh runs, and keep the previous list when a refresh returns empty or fails. Show the CLI's own error state next to the list. Always allow a free-text custom model id.
- **Pattern not worth copying.** A 5-minute respawn of every CLI. For a menubar app, refresh on picker open and on a manual button, plus a long TTL.

## Not verified

- I did not read T3's mobile or guest model-list paths, or the ACP, Cursor, Grok and Muse providers.
- `git log` per file is not available (shallow clone), so file dates are the commit date of the clone, not each file's last change.
- I did not check why `opencode models` (451) and `/api/model` (440) differ.
- OpenCode 1.x behavior comes from reading code only. T3's own table says 1.x is `graceful` and v2 `>=2.0.18` is supported.
- The Pi and Codex runs used one signed-in account each; other accounts or plans may list different models.
- I did not research OpenRouter's API.
