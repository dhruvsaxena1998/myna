# Build

## Round 2

Status: the two blocking review findings are fixed in the wiki, and the screenshots of AC19, AC20 and AC53 are in `exhibits/`. No code changed.

### What changed

- `docs/wiki/product/stories/04-dictation.md`: *How it works today* has a line on the hidden status element: it says each state's label and detail once, never the clock, a countdown or the trace; whether VoiceOver speaks it from the pill's panel is checked on a build (F1).
- `docs/wiki/product/stories/05-meeting-capture.md`: the write-up line says the pill shows "Writing up notes" and the Meetings list "Writing up your notes…", as `Meetings.svelte` and `Meeting.svelte` still do (F2).
- `exhibits/pill-capsule-dictation-dark.png`, `pill-capsule-meeting-dark.png`, `pill-wave-dictation-dark.png`, `pill-wave-meeting-dark.png` (AC19, AC20): each fixture row of this build beside the prototype's same state, from `/prototype-pill` on `origin/prototype/pill-motion` (a164b2bc), both in headless WebKit at 2x, Reduce Motion on, dark. A row the prototype has no state for is shown alone: Paused with Stop?, a muted recording with Stop?, and the three Ask rows after Added without cleanup. The muted recording is added to the fixture's rows and has a prototype state.
- `exhibits/settings-voice-typing-pill-{capsule,wave}-{light,dark}.png` (AC53): Settings > Listen > Pill with the preview in each style and theme.

Read from the sheets, against *Where the prototype is not the source*:

- Sizes, corners, type, icons and the row's slots match in every row. The differences are the listed ones: the sample data (the prototype's simulated level gives its trace and bars height and the glyph's wave an amplitude; the fixture has no mic level, so this build shows dots, a flat trace and a flat glyph wave; the clock, the Call ended and Transcribe countdowns and the percentage are the prototype's simulated numbers), the Error, Notes failed and provider rows (the fixture's own words and provider name), the Off Mac chip and the Stop? button's red, which is a little darker than the prototype's `#ff453a` (it is the contrast fix of `build.md` round 1).
- One thing outside the spec, seen while shooting, and not changed: `.b:hover:not(:disabled)` in `src/lib/Pill.svelte:189` has more weight than `.b.danger`, so Stop? turns grey while the mouse is on it. The prototype has no hover state. The sheets were shot with the mouse away. Whether that is wanted is for the owner.

### Gate

gate: no code changed since round 1 (989a3c16), whose gate passed. This round changes two wiki pages, `build.md` and eight PNGs. `git diff 989a3c16 HEAD -- src src-tauri tests` is empty.

### Left running

None.

## Round 1

Status: the gate passes. The first run failed on six frozen tests that were wrong, not the build (three defects, below). The owner ruled them wrong in `questions.md` Q27, the test writer fixed and re-froze them, and the whole gate passed on the rerun (*Gate*).

### Frozen tests I thought were wrong (fixed under Q27)

1. **`tests/pill-glass-contrast.spec.ts:88`, four tests** (`wave, control, Liquid Glass off: the Listening pill reads over a white desktop`, and the same at frost 0, 50 and 100). The line `if (name === "Listening") await expect(page.locator(".spot.on .hud kbd").first()).toHaveCSS(...)` runs in both styles. In Waveform, Listening has no detail slot, so no keycaps (spec: AC8, the table's *Waveform* paragraph, "Listening shows no hint"). AC75 says the keycap clause is for Capsule only, and AC57's text names no keycaps. The test waits 5 s for a `kbd` that the spec says is not there. Fix: run that line for `style === "capsule"` only.
2. **`tests/calls.spec.ts:94`**, `the default on the Endpoint highlights the provider, and one on this Mac stays on this Mac`. The second question is `ask(page, now + 10_000, { off: false })`. Its `default` is `"local"` (the helper's default), yet the test expects a button named exactly `Whisper, default`. By AC49 the provider's name gets ", default" only when the Endpoint is the default; with Local the default it is `Local, default` and `Whisper`. The test must send `{ default: "endpoint", off: false }` to mean what its comment says (no chip for an Endpoint on this Mac).
3. **`tests/pill.spec.ts:92`**, `Cleaning up…, then Added; a fallback says why and stays up longer than Added`. After the fallback it calls `settle(page)`, then `page.clock.runFor(2500)`, then expects the pill to still show. With `page.clock.install()` the page's clock also runs in real time: a probe of `settle` after a fallback event measured 212 ms of page time. 212 + 2500 is more than the 2.6 s of AC26, so the pill has gone by then, for any build that keeps AC26. Fix: run `runFor` from the fallback event (no `settle` before it), or use `runFor(2300)`.

None of the three is a spec question; each changes only the test. Re-freeze with these fixed and the gate's UI check passes.

### What changed

- `src-tauri/src/pill.rs`: `STYLES` is `["capsule", "wave"]`.
- `src-tauri/src/meeting_session.rs`, `src-tauri/src/session.rs`: the words of Myna's own pill warnings, as the spec's table has them (the notification keeps its words).
- `src/lib/pillState.ts`: the types, `style()`, `shown()`, `slots()`, `words()`, in place of the stubs.
- `src/lib/PillSlot.svelte` (new), `src/lib/Pill.svelte` (rewritten): the shell and the row of five slots, both styles, with the fill in the component and no rule that reads `--frost` or `data-liquid`.
- `src/routes/pill/+page.svelte`: one pill, the events and timers of today, `shown()`, the status element, `measure()` on the new row with an empty `glass`. The page's clock tick is 100 ms (was 250), so the last-30-s countdown shows the new second at once (the frozen test of AC26/AC48 reads it right after `settle`).
- `src/lib/PillLook.svelte`, `src/routes/settings/+page.ts`, `src/routes/settings/+page.svelte`: the two styles, the preview as the same component, types from `pillState.ts`.
- `src/lib/Experimental.svelte`: the Liquid Glass description. `src/lib/look.ts`: a stale comment.
- Docs: `README.md`, `DESIGN.md` (HUD pill, Liquid Glass), ADR 0008 (the glass list line), `docs/index.html` and `docs/settings.html` (two styles, the switch's words), the wiki pages `04-dictation.md`, `05-meeting-capture.md` and `01-app-shell.md`. `src-tauri/src/lib.rs:544` has a comment about glass that I left (AC74).

Colours that differ from the prototype (design.md, *Where the prototype is not the source*):

- The Off Mac chip: fill `rgba(0, 0, 0, 0.28)` with `--hud-fg` words, in place of the prototype's `rgba(255, 255, 255, 0.18)` fill and `rgba(255, 255, 255, 0.85)` words. The prototype's chip is under 4.5:1 on the blue and on the grey button; the new one passes the 4.5:1 floor of `tests/pill-glass-contrast.spec.ts` on both.
- The detail and the time use `--hud-2` (`rgba(245, 245, 247, 0.72)`), not the prototype's `.62`. The check's green `#30d158` and the warning's `#ffd60a` stay: they pass 3:1 on the fixed fill.

Not done: the screenshots of AC19, AC20 and AC53 for `exhibits/`, and the by-eye comparison in `pnpm tauri dev` (AC45, AC46 and AC50 are for after apply).

### Gate

Run again after the owner's Q27 ruling and the three fixed, re-frozen test files (`tests/pill-glass-contrast.spec.ts`, `tests/calls.spec.ts`, `tests/pill.spec.ts`). No code changed in this run: the six tests were wrong, not the build. All seven checks pass.

- app builds (`pnpm tauri build --debug --no-bundle`): pass, 35 s.
- Rust tests: pass, 65 s, 815 passed, 13 ignored (same as before).
- clippy: pass, 16 s, 13 warnings in `ai.rs`, `agent.rs`, `echo.rs`, `markdown.rs`, `rules.rs`, `folders.rs`, `download.rs` and `lib.rs`, none in a file this job changed. It ran under `mise x sccache@0.21.0`: the plain `cargo clippy` stops in the `transcribe-cpp-sys` build, because the `sccache` shim has no version set in this worktree.
- frontend types (`pnpm check`): pass, 4 s, 0 errors, 0 warnings.
- unit tests (`pnpm test:unit`): pass, 64 s, 129 tests.
- extension tests (`pnpm test:extension`): pass, 1 s.
- UI tests (`pnpm test:ui`): pass, 281 s, 572 passed, 0 failed. Before: 566 passed, 6 failed.

Test counts: Rust 815, unit 129, UI 572 passed.

<details><summary>UI check, last lines</summary>

```
  ✓  570 tests/pill-states.spec.ts:396:1 › the buttons keep today's tooltips (1.9s)
  ✓  571 tests/pill-states.spec.ts:421:1 › a pill that goes shows no button (5.8s)
  ✓  572 tests/pill-states.spec.ts:474:1 › Myna's own error and warning texts show in full (6.9s)

  572 passed (4.7m)
```

</details>

### Left running

None.
