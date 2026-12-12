# 17: Chat

Tracked in GitHub: [milestone “Ask this meeting”](https://github.com/dhruvsaxena1998/myna/milestone/19).
**Spec stories:** 46–48
**Depends on:** 16

One chat per meeting. The model looks things up in the meeting through transcript tools instead of receiving the whole transcript, and older exchanges are folded into Chat digests so the conversation stays small.

**Code:** Rust `chat.rs`; UI `src/lib/AskPanel.svelte`, `src/lib/MeetingChat.svelte`; tests the Ask tests in `tests/meetings.spec.ts`, Rust tests in `chat.rs`.

## How it works today

- A meeting's page has an Ask button beside Transcript, which opens a chat about that meeting once its notes are written. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca21ff887ecfb28e2e89d7070f3adc9b8a7a0ca4))
- An empty chat offers three starter questions. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ca21ff887ecfb28e2e89d7070f3adc9b8a7a0ca4))
- The model gets the meeting's details and its Summary, and finds lines with two [transcript tools](../../../../GLOSSARY.md#ai): a search for words and a read of a time range. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- Each lookup shows in the thread while it runs, for example "Searched “locks”", and stays with the answer, which streams in. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ca21ff887ecfb28e2e89d7070f3adc9b8a7a0ca4))
- Under each answer are "Looked up N passages", the model, the cost and a Copy button, and a time in the answer opens the transcript at that line. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca21ff887ecfb28e2e89d7070f3adc9b8a7a0ca4))
- A model that takes no tools, an [Agent](../../../../GLOSSARY.md#ai) included, gets the best passages in its prompt, and its answer says "Answered from N passages". ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- The thread stays with the meeting, each question takes the last 10 exchanges with it, and Clear deletes the thread. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- The Chat model has its own row in Settings › Meeting notes and uses the [Main model](../../../../GLOSSARY.md#ai) until the user picks a different one. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- The question box shows whether the Chat model is [off-device](../../../../GLOSSARY.md#ai), and with no model set, the panel tells the user which model to set and opens Settings. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))

### Requirements

- A request never holds the whole transcript or a line that the user left out of their notes. ([issue #252](https://github.com/dhruvsaxena1998/myna/issues/252), [PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- A question gets at most 8 lookups, and after that the model must answer. ([issue #252](https://github.com/dhruvsaxena1998/myna/issues/252), [PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))
- A thread shows only on the meeting it was written for, also when a new meeting gets the id of a deleted one. ([PR #255](https://github.com/dhruvsaxena1998/myna/pull/255))

### Decisions

- **Myna remembers an [Endpoint](../../../../GLOSSARY.md#ai) model that refuses tools, and sends its next questions straight to passages until the user picks the Chat model again.** Why: later questions then go directly to the passages and do not try the tools again. ([issue #252](https://github.com/dhruvsaxena1998/myna/issues/252), [commit](https://github.com/dhruvsaxena1998/myna/commit/155c7b00f5acce4d5ede36ffabdf8bc78e0037df))

## Plan (history)

### Stories
- As a user, I want to ask follow-up questions about a meeting and see which passages the answer came from.
- As a user, I want my chat kept with the meeting, with Clear chat.
- As a user, I want tokens, cost and how full the context window is shown, with a Compact button when it gets full.
- As a user, I want to switch the Chat model mid-thread and be told what that costs.

### Decisions (detail in the linked tickets)
- Each request: meeting header (facts, Summary version showing, chunk outline) → Chat digests → up to the last 10 exchanges → question. Tools `search_transcript`, `read_transcript`, `get_screenshots`, bound to one meeting, included lines only, about 2K tokens per result, 8 lookups per question; Endpoints via function calling with FTS5 fallback, Agents through Myna's MCP relay: [Transcript tools for Chat](../../local-ai/issues/24-chat-transcript-tools.md).
- Chat digests every 10 exchanges, merged at 3, written in the background by the Chat digest row (inherits Fast); Compact digests early; model switch warns of the uncached resend; a regenerated Summary adds a divider: [Summary templates and chat persistence](../../local-ai/issues/33-summary-templates-chat-persistence.md), with background in [How T3 Code handles chat history, compaction and model handoff](../../local-ai/issues/34-t3-chat-compaction-handoff.md).
- Context meter and Compact at 60%; cost in the footer: [Cost and context-window display](../../local-ai/issues/10-cost-and-context-display.md).
- Screenshots: 3 per lookup, 6 per question, stubbed in later turns: [Screenshots in AI](../../local-ai/issues/32-screenshots-in-ai.md).

### Done when
- [ ] An answer cites "Looked up N passages" with clickable timestamps
- [ ] Requests never contain the whole transcript or collapsed segments (tested against a stub)
- [ ] After 10 exchanges a digest row exists and the next request sends it in place of those exchanges; originals stay visible
- [ ] Switching model shows the resend estimate before the first send; each reply is labelled with its model
- [ ] Works through an Endpoint with tools, a local model without tools (FTS5 fallback), (Agents deferred: agents map (the issue “Agents as an AI provider (deferred, Experimental first)” (milestone Agents as an AI provider)))
- [ ] Checked on the real app from a fresh install

### Open questions for you
- none
