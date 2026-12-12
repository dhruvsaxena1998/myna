# 12: Experimental features

Tracked in GitHub: no milestone yet; see the [milestones](https://github.com/dhruvsaxena1998/myna/milestones).
**Spec stories:** 50, 51, 53, 56
**Depends on:** 04, 05, 08, 10

Off-by-default extras that are not reliable enough to be normal settings: Uhm filler detection, muted-segment triage and screenshot relevance. LLM cleanup and screenshots in AI have left this page (stories 04 and 16).

**Code:** Rust `ai_log.rs`; UI `src/lib/Experimental.svelte`, `src/lib/AiLog.svelte`, `src/lib/Traces.svelte`, `src/lib/Overview.svelte`, `src/lib/stats.ts`; tests `tests/ai-log.spec.ts`, `tests/traces.spec.ts`, `tests/stats.spec.ts`, Rust tests in `ai_log.rs`.

## How it works today

- Settings › General has a "Use experimental features" switch, off by default, and while it is on, an Experimental page shows in the sidebar. ([commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f))
- Turning that switch off turns every experimental feature off, and each feature keeps its own switch for the next time. ([commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f), [commit](https://github.com/dhruvsaxena1998/myna/commit/c469d921041eaa65e8c2f28052798d041eb888fc))
- The Experimental page has one switch per feature, each off by default: Liquid Glass (macOS 26 or later), [Stats for nerds](../../../../GLOSSARY.md#stats), [Agents](../../../../GLOSSARY.md#ai) and the [AI log](../../../../GLOSSARY.md#stats). ([commit](https://github.com/dhruvsaxena1998/myna/commit/91e6878664c2867c17faa430c2010b90ccc39844), [commit](https://github.com/dhruvsaxena1998/myna/commit/c469d921041eaa65e8c2f28052798d041eb888fc), [commit](https://github.com/dhruvsaxena1998/myna/commit/c03a60092f827731e6c942925b6f817a90b39522), [commit](https://github.com/dhruvsaxena1998/myna/commit/d60d0c6412c749ec87048137370a97def7fb23e8))
- With the AI log on, Myna keeps each call to an [AI provider](../../../../GLOSSARY.md#ai) on this Mac: the prompt as sent, the reply as it came back, the times, the tokens and the cost. ([commit](https://github.com/dhruvsaxena1998/myna/commit/ca2ba0ca2be1d737ef1b929bec8da334ab2e1af1))
- The AI log page in the main window shows one row per dictation or meeting, newest first, and a row opens to the calls made for it. ([commit](https://github.com/dhruvsaxena1998/myna/commit/c70259b8c05f37de0122cb97bfaf7cc750e15a26))
- Each call opens to its details, with a Copy button on each part, such as the prompt, the reply and the error. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d60d0c6412c749ec87048137370a97def7fb23e8))
- Errors only hides the calls that worked, and Clear all empties the log after the user confirms. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d60d0c6412c749ec87048137370a97def7fb23e8))
- A new call shows on the AI log page when it ends, with no reload. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d60d0c6412c749ec87048137370a97def7fb23e8))

### Requirements

- Nothing is recorded while the AI log switch or the experimental features switch is off. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca2ba0ca2be1d737ef1b929bec8da334ab2e1af1))
- The AI log never holds audio or an API key, and an image in a prompt becomes a placeholder with its size. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca2ba0ca2be1d737ef1b929bec8da334ab2e1af1))
- A failed write to the AI log never makes the call itself fail. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246))
- The AI log keeps the last 500 calls. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246))

### Decisions

- **The AI log is one JSONL file in the data folder, not a database table.** Why: it needs no migration, so older builds read the same data as before, and the user can also read the file with `tail` or `jq`. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca2ba0ca2be1d737ef1b929bec8da334ab2e1af1))
- **Calls are recorded at one point, where a feature opens its connection to a provider.** Why: a new AI feature is then logged without its own logging code. ([issue #246](https://github.com/dhruvsaxena1998/myna/issues/246), [commit](https://github.com/dhruvsaxena1998/myna/commit/ca2ba0ca2be1d737ef1b929bec8da334ab2e1af1))

## Plan (history)

### Stories
- As a user, I want an Experimental section, off by default.
- As a user, I want Uhm filler detection with a Dictation / Meetings switch pair.
- As a user, I want possibly-muted segments triaged by my Decision provider, text only, with each inclusion marked and undoable.
- As a user, I want screenshot relevance to drop uninformative frames, through a provider that reads images.

### Decisions (detail in the linked tickets)
- Muted-segment triage and screenshot relevance are Decision tasks with their own toggles and per-task override; triage includes only at p ≥ 0.8 from a Decision API, marks "included by triage" with one-click undo, and when routed off-device the toggle reads "Sends possibly-muted speech off this Mac": [Decision provider shape](../../local-ai/issues/08-decision-provider-shape.md).
- Screenshot relevance is offered only when the routed model reads images (Agents deferred: agents map (the issue “Agents as an AI provider (deferred, Experimental first)” (milestone Agents as an AI provider))); manual captures skip it: [Screenshots in AI](../../local-ai/issues/32-screenshots-in-ai.md), [Image input through Agent CLIs](../../local-ai/issues/19-agent-image-input.md).
- Uhm needs macOS 15+ and publishes no accuracy numbers, so it stays here: [Uhm, Voz and cloud STT endpoints](../../local-ai/issues/05-stt-models-and-endpoints.md).
- Laya is not in Phase 1.

### Done when
- [ ] Experimental page renders on a fresh install with every feature off
- [ ] Triage marks and undoes inclusions; collapsed segments are sent only when triage is on (tested)
- [ ] Off-device pills where data leaves
- [ ] Checked on the real app from a fresh install

### Open questions for you
- none
