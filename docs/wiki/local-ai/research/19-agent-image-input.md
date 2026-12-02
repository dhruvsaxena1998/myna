# Image input through Agent CLIs

Ticket: [`docs/wiki/local-ai/issues/19-agent-image-input.md`](../issues/19-agent-image-input.md). Researched 2026-10-31. Builds on `17-prior-art-t3code-zed.md` and ADR 0002.

Sources are each project's docs and source, cloned the same day, plus vendor docs fetched the same day. I read `--help` on the installed CLIs and nothing else. I ran no prompts and no login, so every behavior below is read from text and code, not observed. Code links point at these commits.

- OpenAI Codex, [67f0994](https://github.com/openai/codex/commit/67f0994b532b8740f14b5b738af7b7b2a915b1d6). Installed: `codex-cli 0.164.0`.
- OpenCode, [bf544cd](https://github.com/anomalyco/opencode/commit/bf544cd419c5f17535c0d5af929f7ecd41188320), package version 2.2.5. Installed: `v2.1.4`.
- Pi, [44d9fb5](https://github.com/earendil-works/pi/commit/44d9fb5f6e553c425def5dcd7a61e904dd6d7794). Installed: `0.85.0`.
- T3 Code, [79f1fad](https://github.com/pingdotgg/t3code/commit/79f1fadfc6020b820d541ca4691d2feebb15dd1b).
- Claude Code docs at code.claude.com, installed `2.1.314`.

## Summary

All four agents can take an image inline. None needs a file-read tool for it. In each case either Myna sends the bytes as base64, or the CLI process itself reads the file named on the command line and puts the bytes in the request. The one path that does need a tool is Claude Code's "give Claude an image path" workflow, which Myna should not use.

The shape differs per agent. Claude takes image content blocks on stdin. Codex takes `--image <file>`. OpenCode takes `--file` on `opencode run`, or a `files` entry on its server prompt call. Pi takes an `images` array on the RPC `prompt` command.

Three things hold for all four and matter for Myna's plan. A model that cannot see images does not fail the call. Codex, OpenCode and Pi swap the image for a placeholder sentence, and the model then summarizes without the screenshots. Myna must check vision support before sending and show the user if it is missing. Image count limits are loose except on Claude, where more than 20 images in one request triggers a stricter size cap. The screenshot plan of up to 20 downscaled JPEGs sits right at that line.

## Per-agent table

| | Claude Code | Codex | OpenCode | Pi |
|---|---|---|---|---|
| Headless mode in ADR 0002 | `claude -p` | `codex exec` | `opencode serve` | `pi --mode rpc` |
| How an image goes in | `--input-format stream-json`, stdin line is a user message whose content has `{"type":"image","source":{"type":"base64","media_type":...,"data":...}}` | `codex exec -i, --image <FILE>...`. The CLI reads the file and sends a base64 data URL | Server `session.prompt` with `files: [{uri, name}]`. `opencode run -f, --file` also attaches a file. The process reads the file and inlines it | RPC `prompt` command with `images: [{"type":"image","data":<base64>,"mimeType":...}]`. `pi -p @file.png` also works but RPC rejects `@file` |
| Needs a read tool | No for base64 blocks. Yes, by inference, for the path-in-prompt workflow | No. `view_image` is a separate tool and is not on this path | No. The server or CLI reads the file | No. Bytes arrive in the request |
| Count limit | API: 100 per request on 200k-context models, 600 on others. More than 20 images lowers the per-image size cap to 3,000 px | None found in the CLI | None found for count. Oldest images are dropped from the request past 25 MiB total | None enforced. Pi's docs say catalog limits are not yet applied |
| Size limit | 10 MB base64 per image on the Claude API, 5 MB on Bedrock. 8000 by 8000 px | Resized to fit 2048 px. File cap 1 GiB | 20 MiB per attachment. Resized to 2000 by 2000 px and 5 MiB base64 | Auto-resize to 2000 by 2000 px and 4.5 MiB base64, on by default |
| Models | Current Claude models, including Haiku | Models whose catalog `input_modalities` include `image`. All in the bundled list do | Models whose capabilities list image input, from models.dev | Models whose `input` includes `image`, shown by `pi --list-models` |
| Text-only model | Not stated. Unverified | Image replaced by a placeholder, call continues | Replaced by an "ERROR: Cannot read ... Inform the user." text part, call continues | Replaced by "(image omitted: model does not support images)", call continues |
| T3 Code sends images | Yes in chat threads, as base64 blocks through the Agent SDK. Not in its `claude -p` text jobs | Yes in text jobs, as `--image` | Yes, as file parts or `files` | Yes, in RPC `prompt` as base64 |

## Claude Code

**Input format.** The CLI reference lists `--input-format` with values `text` and `stream-json`, and says it works only with `--print`. https://code.claude.com/docs/en/cli-reference.md It does not describe the stdin line. The shape comes from the Agent SDK. The SDK's streaming-input page lists "Image uploads" as a capability and shows a user message whose content mixes a `text` block and an `image` block with a `base64` source and a `media_type`. https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md The SDK's `SDKUserMessage` type carries `message: MessageParam` from Anthropic's SDK, so any block the Messages API accepts is legal. https://code.claude.com/docs/en/agent-sdk/typescript.md The changelog also mentions "queued prompts sent as content blocks over `--input-format stream-json`", which shows the CLI accepts content blocks on stdin. https://code.claude.com/docs/en/changelog

That the SDK drives the CLI over this stdin protocol is my inference from those pages. No page states it in one line.

**Tools.** A base64 block is part of the request, so no tool runs. The other documented route, in "Work with images", is "Provide an image path to Claude, for example 'Analyze this image: /path/to/your/image.png'". https://code.claude.com/docs/en/common-workflows.md The page does not say how Claude opens the file. The likely answer is the Read tool, which `--tools ""` removes. I did not verify it. Myna should use base64 blocks only.

**What T3 does.** In chat threads T3 reads each image, checks that its MIME type is one of gif, jpeg, png or webp, and pushes a base64 `image` block. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts#L2292-L2332 T3's one-shot `claude -p --tools ""` text jobs take no attachments. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/apps/server/src/textGeneration/ClaudeTextGeneration.ts So T3 is not evidence that images work with tools off. It is evidence that the base64 block format is accepted.

**Limits.** These are Claude API limits from the vision page, and the CLI sits on top of whichever backend the user signed in to. Per request: 100 images on models with a 200k context window, 600 on others. Per image: 8000 by 8000 px, 10 MB base64 on the Claude API, 5 MB on Bedrock. "If a single API request contains more than 20 images, a stricter per-image dimension limit applies", and the page's safe rule is to keep each side under 3,000 px or keep the request to 20 images or fewer. https://platform.claude.com/docs/en/build-with-claude/vision.md Images from earlier turns count, so a Chat conversation that resends screenshots crosses 20 sooner than Summary does. T3 caps total retained payload below Anthropic's request limit, which shows that request size is a real constraint with many images.

**Models.** The vision page lists Fable, Mythos, Opus, Sonnet and Haiku families, including `claude-haiku-4-5-20251001` and `claude-haiku-5-5`. https://platform.claude.com/docs/en/build-with-claude/vision.md

## Codex

**Flag.** `codex exec --help` on 0.164.0 shows `-i, --image <FILE>...` with the text "Optional image(s) to attach to the initial prompt". The source defines it with a comma delimiter, so `-i a.jpg,b.jpg` and repeated flags both work. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/exec/src/cli.rs#L190-L198

**No tool involved.** `exec` turns each path into a `UserInput::LocalImage`. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/exec/src/lib.rs#L944-L950 Core then calls `std::fs::read` on the path itself, resizes it to fit, and builds an `InputImage` whose URL is an inline `data:` URL. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/protocol/src/models.rs#L2188-L2210 This runs inside the Codex process before the request, not as a model tool call, so `-s read-only` and MCP off do not block it. The separate `view_image` tool, which a model calls to look at a file, is not on this path.

**Details worth knowing.**
- Images are resized so neither side exceeds 2048 px. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/utils/image/src/lib.rs#L26 The byte cap is 1 GiB, which is no real limit.
- Codex wraps each image in text tags that include the local file path. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/protocol/src/models.rs#L2005-L2025 Myna's temp path will appear in the prompt. Use neutral file names.
- An unreadable, invalid or unsupported image becomes a text placeholder, not an error. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/protocol/src/models.rs#L1900-L1960 A bad JPEG would let the call succeed with no image.
- When the model's `input_modalities` lack `image`, history normalization replaces images with an "unsupported media" fragment. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/core/src/context_manager/normalize.rs#L346-L366 Every model in the bundled `models.json` lists `text` and `image`. https://github.com/openai/codex/blob/67f0994b532b8740f14b5b738af7b7b2a915b1d6/codex-rs/models-manager/models.json
- I found no cap on image count in the CLI. The API behind it may have one. Not verified.

**What T3 does.** Its Codex text job passes `--image <path>` for each image attachment, then `-` so the prompt comes from stdin, alongside `-s read-only --ephemeral` and MCP off. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/apps/server/src/textGeneration/CodexTextGeneration.ts#L279-L300 This is working prior art for exactly Myna's setup.

## OpenCode

**Interfaces.** `opencode run --help` on v2.1.4 shows `--file, -f string  File to attach to the message`. Myna's ADR picks `opencode serve`, so the server call matters more. T3's v2 text job calls `session.prompt` with `text` and `files: [{uri: "file://<path>", name}]`. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/packages/provider-opencode/src/server/v2/textGeneration.ts#L134-L143 T3's older chat path passes `type: "file"` parts with `mime`, `filename` and a `file://` URL, and only for png, jpeg, gif, webp, plain text and PDF under 20 MiB. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/packages/provider-opencode/src/server/OpenCodeRuntime.ts#L319-L365 I did not find a documented way to put base64 in the older server API. The v2 materializer does accept `data:` URIs, so Myna can skip the temp file there.

**No tool involved.** In OpenCode's main branch, `materializeAttachment` reads the file or decodes the `data:` URI inside the session service, rejects anything over 20 MiB, and for png, jpeg, gif, webp and bmp runs the image normalizer. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/session/prompt.ts#L92-L162 The normalizer defaults to 2,000 by 2,000 px and 5 MiB of base64. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/image.ts#L60-L68 The CLI's own `prepareFile` for `opencode run --file` does the same read, with a base64 `data:` URI. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/cli/src/run/noninteractive.ts#L878-L883 Plain-text files are the exception, since they become inline text, which is irrelevant for images.

**Limits and models.**
- When the model's capabilities lack image input, the request builder replaces the image with `ERROR: Cannot read "<name>" (this model does not support image input). Inform the user.` The call continues. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/session/model-request.ts#L136-L151
- Once images in the request pass 25 MiB, the oldest are dropped down to 15 MiB. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/session/model-request.ts#L44-L45 Twenty small JPEGs are far under that. A long Chat could reach it.
- OpenCode takes its model list from models.dev, with `modalities.input` defaulting to text only when absent. https://github.com/anomalyco/opencode/blob/bf544cd419c5f17535c0d5af929f7ecd41188320/packages/core/src/models-dev/v1.ts#L135 Which models accept images depends on the provider the user configured, so Myna must read capabilities from the server and cannot assume them.

**Version gap.** The installed binary is 2.1.4 and the source I read is 2.2.5. The `files` shape is from the newer tree and T3's v2 adapter. I did not confirm that 2.1.4 accepts the same call. Not verified.

## Pi

**Interfaces.** The RPC `prompt` command takes an optional `images` array of `{"type":"image","data":"base64-encoded-data","mimeType":"image/png"}`, and `steer` and `follow_up` take the same field. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/rpc-commands.md#L15-L44 The CLI also accepts `@path` for "a text file or image in the first prompt", but "RPC mode rejects `@file` arguments". https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/cli.md#L30-L51 So with `--mode rpc` the only route is base64 in the command. That is also the path T3 uses. https://github.com/pingdotgg/t3code/blob/79f1fadfc6020b820d541ca4691d2feebb15dd1b/packages/provider-pi/src/server/adapter.ts#L2360-L2386

**No tool involved.** The bytes arrive in the request. The `read` tool can also load images, but only when the model calls it, and `--no-tools` removes it. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/cli.md#L122-L126

**Limits and models.**
- Pi resizes by default to 2000 by 2000 px, 4.5 MiB of base64, JPEG quality 80. The `images.autoResize` setting turns this off. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/models.md#L83-L102 It also has `images.blockImages`, default false, which would stop images reaching the model if a user turned it on. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/settings.md#L113-L114 Myna should not trust that a user's global settings leave it off.
- The same page says the catalog can describe `images.maxPerMessage` and `images.maxPerRequest`, "but Pi does not yet rewrite or reject history based on them". Nothing in Pi caps image count. The provider's own API still might.
- The model list reports `"input": ["text", "image"]` per model, and `pi --list-models` prints an images column. https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/coding-agent/docs/rpc-commands.md#L848 A non-vision model gets the placeholder "(image omitted: model does not support images)". https://github.com/earendil-works/pi/blob/44d9fb5f6e553c425def5dcd7a61e904dd6d7794/packages/ai/src/api/transform-messages.ts#L12

## Not verified

- No CLI was run on an image. I do not know that `claude -p --tools "" --input-format stream-json` accepts an image block end to end, that it works with `--output-format json` and a JSON schema, or what happens on a text-only model.
- How Claude Code opens an image path given in the prompt. I assumed the Read tool. The docs do not say.
- That the Agent SDK's streaming input is the same stdin protocol as `--input-format stream-json`. Likely, not stated.
- Whether Codex or its backend caps image count per turn.
- Whether OpenCode 2.1.4, the installed version, takes the `files` field that 2.2.5 source does.
- Whether a user's Codex, OpenCode or Pi sign-in lands on a model with vision. Each agent decides this from its own catalog and the user's provider.
- Token cost of 20 images per agent. Not measured. The Claude vision page documents a per-image token formula, which I did not apply.
- The ADR's tool-off flags for OpenCode over `serve` were not re-checked here. This note covers images only.

## What this means for the decision

- Image input is possible for all four agents with tools off, so ADR 0002 does not need to change for it.
- Send images inline, never as a path the model must open. Use stdin base64 blocks for Claude, `--image` for Codex, a `data:` URI or `file://` file entry for OpenCode, and base64 in the RPC `prompt` for Pi. Do not use the "give Claude an image path" route.
- Pre-flight a vision check per agent and model. Pi gives `input` per model, Codex gives `input_modalities`, OpenCode gives capabilities. Claude has no check, but its listed current models all take images. If the model lacks vision, say so in the UI and fall back to text only. Three of four agents otherwise swap in a placeholder and answer without the screenshots, with no error.
- Keep the screenshot count at 20 or fewer per Claude request and each image under 3,000 px. Downscaling to about 1,500 px on the long side keeps all four agents clear of their resize steps. Chat history that resends images can push Claude past 20, so Chat should resend text and drop images from older turns.
- JPEG at modest quality fits every size limit found. The smallest cap is Bedrock's 5 MB of base64 per image, and Pi's 4.5 MiB and OpenCode's 5 MiB are close behind. A 1,500 px JPEG is far under all of them.
- The keep/drop check on a pair of frames is a small request on any agent. Use a one-shot call with two images and a JSON schema. T3's Codex text job is the closest working example. Claude's tool-off text job in T3 does not carry images, so that path needs an actual test.
- Use neutral file names for the Codex and OpenCode paths. Codex writes the path into the prompt.
- Do not trust a user's global settings. Pi's `images.blockImages` and `images.autoResize` can change what the model sees. Detect or override them for Myna's launches if Pi exposes a flag for it. I did not find one.
- Before shipping Claude image input, run one real call with `--tools ""` and a base64 block, and check the result. Treat the Claude row as unconfirmed until then.
