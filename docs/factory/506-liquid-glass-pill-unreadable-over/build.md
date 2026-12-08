## Round 1

The gate passes. With Liquid Glass on, the pill's fill now runs from 0.63 dark at Glass opacity 0 to 0.9 at 100, and all 28 cases of the loop are green (18 red before the fix, 21 red with the extended test).

### What changed

- `src/routes/pill/+page.svelte`: the `html[data-liquid]` fill of `.ask` and `.spot .hud` is now `rgba(28,28,30, calc(.63 + var(--frost, .5) * .27))`, with the comment above `.spot .hud` saying what the floor is for. A new rule turns the dictation key's letters white under Liquid Glass (pill page only, so Settings' previews keep grey keys).
- `tests/pill-glass-contrast.spec.ts`: a seventh state (the transcribe question), the 4.5:1 bar for main words straight on the fill and 3:1 for everything else (Q5, Q9), the fill check (AC4, AC8), the transcribe question's words (AC6) and the key's colour (AC9). Header comment updated.
- `tests/pill.spec.ts`: the Liquid Glass test expected the old clear fill (`rgba(28, 28, 30, 0)`) at the default Glass opacity, which AC8 replaces. It now expects the tint floor at 50, `rgba(28, 28, 30, 0.765)`. This was the gate's one failure in the first run.
- `docs/wiki/product/stories/01-app-shell.md`: one line on the tint floor under *How it works today*, and a decision on why the clear end isn't fully clear (AC13).
- `docs/factory/506-liquid-glass-pill-unreadable-over/exhibits/`: the meeting-detected pill over white with Liquid Glass at frost 0 and 100 (AC10). Taken with a throwaway Playwright script, not committed.

### Defaults taken

None.

### Oath

1. **Architecture:** only CSS in the pill window's page changed. `look.ts` still sets `--frost` (0 to 1) and `html[data-liquid]` from the `look` setting; the two Liquid Glass rules in `src/routes/pill/+page.svelte` read `--frost` into the alpha of the `.hud` and `.ask` fill. The native `NSGlassEffectView` (`src-tauri/src/look.rs`, `glass()`) sits behind the page as before, unchanged. No command, event or stored value changed.
2. **Why this approach:** the formula comes from Q1 (a) and Q4 (a). Regular glass (Q1 b) measured 2.06:1 over white; dark words (c) need Screen Recording; raising only the default (d) leaves saved values of 50 or below unreadable. `--hud-bg` was not reused because it is a fixed 0.74 and turns solid without `backdrop-filter` (Q10). The key rule lives in the pill page rather than `Pill.svelte` so Settings' previews don't change (Q6).
3. **Assumptions:** that the native glass never makes the backdrop lighter than white. The test models the glass as letting white through unchanged, the worst case; if the real glass brightened it, words could fall under their bar. That WebKit in the app evaluates `calc()` inside `rgba()` alpha the same as Playwright's WebKit, as the old formula already relied on.
4. **Races & failure:** none: it is a stylesheet rule. A change of Glass opacity re-evaluates the custom property at once, as before. Nothing is stored, so an older or newer Myna reads the same `frost` value and simply draws its own fill.
5. **Proof:** `pnpm exec playwright test tests/pill-glass-contrast.spec.ts`: 28 passed (before the fix: 21 failed, 7 passed, every Liquid Glass case red). At frost 0 the main words log 4.54, grey words 3.2, button words 3.43, the key 3.43. `pnpm exec playwright test tests/look.spec.ts`: passes unchanged (AC12). `pnpm gate`: all seven checks pass, 462 UI tests.
6. **Blast radius:** only the pill window with Liquid Glass on: every pill state and the ask bar get darker. The pill without Liquid Glass keeps `--hud-bg` (the control asserts 0.74). The Settings window's own Liquid Glass rules and its pill previews are untouched. `tests/pill.spec.ts` had one assertion of the old clear fill, updated.
7. **Not tested:** the hand check on macOS 26 over a real white window was not done; the native glass's real effect (H5 of the diagnosis) stays unmeasured. Dictation styles other than capsule (orb, wave, card) and sub-states (writing, paused, failed) are not their own cases; they share the same fill rule.

### Gate

- app builds: pass (29s)
- Rust tests: pass (35s)
- clippy: pass (15s), no Rust change, so no new warnings
- frontend types: pass (4s)
- unit tests: pass (31s)
- extension tests: pass (0s)
- UI tests: pass (89s); the first run failed on `tests/pill.spec.ts:176` (the old clear fill), fixed above
- tests: Rust 627 -> 627, unit 66 -> 66, extension 30 -> 30, UI 458 -> 462 (the loop 24 -> 28)

<details><summary>app builds</summary>

```
warning: method `is_clean` is never used
  --> src/voice.rs:72:12
warning: `myna` (lib) generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.43s
       Built application at: src-tauri/target/debug/myna
app builds: pass (29s)
```
</details>

<details><summary>Rust tests</summary>

```
test result: ok. 627 passed; 0 failed; 12 ignored; 0 measured; 0 filtered out; finished in 7.73s
   Doc-tests myna_lib
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Rust tests: pass (35s)
```
</details>

<details><summary>clippy</summary>

```
warning: `myna` (lib) generated 10 warnings (run `cargo clippy --fix --lib -p myna -- ` to apply 6 suggestions)
warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.21s
clippy: pass (15s)
```
</details>

<details><summary>frontend types</summary>

```
COMPLETED 301 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
frontend types: pass (4s)
```
</details>

<details><summary>unit tests</summary>

```
ℹ tests 66
ℹ pass 66
ℹ fail 0
unit tests: pass (31s)
```
</details>

<details><summary>extension tests</summary>

```
ℹ tests 30
ℹ pass 30
ℹ fail 0
extension tests: pass (0s)
```
</details>

<details><summary>UI tests</summary>

```
  ✓  458 tests/pill.spec.ts:176:1 › Liquid Glass: the glass follows the drawn pill, its corners, and whether it shows (300ms)
  ✓  459 tests/pill.spec.ts:188:1 › Liquid Glass: a new tint re-dresses the glass, and turning it off takes the glass away (256ms)
  ✓  460 tests/pill.spec.ts:201:1 › Ask how it went: 👍 says thanks, 👎 offers Fix it, and only the buttons take the mouse (370ms)
  ✓  461 tests/pill.spec.ts:226:1 › a new dictation clears the question (266ms)
  ✓  462 tests/pill.spec.ts:235:1 › the question goes away by itself; hovering the buttons holds it 8 s at most, and leaving lets it go (465ms)

  462 passed (1.5m)
UI tests: pass (89s)
gate passed
```
</details>

<details><summary>The loop, before and after (AC7)</summary>

```
before the fix, test as committed by the diagnosis: 18 failed, 6 passed
before the fix, extended test: 21 failed, 7 passed (every Liquid Glass case red, the control green)
after the fix: 28 passed
[506] frost 0 dictation: Listening=4.54, Release ⌥Space to paste=3.2, ⌥=3.43, Space=3.43 (fill rgba(28, 28, 30, 0.63))
[506] frost 0 meeting detected: .live dot=2.45, Meeting detected=4.54, Call in Chrome=3.2, Start notes=15.63, icon in Dismiss=3.2 (fill rgba(28, 28, 30, 0.63))
[506] frost 0 transcribe question: Transcribe:=4.54, Local=15.63, OpenAI=3.43, Sends audio off this Mac=3.46, · 10 s=3.2, 10 s=3.2 (fill rgba(28, 28, 30, 0.63))
[506] frost 0 ask bar: icon in pill=4.54, Added where you were typ=4.54, icon in Good dictation=3.2, icon in Bad dictation=3.2 (fill rgba(28, 28, 30, 0.63))
```
</details>

Hand check (design.md): not done.

### Left running

None.
