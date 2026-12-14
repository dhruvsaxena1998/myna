# Build

## Round 1

### What changed

- `src-tauri/src/pill.rs`: `pill_frame` replaces `pill_hit`. The poll's state (`Poll`: rects and `polling`) with `set`, `pass`, `over` and `hover`; the thread `poll`; `inside` stays and `over` uses it. The look in memory (`LOOK`, `remember`). The stubs are now real code.
- `src-tauri/src/look.rs`: `glass` keeps the views that stay when the count changes: it removes only the extra views and adds only the missing ones, and fades in only the new ones.
- `src-tauri/src/lib.rs`: `pill::pill_frame` in `generate_handler!` in place of `pill::pill_hit`; setup and `look_set` fill the look in memory (the database lock is dropped first).
- `src/lib/pillFrame.ts`: new. `rect`, `glassRect`, `reporter`.
- `src/routes/pill/+page.svelte`: `hit`, `slid`, `syncGlass`, their effects and the two `ontransitionend` handlers go. `measure()`, one reporter, one effect for what moves an element and one `ResizeObserver` effect take their place. The `look` listener asks for a forced send. The call passes `{ hits, glass }` as literal keys so `tests/commands.node-test.mjs` can read them.
- `tests/tauri.ts`: `pill_hit` leaves the default answers (AC44). No frozen test changed.
- Docs: `docs/adr/0008-pill-reports-its-rects-in-one-message-per-frame.md`; `04-dictation.md` (Code line, how it works, decision); `01-app-shell.md` (how it works, decision); `docs/wiki/testing/coverage.md` (`pill_frame`). `README.md` doesn't change: no feature is added or changed.
- AC45 and AC46 (the glass doesn't fade, no glass edge, buttons work in each style) are `[after apply]`; I did not run `pnpm tauri dev` by eye, so A13's edge check is still open for the apply.

### Gate

- app builds: pass (31 s)
- Rust tests: pass (62 s)
- clippy: pass (14 s)
- frontend types: pass (5 s)
- unit tests: pass (67 s)
- extension tests: pass (1 s)
- UI tests: pass (107 s)

Tests: Rust 811 passed (3 of them were red stubs), unit 124, UI (Playwright) 513 passed after; before the build 17 frozen tests were red.

<details><summary>Last lines of the gate output</summary>

```
frontend types: pass (5s)
gate: unit tests: pnpm test:unit
unit tests: pass (67s)
gate: extension tests: pnpm test:extension
extension tests: pass (1s)
gate: UI tests: pnpm test:ui
UI tests: pass (107s)
gate passed
```

</details>

The first gate run failed on `tests/commands.node-test.mjs` (the page passed `frame` as one variable, whose keys the check can't read); fixed with literal keys and the whole gate re-run.

### Left running

None.
