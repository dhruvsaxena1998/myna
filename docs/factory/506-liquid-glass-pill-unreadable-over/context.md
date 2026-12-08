# Context

- [Issue #506](https://github.com/dhruvsaxena1998/myna/issues/506): the job. The meeting-detected pill vanishes over a light window with Liquid Glass on.
- [`questions.md`](questions.md): the authority. Q1 keeps a dark tint at every slider position. Q2 covers every pill state and the ask bar. Q3 keeps the slider's labels. Q4 sets the bar and the fill (0.63 to 0.9). Q5 and Q6 are open and not blocking.
- [`research/diagnosis.md`](research/diagnosis.md): the confirmed cause, the contrast numbers, the minimised repro and which states share the clear fill.
- [`research/glass-probe.swift`](research/glass-probe.swift): the native glass probe. It measures only the glass, so it is evidence for the cause, not a check of the fix.
- [`src/routes/pill/+page.svelte`](../../../src/routes/pill/+page.svelte): the two `html[data-liquid]` fill rules at the end of `<style>` (`.ask`, line 305; `.spot .hud`, line 318) are what the job changes. The `actions` snippet (line 233) holds the buttons whose words sit on `--hud-fill`. `shown` (line 41) picks the meeting pill's state, the transcribe question included.
- [`src/lib/Pill.svelte`](../../../src/lib/Pill.svelte): the `.hud` and its words, `.sub` in `--hud-2`, and `kbd` on `--hud-fill` (line 164). Settings previews use it too, which is why the job doesn't change it.
- [`src/lib/look.ts`](../../../src/lib/look.ts): sets `--frost` from 0 to 1 and `data-liquid`. The job reads it and doesn't change it.
- [`src/lib/Experimental.svelte`](../../../src/lib/Experimental.svelte): the Glass opacity slider and its "Clear" and "Tinted" ends, kept by Q3.
- [`src/lib/meetings.ts`](../../../src/lib/meetings.ts): `SttAsk`, the payload of the transcribe question that the test emits.
- [`src/lib/HostPill.svelte`](../../../src/lib/HostPill.svelte): the off-device badge the transcribe question shows.
- [`design/tokens.css`](../../../design/tokens.css), line 101: `--hud-bg` (alpha 0.74), `--hud-fg`, `--hud-2`, `--hud-fill` and the caution colours the contrast numbers use.
- [`src-tauri/src/look.rs`](../../../src-tauri/src/look.rs): `glass()` sets up the pill's `NSGlassEffectView` (Clear, DarkAqua). Not changed: Q1 (b) is out.
- [`tests/pill-glass-contrast.spec.ts`](../../../tests/pill-glass-contrast.spec.ts): the loop, committed red by the diagnosis.
- [`tests/look.spec.ts`](../../../tests/look.spec.ts), line 167: the tests of the slider, which must pass unchanged.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): no *High* or *Medium* row matches, so the tier is low.
- [`AGENTS.md`](../../../AGENTS.md), *Compatibility*: the `frost` setting keeps its name and meaning; the job doesn't touch it. *Shipping*: the wiki page changes in the same commit.
- [`docs/wiki/README.md`](../../wiki/README.md), *Page format*: the form of the wiki page.
- ADRs: none relates. The job decides nothing an ADR records.
- [`GLOSSARY.md`](../../../GLOSSARY.md): has no entry for the pill's look. The job adds no term.

## Wiki pages

The issue has no milestone. Liquid Glass and its Glass opacity slider are recorded on the app shell page.

- `docs/wiki/product/stories/01-app-shell.md`: the Glass opacity line says the pill keeps a dark tint behind its words even at the clear end, so it reads over a light window; a new decision says why the clear end isn't fully clear (Clear and Regular glass both stay light over white, 1.31:1 and 2.06:1), with Q1 and Q4 as the reasons

## Glossary

| Word | Meaning |
|---|---|
| Liquid Glass | The experimental setting (macOS 26 or later) that puts macOS's own glass, `NSGlassEffectView`, behind the pill and the Settings window. While it is on, the page sets `html[data-liquid]`. |
| Glass opacity | The slider under Liquid Glass, 0 ("Clear") to 100 ("Tinted"), default 50. Stored as `frost`; the page reads it as `--frost`, 0 to 1. It sets the pill's own fill, not the glass. |
| Tint floor | The darkest the pill's fill is at Glass opacity 0 with Liquid Glass on: `rgba(28,28,30,0.63)`. |
| Pill fill | The background of the pill's `.hud` (and of the ask bar), behind its words and above the native glass. |
| Main words | Words in `--hud-fg` (`#F5F5F7`), straight on the pill fill. Held to 4.5:1 over white. |
| Grey words | Words in `--hud-2` (`--hud-fg` at 0.72). Held to 3:1 over white. |
| Button words | Words inside a button or key with its own light fill (`--hud-fill`). Held to 3:1 over white ([Q5](questions.md)). |
| Ask bar | The thumbs and "Fix it" bar beside the dictation pill after a paste (`.ask`). |
| Transcribe question | The meeting pill's state that asks Local or the provider after a stop (`stt-ask`, #478). |
| Loop | The test the diagnosis committed, `tests/pill-glass-contrast.spec.ts`: each pill state over a white desktop, with Liquid Glass off and at frost 0, 50 and 100. |
