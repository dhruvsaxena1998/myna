# Decision APIs and small classifier models

Researched 2026-10-31. Prices and model lists change, so treat the numbers as a snapshot. The OpenRouter model list was pulled from the live models API on that date.

## What "Jev" and "OpenAI Decisions" are

Both exist, both are real products, and both are hosted APIs that return typed answers instead of free text.

**Jev** is TypeSafe's model. TypeSafe calls it the first "System One" model. You send a `state` (your data) and named, typed questions, and you get structured answers back with no text generation ([TypeSafe docs index](https://docs.typesafe.ai/llms.txt), [introduction](https://docs.typesafe.ai/introduction.md)). It is not a chat model and it does not use `/chat/completions`.

**OpenAI Decisions** is OpenAI's `POST /v1/decisions` endpoint. It evaluates text, images and JSON and returns typed answers ([OpenAI guide](https://developers.openai.com/api/docs/guides/decisions)). The guide says it is generally available after a public beta. The only supported model is `gpt-6-luna` ([API reference](https://developers.openai.com/api/reference/cli/resources/decisions/methods/create)).

Neither name is imprecise. One naming trap is the spec's "Jev-format" adapter, which means TypeSafe's native `/v1/systemone` format. TypeSafe also sells a "Jev Router" on OpenRouter, which is a different product (see below).

## Wire format

### Jev

- Endpoint is `POST https://api.typesafe.ai/v1/systemone` ([OpenAPI spec](https://api.typesafe.ai/openapi.json)).
- Auth is `Authorization: Bearer <API_KEY>`. `GET /v1/models` lists model names ([OpenAPI spec](https://api.typesafe.ai/openapi.json)).
- Request fields are `model`, `state` (string, object or array), `questions` (an object keyed by a name you choose) and an optional `assets` object for images ([OpenAPI spec](https://api.typesafe.ai/openapi.json)).
- Question types are `noul` (yes/no probability), `choice` (options in `criteria`, a name-to-description map), `score` (ordered levels) and `box` (image location) ([OpenAPI spec](https://api.typesafe.ai/openapi.json)).
- The response is `{model, answers, usage}`. `answers` is an object keyed by question name. A choice answer has `choice`, `confidence` and `probabilities` for every option. A noul answer has `noul` from 0 to 1 ([OpenAPI spec](https://api.typesafe.ai/openapi.json), [Choice page](https://docs.typesafe.ai/primitives/choice.md)).
- Images need the request header `TypeSafe-Danger-Zone-Images: true` and a vision-capable model ([OpenAPI spec](https://api.typesafe.ai/openapi.json)).
- Models are `jev-1.13.0` and `jev-1.14.0`. `jev-latest` and `jev-preview` are aliases that currently point to 1.14.0 ([models page](https://docs.typesafe.ai/models)). TypeSafe's own docs do not say which versions read images. Bifrost's gateway docs say 1.13 and 1.14 both do ([Bifrost](https://docs.getbifrost.ai/providers/supported-providers/typesafe.md)). That is a third-party claim.

### OpenAI Decisions

- Endpoint is `POST /v1/decisions`, with a bearer token from `OPENAI_API_KEY` in the examples ([guide](https://developers.openai.com/api/docs/guides/decisions)).
- Request fields are `model` (`gpt-6-luna` only), `input` (a string, or an ordered array of messages, tool calls and tool outputs) and the questions, each with a unique `name` ([guide](https://developers.openai.com/api/docs/guides/decisions), [API reference](https://developers.openai.com/api/reference/cli/resources/decisions/methods/create)). The reference page names the field `question`, while the guide says `questions`. Check the real field name against the live API before coding.
- Question types are `predicate` (probability), `choice` (pick one value, with `probabilities` and `confidence`) and `score` (2 to 10 ordered levels) ([guide](https://developers.openai.com/api/docs/guides/decisions)).
- The response has `answers` as an ordered array, with a `name` on each item, plus `model` and `usage`. One question can come back as a `refusal` while the rest are answered ([API reference](https://developers.openai.com/api/reference/cli/resources/decisions/methods/create)).
- Images go in as inline base64 data URLs or public HTTP(S) URLs. `file_id`, files and audio are not supported ([guide](https://developers.openai.com/api/docs/guides/decisions)).

The two formats differ: Jev returns answers as an object keyed by question name, OpenAI returns an array in question order, and the choice criteria differ (a map in Jev, a list of values in OpenAI). One adapter per provider is needed.

## Pricing and limits

| | Jev | OpenAI Decisions |
|---|---|---|
| Input price | $0.042 per 1M tokens ([models page](https://docs.typesafe.ai/models)) | $0.10 per 1M uncached tokens ([guide](https://developers.openai.com/api/docs/guides/decisions)) |
| Output | Free ([models page](https://docs.typesafe.ai/models)) | Not charged ([guide](https://developers.openai.com/api/docs/guides/decisions)) |
| Questions per request | No separate limit, bounded by context ([models page](https://docs.typesafe.ai/models)) | 1 to 400 ([guide](https://developers.openai.com/api/docs/guides/decisions)) |
| Options per choice question | 255 maximum ([OpenAPI spec](https://api.typesafe.ai/openapi.json)) | Not stated by OpenAI. Pipecat's client enforces 255 on its own ([Pipecat](https://docs.pipecat.ai/api-reference/server/classifiers/openai-decisions.md)) |
| Context | 64k per request and 32k per question by default. A long-context header raises both to 262k, slower and less accurate ([models page](https://docs.typesafe.ai/models)) | Not stated on the pages read |
| Rate limits | Per organization, in tokens and requests per second, set in the developer console ([models page](https://docs.typesafe.ai/models)) | Not stated on the pages read |
| Input types | Text, plus images with the header | Text, JSON and images |

OpenAI also discounts cache reads and charges cache writes. Prompt caching needs a shared prefix of at least 1,024 tokens ([guide](https://developers.openai.com/api/docs/guides/decisions)). A repeated folder list at the front of every request could qualify, though the guide describes caching the shared `input`, so check whether question text counts.

## Latency

Neither vendor publishes a latency number in the pages I read.

- OpenAI says Decisions is "about 10x faster than the Responses API" ([guide](https://developers.openai.com/api/docs/guides/decisions)). That is a vendor claim with no baseline stated.
- TypeSafe says extra questions "barely change" response time because questions run in parallel, and that long context is slower ([TypeSafe introduction](https://docs.typesafe.ai/introduction.md), [models page](https://docs.typesafe.ai/models)). Its parallel-questions cookbook reports batching 13 questions was 10.0x faster than separate calls ([cookbook index](https://docs.typesafe.ai/llms.txt)). That compares batching with not batching. It is not an absolute latency.
- Pipecat's OpenAI Decisions client defaults to a 10-second timeout and retries 429 and 503 up to 3 times ([Pipecat](https://docs.pipecat.ai/api-reference/server/classifiers/openai-decisions.md)). Those are client defaults, not measured latency.

We would need to measure latency ourselves.

## Folder picking among 10 to 20 options

- Both APIs accept far more than 20 options. TypeSafe's own docs say a Choice question works reliably up to roughly 240 options ([classification cookbook](https://docs.typesafe.ai/cookbooks/classification_using_confidence.md)).
- TypeSafe advises sending the full option list instead of a shortlist, and adding an "other" option or a companion yes/no question for inputs that fit nothing ([Choice page](https://docs.typesafe.ai/primitives/choice.md)).
- TypeSafe's only published accuracy figure for a large choice is a 75-option SEC filing test. Jev 1.12 named the right group for 65% of 60 filings overall. It was right 90% of the time on the 30 filings where confidence was at least 0.9, and 40% on the other 30 ([cookbook](https://docs.typesafe.ai/cookbooks/classification_using_confidence.md)). The authors call the sample small, and it measures 75 options, not 10 to 20.
- OpenAI publishes no accuracy figures for choice questions on the pages I read.
- Both return per-option probabilities and a confidence value, so the app can fall back to "ask the user" when confidence is low.

## OpenRouter

OpenRouter's chat completions endpoint is `POST https://openrouter.ai/api/v1/chat/completions` with a bearer key ([OpenRouter API overview](https://openrouter.ai/docs/api-reference/overview)).

- **No typed-decision endpoint.** OpenRouter's models list has no Decisions endpoint and no raw Jev model ([models API](https://openrouter.ai/api/v1/models)). `typesafe/jev-router` is listed. Its description says it picks a model and reasoning effort per request, it takes chat-completions input, and its price is reported as `-1` (variable) with an empty endpoints list at the time of the check ([models API](https://openrouter.ai/api/v1/models), [endpoints](https://openrouter.ai/api/v1/models/typesafe/jev-router/endpoints)). It is a router over chat models, not the System One API.
- **`openai/gpt-6-luna` is on OpenRouter** at $0.10 per 1M input and $0.50 per 1M output, with `response_format` and `structured_outputs` ([models API](https://openrouter.ai/api/v1/models)). Through chat completions the output is billed, unlike on the native Decisions endpoint.
- **Structured output.** `response_format: {type: "json_schema", json_schema: {name, strict, schema}}` is the way to force a pick-one answer. Support varies per model and per provider endpoint. Setting `provider.require_parameters: true` restricts routing to endpoints that support every parameter in the request ([structured outputs](https://openrouter.ai/docs/guides/features/structured-outputs), [provider selection](https://openrouter.ai/docs/guides/routing/provider-selection)).
- **Latency control.** `provider.sort` accepts `price`, `throughput` or `latency`. `preferred_max_latency` moves slow providers to the back instead of excluding them ([provider selection](https://openrouter.ai/docs/guides/routing/provider-selection)).
- **Logprobs.** Models list `logprobs` and `top_logprobs` in `supported_parameters` ([models API](https://openrouter.ai/api/v1/models)). OpenRouter's docs pages I read do not describe the response format, so confirm with a live call. Logprobs on a single answer token would give a confidence signal like the decision APIs return.

### Candidate cheap models

Prices are per 1M tokens, input and output, from the models API on 2026-10-31. "Schema" means `response_format` and `structured_outputs` are listed. "Logprobs" means `logprobs` is listed. Nothing here has been tested for classification accuracy, and I found no primary-source benchmark for these models on this task. The list is a starting point for our own test.

| Model id | Price | Context | Schema | Logprobs | Images |
|---|---|---|---|---|---|
| `openai/gpt-oss-20b` | 0.018 / 0.09 | 131k | yes | yes | no |
| `mistralai/mistral-nemo` | 0.029 / 0.03 | 131k | yes | yes | no |
| `meta-llama/llama-3.1-8b-instruct` | 0.05 / 0.08 | 131k | yes | yes | no |
| `google/gemma-3-4b-it` | 0.05 / 0.10 | 131k | yes | yes | yes |
| `google/gemma-3-12b-it` | 0.05 / 0.15 | 131k | yes | no | yes |
| `openai/gpt-5-nano` | 0.05 / 0.40 | 400k | yes | no | yes |
| `mistralai/ministral-3b-2512` | 0.10 / 0.10 | 131k | yes | no | yes |
| `openai/gpt-4.1-nano` | 0.10 / 0.40 | 1.05M | yes | no | yes |
| `google/gemini-2.5-flash-lite` | 0.10 / 0.40 | 1.05M | yes | no | yes |
| `google/gemma-4-26b-a4b-it` | 0.0675 / 0.225 | 262k | yes | yes | yes |
| `qwen/qwen3-14b` | 0.12 / 0.24 | 41k | yes | yes | no |
| `openai/gpt-4o-mini` | 0.15 / 0.60 | 128k | yes | yes | yes |
| `openai/gpt-6-luna` | 0.10 / 0.50 | 1.05M | yes | no | yes |

The reasoning models in this list (`gpt-5-nano`, `gpt-oss-20b`, `qwen3-14b`) list a `reasoning` parameter. Reasoning tokens would add output cost and latency on a task that needs one token, so they should be tested with reasoning off or at minimal effort. I did not verify that each can turn reasoning off.

## What this means for the decision

- Jev and OpenAI Decisions are both real, hosted, and cheap: $0.042 and $0.10 per 1M input tokens, output free. For a screenshot or segment classification the cost is on the order of the input only.
- Neither is reachable through plain chat completions or OpenRouter. Each needs its own adapter and API key. The wire formats differ (object keyed by name versus ordered array), so a shared "decision provider" interface has to hide that.
- Both handle 10 to 20 folders comfortably on stated limits, and both return per-option probabilities and confidence. Neither vendor publishes accuracy or latency for this size of choice, so we must measure on real Myna data.
- Image classification (keep this screenshot?) works on both, with OpenAI taking base64 or URLs and Jev needing an extra header and a vision-capable version.
- OpenAI's per-request option limit for `choice` is undocumented in the pages read. Jev's limit of 255 is documented.
- The "Jev Router" on OpenRouter is not Jev's typed API. Do not treat it as a way to reach Jev through OpenRouter.
- For the OpenRouter path, the plain chat-completions route needs a JSON-schema or constrained answer. The table above lists models that advertise that support. Pin `require_parameters: true` so a request does not route to a provider that ignores the schema.
- Laya was only a local Jev-compatible server in the old spec. With it dropped, Jev-format support only matters for the hosted Jev API.
