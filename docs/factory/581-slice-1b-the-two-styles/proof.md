3 probes: 2 hold, 0 wrong, 1 unproven. A16 needs the owner: only VoiceOver on a real build decides it, and AC50 already checks it after apply. A18 settles the two "if cut" lines: the Talk hint is cut and takes "Talk, then stop it in the menu"; `pill::ALLOW` fits and keeps its words.

## Run 1

Each width probe ran the prototype's route (`origin/prototype/pill-motion`, `src/routes/prototype-pill/`) on a Vite dev server in Playwright's headless WebKit, the engine the tests use. The route sat in `src/routes/prototype-pill/` only while the probes ran. The prototype's Reduced motion was on, so the slots took their widths at once. Each probe ran twice, with the same numbers both times.

### A16: VoiceOver announces the visually hidden `role="status"` span in the pill's panel

**Result:** unproven

- Probe: a span with `class="sr-only" role="status"` added to a page that loads `design/tokens.css`, its text changed, and WebKit's accessibility tree read before and after.
- Command: `node .scratch/probes/a16/ax.mjs http://127.0.0.1:1987`
- Output:
  ```
  css: absolute 1pxx1px clip-path=inset(50%) display=block visibility=visible
  before: - status: Listening Release Control Option Shift Space to paste
  after: - status: Writing…
  by role: 1
  ```
- What this shows: `.sr-only` keeps the span in WebKit's accessibility tree as a `status`, and the tree carries its new text. It hides the span with `clip-path`, not `display: none` or `visibility: hidden`, so nothing prunes it.
- Why it is unproven: whether VoiceOver speaks the change from a non-activating panel that never takes focus can only be heard with VoiceOver on, in a Tauri build of the pill. That turns VoiceOver on the owner's Mac and needs a person to listen; headless WebKit has no VoiceOver.
- What decides it: AC50, after apply. With VoiceOver on, a dictation from Listening to Added is announced once per state. If it isn't, the status element must move into a part of the panel VoiceOver watches, or the announcement must go through the native side.

### A17: Capsule's Listening row with `Ctrl+Alt+Shift+Space` is narrower than 480 points

**Result:** holds

- Probe: the prototype's Listening and Listening, tap rows in Capsule, with the keycaps `⌃ ⌥ ⇧ Space` drawn as `Keys.svelte` draws `Ctrl+Alt+Shift+Space` (`keycaps()` in `src/lib/shortcut.ts`), in the prototype's `kbd` style. The probe read the shell's width with the prototype's 200-point maximum on the detail, then removed the maximum, as the design does for this hint, and read it again.
- Command: `node .scratch/probes/a17-a18/measure.mjs http://127.0.0.1:1987`
- Output:
  ```
  Capsule Listening {"font":"13px / 18px -apple-system, …","text":"Release ⌃⌥⇧Space to paste","clipped":200,"cutAt200":true,"natural":218.046875,"shellAt200":348.71875,"shellWithNoMax":366.859375,"rowPad":"0px 6px 0px 12px","kbds":"19.3,20.6,20.7,45.7"}
  Capsule Listening, tap {"font":"13px / 18px -apple-system, …","text":"Press ⌃⌥⇧Space again to paste","clipped":200,"cutAt200":true,"natural":240.546875,"shellAt200":349.015625,"shellWithNoMax":389.6875,"rowPad":"0px 6px 0px 12px","kbds":"19.3,20.6,20.7,45.7"}
  ```
- The hold row is 367 points wide and the menu row 390, with the clock at "0:0n". Both leave over 90 points under 480. The hint itself is 218 and 241 points: wider than 200. So AC13's "not cut at 200 points" is correct only because Capsule's Listening hint has no 200-point maximum (design.md, *`PillSlot.svelte` and `Pill.svelte`*). A test that keeps the maximum on that hint fails AC13.

### A18: every title of the error table is at most 160 points and every hint held to 200 points at most 200

**Result:** holds

- Probe: in the prototype's Error row, the probe set the label's and the detail's text to each title and hint of `spec.md`'s table *Myna's own error and warning texts*, with the two "if cut" lines and today's meeting title. For each text it read whether the prototype's maximum cuts it (`scrollWidth > clientWidth`), and its width with no maximum. Both styles.
- Command: `node .scratch/probes/a17-a18/measure.mjs http://127.0.0.1:1987`
- Output (Capsule; Waveform's lines are the same, to the tenth of a point):
  ```
  Capsule label font: 500 13px / 18px -apple-system, BlinkMacSystemFont, Helvetica Neue, sans-serif | detail font: 13px / 18px -apple-system, BlinkMacSystemFont, Helvetica Neue, sans-serif
  Capsule title 125.5pt fits  Didn’t hear anything
  Capsule title 145.3pt fits  Needs Input Monitoring
  Capsule title 140.1pt fits  Needs the Microphone
  Capsule title 121.0pt fits  Needs Accessibility
  Capsule title 107.5pt fits  No speech model
  Capsule title 151.8pt fits  Couldn’t add your words
  Capsule title 123.5pt fits  Couldn’t start notes
  Capsule title 112.7pt fits  Can’t hear the call
  Capsule title 177.3pt CUT  Couldn’t start meeting notes
  Capsule hint  168.2pt fits  Hold the keys while you talk
  Capsule hint  215.7pt CUT  Talk, then stop it from the menu bar
  Capsule hint  174.8pt fits  Talk, then stop it in the menu
  Capsule hint  199.5pt fits  Allow it in Settings › Voice typing
  Capsule hint  111.7pt fits  Allow it in Settings
  Capsule hint  173.1pt fits  Try the shortcut or the menu
  Capsule hint  175.7pt fits  Allow Microphone in Settings
  Capsule hint  186.8pt fits  Allow System Audio in Settings
  ```
- Every title of the table fits in 160 points. "Couldn’t start meeting notes" is cut, but it is today's title, which the table replaces with "Couldn’t start notes".
- "Talk, then stop it from the menu bar" is cut: 215.7 points. Its "if cut" words, "Talk, then stop it in the menu", fit at 174.8. The builder changes the hint at `src-tauri/src/session.rs:789` and the test at `:2158` (design.md, *Rust*), and AC79 plays the new words.
- `pill::ALLOW`, "Allow it in Settings › Voice typing", fits at 199.5 points and keeps its words. `pill.rs`, the "Needs the Microphone" notification and the tests that write `ALLOW` out don't change. Its margin is half a point. A change of font, size, weight or letter spacing in the detail cuts it.
- Every other hint held to 200 points fits. No text needs words the pack doesn't name.
