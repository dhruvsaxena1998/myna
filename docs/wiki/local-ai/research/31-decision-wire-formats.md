# Decision endpoints: OpenRouter, Jev and OpenAI Decisions

Researched 2026-11-01. Builds on [03-decision-apis.md](03-decision-apis.md). Model lists and prices change, so treat numbers as a snapshot. The OpenRouter model list came from public, keyless calls to its models API on that date. I made no authenticated or paid calls, so nothing below was tested against a live decision request.

## Short answer

- OpenRouter's `POST /api/alpha/decisions` uses the Jev (TypeSafe) wire format, not OpenAI's. Its schema has `state`, a `questions` object keyed by name, and an `answers` object keyed by name ([OpenRouter API reference](https://openrouter.ai/docs/api/api-reference/alphadecisions/submit-a-decisions-request.md)).
- OpenRouter serves non-Jev models behind that same shape. `openai/gpt-6-luna-decisions` is described as GPT-6 Luna "served through OpenAI's Decisions API", yet the request you send is the Jev shape ([model endpoints](https://openrouter.ai/api/v1/models/openai/gpt-6-luna-decisions/endpoints), [Multimodal Decisions guide](https://openrouter.ai/docs/guides/community/multimodal-decisions.md)). OpenRouter does the translation.
- So Myna needs two wire formats, not three: the Jev shape (direct Jev and OpenRouter) and the OpenAI shape.

## Comparison

| | Jev direct | OpenRouter `/api/alpha/decisions` | OpenAI `/v1/decisions` |
|---|---|---|---|
| URL | `POST https://api.typesafe.ai/v1/systemone` | `POST https://openrouter.ai/api/alpha/decisions`. A TypeSafe-compatible alias `POST https://openrouter.ai/api/v1/systemone` also exists | `POST https://api.openai.com/v1/decisions` |
| Auth | `Authorization: Bearer <key>` | `Authorization: Bearer <OpenRouter key>` | `Authorization: Bearer <key>` |
| Model field | `model`, e.g. `jev-latest` | `model`, namespaced, e.g. `typesafe/jev-1.14`. The `/v1/systemone` alias also takes bare Jev ids | `model`, only `gpt-6-luna` |
| Content | `state`: string, object or array | `state`: string, object or array. Images as `image_url` parts inside `state`, or an `assets` map | `input`: string or ordered array of messages. JSON as `input_json` parts |
| Questions | `questions` object keyed by a name you pick. Types `noul`, `choice`, `score`, `box` | Same object and types as Jev. `box` only works on Jev 1.14 | `questions` array, each with a `name`. Types `predicate`, `choice`, `score` |
| Choice options | `criteria`: map of option name to description, 1 to 255 entries | `criteria`: same map | `choices`: array of `{value, description}` |
| Yes/no | `noul`, answer `noul` 0 to 1 | `noul`, same | `predicate`, answer `probability` 0 to 1 |
| Images | `assets` map with `data_base64` plus `format`, header `TypeSafe-Danger-Zone-Images: true` | `image_url` data URL parts in `state` (png, jpeg, webp), or the TypeSafe-style `assets` map. No remote URLs. Header not needed | `input_image` parts with a base64 data URL or public http(s) URL |
| Response | `{model, answers, usage}`. `answers` is an object keyed by question name | Same, plus `id`, `provider`, `usage.cost` | `{answers: [...]}` array. Each item has `name` and `type`. A question can come back as `refusal` |
| Choice answer | `{type, choice, confidence, probabilities: {option: p}}` | Same | `{type, choice, confidence, probabilities: [{value, probability}]}` |
| Usage | `input_tokens`, `output_tokens` | `input_tokens`, `output_tokens`, `cost` | `usage.input_tokens` plus cached and cache-write token details |
| Price | $0.042 per 1M input, output free | Passed through per model. Jev 1.14 $0.042 per 1M. `gpt-6-luna-decisions` $0.10 per 1M input, completion 0 | $0.10 per 1M uncached input. Cache reads and writes priced separately |
| Questions per request | Bounded by context | Not documented on the pages read | 1 to 400 |
| Stability | Versioned model ids (`jev-1.13`, `jev-1.14`) plus aliases | "alpha" in the path. See below | Generally available after beta |

Sources for the Jev column: [TypeSafe OpenAPI](https://api.typesafe.ai/openapi.json). Sources for the OpenAI column: [OpenAI Decisions guide](https://developers.openai.com/api/docs/guides/decisions). The guide uses `questions` and `choices`. Note that [03-decision-apis.md](03-decision-apis.md) flagged a `question` versus `questions` mismatch with the reference page. The guide settles it as `questions`, but check against a live call before coding.

## What OpenRouter adds and drops

- It accepts either image style. Inline `image_url` parts are the Chat Completions style. The TypeSafe `assets` map also works, so a request written for `api.typesafe.ai` runs on OpenRouter as-is, except the multipart `part` field is rejected ([DecisionsImageAsset schema](https://openrouter.ai/docs/api/api-reference/alphadecisions/submit-a-decisions-request.md)).
- Non-Jev models read images only as top-level `state` items. An image nested deeper or placed in `instructions` or `criteria` returns a 400. Only Jev reads images in those positions ([Multimodal Decisions guide](https://openrouter.ai/docs/guides/community/multimodal-decisions.md)).
- Image count caps differ by model. For example at most 4 for Clef models, 16 for Mercury Decide and the Baseten models, 128 for GPT-6 Luna Decisions (same guide).
- Choice `criteria` may have `null` values for non-Jev use (the guide's own example does this), so descriptions are optional.
- Extras: `provider` routing preferences, `session_id`, `user`, `trace`. Errors use OpenRouter's normal JSON error body, with 402 for insufficient credits and 429 for rate limits ([API reference](https://openrouter.ai/docs/api/api-reference/alphadecisions/submit-a-decisions-request.md)).
- Per-model limits and prices vary. Context lengths in the list run from 8,192 (`jaredpalmer/kev-4b`) to 1,050,000 (`openai/gpt-6-luna-decisions`). Some models are text only. Prices run from $0.01 to $0.24 per 1M input, with a free tier (`respan/span-01-lite:free`).

## How "alpha" is OpenRouter's route

- The path says alpha, and the SDK namespace is `alpha.decisions` ([TypeScript SDK page](https://openrouter.ai/docs/client-sdks/typescript/sdks/decisions/README.md)). Neither the SDK page nor the guides say what alpha means or promise anything.
- OpenRouter's versioning page says the API has one stable version, `v1`, and that "All endpoints documented in the API Reference are part of `v1`". It lists breaking changes and says they appear in the changelog with migration notes ([API Versioning](https://openrouter.ai/docs/api_reference/versioning.md)). That page makes no exception for alpha paths, and it does not mention alpha at all. The `/api/alpha/` path sits outside `/api/v1`, so I would not assume the promise covers it.
- The route first appeared in the changelog on 2026-09-17 ([changelog](https://openrouter.ai/docs/changelog.md)). It has since had schema changes. One entry on 2026-09-20 removed an `alpha.decisions` tag from a different route, `/systemone`, marked "No action needed". Other entries changed question and answer union types. I found no entry for the route marked as breaking.
- OpenRouter's own docs treat it as the main way to call Jev. The Jev hub page and tutorial lead with it, and a TypeSafe-compatible `/api/v1/systemone` alias (on the stable `v1` path) was added on 2026-09-20 ([Jev hub](https://openrouter.ai/docs/guides/community/jev.md), [TypeSafe SDK guide](https://openrouter.ai/docs/guides/community/typesafe-sdk.md)).
- Practical read: the Jev-shaped request is stable in practice and is mirrored on a `v1` path for Jev ids. Using `/api/v1/systemone` instead of `/api/alpha/decisions` avoids the alpha path, but the guide only promises it for TypeSafe-style model ids. I did not test whether it accepts `openai/gpt-6-luna-decisions` or other vendors' ids. The TypeSafe guide says it "accepts TypeSafe's bare System One model IDs" and passes through ids with an author prefix.

## Listing models

- **Direct Jev.** `GET https://api.typesafe.ai/v1/models` with a bearer key returns `{models: [{name, description, release_date}]}`. The schema describes it as "available to the authenticated account", and a keyless call returns 403, so a key is needed ([TypeSafe OpenAPI](https://api.typesafe.ai/openapi.json)). Aliases like `jev-latest` are in the list. Capabilities such as vision are not in the metadata.
- **Direct OpenAI Decisions.** The Decisions guide says only `gpt-6-luna` is supported and never mentions a models endpoint ([guide](https://developers.openai.com/api/docs/guides/decisions)). The `gpt-6-luna` model page does not list `/v1/decisions` among its endpoints and does not say whether `GET /v1/models` marks it as decisions-capable ([model page](https://developers.openai.com/api/docs/models/gpt-6-luna)). I could not test the live list without a key. Use a fixed id.
- **OpenRouter.** `GET https://openrouter.ai/api/v1/models?output_modalities=decisions` works without a key and returned 33 models on 2026-11-01. Each has `architecture.input_modalities`, `pricing.prompt`, `context_length` and `endpoints: ["/api/alpha/decisions"]`. Without the parameter, decision models are left out of the default list ([Models docs](https://openrouter.ai/docs/guides/overview/models.md)). Add `&input_modalities=image` to keep only models that read images. Two listed models also have `/api/alpha/extractions` (`inception/mercury-decide`). The list includes `~` alias ids that track the latest release.

## One adapter or per-format

- Two adapters behind one Decision provider interface. One for the Jev shape, one for the OpenAI shape.
- The Jev-shape adapter takes a base URL, a bearer key, the path and a model id. It serves direct Jev (`api.typesafe.ai/v1/systemone`) and OpenRouter (`/api/alpha/decisions` or `/api/v1/systemone`). The differences are small: the image-format header on direct Jev, `assets` versus `image_url` parts, and model id namespacing.
- OpenRouter is the only way to reach the other 30-odd decision models (Liquid, Perplexity, Cloudflare, Baseten, and others), all in the Jev shape. Its `openai/gpt-6-luna-decisions` also lets a user reach GPT-6 Luna Decisions with one OpenRouter key and no OpenAI shape.
- The OpenAI-shape adapter is only needed for a user who has an OpenAI key and wants the direct endpoint. It is optional for a first release.
- The two shapes are cheap to map into Myna's own types: choice becomes one option plus probabilities, yes/no becomes one number. The mapping differences are a name-keyed object versus a name-tagged array, a criteria map versus a choices array, and `noul` versus `predicate`.

## Not checked

- No live requests, so error shapes, latency and field names such as the OpenAI `refusal` payload are from docs only.
- OpenRouter's rate limits for the Decisions route and its per-request question cap are not stated on the pages I read.
- I did not test whether `/api/v1/systemone` accepts non-Jev model ids.
- Whether OpenAI's live `GET /v1/models` includes `gpt-6-luna` needs a key.
