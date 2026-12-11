# Dragging the meeting pill like picture-in-picture

Date: 2026-12-11. No source edited. AOSP, Flutter, motion and tao files were downloaded to /tmp only, to read them. The prototype read is `src/routes/prototype-pill/+page.svelte` ("Dragging a meeting pill").

## Verdict
Keep the model the prototype already has: track 1:1, project the release velocity to pick the side and height, then dock on a spring. Drop the "velocity kick". Apple and AOSP both start the dock spring at the finger's own speed. The kick swaps that speed for ω·distance at the moment of release. A slow release then fires off at up to 10,000 px/s or more, and a pill still moving away from its target turns around instantly at full speed. That jump is the most likely cause of the "weird" feel. Use a closed-form critically damped spring, response 0.4 s (ω ≈ 15.7/s). Give it the measured release velocity in px/s. For the height, use a shorter projection than UIScrollView's `normal`. For the real window, run the physics in Rust: a display link calls `setFrameOrigin` once per frame. Don't send a `setPosition` IPC call per frame from the webview.

## 1. The recommended model

### 1.1 Tracking (finger down)
- The pill stays under the finger 1:1. "One-to-one tracking is extremely important. When swiping or dragging, the contents should stay attached to the gesture." (WWDC18 803) https://developer.apple.com/videos/play/wwdc2018/803/
- Past the screen edge, use rubber-band resistance. When the finger lets go, elasticity pulls the pill back inside (WWDC18 803, same URL). The prototype's formula `(1 - 1/(x·0.55/d + 1))·d` is the community's reconstruction of UIScrollView's. The 0.55 constant is not in Apple's docs: unverified.
- Grabbing the pill mid-flight must stop the dock and pick it up where it is. Apple calls this "constant redirection and interruption" (WWDC18 803). The HIG says "Let people cancel motion": "don't make people wait for an animation to complete". https://developer.apple.com/design/human-interface-guidelines/motion

### 1.2 Release velocity
- Record a sample (time, x, y) for every pointer move. Include the coalesced moves: `getCoalescedEvents()` returns the raw positions that were merged into one `pointermove`. https://w3c.github.io/pointerevents/ It ships in Safari 18.2+ (MDN browser-compat-data, `api/PointerEvent.json`). https://github.com/mdn/browser-compat-data/blob/main/api/PointerEvent.json
- Compute the velocity over the last ~100 ms:
  - motion: (newest point − the first point at least 100 ms older) / Δt (`getVelocity(history, 0.1)` in PanSession.ts). https://github.com/motiondivision/motion/blob/main/packages/motion-dom/src/gestures/pan/PanSession.ts
  - Flutter's default tracker: a weighted least-squares quadratic fit over the last 20 samples within 100 ms. https://github.com/flutter/flutter/blob/master/packages/flutter/lib/src/gestures/velocity_tracker.dart
  - Flutter's iOS-like tracker: a weighted average of the last three sample-to-sample velocities (0.6 / 0.35 / 0.05). Its comment says this approximates "the scroll velocity of an iOS scroll view at the moment the user touch was released". Same file.
  - AOSP PiP: Android's `VelocityTracker` with `computeCurrentVelocity(1000, maxFlingVelocity)`, in px/s, capped. https://github.com/aosp-mirror/platform_frameworks_base/blob/main/libs/WindowManager/Shell/src/com/android/wm/shell/pip/phone/PipTouchState.java
- If the pointer stopped before release, the velocity is zero. Flutter treats the pointer as stopped after 40 ms without a sample (`_assumePointerMoveStoppedMilliseconds = 40`). Same Flutter file.
- Recommendation: the motion method (≥100 ms window) is enough. Use 40 ms as the stop cutoff. Measure the pill's own position, not the finger's, so rubber-banding doesn't add speed the pill never had.

### 1.3 Projection: where it would come to rest
- Apple's PiP uses the release velocity and the scroll view's deceleration rate to make an "imaginary PIP position", and then "I send my PIP there, by retargeting it" (WWDC18 803). The talk names `UIScrollView.DecelerationRate` but the transcript doesn't show the code.
- The formula, as written in the public fluid-interfaces PiP demo (community, not Apple): `project(v, r) = (v / 1000) · r / (1 − r)`. https://github.com/nathangitter/fluid-interfaces/blob/master/FluidInterfaces/FluidInterfaces/Pip.swift. It is the sum of a velocity in px/ms that shrinks by a factor r every millisecond (my derivation).
- Rates: `normal` = 0.998 and `fast` = 0.99. Apple's docs don't state the numbers (https://developer.apple.com/documentation/uikit/uiscrollview/decelerationrate-swift.struct/normal). The values come from SDK headers as quoted by third parties, e.g. https://medium.com/@esskeetit/scrolling-mechanics-of-uiscrollview-142adee1142c: unverified against Apple. They give these distances per 1000 px/s of release velocity:
  - `normal` (0.998): 499 px, about v · 0.5 s.
  - `fast` (0.99): 99 px.
  - AOSP PiP and bubbles: friction 1.9, decay `v·e^(−4.2·1.9·t)`, so 125 px. `DEFAULT_FRICTION = 1.9f` in PipMotionHelper.java; `-4.2f` in androidx FlingAnimation.java. https://github.com/aosp-mirror/platform_frameworks_base/blob/main/libs/WindowManager/Shell/src/com/android/wm/shell/pip/phone/PipMotionHelper.java, https://github.com/androidx/androidx/blob/androidx-main/dynamicanimation/dynamicanimation/src/main/java/androidx/dynamicanimation/animation/FlingAnimation.java
  - motion `inertia`: `power · v` with power 0.8, so 800 px. https://github.com/motiondivision/motion/blob/main/packages/motion-dom/src/animation/generators/inertia.ts
- **Side (x):** project with `normal` (0.998), as Apple's PiP does, and take the edge nearer to the projected x. A flick of ~1,400 px/s carries the pill across a 1,400 px wide screen from one edge. A slow drag that hasn't passed the middle goes back.
- **Height (y):** Apple's PiP only snaps to corners, so its projection only has to pick one. Myna docks at a continuous height, like Android PiP. Android estimates the resting y with friction 1.9, which is ¼ of Apple's `normal` distance (`estimateFlingEndValue(startY, velY, mFlingConfigY)` in PipMotionHelper.java). Recommendation: use the Android value (≈ `v · 0.125 s`, or `fast` 0.99 ≈ `v · 0.1 s`) for y, then clamp to the screen. This is my judgement, not a cited rule: 0.998 sends a modest 800 px/s vertical drift 400 px further than the finger went.
- Android also picks the PiP side from the sign of the x velocity alone. A zero velocity is nudged to ±0.001 toward the nearer side (`movetoTarget`, PipMotionHelper.java). Apple's projection is the better fit for "a slow drag that hasn't passed the middle returns".

### 1.4 The dock spring
- Type: a damped harmonic spring with mass 1. Use damping ratio ζ = 1 (no overshoot from rest). Apple: "we recommend starting with 100% damping, or no overshoot", and "if the gesture... has momentum... reward that momentum with a little bit of overshoot" (WWDC18 803). `UISpringTimingParameters.dampingRatio`: "To smoothly decelerate the animation without oscillation, specify a value of 1." https://developer.apple.com/documentation/uikit/uispringtimingparameters/init(dampingratio:initialvelocity:)
- Response: 0.4 s. That's the value in the public PiP demo (`UISpringTimingParameters(damping: 1, response: 0.4, ...)`, Pip.swift above, community). SwiftUI's default `spring` is response 0.5, dampingFraction 0.825. https://developer.apple.com/documentation/swiftui/animation/spring(response:dampingfraction:blendduration:)
- Conversion (mass 1): `stiffness = (2π / response)²` and `damping = 4π · ζ / response`. This matches Apple's own example `Spring(duration: 0.5, bounce: 0.3)` → stiffness 157.9, damping 17.6 (ζ = 0.7). https://developer.apple.com/documentation/swiftui/spring
  - Response 0.4, ζ 1: ω = 15.7/s, stiffness 246.7, damping 31.4.
  - Response 0.35, ζ 1: ω = 18.0/s, stiffness 322.3, damping 35.9.
  - AOSP PiP after a fling: stiffness 700, ζ 1 (`SpringConfig(700f, DAMPING_RATIO_NO_BOUNCY)`), so ω = 26.5/s and response 0.24 s. Bubbles: stiffness 700, ζ 0.85. Sources: PipMotionHelper.java, and StackAnimationController.java in the same folder tree. https://github.com/aosp-mirror/platform_frameworks_base/blob/main/libs/WindowManager/Shell/src/com/android/wm/shell/bubbles/animation/StackAnimationController.java
  - The prototype: ω = 22/s, response 0.29 s. That is already between Apple's demo and Android, so the spring's speed is not what's wrong.
- Timing from rest, ζ = 1 (my calculation): ω = 15.7 reaches 95% of the way in 0.30 s and is within 1 px of a 600 px trip in 0.55 s. ω = 22 does the same in 0.22 s and 0.39 s. Its peak speed comes at t = 1/ω (64 ms or 45 ms), so a spring from rest has no pause you could see.
- Overshoot: with ζ = 1 the spring overshoots only when the initial speed toward the target exceeds ω·distance (from the closed form below). A hard flick at a near edge then overshoots by a few px (e.g. 3,000 px/s with 100 px to go: about 11 px). That is the "reward momentum" overshoot Apple describes, so let it happen.

### 1.5 Handing the release velocity to the spring
- Start the spring from the pill's current position, with the measured release velocity. Don't start it from rest, and don't use a made-up speed.
- UIKit units: `initialVelocity` is "normalized to the total distance of the animation", so `dx = velocity.x / (target.x − current.x)`, with 0 when the distance is 0. https://developer.apple.com/documentation/uikit/uispringtimingparameters/initialvelocity The PiP demo does this (`relativeVelocity`, Pip.swift).
- Absolute units (Android `SpringAnimation`, motion, your own spring): pass px/s as is. motion's `velocity` is in units per second; it converts ms internally (`inheritVelocity`). https://github.com/motiondivision/motion/blob/main/packages/motion-dom/src/animation/generators/spring.ts
- CASpringAnimation's `initialVelocity`: positive is "towards the spring attachment point". Its docs don't state the units, so it's unverified that it is normalised like UIKit's. https://developer.apple.com/documentation/quartzcore/caspringanimation/initialvelocity

### 1.6 Interruption
- On pointer-down during a dock: stop the spring and keep the current position. Zero the stored velocity. Measure the grab offset from that position, so nothing jumps.
- On release after a real drag: a new projection and a new spring, from the new velocity.
- On release without a drag (a tap mid-flight): restart the dock from rest at the current position. Don't resume the old velocity.
- SwiftUI's springs behave this way: "each animation will be replaced by their successor, preserving velocity from one animation to the next" (spring(response:dampingFraction:blendDuration:) docs above).

### 1.7 Lift (scale and shadow)
- Apple's talk doesn't describe a lift for PiP. The 1.04 scale and deeper shadow are a Myna design choice, not part of the cited model.
- If kept: drive it with its own short spring (ζ = 1, response ~0.25 s; my suggestion) and keep it out of the geometry. Bounds and targets come from the unscaled size. Put `scale` on an inner element and `translate` on the outer one. Measure with `offsetWidth` / `offsetHeight`, which ignore transforms.
- Animate the opacity of a pre-drawn deep shadow, not the `box-shadow` blur radius. Repainting a 30→60 px blur under a `backdrop-filter` every frame is expensive (general rendering advice; not measured in WKWebView).

### 1.8 Reduce Motion
- `prefers-reduced-motion: reduce` follows macOS System Settings > Accessibility > Display (15 and earlier) or Motion (26+) > Reduce motion. https://developer.mozilla.org/en-US/docs/Web/CSS/@media/prefers-reduced-motion
- Keep the 1:1 tracking, because it's direct manipulation, not added motion. On release, put the pill at the target with no spring travel, or fade it out and in at the target. Drop the lift scale. Apple: "Make motion optional." (HIG Motion, URL above). The fade choice is my suggestion; the HIG page I could read doesn't prescribe one.

## 2. Where the prototype deviates, and the likely cause of the feel
1. **The velocity kick (the main cause).** On release, any speed toward the target below ω·d (22·d) is replaced by 22·d. For a 500 px dock that's 11,000 px/s from the first frame, even when the hand was moving at 300 px/s. A pill moving away from its target reverses at full speed in one frame. It does the same on y. With v₀ = ω·d the critically damped spring becomes a pure exponential: fastest at t = 0, then always slowing. So the pill seems to be shot rather than thrown. Apple and the PiP demo pass the measured velocity (1.5). Android bubbles do raise the x velocity to a minimum, but only to `distance · friction · 4.2` (≈ 8·d/s, a third of the kick), only on x, and they feed it into a friction fling, not straight into a spring (`minimumVelocityToReachEdge`, StackAnimationController.java). Android PiP uses `flingMustReachMinOrMax` for the same purpose (PipMotionHelper.java).
2. **The original "stops, then a second later it sticks" is not explained by the spring.** ω = 22 from rest is 95% done in 0.22 s (1.4), so the slowness came from somewhere else. A likely mechanism (a hypothesis, not checked): the physics clamps each step to `min(dt, 1/30)`. If frames take longer than 33 ms, simulated time runs slower than real time and the dock crawls in steps. Release is the moment the lift spring starts animating `box-shadow` (blur 60→30 px) and `scale` on an element with `backdrop-filter`, which is the most likely source of long frames. The prototype's `fps` / `worst` readout can confirm or rule this out: watch `worst` during a release. The kick may have "fixed" this by finishing the move inside fewer frames.
3. **The y projection is too long.** `normal` (0.998) sends the pill v·0.5 s further vertically. Android uses about a quarter of that for a continuous edge height (1.3). A pill that lands well above or below where the hand pointed feels like it has a mind of its own.
4. **Integration.** Semi-implicit Euler at ω = 22 is stable and doesn't overshoot at 1/120, 1/60 or even 1/30 s steps (I checked numerically). So it isn't visibly wrong at normal frame rates. It isn't exact, though, and the dt clamp ties it to frame rate (point 2). AndroidX `SpringForce` and motion's `spring` both evaluate the closed-form solution at elapsed time t instead (SpringForce.java `updateValues`, https://github.com/androidx/androidx/blob/androidx-main/dynamicanimation/dynamicanimation/src/main/java/androidx/dynamicanimation/animation/SpringForce.java; spring.ts above).
5. **The velocity estimate is mostly fine.** Two points 80 ms apart, zeroed after 60 ms still, is close to motion (100 ms) and Flutter (40 ms). It reads the finger, not the pill, so a release inside the rubber band counts speed the pill didn't have. It skips coalesced events.
6. **The scale feeds into the bounds.** `homeRect()` divides the measured rect by `1 + 0.04·lift.current`, but the rect is from the last rendered frame while `lift.current` is from this one. The target therefore drifts by a pixel or two while the lift settles. Small, but avoidable (1.7).
7. **A tap mid-flight keeps stale velocity.** `down()` pauses the physics. `up()` with no drag returns early with `goal` and `vel` unchanged, so the dock resumes with the old speed after the pause (1.6).
8. Matches the sources: 1:1 tracking, the rubber band, Apple's projection formula, ζ = 1, interruption on grab.

## 3. Web prototype: how to build it
- **Write the spring by hand, closed form.** It's about 10 lines, adds no dependency, and ports line for line to Rust for the native build (section 4). For ζ = 1, per axis, with displacement `a = x₀ − T` and `b = v₀ + ω·a` at the start time t₀:
  - `x(t) = T + (a + b·t)·e^(−ωt)`
  - `v(t) = (b − ω·(a + b·t))·e^(−ωt)`
  - Here t = (rAF timestamp − t₀)/1000. It's exact at any frame rate and needs no dt clamp. On retarget (bounds change, re-grab), restart from the current x(t), v(t). Stop when |x − T| < 0.5 px and |v| < 10 px/s (motion's drag defaults: `restDelta: 1, restSpeed: 10`, VisualElementDragControls.ts, https://github.com/motiondivision/motion/blob/main/packages/motion-dom/src/gestures/drag/VisualElementDragControls.ts).
- **If motion's `animate` is used instead,** pass `type: "spring", stiffness, damping, velocity` (px/s) or `visualDuration`. Never pass `duration`: a duration spring "starts from rest and ignores `velocity`". https://motion.dev/docs/spring Defaults are stiffness 100, damping 10, mass 1 (spring.ts). The docs page says stiffness defaults to 1; the source says 100. Don't use `inertia` with `modifyTarget` to snap. When the target changes it recomputes `amplitude = target − origin`, so the start speed becomes `amplitude / timeConstant` and the release velocity is lost (inertia.ts). That is the same jump as the kick. motion isn't a Myna dependency today; adding it just for this isn't worth it.
- **Pointer handling:** keep `setPointerCapture`. Push samples from `e.getCoalescedEvents()` (when present) in `pointermove`. Set the position straight from the pointer in the event (1:1). Run the spring only from rAF after release. Pointer moves may already be aligned to frames: the spec allows a user agent to delay `pointermove` "to align with the display refresh rate" (Pointer Events spec above). Moving the pill in the event handler is fine either way.
- **Order on release:** velocity (1.2) → projected x picks the side, projected y (short rate) clamped gives the height → spring per axis from current position and velocity, ζ = 1, response 0.4 → lift springs back down on its own, outside the geometry.
- **Under test:** a pure function `dock(pos, vel, bounds) → target` and `springAt(a, v₀, ω, t)` are easy to unit test (side flip at the middle, a flick crossing, no overshoot from rest, continuity of v at t = 0).

## 4. Native build: moving the real pill window
What Myna has today:
- The pill window is 720×100, transparent, non-focusable, made into a non-activating `NSPanel`, and moved with `setFrameOrigin`. It ignores the mouse except over hit rects, which a thread polls every 40 ms (`pill_hit`). Files: `src-tauri/src/pill.rs`, `src-tauri/tauri.conf.json`.
- The meeting pill drags with `getCurrentWindow().startDragging()` (`src/routes/pill/+page.svelte`).
- The minimum macOS is 14.2.

Facts that shape the choice:
- tao's `drag_window` (behind Tauri's `startDragging`) calls `performWindowDragWithEvent:` on the current event. https://github.com/tauri-apps/tao/blob/dev/src/platform_impl/macos/window_delegate.rs AppKit: this hands the drag to the Window Server, and "This method returns right away, and a mouse-up event may not get sent." https://developer.apple.com/documentation/appkit/nswindow/performdrag(with:) So with `startDragging` the page gets no pointer-up and no release velocity. Local event monitors don't see events "consumed by... window dragging" either. https://developer.apple.com/documentation/appkit/nsevent/addlocalmonitorforevents(matching:handler:)
- tao's `set_outer_position` is `setFrameTopLeftPoint` on the main thread (window_delegate.rs above). `setFrameOrigin` positions the frame in screen coordinates; the window server limits coordinates to ±16,000. https://developer.apple.com/documentation/appkit/nswindow/setframeorigin(_:)
- `NSView.displayLink(target:selector:)` (macOS 14+) calls back "in-sync with the display the view is on". https://developer.apple.com/documentation/appkit/nsview/displaylink(target:selector:)

Options:
- **A. JS drives the window: `setPosition` per pointer move or per rAF.** Each frame makes an async IPC hop to the Rust thread, then a hop to the main thread, then the move. That pacing doesn't follow the display, and the page's pointer coordinates move with the window (use `screenX/Y`). Whether it holds 60 fps steadily is unverified. The extra latency of one or more frames is exactly what breaks 1:1 tracking. Not recommended.
- **B. A large transparent window per screen; the pill moves inside it in CSS.** The web prototype's code works as is, at display rate. Costs:
  - A screen-sized always-on-top webview has to pass clicks through everywhere except the pill. The current hit polling is 40 ms, so a click can fall through right after the pointer arrives.
  - A drag can't cross screens without handing over between windows.
  - Each screen gets one more full-size transparent layer to composite (not measured).
- **C. Rust owns the drag and the dock (recommended).**
  - On pointer-down past the 4 px threshold, the page calls a command with the press point in screen coordinates. Rust records the window origin and the press point.
  - While the button is held, a display link on the pill's view moves the window: `origin = start + (NSEvent.mouseLocation − press)`, with the rubber band past the visible frame. It samples (time, origin) for the velocity. It reads `NSEvent.pressedMouseButtons` each frame to detect the release, because the page may not get a mouse-up.
  - On release it runs the same projection and closed-form spring (sections 1 and 3) per display-link tick and calls `setFrameOrigin`. A new press during the dock interrupts it.
  - The page only plays the lift in CSS. The window needs a few px of padding for the scale and the shadow.
  - This keeps every frame on the main thread in sync with the display, with no IPC per frame. It reuses what `pill.rs` already does: objc2, `NSPanel`, `setFrameOrigin`, `NSEvent::mouseLocation`. It works on whichever screen the pointer is on.
  - Unverified:
    - whether the display link keeps firing while the panel ignores mouse events;
    - whether polling `mouseLocation` per frame tracks as tightly as a Window Server drag;
    - how `NSScreen.visibleFrame` edges behave across screens.
  - Prototype it on a dev build first.
- **D. Keep `startDragging` for tracking and add a native dock after it.** This gives the Window Server's own 1:1 drag and Spaces handling for free. Rust detects the release (poll `pressedMouseButtons`) and estimates velocity from the window's moves, then docks as in C. Costs:
  - no rubber band;
  - the system's own clamping at the menu bar;
  - an unverified dependency: whether the window's frame (or Tauri's `Moved` event) updates at frame rate during a Window Server drag.
  - A smaller change than C if that holds.

Recommendation: C, with D as the fallback if the display-link tracking lags. Put the spring and projection in a small pure Rust function with unit tests. The web prototype and Rust then share one spec: the numbers in section 1.

## Not verified
- Apple's own sample code for `project()`: the transcript describes it but doesn't show it. The formula and the 0.4 s response come from a public community demo.
- The numeric values of `UIScrollView.DecelerationRate.normal/.fast` (0.998 / 0.99): from third-party sources, not Apple docs.
- The rubber-band constant 0.55.
- CASpringAnimation `initialVelocity` units.
- The cause of the original slow dock (2.2 is a hypothesis: check the `worst` frame readout).
- Frame rates of approaches A, C and D on real hardware.
- Whether WKWebView runs rAF at 120 Hz on ProMotion displays.
- Android `VelocityTracker`'s native strategy constants: the AOSP native file wouldn't download, so Flutter's port is cited instead.
