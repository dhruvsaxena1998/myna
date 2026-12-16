# Build

## Round 2

### What changed

- `docs/wiki/product/stories/04-dictation.md` (F1): the `dictation-lines` bullet cites the spec of #518 and its Q1 beside the spec of #579; the "Show your words as you talk" bullet has no #518 bracket.
- `src/lib/Pill.svelte` (F2): the card's width is the custom property `--card-w: 400px` on `.hud`, read by `.hud.carded` and `.card` with `var()`.
- `src/routes/pill/+page.svelte` (F3): the event's type is named `LiveLines` once and used for `live` and the `dictation-lines` listener.
- No frozen test changed; no behaviour change, so no new test.

### Gate

- app builds: pass, 39 s
- Rust tests: pass, 68 s
- clippy: pass, 16 s; 13 warnings, none in a changed file
- frontend types: pass, 6 s
- unit tests: pass, 76 s
- extension tests: pass, 0 s
- UI tests: pass, 317 s

Test counts: Rust 884 -> 884, unit 152 -> 152, extension 30 -> 30, UI 606 -> 606.

<details><summary>Last lines of each check</summary>

```
build: Built application at: .../src-tauri/target/debug/myna (exit 0)
rust: test result: ok. 884 passed; 0 failed; 13 ignored
clippy: warning: `myna` (lib test) generated 13 warnings (9 duplicates)
check: COMPLETED 312 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
unit: ℹ pass 152, fail 0
extension: ℹ pass 30, fail 0
ui: 606 passed (5.3m)
```

</details>

### Left running

None.

## Round 1

### What changed

- `src-tauri/src/pill.rs`: `Look.live_text`, read with `read_switch("pill_live_text", true)`; `set_look` writes it last, after the style and Position.
- `src-tauri/src/lib.rs`: `pill_look_set` takes `live_text` and sends it in `pill-look`.
- `src/lib/pillState.ts`: `Look.live_text?`, `id?` on the `listening` state.
- `src/lib/Pill.svelte`: `.hud` is the outer box, the row is `.strip` inside it; the card, the dots, the props `lines`, `more`, `below`.
- `src/routes/pill/+page.svelte`: the `dictation-lines` listener, the held lines, `seen` (no card until a look arrives), the props passed to `Pill`.
- `src/lib/PillLook.svelte`: the row "Show your words as you talk" (not rendered when `showLive` is false); `save` always sends `{ style, place, liveText }` and tells the Settings page the saved look.
- `src/routes/settings/+page.svelte`: keeps the saved pill look (`pillLook`), passes `showLive`; "Transcribe while you talk" is drawn only for a model that can do it.
- `tests/commands.node-test.mjs`: the `PillLook.svelte` entry leaves `UNREAD`, as `design.md` says.
- `README.md`, `docs/wiki/product/stories/04-dictation.md`: the card, the new switch, when each switch shows; the **Code:** line.
- `docs/factory/579-slice-4-the-live-card/exhibits/`: the five screenshots of AC19, from the Playwright page.
- No frozen test changed. No line of `session.rs`, `chunks.rs`, `dictation.rs`, `voice.rs` or `storage.rs` changed (AC18).

One bug on the way, fixed before it was committed: the card's derived value read `live?.id === cur.id`, which is true when both are undefined; it now requires `live !== null`.

### Gate

- app builds: pass, about 3 min
- Rust tests: pass, 64 s
- clippy: pass, 130 s; 13 warnings, none in a changed file or line
- frontend types: pass, 5 s
- unit tests: pass, 65 s
- extension tests: pass, 2 s
- UI tests: pass, 380 s

Test counts: Rust 883 -> 884 (AC17 was red), unit 152 -> 152, extension 30 -> 30, UI 606 passed after (the 23 frozen Playwright tests were red before, the rest green).

<details><summary>Last lines of each check</summary>

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 38s
       Built application at: /Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-579-slice-4-the-live-card/src-tauri/target/debug/myna
exit 0
---
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

exit 0 64s
---

warning: `myna` (lib test) generated 13 warnings (9 duplicates)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 10s
---
1797409573343 START "/Users/dhruv@shurutech.com/Dev/dhruvsaxena1998/myna.factory-579-slice-4-the-live-card"
1797409573344 COMPLETED 312 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
---
ℹ tests 152
ℹ pass 152
ℹ fail 0
---
ℹ pass 30
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 1396.779
---

  606 passed (5.2m)
ui exit 0 380s
```

</details>

### Left running

None.
