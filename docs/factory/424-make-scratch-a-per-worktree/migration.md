Built: 2026-12-03

# Migration table: #424

What happens to each file under the main checkout's `.scratch/` (spec.md steps 12 to 16). Approve, change or drop any row before the PR opens. Not listed, because `apply.sh` moves them to `factory/state/` instead: every `.scratch/factory/<id>/` folder that holds a `state.md`, `.scratch/factory/main.md` and `.scratch/factory/otel/`. Also not listed: `node_modules/` and `.DS_Store`.

- `wiki`: not in GitHub, `docs/wiki/` or ADR 0004; committed on this branch at the destination in the note, linked from `docs/wiki/README.md`, then deleted by `apply.sh`.
- `delete`: the content already lives where the note says. Every file under `local-ai/` and `myna/` is a copy, brought back by worktree removals, of the file #258 moved (commit `62e9769`): same bytes as the blob the note names, which `git show` prints, and its rewritten twin is in `docs/wiki/`.
- `keep`: a folder `apply.sh` never touches. It stays as tmp.

`apply.sh` deletes a `wiki` or `delete` file only while its SHA-256 still equals the one in [migration.sha256](migration.sha256), taken when this table was built.

Counts: delete 87, wiki 2, keep 5 (folders).

| Path | Action | Note |
|---|---|---|
| `factory/design.md` | wiki | `docs/wiki/factory/design.md`; removals: none (leak check clean) |
| `local-ai/issues/01-gemma-on-apple-silicon.md` | delete | `docs/wiki/local-ai/issues/01-gemma-on-apple-silicon.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/01-gemma-on-apple-silicon.md` |
| `local-ai/issues/02-apple-on-device-model.md` | delete | `docs/wiki/local-ai/issues/02-apple-on-device-model.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/02-apple-on-device-model.md` |
| `local-ai/issues/03-decision-apis.md` | delete | `docs/wiki/local-ai/issues/03-decision-apis.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/03-decision-apis.md` |
| `local-ai/issues/04-per-response-usage.md` | delete | `docs/wiki/local-ai/issues/04-per-response-usage.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/04-per-response-usage.md` |
| `local-ai/issues/05-stt-models-and-endpoints.md` | delete | `docs/wiki/local-ai/issues/05-stt-models-and-endpoints.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/05-stt-models-and-endpoints.md` |
| `local-ai/issues/06-gemma-runtime.md` | delete | `docs/wiki/local-ai/issues/06-gemma-runtime.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/06-gemma-runtime.md` |
| `local-ai/issues/07-apple-model-role.md` | delete | `docs/wiki/local-ai/issues/07-apple-model-role.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/07-apple-model-role.md` |
| `local-ai/issues/08-decision-provider-shape.md` | delete | `docs/wiki/local-ai/issues/08-decision-provider-shape.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/08-decision-provider-shape.md` |
| `local-ai/issues/09-provider-configuration.md` | delete | `docs/wiki/local-ai/issues/09-provider-configuration.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/09-provider-configuration.md` |
| `local-ai/issues/10-cost-and-context-display.md` | delete | `docs/wiki/local-ai/issues/10-cost-and-context-display.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/10-cost-and-context-display.md` |
| `local-ai/issues/11-long-meetings-context.md` | delete | `docs/wiki/local-ai/issues/11-long-meetings-context.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/11-long-meetings-context.md` |
| `local-ai/issues/12-openrouter-key.md` | delete | `docs/wiki/local-ai/issues/12-openrouter-key.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/12-openrouter-key.md` |
| `local-ai/issues/13-cloud-stt-endpoint.md` | delete | `docs/wiki/local-ai/issues/13-cloud-stt-endpoint.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/13-cloud-stt-endpoint.md` |
| `local-ai/issues/14-acp-research.md` | delete | `docs/wiki/local-ai/issues/14-acp-research.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/14-acp-research.md` |
| `local-ai/issues/15-acp-provider.md` | delete | `docs/wiki/local-ai/issues/15-acp-provider.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/15-acp-provider.md` |
| `local-ai/issues/16-hosted-decision-provider.md` | delete | `docs/wiki/local-ai/issues/16-hosted-decision-provider.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/16-hosted-decision-provider.md` |
| `local-ai/issues/17-prior-art-t3code-zed.md` | delete | `docs/wiki/local-ai/issues/17-prior-art-t3code-zed.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/17-prior-art-t3code-zed.md` |
| `local-ai/issues/18-ask-anthropic.md` | delete | `docs/wiki/local-ai/issues/18-ask-anthropic.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/18-ask-anthropic.md` |
| `local-ai/issues/19-agent-image-input.md` | delete | `docs/wiki/local-ai/issues/19-agent-image-input.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/19-agent-image-input.md` |
| `local-ai/issues/20-curated-list-shape.md` | delete | `docs/wiki/local-ai/issues/20-curated-list-shape.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/20-curated-list-shape.md` |
| `local-ai/issues/21-user-model-list.md` | delete | `docs/wiki/local-ai/issues/21-user-model-list.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/21-user-model-list.md` |
| `local-ai/issues/22-live-pricing-source.md` | delete | `docs/wiki/local-ai/issues/22-live-pricing-source.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/22-live-pricing-source.md` |
| `local-ai/issues/23-fill-curated-prices.md` | delete | `docs/wiki/local-ai/issues/23-fill-curated-prices.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/23-fill-curated-prices.md` |
| `local-ai/issues/24-chat-transcript-tools.md` | delete | `docs/wiki/local-ai/issues/24-chat-transcript-tools.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/24-chat-transcript-tools.md` |
| `local-ai/issues/25-agent-single-mcp.md` | delete | `docs/wiki/local-ai/issues/25-agent-single-mcp.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/25-agent-single-mcp.md` |
| `local-ai/issues/26-sandboxed-agent-runs.md` | delete | `docs/wiki/local-ai/issues/26-sandboxed-agent-runs.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/26-sandboxed-agent-runs.md` |
| `local-ai/issues/27-live-seatbelt-run.md` | delete | `docs/wiki/local-ai/issues/27-live-seatbelt-run.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/27-live-seatbelt-run.md` |
| `local-ai/issues/28-llm-cleanup.md` | delete | `docs/wiki/local-ai/issues/28-llm-cleanup.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/28-llm-cleanup.md` |
| `local-ai/issues/29-live-model-lists.md` | delete | `docs/wiki/local-ai/issues/29-live-model-lists.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/29-live-model-lists.md` |
| `local-ai/issues/30-t3-model-discovery.md` | delete | `docs/wiki/local-ai/issues/30-t3-model-discovery.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/30-t3-model-discovery.md` |
| `local-ai/issues/31-decision-wire-formats.md` | delete | `docs/wiki/local-ai/issues/31-decision-wire-formats.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/31-decision-wire-formats.md` |
| `local-ai/issues/32-screenshots-in-ai.md` | delete | `docs/wiki/local-ai/issues/32-screenshots-in-ai.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/32-screenshots-in-ai.md` |
| `local-ai/issues/33-summary-templates-chat-persistence.md` | delete | `docs/wiki/local-ai/issues/33-summary-templates-chat-persistence.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/33-summary-templates-chat-persistence.md` |
| `local-ai/issues/34-t3-chat-compaction-handoff.md` | delete | `docs/wiki/local-ai/issues/34-t3-chat-compaction-handoff.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/34-t3-chat-compaction-handoff.md` |
| `local-ai/issues/35-final-rewrite.md` | delete | `docs/wiki/local-ai/issues/35-final-rewrite.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/issues/35-final-rewrite.md` |
| `local-ai/live/12/or.py` | delete | `docs/wiki/local-ai/live/12/or.py` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/12/or.py` |
| `local-ai/live/27/app.py` | delete | `docs/wiki/local-ai/live/27/app.py` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/27/app.py` |
| `local-ai/live/27/profile.sb` | delete | `docs/wiki/local-ai/live/27/profile.sb` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/27/profile.sb` |
| `local-ai/live/27/relay.py` | delete | `docs/wiki/local-ai/live/27/relay.py` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/27/relay.py` |
| `local-ai/live/27/run.sh` | delete | `docs/wiki/local-ai/live/27/run.sh` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/27/run.sh` |
| `local-ai/live/32/mkimg.py` | delete | `docs/wiki/local-ai/live/32/mkimg.py` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/32/mkimg.py` |
| `local-ai/live/32/notes.md` | delete | `docs/wiki/local-ai/live/32/notes.md` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/32/notes.md` |
| `local-ai/live/32/run.sh` | delete | `docs/wiki/local-ai/live/32/run.sh` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/32/run.sh` |
| `local-ai/live/32/test.png` | delete | `docs/wiki/local-ai/live/32/test.png` (same bytes); same bytes as `62e9769^:.scratch/local-ai/live/32/test.png` |
| `local-ai/map.md` | delete | `docs/wiki/local-ai/map.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/local-ai/map.md` |
| `myna/handoffs/03-models-ticket-3.md` | delete | handoff note dropped by #258 (its Q12); same bytes as `62e9769^:.scratch/myna/handoffs/03-models-ticket-3.md` |
| `myna/handoffs/04-dictation-ticket-2.md` | delete | handoff note dropped by #258 (its Q12); same bytes as `62e9769^:.scratch/myna/handoffs/04-dictation-ticket-2.md` |
| `myna/handoffs/04-dictation-ticket-3.md` | delete | handoff note dropped by #258 (its Q12); same bytes as `62e9769^:.scratch/myna/handoffs/04-dictation-ticket-3.md` |
| `myna/handoffs/04-dictation-ticket-7-llm-cleanup.md` | delete | handoff note dropped by #258 (its Q12); same bytes as `62e9769^:.scratch/myna/handoffs/04-dictation-ticket-7-llm-cleanup.md` |
| `myna/prototype/icon-variants.html` | delete | `docs/wiki/product/prototype/icon-variants.html` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/icon-variants.html` |
| `myna/prototype/index.html` | delete | `docs/wiki/product/prototype/index.html` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/index.html` |
| `myna/prototype/mini-pill-variants.html` | delete | `docs/wiki/product/prototype/mini-pill-variants.html` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/mini-pill-variants.html` |
| `myna/prototype/pill-variants.html` | delete | `docs/wiki/product/prototype/pill-variants.html` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/pill-variants.html` |
| `myna/prototype/shots/detail-dark.png` | delete | `docs/wiki/product/prototype/shots/detail-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/detail-dark.png` |
| `myna/prototype/shots/detail-light.png` | delete | `docs/wiki/product/prototype/shots/detail-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/detail-light.png` |
| `myna/prototype/shots/meetings-dark.png` | delete | `docs/wiki/product/prototype/shots/meetings-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/meetings-dark.png` |
| `myna/prototype/shots/meetings-light.png` | delete | `docs/wiki/product/prototype/shots/meetings-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/meetings-light.png` |
| `myna/prototype/shots/onboarding-dark.png` | delete | `docs/wiki/product/prototype/shots/onboarding-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/onboarding-dark.png` |
| `myna/prototype/shots/onboarding-light.png` | delete | `docs/wiki/product/prototype/shots/onboarding-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/onboarding-light.png` |
| `myna/prototype/shots/pill-dark.png` | delete | `docs/wiki/product/prototype/shots/pill-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/pill-dark.png` |
| `myna/prototype/shots/pill-light.png` | delete | `docs/wiki/product/prototype/shots/pill-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/pill-light.png` |
| `myna/prototype/shots/popover-dark.png` | delete | `docs/wiki/product/prototype/shots/popover-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/popover-dark.png` |
| `myna/prototype/shots/popover-light.png` | delete | `docs/wiki/product/prototype/shots/popover-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/popover-light.png` |
| `myna/prototype/shots/settings-dark.png` | delete | `docs/wiki/product/prototype/shots/settings-dark.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/settings-dark.png` |
| `myna/prototype/shots/settings-light.png` | delete | `docs/wiki/product/prototype/shots/settings-light.png` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/shots/settings-light.png` |
| `myna/prototype/styles.css` | delete | `docs/wiki/product/prototype/styles.css` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/styles.css` |
| `myna/prototype/trace-variants.html` | delete | `docs/wiki/product/prototype/trace-variants.html` (same bytes); same bytes as `62e9769^:.scratch/myna/prototype/trace-variants.html` |
| `myna/spec.md` | delete | `docs/wiki/product/spec.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/spec.md` |
| `myna/stories/01-app-shell.md` | delete | `docs/wiki/product/stories/01-app-shell.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/01-app-shell.md` |
| `myna/stories/02-onboarding.md` | delete | `docs/wiki/product/stories/02-onboarding.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/02-onboarding.md` |
| `myna/stories/03-models.md` | delete | `docs/wiki/product/stories/03-models.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/03-models.md` |
| `myna/stories/04-dictation.md` | delete | `docs/wiki/product/stories/04-dictation.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/04-dictation.md` |
| `myna/stories/05-meeting-capture.md` | delete | `docs/wiki/product/stories/05-meeting-capture.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/05-meeting-capture.md` |
| `myna/stories/06-mute-and-privacy.md` | delete | `docs/wiki/product/stories/06-mute-and-privacy.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/06-mute-and-privacy.md` |
| `myna/stories/07-browser-extension.md` | delete | `docs/wiki/product/stories/07-browser-extension.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/07-browser-extension.md` |
| `myna/stories/08-screenshots-and-video.md` | delete | `docs/wiki/product/stories/08-screenshots-and-video.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/08-screenshots-and-video.md` |
| `myna/stories/09-transcript-and-speakers.md` | delete | `docs/wiki/product/stories/09-transcript-and-speakers.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/09-transcript-and-speakers.md` |
| `myna/stories/10-ai-providers.md` | delete | `docs/wiki/product/stories/10-ai-providers.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/10-ai-providers.md` |
| `myna/stories/11-folders.md` | delete | `docs/wiki/product/stories/11-folders.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/11-folders.md` |
| `myna/stories/12-experimental.md` | delete | `docs/wiki/product/stories/12-experimental.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/12-experimental.md` |
| `myna/stories/13-data-and-retention.md` | delete | `docs/wiki/product/stories/13-data-and-retention.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/13-data-and-retention.md` |
| `myna/stories/14-release-and-updates.md` | delete | `docs/wiki/product/stories/14-release-and-updates.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/14-release-and-updates.md` |
| `myna/stories/15-branding.md` | delete | `docs/wiki/product/stories/15-branding.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/15-branding.md` |
| `myna/stories/16-summary-and-cleanup.md` | delete | `docs/wiki/product/stories/16-summary-and-cleanup.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/16-summary-and-cleanup.md` |
| `myna/stories/17-chat.md` | delete | `docs/wiki/product/stories/17-chat.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/17-chat.md` |
| `myna/stories/18-settings-v2.md` | delete | `docs/wiki/product/stories/18-settings-v2.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/18-settings-v2.md` |
| `myna/stories/README.md` | delete | `docs/wiki/product/stories/README.md` (links and status rewritten by #258); same bytes as `62e9769^:.scratch/myna/stories/README.md` |
| `research/393-factory-analytics-tooling.md` | wiki | `docs/wiki/factory/393-factory-analytics-tooling.md`; removals: none (leak check clean) |
| `echo-bleed/` | keep | tmp |
| `meeting-settings-ux/` | keep | tmp |
| `rules-cleanup/` | keep | tmp |
| `trials/` | keep | tmp |
| `unslop-ui/` | keep | tmp |
