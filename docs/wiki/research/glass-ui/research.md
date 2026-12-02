# Glass look for Myna: Glisse vs native

Date: 2026-11-03. Nothing installed, no source edited. The npm tarball was unpacked to /tmp only, to read it.

## Verdict
Do not adopt Glisse. It is React-only, it refracts page content only (never the desktop), and in WKWebView its real refraction mostly turns off. For real glass, use native: `NSGlassEffectView` on macOS 26+ (via `window-vibrancy` >= 0.7), and keep today's vibrancy on 14/15. Smallest first step is a pill-only native glass behind an experimental toggle.

## 1. What Glisse is
- "A faithful implementation of Apple's Liquid Glass for the web." Components: Button, TabBar, SegmentedControl, Menu, Input, Slider, Switch, Glass. https://glisse.kelvinzhang.ca/
- Repo https://github.com/0kzh/glisse (MIT, 168 stars). Created 2026-10-23, last push 2026-10-30, 3 open issues (GitHub API https://api.github.com/repos/0kzh/glisse).
- npm `glisse` 0.5.0, ten releases between 2026-10-24 and 2026-10-30; MIT; unpacked 242 KB; `dist/index.js` 100 KB (about 26 KB gzipped, measured by me); `dist/styles.css` 27 KB. https://registry.npmjs.org/glisse
- Framework: **React only.** `peerDependencies: react >=18, react-dom >=18`; keywords say "react". https://registry.npmjs.org/glisse. Not usable from Svelte 5 except by embedding React islands, which adds React to a zero-dependency app.
- Maintenance: brand new (about 10 days old), pre-1.0, API will churn. Bus factor 1.
- Rendering (read from dist/index.js in the 0.5.0 tarball, https://registry.npmjs.org/glisse/-/glisse-0.5.0.tgz):
  - Generates SVG `feDisplacementMap` / `feImage` filters from a JS-drawn lens map (a 2D canvas computes a Snell's-law bezel profile; `lensMap`, `profile`).
  - Applies the filter two ways. (a) To a **copy of content marked `data-glisse-backdrop`**, "in every browser". (b) For any other backdrop, through `backdrop-filter: url(#filter)` set via `--lg-filter`, but only in Chromium.
  - Source comments: "Only Chromium applies SVG filters to the live backdrop" (`refractsBackdrop = /Chrom(e|ium)\//.test(userAgent)`). Elsewhere: "other browsers keep the frost and the lit rim" (CSS `backdrop-filter: blur() saturate()` plus a rim highlight).
  - Has WebKit-specific workarounds: filters in bounding-box units, and a comment that "Safari paints none of a filter outside its element".
  - No WebGL. UA sniffing, not feature detection.

## 2. Does it work in WKWebView on macOS 14 / 15 / 26?
- `backdrop-filter: url(#svg)` does not work in Safari/WebKit. WebKit bug 245510 (filed 2022, feDisplacementMap works in Chromium, no effect in Safari): https://bugs.webkit.org/show_bug.cgi?id=245510. A WebKit engineer said accelerated filters, backdrop-filter included, can't use SVG filters (a 2025 duplicate; search-result summary). Related: https://bugs.webkit.org/show_bug.cgi?id=297770. Firefox lacks it too.
- So in Myna's WKWebView, Glisse degrades to blur + saturate + rim highlight, plus real bending only for content you mark `data-glisse-backdrop` inside the page. For a pill or settings window whose backdrop is the desktop, there is nothing to mark, so you'd get plain frosted glass with a lit edge. That is roughly what Myna's pill already is (`blur(24px) saturate(180%)`, src/lib/Pill.svelte:76-77).
- The macOS 14/15/26 WebKit versions were not individually tested. I did not run anything on the real app, per project rules. The bug above is long-standing, so I assume the same on all three; mark "assumed, unverified". Behaviour of the marked-content path in WKWebView is also unverified.
- Note on this machine: it reports Darwin 27 (macOS 27 beta era), so Tahoe-era behaviour must be re-checked on shipping OS builds.

## 3. Desktop behind a transparent window
- CSS `backdrop-filter` (Glisse included) only sees what is inside the webview. Myna's own DESIGN.md says so: "CSS `backdrop-filter` only blurs what is inside the WebView... window and sidebar glass come from native vibrancy" (DESIGN.md:21). Glisse cannot refract or blur the desktop. Its refraction needs a DOM element to copy.
- Native options:
  - Tauri `windowEffects` / `NSVisualEffectView` (what Myna already uses: settings window `"effects": ["sidebar"]`, tauri.conf.json). Blur and vibrancy of the desktop, not Liquid Glass lensing. Works on every supported macOS.
  - `window-vibrancy` >= 0.7 `apply_liquid_glass(window, LiquidGlassOptions::new(NSGlassEffectViewStyle::Clear|Regular).radius(..).opaque(false))`, macOS 26+ only; wraps a real `NSGlassEffectView`; `.content_view(webview)` reparents the WKWebView into the glass view. README: https://github.com/tauri-apps/window-vibrancy/blob/dev/README.md; changelog (0.7.0 added it, 0.8.0 added options, 0.8.1 added `.interactive` for macOS 27+): https://github.com/tauri-apps/window-vibrancy/blob/dev/CHANGELOG.md. Myna's Cargo.lock already contains window-vibrancy (pulled in by Tauri; version not checked), so a direct dependency is small.
  - Raw objc2 `NSGlassEffectView` is the fallback if the crate lags.
- Known risks (open/closed issues in tauri-apps/window-vibrancy):
  - #198 (closed): edges misaligned/square corners with Regular style; #230/#231 corner-clip fix closed. https://github.com/tauri-apps/window-vibrancy/issues/198
  - #229 (open, 2026-09): on macOS 27, packaged (not dev) builds with an NSGlassEffectView sibling behind the WK host hit AppKit SIGABRT crashes. https://github.com/tauri-apps/window-vibrancy/issues/229. Must be tested on a packaged build before shipping.
  - #208 (open): two glass windows sharing focus state, relevant since Myna has settings + pill. https://github.com/tauri-apps/window-vibrancy/issues/208
- Which gets real Liquid Glass: only NSGlassEffectView (macOS 26+). Pill: best candidate (small, no title bar, non-focusable, always on top; `focusable:false` also avoids the key-window quirks). Settings window: possible but riskier (titleBarStyle Overlay, resize, #198/#229); and Myna's design wants opaque content panels, so glass would just be the chrome/sidebar layer.
- Unverified: whether Tauri's built-in `windowEffects` enum gained a glass entry (I could not fetch that file); check tauri docs before assuming none.

## 4. Performance
- Not measured. Reasoning only:
  - Glisse: `getBoundingClientRect`/`getComputedStyle` walks plus a `requestAnimationFrame` loop (`follow`) that updates every lens bound to a marked backdrop while any exists, plus canvas map generation per glass size/theme change. `backdrop-filter` in WKWebView is a compositor layer re-rendered whenever anything beneath changes. A menubar app that is mostly idle would pay little at rest, but the pill is on screen while dictating, over arbitrary desktop content.
  - Native NSGlassEffectView/NSVisualEffectView are rendered by the window server and are the cheapest option. Myna already pays for NSVisualEffectView.
- Needs Instruments/Activity Monitor on a real machine to put numbers on it.

## 5. Recommendation and sketch
Native, not Glisse. Optional later: borrow Glisse's idea (MIT) for in-page controls only if wanted, but not the dependency (React).

Smallest viable version (one ticket):
- Setting: Settings > Look, a toggle "Glass look (experimental)", default off, shown only on macOS 26+ (hidden or disabled with an explanatory hint on 14/15). Stored with the other Look prefs.
- Surface: the dictation pill window only. When on, Rust applies `apply_liquid_glass` (Clear or Regular) to the pill window, sets the pill CSS `--hud-bg` to transparent/light tint and drops the CSS blur; when off, `clear_liquid_glass` and today's CSS blur. Match corner radius to the capsule (pill styles differ in height: 40/32/44/56 px, so radius must follow the style).
- Fallback: macOS < 26, apply failure, or setting off gives the current look. No layout change, so the no-jitter rule holds; apply before the window is shown.
- Gate: manual check on a packaged build (issue #229), on 26 and 27.
Phase 2 (only if phase 1 holds up): settings window chrome/sidebar replaces `sidebar` vibrancy with glass; panels stay opaque per DESIGN.md. Native NSMenu stays as is (it already gets system glass on 26).
Not worth doing: Glisse components in Svelte, or any SVG-filter backdrop trick in WebKit.

## Not verified
- Glisse behaviour inside real WKWebView on 14/15/26 (not run).
- Safari release notes: whether WebKit has landed `backdrop-filter: url()` after the 2023 patch mentioned in bug 245510.
- Tauri `WindowEffect` enum contents; window-vibrancy version in Cargo.lock.
- Any performance numbers.
