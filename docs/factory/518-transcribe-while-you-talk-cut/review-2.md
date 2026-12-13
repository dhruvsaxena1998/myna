---
tier: high
blocking: []
findings:
  F3: follow-up
  F4: follow-up
---

## Verdict

High, the job's tier. No blocking findings. Follow-ups: [#548](https://github.com/dhruvsaxena1998/myna/issues/548).

Reviewed `21ac4d0c..5d8453a1`, the pack excluded. This round only moves the switch from Listen to Understand (Q45), so its own diff matches no high or medium row of `risk.md`.

## Frozen tests

```
59 frozen tests unchanged
```

## Spec

No findings. The switch is the last row of Understand's Speech-to-text section, shown while voice typing is on. With a failing model list, Understand shows its error state and no switch. Listen has no such row. The four new screenshots match AC6. `README.md` and `04-dictation.md` say Understand.

## Standards

No `must` rule is broken.

### F3: `saveLive` repeats `VoiceShortcut.save`

- axis: standards
- where: `src/routes/settings/+page.svelte:118`, against `src/lib/VoiceShortcut.svelte:44`
- failure: the optimistic update, `voice_set` call and revert are copied; a change to how voice settings save must be made twice.
- source: smell 2 (should)
- ruling: follow-up, #548.

### F4: the row is inline, unlike its sibling components

- axis: standards
- where: `src/routes/settings/+page.svelte:331`
- failure: the page holds the row's save logic and markup. Its description has no `title`, and the switch has no `aria-describedby`, unlike `UnloadAfter`.
- source: smell 8 (should)
- ruling: follow-up, #548.

## Correctness

No findings. `pnpm test:ui`: 500 passed. The reviewer checked:

- the shared `voice` state between Listen and Understand;
- a failed save, which reverts the value and the checkbox;
- the disabled state;
- the row hidden with voice typing off;
- the failing model list;
- keyboard and screen reader access.

## Manual checks

- AC6: passed, signed off by the owner on the four Understand screenshots in `exhibits/` (2026-12-13).
