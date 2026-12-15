---
tier: high
blocking: [F1, F2]
findings:
  F1: blocking
  F2: blocking
  F3: follow-up
  F4: follow-up
  F5: follow-up
---

## Verdict

Tier: **high**. It matches two high rows and one medium row in `.claude/skills/factory-review/risk.md`:

- *Stored data* (high): `STYLES` in `src-tauri/src/pill.rs` changes which values of `pill_style` it accepts.
- *Concurrency* (high): `src-tauri/src/meeting_session.rs` and `src-tauri/src/session.rs` change, though only in string literals.
- *Shared frontend state* (medium): `src/lib/pillState.ts` and `src/lib/look.ts` are used by the pill and the Settings routes.

Blocking: F1, F2.

- F1: `docs/wiki/product/stories/04-dictation.md` doesn't mention the hidden status element that `context.md` asks for.
- F2: `docs/wiki/product/stories/05-meeting-capture.md` says the Meetings list shows "Writing up notes"; only the pill does.

Follow-ups: [#588](https://github.com/dhruvsaxena1998/myna/issues/588) (F3, F4, F5, and a UI test that fails some of the time).

## Frozen tests

```
AC57 tests/pill-glass-contrast.spec.ts <style>, <setting>: the <state> pill reads over a white desktop: removed
AC75 tests/pill-glass-contrast.spec.ts <style>: the pill draws the same with Liquid Glass on or off: removed
2 of 48 frozen tests changed
```

Both are false alarms, so neither is a finding. The two tests are still in the file (lines 64 and 93), named by template literals, and the script matches the name in `tests.md` as a fixed string. No test file changed since the freeze: `git diff --stat e0153929..989a3c16 -- tests src-tauri/src/*.rs` is empty.

## Spec

The code meets the spec. Every `[reading]` criterion holds: AC6, AC29, AC59, AC60, AC74 and AC80, and AC61 except for F1 and F2. Every changed line traces to a criterion or to a required doc update.

### F1: 04-dictation.md doesn't mention the status element its `context.md` entry asks for
- axis: spec
- where: docs/wiki/product/stories/04-dictation.md:31
- failure: `grep -n "VoiceOver\|status element"` on the page returns nothing. *How it works today* doesn't describe the hidden status element, which says each state once and never the clock.
- impact: the wiki doesn't record how VoiceOver hears the pill — anyone working on the pill's accessibility — each time they read the page
- source: context.md `## Wiki pages`
- ruling: blocking (a wiki update is missing)

### F2: 05-meeting-capture.md says the Meetings list shows "Writing up notes"
- axis: spec
- where: docs/wiki/product/stories/05-meeting-capture.md, the "While Myna writes up a meeting" line
- failure: Only the pill changed (`src/lib/pillState.ts:113`). `src/lib/Meetings.svelte:197` and `src/lib/Meeting.svelte:611` still show "Writing up your notes…".
- impact: the wiki gives wording the app doesn't show — anyone who checks the page against the app — each time they read it
- source: spec-reviewer step 5
- ruling: blocking (a wiki statement is wrong)

## Standards

No `must` rule is broken. R1 to R4 and R7 to R9 hold on the changed lines.

### F3: The same colour values are written in several new CSS rules
- axis: standards
- where: src/lib/Pill.svelte:159, :169, :197 (`#ff453a`); :154, :161 (`#30d158`); :144, :187, :193 (`rgba(255, 255, 255, 0.12)`); :170, :182 (`rgba(255, 255, 255, 0.14)`)
- failure: each value is a literal in 2 to 3 rules, not one custom property
- impact: a retune changes one copy and leaves the others behind — the owner — on a later design change
- source: R12 (should)
- ruling: follow-up (#588)

### F4: `shown()` takes `Record<string, unknown>` and casts it to `Input`
- axis: standards
- where: src/lib/pillState.ts:53-54
- failure: a misspelled key at the call site compiles and reads as `undefined`
- impact: a silent wrong state svelte-check can't catch — a developer — rare
- source: smell baseline
- ruling: follow-up (#588)

### F5: The button sets are strings put together and parsed apart again
- axis: standards
- where: src/lib/pillState.ts:106, :112; src/lib/Pill.svelte:96, :102
- failure: a new key starting with `rec` or `paused` would match the wrong branch
- impact: a wrong button set after a later change — a developer — rare
- source: smell baseline, Primitive obsession
- ruling: follow-up (#588)

## Correctness

No findings. The reviewer ran `node --test tests/pill-state.node-test.mjs` (5 of 5 pass) and the pill, pill-states, meeting and calls specs (572 of 572 on the second run). It checked four things:

- **State picking in `shown()`:** the Ask comes before dictation, the meeting order matches the old chain, and muted never shows with paused.
- **Click rects on the row:** whole HUD for a meeting, the buttons slot for the Ask, none while the pill goes. The observed elements are always in the DOM, and the offsets ignore the slide.
- **Timers and listeners:** each is torn down on change.
- **Older `pill_style` values:** `orb`, `card` and unknown values read as `capsule` in Rust and at the page's three entry points.

One run failed `tests/meeting.spec.ts:240` once, with no cause found in the code. It's filed in #588.

## Manual checks

- AC19 (Capsule beside the prototype): waiting for the screenshots of round 2.
- AC20 (Waveform beside the prototype): waiting for the screenshots of round 2.
- AC53 (Settings preview, both styles, light and dark): waiting for the screenshots of round 2.
