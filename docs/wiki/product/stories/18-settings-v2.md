# 18: Settings v2

Tracked in GitHub: [milestone “18 · Settings v2”](https://github.com/dhruvsaxena1998/myna/milestone/15) and [#199](https://github.com/dhruvsaxena1998/myna/issues/199); related: [milestone “UI polish (unslop)”](https://github.com/dhruvsaxena1998/myna/milestone/8), [milestone “Quality of life”](https://github.com/dhruvsaxena1998/myna/milestone/27) and [milestone “Meeting notes settings overview”](https://github.com/dhruvsaxena1998/myna/milestone/24).
**GitHub:** milestone "18 · Settings v2", story #199
**Design:** `docs/settings.html` (open it in a browser; the Prototype panel switches theme, accent and scenarios), DESIGN.md › Settings, Grouped list, Toolbar history, Stage path
**Supersedes:** the unslop pass in milestone "UI polish (unslop)", #189 and #190–#198. Their findings are folded into the tickets below.
**Depends on:** nothing new. The Decision model row waits for story 10's Decision provider.

The Settings window is rebuilt around the path your voice takes through Myna. Voice typing becomes three stages, Listen, Understand and Write, followed by Meeting notes, General, AI providers and an opt-in Experimental page. Long lists move one level down into drill-ins, every page gets back and forward, and the row grammar is one shared set of rules instead of copies in each component.

**Code:** UI `src/routes/settings/`, `src/lib/StagePath.svelte`, `src/lib/SelectMenu.svelte`, `design/tokens.css`; tests `tests/settings.spec.ts`, `tests/stage-path.spec.ts`, `tests/grammar.spec.ts`, `tests/select-menu.spec.ts`.

## How it works today

- The Settings sidebar lists Listen, Understand and Write under Voice typing, then Meeting notes, General and AI providers. Experimental shows only while its switch in General is on. ([PR #212](https://github.com/dhruvsaxena1998/myna/pull/212), [commit](https://github.com/dhruvsaxena1998/myna/commit/9c3f08a617fcc23885f00c1c29db44caf1e06b2c))
- ‹ › and ⌘[ ⌘] go back and forward through one history of pages and drill-ins. A drill-in shows a breadcrumb to its page, and a page you come back to keeps its scroll. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9c3f08a617fcc23885f00c1c29db44caf1e06b2c), [commit](https://github.com/dhruvsaxena1998/myna/commit/037702a2a765e0d06f2c22f142282f0a2fdc8653), [commit](https://github.com/dhruvsaxena1998/myna/commit/3adb191fecae4a00df432fd4d8814ce4555d7513))
- Long lists open as drill-ins: the speech-to-text models, Custom vocabulary, Filler exceptions, Cleanup styles, Summary templates and Add a provider. ([commit](https://github.com/dhruvsaxena1998/myna/commit/581911ede3b73450c5c7f5bab530a22e8f9292d5), [commit](https://github.com/dhruvsaxena1998/myna/commit/cfcbe5d424f1d7a1b362b505f5fb948d8f2b53b0), [commit](https://github.com/dhruvsaxena1998/myna/commit/74ca35456fb90b9966eaca3849680f0cff7f93f1), [commit](https://github.com/dhruvsaxena1998/myna/commit/a3b4bf59e2f6b84f4414245944a283127183bbe5))
- Listen has what starts voice typing: the switch, the microphone, the shortcuts and the pill. ([commit](https://github.com/dhruvsaxena1998/myna/commit/08955f4f9f7e09a08b126605036e520550b1d2f0))
- Understand has the speech-to-text model and your words. Write has the insert method, the cleanup model, Cleanup styles and the rating prompt. ([commit](https://github.com/dhruvsaxena1998/myna/commit/581911ede3b73450c5c7f5bab530a22e8f9292d5), [commit](https://github.com/dhruvsaxena1998/myna/commit/cfcbe5d424f1d7a1b362b505f5fb948d8f2b53b0))
- A stage path heads Listen, Understand and Write with the live value of each stage, and a click on a stage opens its page. With voice typing off, Understand and Write show dimmed. ([commit](https://github.com/dhruvsaxena1998/myna/commit/fa4ba6b985ff68c9aa2275eab223068fb9a80d4d))
- Meeting notes has its own speech-to-text model. Until you pick one, meetings use the voice typing model. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038))
- Meeting notes holds the meeting shortcut, Keep my voice when muted, the browser add-on with its pairing code, the meeting models and the permissions. ([commit](https://github.com/dhruvsaxena1998/myna/commit/3826d72cfae5e328f7730a3386a7cd083b47fcc2))
- General has Appearance, Updates, the data folder with Show in Finder, and the switch for experimental features. ([commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f))
- Experimental has Liquid Glass with Glass opacity, [Stats for nerds](../../../../GLOSSARY.md#stats), Agents and the [AI log](../../../../GLOSSARY.md#stats). ([commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f), [commit](https://github.com/dhruvsaxena1998/myna/commit/c03a60092f827731e6c942925b6f817a90b39522), [commit](https://github.com/dhruvsaxena1998/myna/commit/d60d0c6412c749ec87048137370a97def7fb23e8))
- AI providers lists each provider with Test and Remove, and Add a provider can test a provider before you save it. Its Models section has the Main, Fast and Decision models. ([commit](https://github.com/dhruvsaxena1998/myna/commit/74ca35456fb90b9966eaca3849680f0cff7f93f1), [commit](https://github.com/dhruvsaxena1998/myna/commit/037702a2a765e0d06f2c22f142282f0a2fdc8653), [commit](https://github.com/dhruvsaxena1998/myna/commit/d3950f423103fc0ad7cecd775d5922bae97f9e62))
- Pages and rows hold still: the toolbar is one height on every page, and a changed value does not move the rows. A model drill-in that can't read its list says why. ([commit](https://github.com/dhruvsaxena1998/myna/commit/646941bd150b33e3522ab182c2664524a582aabe), [commit](https://github.com/dhruvsaxena1998/myna/commit/4767d4d0d9b1866974531a9e0cb58e51295d3d4f))

### Requirements

- When you delete a speech model, Myna forgets it for both voice typing and meeting notes. ([issue #206](https://github.com/dhruvsaxena1998/myna/issues/206), [commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038))
- With two speech models loaded, the idle unload frees both. ([issue #206](https://github.com/dhruvsaxena1998/myna/issues/206), [commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038))

### Decisions

- **The meeting notes model is a new `meeting_stt` row in `active_model`, and meetings use the `stt` pick when it is missing.** Why: existing installs then work as before, and an older build never reads the row. ([commit](https://github.com/dhruvsaxena1998/myna/commit/d27f11d92556f38133813a5b921ded08014e4038), [issue #206](https://github.com/dhruvsaxena1998/myna/issues/206))
- **All Settings pages share one set of row, button, field and pill rules in `design/tokens.css`.** Why: each component had its own copy, and the sections had uneven spacing. ([issue #131](https://github.com/dhruvsaxena1998/myna/issues/131), [commit](https://github.com/dhruvsaxena1998/myna/commit/9bbbeed2d54f0f0846e86e77fd77f907c94d24c0))
- **A label can be a technical term, such as Custom vocabulary or Speaker diarization.** Why: a plain word can blur what the setting does. ([commit](https://github.com/dhruvsaxena1998/myna/commit/581911ede3b73450c5c7f5bab530a22e8f9292d5), [plan](#plan-history))

## Plan (history)

### Stories
- As a user, I want to find a setting by where it acts on my voice, not by guessing which of eight pages owns it.
- As a user, I want long lists (models, words, styles, providers) out of the way until I open them.
- As a user, I want back and forward like any Mac window.
- As a user, I want a different speech-to-text model for meetings than for voice typing.
- As a user, I want experimental features on their own page, only when I've turned them on.

### Done when
- [ ] The sidebar reads Voice typing (Listen, Understand, Write), Meeting notes, General, AI providers, and Experimental while it's on
- [ ] Every setting from the old pages is on its new page (the coverage list below), with the v2 labels
- [ ] ‹ › and ⌘[ ⌘] work across pages and drill-ins
- [ ] The stage path heads the three voice pages with live values
- [ ] Meeting notes has its own speech-to-text model, defaulting to the voice typing one
- [ ] One row grammar in `design/tokens.css`; no component re-declares rows, buttons, pills, inputs or separators
- [ ] No jitter: every page's data is loaded before it paints, and state changes never move rows
- [ ] Dark and light, every accent, 880×520 and the 640×420 minimum, checked in the real app

### Decisions
- **Structure and order** are the user's call (2026-11-11). Decision provider is no longer a page; it becomes the "Decision model" row on AI providers, which ships with story 10's Decision provider ticket.
- **Labels may be technical** where a plain word blurs the meaning. The v2 labels are in `docs/settings.html`. Main renames: How it starts → Activation, Sounds → Start and stop sounds, Language you speak → Spoken language, Tidy up as I talk → Filler and repeat removal, Words to remember → Custom vocabulary, Never remove → Filler exceptions, How words are added → Insert method, Cleanup model → Cleanup model (Fast), Ask how it went → Rating prompt, Start or stop notes → Recording shortcut, Connection code → Pairing code, Telling voices apart → Speaker diarization, Small choices → Decision model, Highlight colour → Accent colour, See-through panels → Window tint, Where your data lives → Data folder, Opacity → Glass opacity. Settings keys don't change, only the words.
- **Meetings speech-to-text model:** a new task row `meeting_stt` in `active_model`. When it's missing, meetings use the `stt` pick, so existing installs behave as before and older builds ignore the row (AGENTS.md › Compatibility). One catalog and one download store serve both. Deleting a model forgets it for both, as `models::forget` already does.
- **Experimental:** the "Use experimental features" switch stays in General. The Experimental page is listed only while it's on. Its rows keep the normal row grammar so they can move to their real page later.
- **History:** one stack across pages and drill-ins. Changing a page from the sidebar pushes it; going back from a drill-in to its parent is ‹. A drill-in whose subject is deleted (a cleanup style) is dropped from the stack.
- **Kept from the unslop issues:** the shared grammar of #198, the Speech models row fix (#193: the narrow-window rules applying at every width), BrowserAddon loading its state before paint (#192), About's selectable data path (#197), one disabled rule (#196), "Coming later" everywhere (#195).

### Coverage (old → new page)
- Look & appearance → General (Theme, Accent colour, Window tint)
- Voice typing → Listen (Use voice typing, Microphone, Dictate, Dictate with cleanup, Activation, 🌐 key row, Start and stop sounds, Pill style and position) · Understand (Spoken language, Filler and repeat removal, Custom vocabulary, Filler exceptions, Suggested fixes) · Write (Insert method, Accessibility, Cleanup model (Fast), Cleanup styles, Rating prompt, Export ratings)
- Speech models → Understand (Speech-to-text model with drill-in, Unload model when idle) · Meeting notes (Speaker diarization drill-in, its own Speech-to-text model)
- Meeting notes → Meeting notes (Use meeting notes, Recording shortcut, Keep my voice when muted, Browser add-on, Pairing code, Microphone, Screen & System Audio Recording)
- AI provider → AI providers (Providers, Add a provider drill-in, Main model, Fast model)
- Decision provider → AI providers › Decision model (with story 10)
- Experimental features → General (master switch) + Experimental page (Liquid Glass, Glass opacity, Stats for nerds)
- About → General (Version, Update mode, Check frequency, Update channel, Data folder, License)

### Tickets
1. (#200) Shared settings grammar in tokens.css (supersedes #198)
2. (#201) Settings shell: new sidebar, back and forward, drill-ins, Experimental listing
3. (#202) Listen page
4. (#203) Understand page and the Speech-to-text drill-in
5. (#204) Write page and the Cleanup styles drill-in
6. (#205) Stage path on the voice pages
7. (#206) A separate speech-to-text model for meeting notes
8. (#207) Meeting notes page
9. (#208) General and Experimental pages
10. (#209) AI providers page and the Add a provider drill-in
11. (#210) Real app check (human)

### Open questions for you
- Close #189 and #190–#198 as superseded once 18.1 lands, or keep them open as references?
