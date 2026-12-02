# Live pricing source for the curated list

Ticket: [`docs/wiki/local-ai/issues/22-live-pricing-source.md`](../issues/22-live-pricing-source.md). Researched 2026-10-31. The entry shape is in `issues/20-curated-list-shape.md`. What Endpoints return per response is in `research/04-per-response-usage.md` and is not repeated here.

I fetched the three candidate files live on 2026-10-31 at about 12:43 UTC and counted entries with a script. Coverage numbers below are from those copies.

## Summary

- No vendor offers an unauthenticated price list. `GET /v1/models` on OpenAI, Anthropic, Groq and Together all return 401 without a key (checked with curl), and Anthropic's, OpenAI's and Groq's responses carry no prices anyway. Vendor pricing pages are HTML.
- Three aggregators cover the job, each with gaps. Only LiteLLM covers STT prices for Groq and OpenAI, and Jev is in LiteLLM and models.dev but not in OpenRouter's default list. Nothing prices Together STT.
- models.dev is the closest fit. It is MIT, 6 MB (620 KB gzipped), updated every few minutes, and its README publishes a typed Decision view. It lacks STT prices and Together STT.
- LiteLLM is the only source with per-second STT prices for Groq and OpenAI. It is 3.2 MB (167 KB gzipped) and carries an MIT licence for the file.
- OpenRouter's terms forbid scraping the site. The `/models` API is documented and public, but it only prices OpenRouter's own routes, and the STT units are inconsistent.

## The three candidate files

### OpenRouter `GET https://openrouter.ai/api/v1/models`

- Fetched without a key, HTTP 200. The default response is 456 models, 810 KB uncompressed, 81 KB gzipped. Headers: `cache-control: public, max-age=120`, `access-control-allow-origin: *`. Source: response headers from curl.
- Per-model fields: `id`, `context_length`, `pricing.prompt`, `pricing.completion` (USD per token, as strings), `top_provider.max_completion_tokens`, `architecture.input_modalities`. Cache prices appear as `input_cache_read` and `input_cache_write` inside `pricing`. Source: the live response.
- The OpenAPI document in OpenRouter's docs is MIT licensed (`license: MIT` in https://openrouter.ai/docs/api-reference/models/get-models.md). That licence covers the API description, not the price data. I found no data licence.
- Rate limits. The documented limits are for credits and free `:free` models (20 requests per minute, 50 or 1000 per day), plus Cloudflare DDoS protection for requests that "dramatically exceed reasonable usage". There is no stated limit for `/models`. Source: https://openrouter.ai/docs/api-reference/limits.md.
- Terms. The acceptable-use list in https://openrouter.ai/terms bars using "crawlers, browser plugins, add-ons or any other automated technology to scrape or copy any information on the Site or the Services". A documented public endpoint is arguably not scraping, but the text does not exempt it, so I could not confirm that fetching on every launch from every install is permitted. This needs an answer from OpenRouter or a lawyer, not from me.
- Prices are for OpenRouter's route. They match first-party prices for the models I compared (`anthropic/claude-sonnet-5.5` is $2 and $10 per million tokens in OpenRouter, models.dev and LiteLLM), but OpenRouter can differ from the vendor, and it has no Groq or Together entries.
- 7 routers return `"-1"` as the price (for example `typesafe/jev-router`). 6 models have no `max_completion_tokens`. A parser must handle both.
- ID mapping. OpenRouter ids are `vendor/model` with dots in versions (`anthropic/claude-sonnet-5.5`), while Anthropic's native id is `claude-sonnet-5-5`. OpenAI ids match after stripping the `openai/` prefix (`openai/gpt-5.3-codex` is `gpt-5.3-codex`). `:batch` variants appear as separate entries. Source: the live response and models.dev's Anthropic list.

Hidden model types. The default list omits non-text models. `?output_modalities=all` returns 691 models and adds `decisions`, `transcription`, `speech`, `embeddings`, `rerank`, `image` and `video` outputs (live response). Decision models are there with per-token prices:

- `typesafe/jev-1.14`, `~typesafe/jev-latest`: input $0.000000042 per token ($0.042 per million), context 262144.
- `openai/gpt-6-luna-decisions`: input $0.0000001 per token ($0.10 per million), context 1,050,000.

STT in OpenRouter. 30 transcription models appear with `output_modalities: ["transcription"]`. The price field has no unit. `openai/whisper-1` shows `0.0001`, which matches OpenAI's $0.006 per minute only if it is per second. `openai/gpt-4o-transcribe` shows `0.0000025` and `0.00001`, which is per token. `microsoft/mai-transcribe-2` shows `0.1`, with no way to tell the unit from the response. The response carries no unit field, so an app cannot read these safely. None of them is Groq's or Together's own route (`openai/whisper-large-v3` is listed at `0.0000075`, not Groq's price).

### models.dev `https://models.dev/api.json`

- HTTP 200, 5,962,873 bytes uncompressed, 623,581 bytes gzipped (gzip measured locally, and the server returned `content-encoding: gzip` when asked). Fetch time was 0.25 s. Headers: `cache-control: public, max-age=0, must-revalidate`, an `etag`, `access-control-allow-origin: *`. The ETag allows a conditional request, so an unchanged file costs a 304.
- Shape. Top level is provider id, then `models`, keyed by native model id. Each model has `cost` in USD per million tokens (`input`, `output`, `cache_read`, `cache_write`, plus `tiers` for long-context pricing), `limit` (`context`, `output`, sometimes `input`), `modalities.input`, and `last_updated`. 235 providers. Source: the live file.
- Licence. The repository `anomalyco/models.dev` (formerly `sst/models.dev`) is MIT per the GitHub API. Data is community contributed and stored as TOML. Source: `gh api repos/anomalyco/models.dev` and its README.
- Freshness. 100 or more commits in the last week, the newest at 12:23 UTC on 2026-10-31, mostly automated `chore(sync)` commits per provider catalog. Source: GitHub commits API.
- Format stability. `AGENTS.md` states "Never break v1. The published v1 API (`api.json` and its views) must stay backward compatible", and a CI check (`bun run v1:check`) exits 1 on any v1 change. Models that v1 should not publish, including transcription and speech, are marked `v2_only` and left out. That is the reason STT is absent. Source: `AGENTS.md` in the repo.
- Rate limits and terms. I found no documented limit or terms page for the hosted file. It sits behind Cloudflare. The README shows `curl https://models.dev/api.json` as the supported use. OpenCode uses this data internally (README).
- Typed Decision view. `GET https://models.dev/api.json?type=decision` returns 43 KB. It includes `openai/gpt-6-luna-decisions` (input 0.1, output 0), `typesafe/jev-1.14` and `typesafe/jev-1.13` under the `openrouter` provider, and `typesafe-ai/jev-1.14.0` under the `vercel` provider. Source: the README and the live response.
- ID mapping. Keys are the provider's native id. For `openai`, `anthropic` and `groq`, the key is the id the vendor's API takes (`claude-sonnet-5-5`, `gpt-5.3-codex`, `whisper-large-v3`). For OpenRouter it is OpenRouter's id. Each model also has a `canonical_model_id` field for cross-provider matching.

### LiteLLM `model_prices_and_context_window.json`

- URL https://raw.githubusercontent.com/BerriAI/litellm/main/model_prices_and_context_window.json. HTTP 200, 3,173,406 bytes, 166,913 bytes gzipped, 4,551 entries. Header `cache-control: max-age=300`.
- Shape. Flat object, key is a model id, sometimes prefixed with the LiteLLM provider (`groq/whisper-large-v3`, `typesafe/jev-latest`). Fields include `input_cost_per_token`, `output_cost_per_token` (USD per token), `input_cost_per_second` for audio, `max_input_tokens`, `max_output_tokens`, `mode`, `litellm_provider`, and `source`. 3,170 of 4,551 entries have a `source` URL. Source: the live file.
- Licence. The repo's `LICENSE` says content outside `enterprise/` is MIT, and the file is at the repo root. GitHub reports `NOASSERTION` only because the licence file has two parts. Source: raw `LICENSE` and the GitHub API.
- Freshness. The newest commit touching this file was 2026-10-31 07:38 UTC, and 100 or more commits touched it since 2026-10-01 (GitHub API, capped at the page size of 100). Entries have no per-entry date, so one entry's age cannot be read from the file.
- Format stability. The file contains a `sample_spec` object that describes the fields, but I found no stated compatibility promise. Fields are added often (for example `_batches`, `_priority` and `_above_1hr` suffixes appear on current entries). Adding a field does not break a reader that ignores unknown keys. Renaming one would.
- Rate limits and terms. raw.githubusercontent.com has no documented per-client limit that I found. The file is the one LiteLLM itself loads at runtime, so GitHub raw hosting is its expected use.
- ID mapping. First-party entries are bare native ids (`gpt-5.3-codex`, `claude-sonnet-5-5`). Cloud variants repeat the same model under `azure/`, `bedrock/`, `vertex_ai/` and others with different prices, so lookup must filter on `litellm_provider`.

## Coverage by vendor

Cells say what the source returns for that vendor. "Native id" means the key matches the id the vendor's API takes.

| Vendor | OpenRouter `/models` | models.dev | LiteLLM |
|---|---|---|---|
| OpenAI chat | Yes, 98 `openai/` entries, id needs prefix stripped | Yes, 51 models, native id | Yes, native id |
| Anthropic chat | Yes, 30 entries, dotted ids need mapping | Yes, 17 models, native id | Yes, 22 entries, native id |
| Groq chat | No Groq entries | Yes, 14 models, native id | Yes, but only 11 entries and no `llama-3.3-70b-versatile` |
| Together chat | No Together entries | Yes, 32 models, native id | Partial, 94 entries with provider `together_ai`, none for STT |
| Groq STT | No | Models listed, `cost` is `None` | Yes, per second: `whisper-large-v3` 0.00003083, `whisper-large-v3-turbo` 0.00001111 |
| Together STT | No | No | No |
| OpenAI STT | Yes with `output_modalities=all`, unit unclear | Omitted from v1 | Yes: `whisper-1` 0.0001 per second, `gpt-4o-transcribe`, `gpt-4o-mini-transcribe`, `gpt-transcribe` |
| TypeSafe Jev | Only with `output_modalities=all`, plus a router at price `-1` | Not under a TypeSafe provider. Under `?type=decision` from OpenRouter, Vercel, NEAR, OpenCode and others | Yes, `typesafe/jev-1.13.0`, `1.14.0`, `latest`, `preview`, `mode: evaluation`, 0.000000042 per input token |
| OpenAI Decisions | Only with `output_modalities=all`, `openai/gpt-6-luna-decisions` | Only under `?type=decision`, same id | No entry for `gpt-6-luna-decisions` (checked by id and by search for "decision") |
| Claude Code models | Anthropic rows above | Anthropic rows above | Anthropic rows above |
| Codex models | OpenAI rows, includes `gpt-5.3-codex` | OpenAI rows, includes `gpt-5.3-codex` | OpenAI rows, includes `gpt-5.3-codex` |
| OpenCode models | Only models OpenRouter serves | `opencode` and `opencode-go` providers list OpenCode's own catalog with prices | `opencode_go/` entries only, no `opencode/` |
| Pi models | See note below | See note below | See note below |

Pi. I did not find a Pi-specific price list. Pi's `pi-mono` repository builds its catalog with `packages/ai/scripts/hydrate-model-catalog.ts`, and I did not read what that script pulls from. Whatever models a Pi entry names, its price has to come from the underlying provider's row in one of the sources above.

Context window and output limit. OpenRouter gives `context_length` and `max_completion_tokens`. models.dev gives `limit.context` and `limit.output`. LiteLLM gives `max_input_tokens` and `max_output_tokens`, which is input only, not total context. The three disagree for Jev. LiteLLM says 65536, models.dev says 32000 under Vercel and 262144 under OpenRouter, and OpenRouter says 262144. For Jev the value depends on the host, so the curated entry must name which host it prices.

## Vendor pages and APIs

- `GET /v1/models` on OpenAI, Anthropic, Groq and Together returned 401 without a key (curl). They cannot serve an app that holds no key.
- Anthropic's `/v1/models` carries `max_input_tokens` but no price (`research/04-per-response-usage.md`). The others carry no context window either, and none carry a price (same note, plus the 401s).
- Vendor pricing pages are HTML for people. LiteLLM cites them as `source` for each entry (for example https://developers.openai.com/api/docs/pricing, https://deepgram.com/pricing), which is why the weekly drift check in ticket 20 should compare against those URLs.

## Bundled file versus a third-party file at launch

Facts that bear on it:

- Size. Gzipped per launch, models.dev is 620 KB, LiteLLM 167 KB and OpenRouter 81 KB. models.dev supports conditional requests via ETag. Source: the headers above.
- Parsing cost. models.dev and LiteLLM are 6 MB and 3 MB of JSON when decoded, of which Myna needs perhaps 20 entries.
- Format risk. models.dev promises v1 compatibility in its repo. LiteLLM and OpenRouter make no such promise that I found.
- Id risk. Entries are renamed and retired. A model Myna lists can vanish from a third-party file, and the app then shows "cost unknown", which ticket 20 already accepts.
- Gaps. Together STT is in no source, so a hand-kept price is needed whatever else is chosen.
- A third party can publish a wrong price. A bad value would reach every install on its next launch. A job that opens a PR puts a person between the file and the user.
- Terms. OpenRouter's terms are the only ones with a clause that touches automated access. models.dev and LiteLLM are MIT repos.

A middle option follows from this. Myna's own `models/curated.json` on GitHub, rebuilt by a scheduled job from models.dev and LiteLLM, is fetched per launch. The app reads one small file of about 20 entries (an estimate, not a measurement), controls its schema, and can refuse to publish a changed price until a person approves it. The cost is a job to maintain, and a dependency on GitHub hosting at launch, but the dependency exists in the other options too.

## What this means for the decision

- Do not rely on a vendor's own API or page. None is usable without a key, and none is machine readable for prices.
- Use models.dev as the primary upstream. It is MIT, updated every few minutes, covers OpenAI, Anthropic, Groq and Together chat with native ids, has a typed Decision view that includes Jev and OpenAI Decisions, and promises v1 stability.
- Use LiteLLM as a second upstream for STT only. It is the only source with Groq and OpenAI per-second prices, and the units are explicit in the field name (`input_cost_per_second`). Convert to per-minute by multiplying by 60 when building `per_minute`.
- Do not use OpenRouter `/models` for first-party prices. It prices OpenRouter's routes only, has no Groq or Together, STT units are unlabelled, and its terms bar automated copying. It stays the right source for OpenRouter's own Endpoint preset.
- Together STT has no source. Plan on a hand-entered price with `source` set to Together's pricing page, covered by the weekly drift check. I did not find the price, so I am not stating one.
- Decision models need a host chosen per entry. Jev and OpenAI Decisions show different context windows and prices by host. Decide which host the Decision preset targets before filling `context_window`.
- Pi has no direct price source found. Treat Pi entries like OpenCode's. Take the price from the underlying provider's row.
- Decide between fetching a third-party file at launch and fetching Myna's own file. The evidence favours Myna's own `models/curated.json`, built by a scheduled job from the two sources above. It avoids shipping a 6 MB parser, avoids OpenRouter's terms, and lets a reviewer catch a bad price before it reaches users. Fetching models.dev directly is the fallback if Myna cannot maintain a job, and it needs the entry-extraction code, a pinned id list and the ETag check.

## Not verified

- Whether OpenRouter's terms permit a desktop app to call `/models` on each launch. The text I read does not say either way.
- Whether Pi reads from models.dev, OpenRouter or its own file. I listed the script name but did not read it.
- Whether vendor pricing pages match each aggregator today. I compared models.dev, LiteLLM and OpenRouter for one model (`claude-sonnet-5-5`), not for every model on the future list.
- Together's STT price and whether Together offers any STT endpoint. No source I fetched listed one.
- Live behaviour of any source under load. I made one request to each.
