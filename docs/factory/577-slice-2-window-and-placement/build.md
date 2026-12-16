# Build

## Round 1 (slice 2b)

### What changed

- `src-tauri/src/pill.rs`: the stubs filled in (`Which`, `Move`, `Placing`, `flip`, `screen_of`, `pick`, `clamp`, `after_screens`); the `PLACING` lock; the focused-window read through Accessibility (`focused_centre`); `place` now calls `place_on(.., Which::Focused)`, with one short thread per placement and a ticket check on the main thread; `on_screens` and `observe_screens` (observer on the main queue, started in `setup`); the poll's main-thread closure calls `away`.
- `src-tauri/src/lib.rs`: `pill_look_set` places with `Which::Own` only when the Position changed (AC26); the launch places with `Which::Main` (AC49); the `Do::Offer` arm calls `pill::place` (AC50).
- `README.md`, `docs/wiki/product/stories/04-dictation.md` (how it works, one decision), `docs/wiki/product/stories/05-meeting-capture.md` (offer line) (AC42).
- Frozen tests are unchanged; the 14 now pass.

### Gate

- app builds: pass (89 s)
- Rust tests: pass (81 s)
- clippy: pass (136 s); 15 warnings, none in lines this round adds (`src/lib.rs:1363` is an older line)
- frontend types: pass (5 s)
- unit tests: pass (68 s)
- extension tests: pass (1 s)
- UI tests: pass (287 s)

Test counts: Rust 869 -> 883 passed (the 14 frozen tests); UI 585 passed.

<details><summary>Last lines of output</summary>

```
test result: ok. 883 passed; 0 failed; 13 ignored; 0 measured; 0 filtered out
585 passed (4.8m)
```

</details>

Checks of `design.md`: the `spawn`/`Mutex`/`.lock()` diff lines are the one `spawn` in `place_on`, `PLACING` and its short single-statement locks, the one `POLL` lock of `on_screens`, and the three database locks of `lib.rs`; no new `makeKey`, `orderFront`, `activate`, `setFrame` or `setContentSize` in `pill.rs`.

Not run: the `pnpm tauri dev` hand check (a builder can't see the screen or plug in a second screen). Not run, for the owner: the criteria after apply (AC24, AC25, AC37, AC38, AC39, AC44, AC51, AC53), and the hand check of `spec.md` *Risk* on two screens: A5, A11 and A12.

### Left running

None.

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
