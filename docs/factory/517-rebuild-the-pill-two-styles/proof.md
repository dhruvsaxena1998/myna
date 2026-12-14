Run 2: 1 probe and 3 carried. A3, A9 and A10 hold; A11 is wrong. A11 needs the owner: a glass rect made of `offsetLeft` and `offsetWidth` can leave a line of glass beside the pill.

## Run 3

No probe. A13 replaces A11 after Q35. The owner settled it without a probe of its own (Q37): run 2's `bcr` control is the rect A13 describes whenever Liquid Glass is on, because the CSS runs no slide then. Every `probe needed` assumption is now proved or settled.

## Run 2

A11 ran in one `pnpm tauri dev` build of this branch on macOS 27.0 (26A428), screen scale 2, with temporary code that was removed afterwards: a `probe_a11.rs` module in `src-tauri/src/` with a `probe_log` command and a thread that took triggers from files in `.scratch/probes/a11/ctl/`, a white window (a `probe-white` route, `position: fixed; inset: 0; background: #fff`, 870 × 256 points at x 300, y 700, always on top) under the pill, and a `probe-mode` listener in the pill page. The saved look was Liquid Glass on, experimental features on, See-through panels Clear (no tint), style Capsule, Position bottom. The listener set `--frost` to 0, the clear end of Glass opacity.

### A3: The native Liquid Glass view takes a new frame on every animation frame, and a change from one rect to none and back, without a flicker

**Result:** holds (carried from Run 1, unchanged)

### A9: `requestAnimationFrame` runs on every frame in the real pill window

**Result:** holds (carried from Run 1, unchanged)

### A10: `pill_frame` calls reach Rust in the order the page sent them

**Result:** holds (carried from Run 1, unchanged)

### A11: A glass rect in whole points leaves no glass edge to see beside the pill

**Result:** wrong

- Probe: `syncGlass` in `src/routes/pill/+page.svelte` sent the dictation pill's glass rect in one of four ways, picked by a `probe-mode` event:
  - `bcr`: today's `getBoundingClientRect`.
  - `offset`: the rect A11 is about, `offsetLeft` and `offsetTop` summed up the `offsetParent` chain, with `offsetWidth` and `offsetHeight`.
  - `none`: no glass, as a baseline.
  - `wide1`: the offset rect 1 point wider on each side, as a control that shows a line on purpose.
- An optional `_<width>` set the `.hud`'s CSS width to a fraction of a point, as text can make it. The pill showed Listening (`pill::listening`, hold) at the bottom Position over the white window. For each mode the page logged both rects, then `screencapture -x -R575,882,320,60` took the pill's 640 × 120 pixels. A script read the mean grey level of rows 56 to 64 (the pill's middle, where its end is upright) in the columns at its left edge (pixels 14 to 26) and its right edge (614 to 626). Run twice, with the same numbers.
- Command: `touch ctl/listen`, then for each mode `touch ctl/mode-<mode>; sleep 2; screencapture -x -R575,882,320,60 shots2/<mode>.png`, then `python3 -I edge.py shots2/*.png`.
- Output, the rects (`grep "PROBE a11" dev.log`):
  - Today's Listening: `bcr x=209.96875 w=300.0625 right=510.03125 | offsets x=210 w=300 right=510`.
  - Width 300.5: `bcr x=209.75 right=510.25 | offsets x=210 w=301 right=511`.
  - Width 300.75: `bcr x=209.625 right=510.375 | offsets x=210 w=301 right=511`.
  - Width 301.5: `bcr x=209.25 right=510.75 | offsets x=209 w=302 right=511`.
  - WebKit rounds `offsetLeft` and snaps `offsetWidth` each on its own, so the rect's edge can sit outside the pill's edge: 0.75 points at width 300.5, more than the half point A11 expects.
- Output, the grey levels at the right edge (255 is the white window, 94 the pill):
  - `wide1`, the control: `[94, 94, 94, 94, 94, 106, 207, 206, 154, 255, …]`. A line of glass shows as 206 and 154 past the pill.
  - `offset` at width 300.5, 300.625, 300.75 and 300.875, each the same: `[94, 94, 94, 94, 94, 94, 106, 206, 154, 255, …]`. The control's line, one pixel narrower.
  - `bcr` at the same widths: `[…, 94, 94, 97, 255]` (300.5), `[…, 94, 101, 203, 255]` (300.625), `[…, 94, 103, 189, 255]` (300.75), `[…, 94, 105, 172, 255]` (300.875): one pixel of the pill's own soft edge, no line.
  - At width 301.5 the line is on the left: `offset_301p5 L14-26 [255, 255, 255, 154, 206, 106, 94, …]`.
  - Today's Listening (width 300.0625) and width 300.25 hold: the offset rect is inside the pill, `[…, 94, 106, 154, 255, …]` on both sides, the same as `bcr`.
- A zoomed screenshot of the right end at width 300.75, `bcr` next to `offset` next to `wide1`, shows a light crescent along the pill's curve with `offset` and `wide1`, and none with `bcr`.
- What is true instead: a rect of offsets whole points is within a point of the pill. With Glass opacity at Clear, though, it leaves a line of glass beside the pill whenever its rounded edge falls outside the pill's real edge, by a quarter of a point or more. That depends on the pill's width and its centred `x`, so it comes and goes as the words change. Two rects showed no line here: an offset rect that fell inside the pill (width 300.25), and `getBoundingClientRect`'s fractions once the pill had settled. A rect rounded inward on every side (left and top up, right and bottom down) was not tried.
- Items it touches:
  - AC45: no glass shows past the pill's edge once it has settled.
  - AC36, AC37, AC62 and AC64: they compare the glass rect to the box within 1 point, so they pass with the line showing.
  - `design.md` *rect(el)* (line 38) uses the offsets for the glass rects too.
  - The check by eye at design line 111 would stop the build on it.
  - No *Must never happen* item: both are about clicks.

## Run 1

A4 (Svelte's `Spring` in the Tauri WebKit view) held in this run. Its entry is dropped: the spec was narrowed to slice 1a, and `spec.md` *Assumptions* no longer lists A4. All four ran in one `pnpm tauri dev` build of this branch on macOS 27.0 (26A428), with temporary code that was removed afterwards: a `probe_tmp.rs` module in `src-tauri/src/` with the commands `probe_log` and `probe_glass` and a thread that took triggers from files in `.scratch/probes/ctl/`, plus a listener at the end of the pill page's script. `probe_glass(app, n, glass: Vec<look::Glass>, tint)` is a sync command shaped like the design's `pill_frame`: it logs `n`, counts any `n` lower than the last one, and calls `look::glass(&app, "pill", glass, tint)`. The pill window sat at the bottom Position (x 375, y 0, 720 × 100 points, scale 2), was never key, and another app ("Rex") was in front for A3, A9 and A10.

### A3: The native Liquid Glass view takes a new frame on every animation frame, and a change from one rect to none and back, without a flicker

**Result:** holds

- Probe: the pill page called `probe_glass` once per `requestAnimationFrame` for 6.2 s, with one rect (y 28, h 44, radius 20, centred) tinted opaque red (255, 0, 0, 255) so the glass shows in a recording. 0 to 2 s: its width swept 200 → 320 → 200 points once a second. 2 to 4 s: `shown` flipped every 0.4 s. 4 to 6 s: the list flipped between `[rect]` and `[]` every 0.4 s. A blue 12-point bar drawn by the page itself at y 80 had the same width and left edge on each frame, as a control. ffmpeg recorded the window's 1440 × 200 pixels at 60 fps. A script measured, per video frame, the red span on row 100 and the blue span on row 172. Run twice.
- Command: `ffmpeg -f avfoundation -capture_cursor 0 -framerate 60 -i "2:none" -t 9 -vf "crop=1440:200:750:1712" -c:v ffv1 a3-<run>.mkv`, then `python3 -I an2.py a3-<run>.mkv` and `python3 -I an.py a3-1.mkv`.
- Output, width phase:
  - Run 1: `width-phase frames=115 … glass==bar(±1pt)=115 glass!=bar=0`, `min glass span in width phase: 400` (200 points, never missing).
  - Run 2: the same numbers.
  - The glass had the page bar's width on every recorded frame, so it took each new frame in the same frame as the page's own drawing.
- Output, shown and count phases (run 1, the red level over the 12 frames after each change):
  - Every hide: `OFF red over next 12 frames: [0, 0, 0, 0, …]`, a one-frame cut.
  - Every show: `ON red over next 12 frames: [132, 120, 137, 148, 157, 163, 167, 169, 170, 170, 170, 170]`, a fade in over about 8 frames (0.13 s).
  - This was the same for `shown` and for `[]` ↔ `[rect]`. No frame dropped out or flashed back in the middle of a change.
- Note for the builder: a show fades in from alpha 0 and a hide is a cut, because `look::glass` (`src-tauri/src/look.rs:137`) calls `setHidden(!shown)` at once and animates only the alpha back in. The design's rule (`shown` false only once the pill has gone) fits this.

### A9: `requestAnimationFrame` and `Spring` run on every frame in the real pill window, a non-key panel that ignores the mouse while another app is in front

**Result:** holds

- Probe: the `listen` trigger called `pill::listening(&app, true, "Alt+Space", 60, 1)`, so the real pill page showed Listening. One second later the page counted `requestAnimationFrame` callbacks and the steps of a `Spring` (stiffness 0.11, damping 0.86, target flipping between 0 and 300 every 0.7 s), and logged them once a second for 3 s. The pill window was the panel made by `pill::setup` (ignoring the mouse, never key). Another app was frontmost and stayed so. Run twice.
- Command: `osascript -e 'tell application "System Events" to get name of first application process whose frontmost is true'` (gave `Rex` before both runs), then `touch ctl/listen; touch ctl/a9`, then `grep "PROBE a9" dev.log`.
- Output:
  - Run 1: `a9 raf/s=60 spring-steps/s=60 worst=25ms vis=visible focus=false hud=true`, then two seconds of `raf/s=60 spring-steps/s=60 worst=18ms`.
  - Run 2: `raf/s=61`, `60`, `60`, all with `spring-steps/s=60 worst=18ms focus=false`.
  - The window frame line logged after each run: `visible=true key=false`.
  - A3's runs add to this: the same page counted 373 frames in 6.2 s with another app in front.

### A10: `pill_frame` calls reach Rust in the order the page sent them

**Result:** holds

- Probe: `probe_glass`, the sync stand-in for `pill_frame`, with a counter `n` the page increments for each call. Every call logged `ORDER-BACK` when `n` was not above the last `n` received. The runs were A3's two (one call per frame during the width, show and count changes), then 3 stress runs that sent 5 calls in each `requestAnimationFrame` for 6.2 s. Every 200th call also logged whether the command ran on the main thread.
- Command: `touch ctl/a3` (twice) and `touch ctl/a3stress` (three times), then `grep "summary\|ORDER-BACK\|order n" dev.log`.
- Output:
  - A3's runs: `PROBE summary count=374 back=0 last=374`, twice.
  - The stress runs: `PROBE summary count=1866 back=0 last=1866`, three times.
  - `PROBE order n=200 count=200 back=0 main_thread=true`.
  - 6,346 calls, none out of order.
- Why it holds: Tauri 2.12.5 runs a command without `async` inline, in the `ipc://` scheme handler (`tauri-macros` 2.7.4, `command/wrapper.rs`, `body_blocking`), and that handler runs on the main thread. So `pill_frame` must stay a sync `fn`. An `async fn`, or `#[tauri::command(async)]`, runs on the async runtime, and this probe doesn't cover it.
- A probe mistake, not counted: in a first app session a hot reload left two copies of the probe listener, which sent two interleaved counters (`ORDER-BACK n=5 after 5`). A fresh app session gave the clean numbers above.
