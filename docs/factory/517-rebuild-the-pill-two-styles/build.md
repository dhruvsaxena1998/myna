# Build

## Round 2

### What changed

- `src-tauri/src/look.rs` (F3): `glass` read its views back from `view.subviews()`, where a view added `Below` nothing comes first, so the list ran against the rects and a reused view went behind another element. New `in_rect_order` reverses the list, so view i stays behind rect i on every call; `glass` reads its views through it. The new test `a_glass_view_stays_behind_its_rect_from_call_to_call` models the subview list (a new view goes to the back, as AppKit does) over a make, a repeat, a shrink and a grow; it was red before the fix (`[2, 1, 0]` against `[0, 1, 2]`) and is green after. Only the ordering is tested: the AppKit calls themselves can't run without a window, so that the real glass stays still is part of AC45's check at the apply.
- No frozen test changed.

### Gate

- app builds: pass (17 s)
- Rust tests: pass (65 s)
- clippy: pass (15 s)
- frontend types: pass (5 s)
- unit tests: pass (66 s)
- extension tests: pass (1 s)
- UI tests: pass (109 s)

Tests: Rust 811 -> 812 passed (the new one), unit 124, UI (Playwright) 513 passed, unchanged.

<details><summary>Last lines of the gate output</summary>

```
[WebServer] 
  ✓  502 tests/voice.spec.ts:787:1 › transcribe while you talk is on Understand and greyed out for a model that can't use it (2.3s)
  ✓  492 tests/pill.spec.ts:182:1 › hold mode never counts down (9.6s)
  ✓  503 tests/pill.spec.ts:200:1 › Liquid Glass: the glass rects are the pill, the thumbs segment and the meeting pill (1.7s)
  ✓  504 tests/pill.spec.ts:245:1 › Liquid Glass: the pill's glass rect stays when the thumbs buttons appear (813ms)
  ✓  505 tests/pill.spec.ts:264:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (1.3s)
  ✓  506 tests/pill.spec.ts:281:1 › the rects follow a new Position and a new style (521ms)
  ✓  507 tests/pill.spec.ts:305:1 › the pill page reports only pill_frame (579ms)
  ✓  508 tests/pill.spec.ts:318:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (423ms)
  ✓  509 tests/pill.spec.ts:343:1 › a new dictation clears the question (268ms)
  ✓  510 tests/pill.spec.ts:352:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (522ms)
  ✓  511 tests/pill.spec.ts:377:1 › the thumbs buttons are inside the click rects (1.2s)
  ✓  512 tests/pill.spec.ts:398:1 › no click rect when the pill has no buttons or has gone (5.2s)
  ✓  513 tests/pill.spec.ts:422:1 › a quick run of states ends with the thumbs buttons inside the click rects (496ms)

  513 passed (1.8m)
UI tests: pass (109s)
gate passed
the pass is not recorded: the tree has changes that are not committed (git status --porcelain)
exit 0
```

</details>

### Left running

None.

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
