# Myna stories by feature

All stories are **draft**. Edit any file, then ask for one story to be built. Nothing gets built on its own.

Each story's done-check includes running the real app from a fresh install, not just tests.

## Next up

1. **Speaker editing** (story [09](09-transcript-and-speakers.md)): rename a speaker once and the whole meeting follows, hearing their clips, and merge split speakers. The user made this the priority for the next round on 2026-11-18.
2. Echo handling (the issue “Echo handling: keep the call out of "Me"” (milestone Echo bleed) (the issue “Echo handling: keep the call out of "Me"” (milestone Echo bleed)), tickets 01 to 03): spec'd and ready for an agent.

| # | Feature | Depends on |
|---|---|---|
| 01 | [App shell and menubar](01-app-shell.md) | none |
| 02 | [Onboarding to a working app](02-onboarding.md) | 01, 03; then grows as 04/05/09 land |
| 03 | [Model catalog and downloads](03-models.md) | 01 (meeting STT Endpoint needs 10) |
| 04 | [Dictation](04-dictation.md) | 01, 03 |
| 05 | [Meeting recording](05-meeting-capture.md) | 01, 03 |
| 06 | [Mute state and private segments](06-mute-and-privacy.md) | 05 |
| 07 | [Browser extension (Meet and Teams)](07-browser-extension.md) | 05, 06 |
| 08 | [Screenshots and window video](08-screenshots-and-video.md) | 05 |
| 09 | [Speakers and transcript](09-transcript-and-speakers.md) | 05 |
| 10 | [AI providers and models](10-ai-providers.md) | 01 |
| 11 | [Folders](11-folders.md) | 05 (suggestion needs 10, folder defaults need 16) |
| 12 | [Experimental features](12-experimental.md) | 04, 05, 08, 10 |
| 13 | [Data and retention](13-data-and-retention.md) | 05 |
| 14 | [Release and auto-update](14-release-and-updates.md) | 01 |
| 15 | [Logo and menubar icon](15-branding.md) | 01 |
| 16 | [Summary and transcript cleanup](16-summary-and-cleanup.md) | 09, 10 |
| 17 | [Chat](17-chat.md) | 16 |
