# Myna design language

Values live in `design/tokens.css`. This file holds the rules for using them. `design/specimen.html` shows every token and core component in light and dark. Run `node design/check-contrast.mjs` after changing any colour.

Source: `docs/index.html` (prototype, latest round), `docs/flow.html`, and `docs/settings.html` (Settings v2, which replaces the Settings pages in `docs/index.html`). Where the prototype stacked four rounds of overrides, the last round wins and is now the token value.

## Thesis

A quiet Mac utility with a document at its centre. Chrome is glass and hairlines. Content (summaries, transcripts, chat) sits on an opaque page in a reading column. One accent colour carries selection and the primary action. Red means the mic is live, and nothing else.

References: macOS 26 system apps (Notes, Settings, Control Center), Things, Craft, Linear. Not: gradient blobs, purple-on-dark, emoji icons, card grids, marketing adjectives.

## Structure

**Window.** Glass chrome (`--mat-window`), radius `--r-2xl`, 44px titlebar with traffic lights. Inside it sit two panels, inset `--win-inset` from the edge and from each other:
- Sidebar: `--mat-sidebar`, radius `--r-xl`, width `--w-sidebar`.
- Main: opaque `--bg-content`, radius `--r-xl`. A 56px toolbar with no bottom border, then content.

**Settings** (`docs/settings.html`). Sidebar order: Voice typing (Listen, Understand, Write), Meeting notes, General, AI providers, and Experimental, which is listed only while "Use experimental features" is on in General. Row titles may be precise and technical where a plain word blurs the meaning ("Speech-to-text model", "Speaker diarization"); descriptions stay plain.

**Surfaces, back to front.** desk → window material → sidebar material → content page → inset (grouped lists, inspector, live card) → menu material (menus, popovers, toasts, live-notes panel) → HUD. In dark mode each step up is lighter; shadows alone don't separate surfaces there.

**Materials are real vibrancy in the app.** CSS `backdrop-filter` only blurs what is inside the WebView. In Tauri the window and sidebar glass come from native vibrancy (transparent window plus `NSVisualEffectView`); the `--mat-*` tokens are the tint laid over it. Menus and popovers inside the window can use CSS blur. Without blur support, the opaque `--bg-*` fallbacks apply automatically.

**Liquid Glass (experimental, macOS 26+).** Settings › Experimental can swap the vibrancy for macOS's own glass (`NSGlassEffectView`): one sheet of Regular glass behind the whole Settings window. The pill has no glass until #587: it draws its one flat fill. While it's on, and only then, the page is not opaque: `--bg-content`, `--bg-inset` and `--mat-sidebar` thin into frosted fills (`html[data-liquid]` in `tokens.css`) so the glass shows through. Contrast then depends on the desktop, so it stays experimental.

**Radii are concentric.** Inner radius = outer radius − padding between them. Window 26, panels 18 (26 − 8), popover 14 with menu items 8 at 5–6px padding. Interactive controls are capsules (`--r-full`); fields are `--r-md`; multi-line text areas `--r-lg`.

**Reading column.** Document pages are centred at `--w-doc` (920px), wide enough for a Summary's tables. Reading text stops at `--measure` (68ch). The inspector (transcript, chat) is `--w-inspector` on the right of the document; below 1100px it floats over it.

## Colour

Components use semantic tokens only. No hex outside `tokens.css`.

| Job | Token |
|---|---|
| Primary action, selection fill, focus ring, switch on, progress | `--accent` (text on it: `--on-accent`) |
| Accent-coloured words and icons (links, selected nav icon) | `--accent-text` (separate token so it passes contrast on light and dark) |
| Selected nav row, active toolbar toggle | `--accent-soft-strong` |
| Suggestions (folder chip), selected template | `--accent-soft` |
| Recording dot, mic-live level bars | `--rec` |
| Destructive buttons, errors | `--danger`, `--danger-text`, `--danger-soft` |
| "Possibly muted" segments, "sends text off this Mac" | `--caution`, `--caution-text`, `--caution-soft` |
| Installed, saved, meeting detected | `--ok`, `--ok-text` |
| Tag and folder dots | `--label-*` (dot only; the label text stays `--text`) |
| Stats for nerds marks: outcomes, step timing, rules | `--o-*`, `--t-*`, `--k-*` (marks only, never text; outcomes are fixed, not the accent) |

Rules:
- **Red is reserved for capture.** `--rec` appears only when a mic is live. Errors and destructive actions use `--danger`, a different red tuned for text and fills. Never use either for decoration.
- **Privacy states are amber, not red.** "Possibly muted" and "sends off this Mac" are things to notice, not errors. They share `--caution` so the user learns one colour for "this concerns your privacy".
- **Status is never colour alone.** Mic state is a dot plus words ("Mic live · mirrored from Meet", "Mic off · manual"). The recording dot pulses; possibly-muted groups carry a text label; badges are text pills, except the on-device badge, an icon whose words are its tooltip and label.
- No pure white surfaces in light mode: the page is a soft off-white and grouped lists sit a shade darker, so a full window doesn't glare. White stays for small raised things (selected segment, switch knob, default button).
- Text tiers: `--text` for content and labels, `--text-2` for secondary copy, `--text-3` for help, timestamps and section labels. All three clear 4.5:1 on every surface, checked by script.
- Accent is user-selectable (Settings → General: blue default, plus purple, pink, red, orange, yellow, green, graphite) with optional tinted glass. Every accent defines its own fill, on-fill text and light/dark text colour.
- HUD pills (dictation, recording) are dark in both themes, like system HUDs.

## Type

One family: the system font (`--font`). WebKit picks SF Pro Text or Display by size and applies SF's tracking, so no `letter-spacing` anywhere. Check this once in the real WKWebView during story 01.

| Role | Size / line | Weight | Used for |
|---|---|---|---|
| title1 | 26/32 | 700 | Document title, onboarding heading. One per screen. |
| title2 | 18/24 | 600 | Toolbar title |
| title3 | 15/20 | 600 | Section headings, day headers |
| reading | 15/24 | 400 | Summary, transcript, chat messages |
| body | 13/18 | 400 / 500 for labels | Every control, list row, menu item |
| footnote | 12/16 | 400 | Help text, meta, timestamps |
| caption | 11/14 | 600 | Sidebar section labels, pill text |

- Numbers that change or line up (timers, durations, counts, sizes, costs) use `font-variant-numeric: tabular-nums`.
- Paths, keys and model IDs use `--font-mono` at 12px.
- Headings run in order on every screen: one h1, then h2, then h3.
- Sentence case everywhere. No all-caps labels except keyboard glyphs.

## Space and size

4px grid (`--sp-*`). 2px and 6px only for optical nudges inside controls.

- Controls: 30px default (`--h-ctl`), 24px compact (inline chips, suggestion buttons), 36px large. Nav rows 30px, menu items 26px.
- Padding: list rows 12/16, panels 16, document page 24/32 with 48 at the bottom, onboarding 32/48.
- Gaps: 8 between related controls, 12 inside a group, 24 between groups.
- Icons: 16px default, 14px inside small controls, 20px in tiles. Line icons, 1.5 stroke, round caps and joins, `currentColor`. They follow SF Symbols' shapes but are our own SVGs.

## Components (core grammar)

- **Button.** Capsule, 30px, 14px side padding. Default: `--fill-control` with a 0.5px `--line-strong` inner ring and `--shadow-control`. Primary: `--accent` fill, `--on-accent` text, weight 500. Quiet (`.quiet`): transparent until hover. Destructive: `--danger` fill. Icon-only: 30×30 with an `aria-label`. Small (`.sm`): 24px, inside dense rows. One primary per view. Disabled buttons keep their fill and dim their text; every other control (select, switch, segmented, slider) dims to 45% as a whole. One rule each, top level in `tokens.css` (`.btn`, `.select`, `.input`, `.search`), so the update pop-up and the main window share them.
- **Field.** `--fill-field` with a 0.5px `--line-strong` inner ring, radius `--r-md`, 30px tall. Invalid: 1.5px `--danger` ring plus a message underneath with an icon.
- **Dropdown** (`<select class="select">`). A macOS Settings pop-up button: 26px rounded rect (7px radius), `--fill-field`, no ring, no shadow, no hover change, drawn up/down chevrons in near-text grey; one shared rule in `design/tokens.css`. It opens the app's own menu (see Menu), not the native one: `src/lib/SelectMenu.svelte`, mounted once in the root layout, takes over every `select.select`, so pages keep writing plain `<select>`.
- **Slider.** 4px track, `--accent` fill left of a 20px white knob, a small glyph at each end (Liquid Glass opacity: clear ↔ tinted). No ticks.
- **Switch** 38×22, **segmented control** as a capsule track (30px) with equal segments and a raised `--fill-control-on` thumb, the only cue (no bold), so choosing never changes a width, **checkbox/radio** using the native control with `accent-color`.
- **Keycap** (`Keys.svelte`, every place that shows a user's shortcut). One `kbd` per key, its symbol at footnote size in Settings and onboarding and in the surrounding text size elsewhere. A sided modifier adds a small L or R after the symbol in caption size: in Settings and onboarding in `--text-2`, sitting 2px above the keycap's bottom; on the pill in the keycap's colour, sitting on the text baseline. A screen reader hears the key's name in the sentence ("Right Option"), not the symbols.
- **Pill** (status badge). One size, 20px, caption text (600). Three kinds: neutral (`--fill-hover` / `--text-2`), status (`--accent-soft` / `--accent-text`), caution (`--caution-soft` / `--caution-text`). The on-device badge (`HostPill.svelte`) is a round 20px pill holding only a 14px icon: a laptop (neutral) when it stays on this Mac, a cloud (caution) when it goes off; its words are its tooltip and accessible name, and AI providers says what each icon means.
- **Tag.** Capsule, 22px, `--fill-field`, a 7px `--label-*` dot, removable with a 16px ×.
- **Nav row.** 30px, radius `--r-md`, icon in `--text-2`. Selected: `--accent-soft-strong` fill, icon in `--accent-text`, weight 500. Counts trail in `--text-3`, tabular.
- **Grouped list** (Settings grammar). `--bg-inset`, radius `--r-xl`, hairline ring, rows split by a `--line` hairline inset 16px from the left that adds no height. Rows are 60px: title in body 500, one line of description in footnote `--text-2`, trailing control. Status trails as a check plus a word ("✓ Installed", "✓ Allowed"). A long list never sits inline: its row shows a count (`--text-3`, tabular) and a chevron and opens a drill-in page. A section's heading over its list is body 600 in `--text-2`, a label rather than a headline; sub-labels inside a list group (`h3`) are footnote 600 `--text-2`. Word lists are chips in a list row: 24px `--fill-field` capsules with a ×, the input at the end. Below 480px of content width, rows with a wide control (select, segmented, keycaps, slider) stack the control under the text; switches, checks and chevrons stay on the right.
- **Toolbar history.** Every Settings page has ‹ › at the left of the toolbar, one history across pages and drill-ins, disabled when there's nowhere to go; ⌘[ and ⌘] do the same. Drill-ins have no separate back button.
- **Stage path** (Settings › Voice typing only). Listen › Understand › Write replaces the page title next to ‹ ›, in three fixed columns (the last 1.4× wide) so the gaps never change: names in title3 600, the current one in `--text`, the others `--text-3`, chevrons between; under each, its live value in footnote `--text-3` (a keycap for the shortcut, ✓ plus the model name, the insert method and cleanup model, with the caution cloud badge when cleanup sends text off this Mac). Clicking a stage goes there. About 40px tall; the current name reads as the page title, the others as the way there.
- **Menu / popover.** `--mat-menu` with blur, `--edge` inner ring, `--shadow-menu`, radius `--r-lg`, 5px padding. Items 26px, radius `--r-sm`; hover/focus fills `--accent` with `--on-accent` text, like a native menu. Section labels in caption. Shortcuts trail in `--text-3`.
- **HUD pill.** One component in two styles (`src/lib/Pill.svelte`), one row of five slots: indicator, label, detail, time, buttons. Every state, dictation and meeting, is that row, 40px high in **Capsule** (default, fully round) and 44px in **Waveform** (14px corners; in the states about the voice a round badge and a trace of the last mic levels, with no label). One flat fill, `rgba(28, 28, 30, 0.765)`, with a hairline and no blur or shadow, in both themes, whatever the Liquid Glass switch says; `--hud-fg` text at 13px, `--hud-2` for the detail and the time. Buttons are 28px (Waveform 30px), line icons, never emoji; a button at the end of the row sits 6px from the edge (Waveform 7px). Text ends in “…”: a label at 160px, a detail at 200px, a provider name at 110px, and no pill is wider than 480px, where only the detail gives way. The hidden recording pill is a row-height pill with the Myna glyph. Positions: bottom centre (default), top centre, bottom right, top right, inside the visible frame (clear of the menubar and Dock). Errors always say what's wrong and what to do (title + hint). When Dictate with cleanup falls back, the pill says "Added without cleanup" with the reason; a cleanup that works looks like any other paste.
- **Transcript row.** Speaker and time in a 112px left margin, right-aligned; prose in the reading style. In the narrow inspector, speaker and time sit inline above the text. Never chat bubbles.
- **Possibly muted group.** Collapsed row between transcript rows: caution dot plus "N segments while possibly muted", with Show. Expanded, each segment has Play and Include. An included segment keeps a caution marker in its margin so the decision stays visible.
- **Chat.** Assistant messages are plain reading text. User messages are an accent bubble, right-aligned, radius 18 with the bottom-right corner 6.
- **Empty and error states.** A heading, one sentence, one action. No screen ever renders blank.

## Motion

- `--dur` 180ms with `--ease-out` for things appearing and toggling; `--dur-fast` 120ms with `--ease-in` for things leaving and for hovers. Popovers and toasts enter with an 8px rise plus fade.
- Only live indicators loop: the recording dot (`--pulse`) and level bars. Skeletons pulse while loading.
- **No jitter.** A screen never shifts or pops in after it appears. Load a screen's data before showing it (route `load`, or before the window shows); reserve space for anything that arrives later (fixed row heights, skeletons the size of the real content, `tabular-nums` for changing numbers); never let text wrap or controls resize when state changes. A Settings component never reads its first state in `onMount`; it comes from the route's `+page.ts`. Polish is judged on the real app.
- `prefers-reduced-motion` sets every duration to 0 and stops loops. `prefers-contrast: more` makes hairlines strong and lifts `--text-3` to `--text-2`.

## Accessibility

- Text 4.5:1 minimum on every surface, both themes, every accent (enforced by `check-contrast.mjs`).
- Visible focus: 2px `--focus-ring`, 2px offset, on every interactive element. Menus move focus with arrows and close on Esc.
- Status never relies on colour alone.
- Hit areas at least 24×24 even when the glyph is smaller.

## Voice

Plain and short. Say what happens: "Writing up your notes…", "Added where you were typing". No marketing adjectives, no exclamation marks. Sample content is always labelled "Sample data".

- A row's description is a sentence and keeps its period, like macOS Settings. Headings, labels, buttons, pills and status words ("Not tested yet", "Coming later") don't.
- Say a thing once. An explanation that applies to every row goes in the section's help line, not on each row.
- Troubleshooting shows only when it applies: a hint for a stuck permission appears after the user has been to System Settings and come back, not before.

## Open decisions

These are places where the prototype and the spec disagree. They need your call before the stories that touch them:

1. **Module names.** The prototype says "Voice typing" and "Meeting notes". `PRODUCT.md` and the spec say "Dictation" and "Meetings".
2. **Possibly-muted UI.** The spec's core privacy feature does not appear in the latest prototype's transcript panel. The component above is drawn from the spec; the specimen shows it.
3. **Older macOS.** Myna draws its own window corners, panels and shadows, and gets the blur from the same native vibrancy view on every version, so it should look the same on 14.2, 15 and 26. Story 01 checks this on real machines (fine to differ, not fine to look bad).
