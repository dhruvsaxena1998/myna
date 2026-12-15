# Build

## Round 1

### What changed

- `src-tauri/tauri.conf.json`: the `pill` window is 496 × 186 (AC1).
- `src/routes/pill/+page.svelte`: the `.spot` offsets are 8 px from the window's edge, with a comment naming `MARGIN` (AC4, AC5).
- `src-tauri/src/pill.rs`: `MARGIN`, `GAP_BOTTOM`, `GAP_RIGHT`, `GAP_TOP`, the pure `frame` (its `#[allow(dead_code)]` and `todo!()` gone), and `place` calling it and setting only the origin; the doc comment of `place` corrected (AC2, AC15 to AC17, AC23, AC43). The two older pointer tests move to a 496 × 186 window, with points that still fall inside and outside the rects.
- `tests/pill.spec.ts`, `tests/pill-states.spec.ts`, `tests/calls.spec.ts`: viewport 496 × 186 in place of 720 × 100; `tests/pill.spec.ts:162` expects 8 points; the bound at `:366` names 496 and 186 (AC14).
- `docs/wiki/product/stories/04-dictation.md`: a *How it works* line and a *Decision* for the fixed window, and the **Code:** line gains `tauri.conf.json` and the two new test files (AC42).
- Frozen tests are unchanged. `README.md` is unchanged, as `design.md` says.

### Gate

- app builds: pass (113 s)
- Rust tests: pass (66 s)
- clippy: pass (135 s)
- frontend types: pass (5 s)
- unit tests: pass (67 s)
- extension tests: pass (1 s)
- UI tests: pass (302 s)

Test counts: Rust 865 -> 869 passed (the four new `frame` tests); node unit tests 130 passed (AC1's test among them); UI 585 passed.

<details><summary>Last lines of output</summary>

```
test result: ok. 869 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out
app builds: pass (113s) / Rust tests: pass (66s) / clippy: pass (135s) / frontend types: pass (5s)
unit tests: pass (67s) / extension tests: pass (1s)
  585 passed (5.0m)
UI tests: pass (302s)
```

</details>

Checks of `design.md`: no `720` that means the window remains in the listed files; no `setFrame`, `setContentSize` or `set_size` call on the pill's window (only `look.rs`'s glass view); the diff adds no `spawn`, `thread::`, `Mutex` or `.lock()` line to `pill.rs`; no file of *Not in this slice* changed.

Not verified: the `pnpm tauri dev` check of `design.md` (each Position with a dictation, the meeting pill's Stop button and its drag). A builder can't see the screen. The owner should check it by hand; the Playwright specs and the pure `frame` tests cover the page and the arithmetic, not AppKit's real window.

### Left running

None.
