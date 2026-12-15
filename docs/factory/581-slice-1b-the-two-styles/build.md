# Build

## Round 1

Status: blocked. Six frozen tests fail, and all six are wrong, not the build. Three defects, below. Everything else passes: the Rust tests, `pnpm check`, `pnpm test:unit` and 566 of 572 UI tests, including every other row of `tests.md`.

### Frozen tests I think are wrong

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

Not done: the screenshots of AC19, AC20 and AC53 for `exhibits/`, and the by-eye comparison in `pnpm tauri dev` (the build stops on the blocked tests; AC45, AC46 and AC50 are for after apply).

### Gate

- app builds (`pnpm tauri build --debug --no-bundle`): pass, 99 s.
- Rust tests: pass, about 1 min of test time after the build, 815 passed, 13 ignored.
- clippy: pass, 109 s, 13 warnings in `ai.rs`, `agent.rs`, `echo.rs`, `markdown.rs`, `rules.rs`, `folders.rs`, `download.rs` and `lib.rs`, none in a file this job changed. It ran under `mise x sccache@0.21.0`: the plain `cargo clippy` stops in the `transcribe-cpp-sys` build, because the `sccache` shim has no version set in this worktree.
- frontend types (`pnpm check`): pass, 5 s, 0 errors, 0 warnings.
- unit tests (`pnpm test:unit`): pass, 64 s, 129 tests. `tests/pill-state.node-test.mjs` was red on the stub.
- extension tests (`pnpm test:extension`): pass, under 1 s.
- UI tests (`pnpm test:ui`): fail, 287 s, 566 passed, 6 failed: the six above. `tests.md` counted 35 red before the build.

<details><summary>UI check, last lines</summary>

```
  6 failed
    tests/calls.spec.ts:85:1 › the default on the Endpoint highlights the provider, and one on this Mac stays on this Mac
    tests/pill-glass-contrast.spec.ts:64:5 › wave, control, Liquid Glass off: the Listening pill reads over a white desktop
    tests/pill-glass-contrast.spec.ts:64:5 › wave, Liquid Glass at frost 0: the Listening pill reads over a white desktop
    tests/pill-glass-contrast.spec.ts:64:5 › wave, Liquid Glass at frost 50: the Listening pill reads over a white desktop
    tests/pill-glass-contrast.spec.ts:64:5 › wave, Liquid Glass at frost 100: the Listening pill reads over a white desktop
    tests/pill.spec.ts:92:1 › Cleaning up…, then Added; a fallback says why and stays up longer than Added
  566 passed (4.8m)
```

</details>

### Left running

None.
