# Per-response usage, cost and context window by Endpoint

Ticket: [`docs/wiki/local-ai/issues/04-per-response-usage.md`](../issues/04-per-response-usage.md). Researched 2026-10-31.

Scope is the OpenAI-compatible `/v1/chat/completions` surface. Ollama, oMLX and LM Studio claims come from source or the vendor docs repo, read at the commits and versions noted in each section.

## Summary table

| Endpoint | Usage, non-streaming | Usage, streaming | Cost in response | Context window from |
|---|---|---|---|---|
| OpenRouter | Always | Always, last chunk | Yes, `usage.cost` | `GET /api/v1/models`, `context_length` |
| OpenAI | Yes | Only with `stream_options.include_usage` | No | Not in `/v1/models` |
| Anthropic compat | Yes, basic fields only | Supported per docs | No | Native `GET /v1/models`, `max_input_tokens` |
| Ollama | Yes | Only with `include_usage` | No | Not in `/v1/models`; native `/api/show` |
| LM Studio | Yes | Only with `include_usage` (since 0.3.18) | No | Native REST only, `max_context_length` |
| oMLX | Yes | Only with `include_usage` | No | `/v1/models`, `max_model_len` |

Only OpenRouter returns a cost. Every other Endpoint returns token counts, so cost there needs a price per token from somewhere else.

## OpenRouter

Usage is always returned. The `usage: { include: true }` and `stream_options: { include_usage: true }` parameters are deprecated and "have no effect". Source: https://openrouter.ai/docs/use-cases/usage-accounting

Fields, identical for streaming and non-streaming (same source):

- `usage.prompt_tokens`, `usage.completion_tokens`, `usage.total_tokens`
- `usage.completion_tokens_details.reasoning_tokens`
- `usage.prompt_tokens_details.cached_tokens`, `.cache_write_tokens` (only for models with explicit cache pricing), `.audio_tokens`
- `usage.cost`, the total charged to the account
- `usage.cost_details.upstream_inference_cost`, what the upstream provider charged

For streaming, the final SSE message carries the usage. The docs example, trimmed:

```json
{
  "object": "chat.completion.chunk",
  "usage": {
    "prompt_tokens": 194,
    "completion_tokens": 2,
    "total_tokens": 196,
    "cost": 0.95,
    "completion_tokens_details": { "reasoning_tokens": 0 },
    "cost_details": { "upstream_inference_cost": 19 },
    "prompt_tokens_details": { "cached_tokens": 0, "cache_write_tokens": 100, "audio_tokens": 0 }
  }
}
```

Usage can also be fetched later from the `/generation` endpoint using the response `id`. `upstream_inference_cost` is only populated there for bring-your-own-key requests (same source).

Context window and prices: the model list object has `context_length` (integer or null), `top_provider.context_length`, `top_provider.max_completion_tokens`, and `pricing.prompt` and `pricing.completion` as strings in USD per token. Source: https://openrouter.ai/docs/api/api-reference/models/get-models

## OpenAI

Non-streaming `usage` (`CompletionUsage`): `prompt_tokens`, `completion_tokens`, `total_tokens`, optional `completion_tokens_details` (`accepted_prediction_tokens`, `audio_tokens`, `reasoning_tokens`, `rejected_prediction_tokens`, `text_tokens`) and optional `prompt_tokens_details` (`audio_tokens`, `cache_write_tokens`, `cached_tokens`, `image_tokens`, `text_tokens`). The response `model` field is "the model used for the chat completion". There is no cost field. Source: https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create

Streaming needs `stream_options: {"include_usage": true}`. Then `usage` is `null` on every chunk except the last, and that last chunk can have an empty `choices` array. A cancelled or cut stream may never deliver the usage chunk. Source: https://developers.openai.com/api/reference/resources/chat/subresources/completions/streaming-events

```json
{"id":"chatcmpl-...","object":"chat.completion.chunk","model":"...","choices":[],
 "usage":{"prompt_tokens":24,"completion_tokens":53,"total_tokens":77}}
```

(Shape assembled from the field lists above; the docs page names the fields but its example chunks were not captured here.)

Context window: the model object has only `id`, `created`, `object`, `owned_by`, `shutdown_date`. No context window and no pricing. Source: https://developers.openai.com/api/reference/resources/models/methods/list

## Anthropic OpenAI-compatible endpoint

Base URL `https://api.anthropic.com/v1/`. The compatibility table marks `stream_options` "Fully supported". Response fields `usage.prompt_tokens`, `usage.completion_tokens` and `usage.total_tokens` are "Fully supported". `usage.prompt_tokens_details` and `usage.completion_tokens_details` are "Always empty". Prompt caching is not supported on this layer, so cache token counts are not visible. `choices[]` always has length 1 and `model` is supported. Source: https://platform.claude.com/docs/en/cli-sdks-libraries/libraries/openai-sdk

The page does not describe the streaming usage chunk shape, and it documents no cost field. Anthropic's compat page says the layer is "primarily intended to test and compare model capabilities" and not a long-term production solution (same source).

Context window: the native `GET /v1/models` returns `max_input_tokens` ("Maximum input context window size in tokens", number or null) and `max_tokens` (maximum value for the `max_tokens` parameter), plus `id`, `display_name`, `capabilities`. It returns no pricing. This is Anthropic's native route (needs `anthropic-version` header), and the compat page does not document a models route. Source: https://platform.claude.com/docs/en/api/models/list

## Ollama

Source read: `openai/openai.go` and `middleware/openai.go` at commit 4d22e65 of https://github.com/ollama/ollama (the middleware file at `main` the same day).

Non-streaming: `ToChatCompletion` sets `Usage: ToUsage(r)`. https://github.com/ollama/ollama/blob/main/openai/openai.go

```go
type Usage struct {
    PromptTokens        int                  `json:"prompt_tokens"`
    PromptTokensDetails *PromptTokensDetails `json:"prompt_tokens_details,omitempty"` // cached_tokens only
    CompletionTokens    int                  `json:"completion_tokens"`
    TotalTokens         int                  `json:"total_tokens"`
}
```

`prompt_tokens` comes from `Metrics.PromptEvalCount` and `completion_tokens` from `Metrics.EvalCount`. `prompt_tokens_details.cached_tokens` appears only when `PromptEvalCachedCount` is non-nil.

Streaming: the middleware honours `stream_options.include_usage`. When it is true, after the finish chunk it writes one more chunk with `choices: []` and `usage` set, then `data: [DONE]`. Without it, no chunk carries usage. The same chunk also gets a `Timings` field. https://github.com/ollama/ollama/blob/main/middleware/openai.go

Ollama's docs list `stream_options.include_usage` as supported but document no `usage` response field. https://docs.ollama.com/api/openai-compatibility

Model id: the chunk and response `model` carries the requested model name (not verified in source here).

Cost: none.

Context window: `/v1/models` entries have only `id`, `object`, `created`, `owned_by` (same `openai.go`; the docs say `owned_by` is the Ollama username, default `library`). The native `POST /api/show` returns `model_info` with an architecture-prefixed key, for example `"llama.context_length": 8192` next to `"general.architecture": "llama"`. https://github.com/ollama/ollama/blob/main/docs/api.md

## LM Studio

LM Studio's server is not open source. This section uses the vendor docs repo (https://github.com/lmstudio-ai/docs, main) and the docs site.

Streaming: the API changelog for 0.3.18 (2025-07-10) says "Added support for the `stream_options` object on OpenAI-compatible endpoints. Setting `stream_options.include_usage` to `true` returns prompt and completion token usage during streaming." https://github.com/lmstudio-ai/docs/blob/main/1_developer/api-changelog.md

The chat-completions compat page lists supported payload parameters (`model`, `messages`, `temperature`, `top_p`, `top_k`, `max_tokens`, `stream`, `stop`, `presence_penalty`, `frequency_penalty`, `logit_bias`, `repeat_penalty`, `seed`) and does not mention `stream_options` or `usage`. https://lmstudio.ai/docs/developer/openai-compat/chat-completions

Non-streaming: the compat page documents no usage shape. The beta REST page (`/api/v0/chat/completions`) shows this response, which matches the OpenAI field names. https://lmstudio.ai/docs/developer/rest/endpoints

```json
"usage": { "prompt_tokens": 24, "completion_tokens": 53, "total_tokens": 77 },
"stats": { "tokens_per_second": 51.4, "time_to_first_token": 0.111, "generation_time": 0.954, "stop_reason": "eosFound" },
"model_info": { "arch": "granite", "quant": "Q4_K_M", "format": "gguf", "context_length": 4096 }
```

Cost: none.

Context window: the docs describe it only on LM Studio's native routes. `GET /api/v0/models` returns `max_context_length` per model, and the chat response above carries `model_info.context_length`. The newer `GET /api/v1/models` returns `max_context_length` (number or null) and `loaded_instances[].config.context_length`, the length the loaded instance was configured with. The docs example shows 4096 loaded against 262144 maximum, so the two differ. https://lmstudio.ai/docs/developer/rest/list. The `/v1/models` compat page documents no response fields. https://lmstudio.ai/docs/developer/openai-compat/models

## oMLX

Source read: https://github.com/jundot/omlx at `main` (commit 5c6cbd6 the day of reading), `omlx/api/openai_models.py` and `omlx/server.py`.

Non-streaming `ChatCompletionResponse.usage` is a `Usage` model: `prompt_tokens`, `completion_tokens`, `total_tokens` (from the base class), `prompt_tokens_details.cached_tokens` and `.audio_tokens`, `completion_tokens_details.reasoning_tokens`, plus oMLX extensions in seconds or tokens per second: `model_load_duration`, `time_to_first_token`, `time_to_first_visible_token`, `total_time`, `prompt_eval_duration`, `generation_duration`, `prompt_tokens_per_second`, `generation_tokens_per_second`. https://github.com/jundot/omlx/blob/main/omlx/api/openai_models.py

Streaming: `stream_chat_completion` honours `stream_options.include_usage` and, after the finish chunk, emits a chunk with `choices: []` and `usage` filled (prompt, completion, total, cached tokens, reasoning tokens, timings). Streaming text completions do the same. Without the option no usage chunk is sent. One path (the built-in markitdown pseudo-model) emits a usage chunk of zeros. https://github.com/jundot/omlx/blob/main/omlx/server.py

```json
{"id":"chatcmpl-...","object":"chat.completion.chunk","model":"...","choices":[],
 "usage":{"prompt_tokens":24,"completion_tokens":53,"total_tokens":77,
          "prompt_tokens_details":{"cached_tokens":0},
          "completion_tokens_details":{"reasoning_tokens":0}}}
```

Reasoning tokens in the streaming path are computed by re-encoding the accumulated reasoning text with the tokenizer (`len(engine.tokenizer.encode(accumulated_reasoning))`), so they are a local count (same `server.py`).

Cost: none. `openai_models.py` has no cost or price field.

Context window: `GET /v1/models` entries have `id`, `object`, `created`, `owned_by` (default `omlx`) and `max_model_len`, described in a source comment as a vLLM-compatible extension so clients can read the effective context window from the listing. The value comes from `get_max_context_window()`, which is the configured per-model limit (fallback default 32768, optionally capped by an operator policy), not the model's trained maximum. https://github.com/jundot/omlx/blob/main/omlx/server.py

## What this means for the decision

- Summing tokens per response works on all six Endpoints. Summing cost from the response works only on OpenRouter (`usage.cost`).
- For OpenAI, Anthropic, Ollama, LM Studio and oMLX, cost needs a per-token price from outside the response. OpenRouter's `/models` `pricing` is the only price source found in these APIs, and it prices OpenRouter models, not the others. Without a price list, those Endpoints can show tokens only.
- Streaming needs `stream_options: {"include_usage": true}` on the request for OpenAI, Ollama, LM Studio and oMLX. OpenRouter ignores it. Anthropic lists it as supported without describing the chunk.
- The usage chunk arrives last with an empty `choices` array, so the stream parser must read `usage` from chunks that carry no delta. A cancelled stream may never deliver it (OpenAI docs), so a cancelled response may have no usage.
- Use `prompt_tokens`, `completion_tokens` and `total_tokens` as the common fields. Treat every `*_details` field as optional, since Anthropic's are always empty and Ollama has only `cached_tokens`.
- Context window has no common source. OpenRouter (`context_length`) and oMLX (`max_model_len`) give it in `/v1/models`. Anthropic needs its native route (`max_input_tokens`), Ollama needs `/api/show`, LM Studio needs its native REST route, and OpenAI exposes none. Plan for a per-Endpoint adapter plus a manual override.
- For LM Studio and oMLX the number is the configured or loaded length, not the model maximum, so the figure can change when the user reloads a model.

## Not verified

- Exact streaming chunk examples for OpenAI, Anthropic compat and LM Studio, because their docs pages name fields without showing the chunk.
- Whether LM Studio's `/v1/chat/completions` non-streaming response matches the `/api/v0` example field for field. The compat docs do not show it.
- LM Studio's `/v1/models` response fields.
- Behaviour of current Ollama release binaries, as opposed to `main`.
