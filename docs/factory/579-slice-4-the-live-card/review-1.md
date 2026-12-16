---
tier: high
blocking: [F1]
findings:
  F1: blocking
  F2: follow-up
  F3: follow-up
---

## Verdict

Tier high: Stored data (the new `setting` key `pill_live_text`, `src-tauri/src/pill.rs`), with IPC (`pill_look_set` takes `live_text`; `pill-look` and `pill_look_get` carry it) and Shared frontend state (`src/lib/pillState.ts`) at medium.

Blocking: F1.

- F1: the wiki's source links of #518 sit on the bullet of the new switch, and the bullet of the lines event lost them.

No follow-up issue: F2 and F3 go to the builder with F1 in round 2, by the owner's standing rule to fold quality fixes into one pass.

Reviewed: `a4cdc68b..96d5b010`.

## Frozen tests

`node scripts/frozen-tests.mjs`: `23 frozen tests unchanged`.

## Spec

The restatement matches Q1. Each `[test]` criterion (AC1 to AC17, AC20 to AC25) has the test `tests.md` names. AC18: `storage.rs`, `session.rs`, `chunks.rs`, `dictation.rs` and `voice.rs` have no changed line. Every changed line traces to a criterion. `README.md` is updated.

### F1: The wiki's #518 source links moved from the lines-event bullet to the end of the new switch's bullet

- axis: spec
- where: docs/wiki/product/stories/04-dictation.md:62-63
- failure: The bullet about the `dictation-lines` event now cites only the spec of #579. The links to #518's spec and Q1, which are about the lines event and the id, sit as a second bracket at the end of the bullet about "Show your words as you talk", which they say nothing about.
- impact: a reader who follows the page's sources is sent to #518 Q1 for the switch, and finds no source for the lines event — the owner — normal use
- source: spec.md, *What changes*, the docs; `AGENTS.md`, *Shipping* (the review blocks on a wiki update that is wrong)
- ruling: blocking. Read at lines 62 and 63: the second bracket is on the switch's bullet.

## Standards

### F2: The card's 400px width is written in two rules of Pill.svelte

- axis: standards
- where: src/lib/Pill.svelte:146, src/lib/Pill.svelte:157
- failure: `.hud.carded { min-width: 400px; }` and `.card { … width: 400px; … }`. R12: "A CSS value written in more than one rule of a file is set once as a custom property and read with `var()`".
- impact: a later change of one width and not the other cuts the card or leaves the pill wider than it — the builder — rare
- source: R12 (should)
- ruling: follow-up. A `should` rule; fixed with F1 in round 2.

### F3: The type of the `dictation-lines` payload is written out twice on the pill page

- axis: standards
- where: src/routes/pill/+page.svelte:57, src/routes/pill/+page.svelte:194
- failure: the same object type appears in the `$state` and in the `listen` call; a field added to the event needs both changed.
- impact: one copy is updated and not the other when the event changes — the builder — rare
- source: Duplicated code (smell)
- ruling: follow-up. A smell; fixed with F1 in round 2.

## Correctness

No findings.

## Manual checks

- AC19: waits for the owner's sign-off of the five screenshots in `exhibits/`.
