# Myna wiki

The product docs, decisions and research notes that used to live in the local markdown tracker on one machine. Decisions with lasting weight are ADRs in [`docs/adr/`](../adr/); the words are in [`GLOSSARY.md`](../../GLOSSARY.md).

**GitHub holds the status**, not this wiki: each feature is a [milestone](https://github.com/dhruvsaxena1998/myna/milestones), its spec or map is the milestone's parent issue, and each ticket is an [issue](https://github.com/dhruvsaxena1998/myna/issues). A page that had a `Status:` line links its milestone or issue in its place.

## Product

- [product/spec.md](product/spec.md): the phase 1 spec.
- [product/stories/](product/stories/README.md): one story per feature, 01 to 18.
- [product/prototype/](product/prototype/): the clickable prototype of the app.

## Local AI

- [local-ai/map.md](local-ai/map.md): local and cloud AI for summaries and chat, and the decisions it led to.
- [local-ai/issues/](local-ai/issues/): its answered questions, one page each.
- [local-ai/research/](local-ai/research/): the research behind those answers.
- [local-ai/live/](local-ai/live/): harnesses and notes from live runs.

## Factory

- [factory/design.md](factory/design.md): the software factory's design as first agreed (2026-12-02); [ADR 0004](../adr/0004-software-factory.md) holds what lasted.
- [factory/393-factory-analytics-tooling.md](factory/393-factory-analytics-tooling.md): which tool measures time, tokens, cost and agents per step (#393).

## Research

- [research/hex/](research/hex/): how Hex (and Granola) do speed, accuracy, audio, output and call detection.
- [research/hex-ideas.md](research/hex-ideas.md): ideas taken from Hex.
- [research/hinglish-stt.md](research/hinglish-stt.md) and [research/hinglish-stt-models.md](research/hinglish-stt-models.md): speech-to-text for Hindi-English.
- [research/auto-update/](research/auto-update/02-updater-facts.md): updater and signing facts.
- [research/glass-ui/](research/glass-ui/research.md): a glass look for Myna.
- [research/learn-from-dictations/](research/learn-from-dictations/01-read-back-across-apps.md): read-back across apps.
- [research/meeting-settings-ux/](research/meeting-settings-ux/research.md): how comparable apps lay out meeting settings, and an inventory of Myna's page.
- [research/rules-cleanup/](research/rules-cleanup/): model biasing, Apple speech and spoken numbers.
- [research/stt-catalog/](research/stt-catalog/01-stt-model-candidates.md): public speech-to-text models Myna could offer.
