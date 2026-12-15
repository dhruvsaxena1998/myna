# Proof

Run 3 (slice 2b, A7 only) probed 1 assumption against its new bound of 150 ms: it holds. Over 47 reads, the slowest took 21.6 ms. A4 was not probed again, and A5, A11 and A12 are known risks the owner accepted ([Q42](questions.md)), so no entry needs the owner.

Run 2 (slice 2b) probed 5 assumptions: 1 holds (A4), 1 is wrong (A7, against its first bound of 50 ms), 3 are unproven (A5, A11, A12). A5, A11 and A12 need a second screen, a change of resolution or an unplugged monitor. This Mac has one screen, and the brief forbids changing system settings.

The probes ran in small Swift programs that make the same AppKit and Accessibility calls as `design.md`. They did not run in a Myna dev build. The Accessibility permission came from the app that launched the shell.

## Run 3 (A7)

Slice 2b, 2026-12-15. The same Mac and one screen as Run 2. Only A7 was probed, with its new bound ([Q41](questions.md)).

### A7: For an app that answers, the whole read (the three Accessibility reads) takes under 150 ms

**Result:** holds

- Probe: `.scratch/probes/A7/probe.swift`. A spawned thread (`Thread.detachNewThread`) runs the read of `design.md`, *The focused-window read*, while the main thread runs `NSApplication.run()`: `frontmostApplication`, `AXUIElementCreateApplication`, `AXUIElementSetMessagingTimeout(app, 0.1)`, `AXFocusedWindow`, `AXUIElementSetMessagingTimeout(window, 0.1)`, then `AXPosition` and `AXSize` through `AXValueGetValue`. It times the whole read, and `frontmostApplication` apart. The app in front was Rex, an app that answers, read only. 47 reads, as in Run 2: 16 fresh processes, 3 reads each and 2 in the last, with 2 s between processes. Then 3 more first reads, each from a freshly compiled binary, to look for a cold read.
- Command: `swiftc -module-cache-path mc probe.swift -o probe`; `for i in $(seq 1 16); do n=3; [ $i -eq 16 ] && n=2; ./probe $n "run$i"; sleep 2; done`; `for k in 1 2 3; do rm -f probe; swiftc -module-cache-path mc probe.swift -o probe && ./probe 1 "fresh$k"; done`
- Output:
  - All 47 reads succeeded (`ok pos=(-0.0, 33.0) size=(731.0, 923.0)`) off the main thread (`main=no`). The slowest: `[run10 #1] main=no t=21.6ms workspace=2.4ms app=Rex ok …`.
  - The slow cases are the first read in each process: 17.4 to 21.6 ms over the 16 processes. Every later read took 0.1 to 0.3 ms.
  - The first read from each freshly compiled binary: `t=14.6ms`, `t=15.2ms`, `t=15.9ms`.
  - The slowest read of this run was a check read before the 47, the first run of the first build: `[test #1] main=no t=48.5ms workspace=30.3ms app=Rex ok …`. Of its 48.5 ms, 30.3 ms went to `frontmostApplication`, not to Accessibility.
- No read came near 150 ms. Run 2's 114.5 ms read didn't happen again in 51 reads. Its cause is still not known, and the probe can't force it. Every read of Runs 2 and 3 took under 150 ms, the 114.5 ms one included, so the pill is seen at the last placement's spot for at most about nine frames, as AC39 allows. AC39 checks the result by eye after apply.

## Run 2

Slice 2b, 2026-12-15. One screen only: the built-in Retina display, 1470 × 956 points (`system_profiler SPDisplaysDataType`: one display, "Main Display: Yes").

### A4: A read of the frontmost app's `AXFocusedWindow` works from a thread that is not the main thread, with a 0.1 s timeout per element, and gives no centre within 0.35 s when it can't read

**Result:** holds

- Probe: `.scratch/probes/A4/probe.swift`. A spawned thread (`Thread.detachNewThread`) runs the read of `design.md`, *The focused-window read*: `frontmostApplication`, `AXUIElementCreateApplication`, `AXUIElementSetMessagingTimeout(app, 0.1)`, `AXFocusedWindow`, `AXUIElementSetMessagingTimeout(window, 0.1)`, then `AXPosition` and `AXSize` through `AXValueGetValue`. The main thread runs `NSApplication.run()`, as Myna's event loop does. A helper program (`helper.swift`) is the "other app": it shows a window and activates itself. The probe checks that `frontmostApplication` is the helper before each case. Each case is read 5 times, and the whole probe ran 3 times.
  - Case 1, another app's window: the helper with its window in front.
  - Case 2, Myna's own Settings window: the probe's own window in front, with its main thread free.
  - Case 3, an app with no window: the helper in front after it closed its only window, as Finder is with every window closed.
  - Case 4, an app that doesn't answer: the helper of case 1 after `kill -STOP <its pid>`, then `kill -CONT` and a terminate.
  - Case 5, Accessibility off: a separate bundle, `Case5.app` (ad-hoc signed, `LSUIElement`), started with `open -n`. It is its own responsible process and was never granted Accessibility, as on a first run. No permission was changed. Before, during and after its run, `CGWindowListCopyWindowInfo` listed the windows on screen and looked for one owned by `universalAccessAuthWarn` (the prompt) or by `Case5`.
- Command: `swiftc -module-cache-path mc probe.swift -o probe && ./probe "$PWD/helper"` (3 runs); `open -n Case5.app --args "$PWD/case5.log"; ./winlist` (before, at 1.5 s and at 2.5 s).
- Output (main=no means the read ran off the main thread):
  - Case 1: `[case1-other-window #1] main=no t=19.0ms centre=(400.0, 590.0) ok app=helper pos=(200.0, 424.0) size=(400.0, 332.0)`, reads 2 to 5 at 0.6 to 1.2 ms.
  - Case 2: `[case2-own-window #1] main=no t=0.8ms centre=(550.0, 440.0) ok app=probe pos=(300.0, 224.0) size=(500.0, 432.0)`, all reads at 0.2 to 0.8 ms.
  - Case 3: `[case3] helper still front after its window closed: true`, then `[case3-no-window #1] main=no t=18.2ms centre=none AXFocusedWindow err -25212` (`kAXErrorNoValue`), the later reads at 0.2 ms.
  - Case 4: `[case4] front pid is stopped helper: true`, then `[case4-stopped #1] main=no t=106.0ms centre=none AXFocusedWindow err -25204` (`kAXErrorCannotComplete`). The 15 reads over the 3 runs took 100.8 to 110.1 ms, all under 0.35 s.
  - Case 5: `trusted=false`, then `[case5 #1] main=no t=12.0ms app=Rex AXFocusedWindow err=-25211 centre=none` (`kAXErrorAPIDisabled`), the later reads at 0.3 to 0.9 ms. `onscreen windows=16 prompt-or-case5 windows=0 []` before, at 1.5 s and at 2.5 s, and again after it exited: macOS showed no prompt.
- One more fact for the builder: in case 1, the helper's AppKit frame is at y = 200 with a height of 332 points, and Accessibility gives y = 424 = 956 − 200 − 332. Accessibility counts from the top left of the first screen, as AC18 says.

### A5: `NSApplicationDidChangeScreenParametersNotification` reaches a Rust observer with no queue, on the main thread, and macOS may move the window before it comes

**Result:** unproven

- Why: the notification only comes when the screens change. On this Mac that means changing the display's resolution in System Settings or plugging and unplugging a monitor. The brief forbids changing system settings, and this Mac has no second monitor. Posting the notification by hand would prove nothing about the thread AppKit posts it on, or about where macOS moves the window.
- What would decide it: the probe of `spec.md` A5, in a dev build on a Mac where the resolution can be changed and a monitor can be unplugged. The probe prints the thread of each notification, the screens' frames, and the pill window's frame every 40 ms. Until then, `design.md`'s way out stands: pass `NSOperationQueue::mainQueue()`, which makes the thread question moot at the cost of one argument.
- Touches: AC35, and the Q8 limit in `spec.md` *Out of scope* (whether a poll pass can land between macOS's move and the notification). *Must never happen* 1 (AC28, AC30 to AC33, AC37, AC44) relies on the block running at all.

### A7: For an app that answers, the whole read takes under 50 ms

**Result:** wrong

- Probe: the probe of A4 times each whole read, from `frontmostApplication` to `AXSize`. It also read whatever app was in front at the start (Rex, an app that answers, read only), 3 times per process, in 13 fresh processes. One more variant timed `frontmostApplication` apart from the Accessibility calls.
- Command: `./probe "$PWD/helper"` (3 runs, as A4); `for i in $(seq 1 10); do ./probe "$PWD/helper" frontonly | grep "#"; done`; and the split-timing build run twice from each of 3 freshly compiled binaries.
- Output:
  - The very first read of the first run: `[current-front #1] main=no t=114.5ms centre=(365.5, 494.5) ok app=Rex pos=(-0.0, 33.0) size=(731.0, 923.0)`. The read succeeded, so no timeout fired.
  - Each later first read in a process took 16.1 to 26.8 ms (`[current-front #1] main=no t=17.3ms …`), and every read after it 0.2 to 1.4 ms. Cases 1, 2 and 3 of A4 stayed under 27 ms in each run, so the pass rule `spec.md` gives (the first three cases each under 50 ms) passed. The claim itself didn't.
  - Split timing: `workspace=0.1ms` of `t=20.7ms`. The first-read cost is in the Accessibility calls, not in `frontmostApplication`.
  - The 114.5 ms didn't happen again in 46 later reads, among them 6 first reads from freshly compiled binaries. Its cause is not known: likely an app that answers Accessibility for the first time in a while, or a client's first contact with the Accessibility server.
- What is true instead: a read of an app that answers usually takes under 27 ms the first time in a process and about 1 ms after that. A cold read can take over 100 ms with no timeout, so the pill can show at the last placement's spot for about 7 frames before it moves.
- Touches: AC39 (by eye, "the pill is not seen on the first screen at any time") can fail on a cold read. Also touched: the Q10 limit in `spec.md` *Out of scope*, which bounds only an app that doesn't answer (0.3 s), and *Must never happen* 2 only as far as AC39 shows it. No *Must never happen* item breaks: the pill still lands on the right screen.

### A11: `setFrameOrigin` to a screen that is not the main one shows the pill's panel there, also over a full-screen app, and keeps 496 × 186 points on a screen of another scale factor

**Result:** unproven

- Why: it needs a second screen, and for its scale part a screen of scale factor 1 beside the Retina one. This Mac has one screen (`system_profiler SPDisplaysDataType`: `Color LCD … Resolution: 2560 x 1664 Retina … Main Display: Yes`, no other display).
- What would decide it: the probe of `spec.md` A11, in a dev build with two screens of different scale factors. Move the pill window with `setFrameOrigin` to the second screen, once with a normal window in front there and once with a full-screen app there. Print the window's frame after each move, in both directions. It passes when the pill is seen, the frame stays 496 × 186 points and the whole pill is drawn.
- Touches: AC24, AC37, AC51 and AC53, and *Must never happen* 4 (the window's size on a screen of another scale factor).

### A12: `NSScreen::mainScreen`, read in Myna while another app is in front, names one screen in a stable way, the screen the pill shows on before this change

**Result:** unproven

- Probe: the probe of A4 printed `NSScreen.main` and `NSScreen.screens[0]` on the main thread after each case.
- Command: `./probe "$PWD/helper"` (3 runs, as A4).
- Output: in every case and every run, `screens=1 mainScreen=(0.0, 0.0, 1470.0, 956.0) first=(0.0, 0.0, 1470.0, 956.0)`. With one screen, both name the only screen.
- Why it is not decided: the question is which screen `mainScreen` names when the two can differ, with the frontmost app once on each of two screens. That needs a second screen, which this Mac doesn't have.
- What would decide it: the same probe on a Mac with two screens, with the frontmost app (and Finder with no window, after work on each screen) once on each screen. Record the frame `mainScreen` gives in each case.
- Touches: AC25, which names "the screen that A12's probe recorded" for Finder with no window. That screen has no record yet, so AC25 can't be judged after apply as written. Also touched: AC20 and AC21 (the fallback to the main screen) and *Must never happen* 1 (the read fails: the pill must still land on a screen; with one screen it does).

## Run 1

Slice 2a.

Nothing to probe.
