# UI and UX

Read when the diff touches `src/routes/`, a `.svelte` file or `extension/`. Read `DESIGN.md` first: it is the design you check against. Walk the feature as its user would, from where they start to where they end. A failure blocks only when it stops someone using the feature, or when a criterion passes in a test but fails for a real person. Everything else is a follow-up.

- **Consistency:** spacing, type sizes, colours, radii or icons that differ from the screens next to it or from `DESIGN.md`; a new component where `src/lib/` has one.
- **Layout:** overflow, clipping, truncation with no tooltip, misalignment, content that jumps when loading ends, a narrow window (the settings window is small).
- **Themes:** a hard-coded colour instead of a token; text or borders that vanish in light or dark.
- **Accessibility:** contrast below WCAG AA, a missing or invisible focus ring, a control with no accessible name, a hit target under 24px, meaning carried by colour alone.
- **States:** what the user sees with nothing yet, while it loads, when it fails and when it partly fails. A failure with no message, or one that doesn't say what to do next.
- **Words:** labels that use internal names instead of `GLOSSARY.md`'s words, vague text ("Something went wrong"), or text that disagrees with the same thing elsewhere.
- **Keyboard:** a flow that needs a mouse, focus that lands in the wrong place after an action, Escape or Enter doing something the rest of the app doesn't.
- **Surprise:** an action with no undo and no confirm, a setting that changes something the user didn't expect, a default that is wrong for most people.

A screenshot from a Playwright spec with `fakeTauri` (`tests/tauri.ts`), in light and dark, is evidence. Name the file, the route, the state and the theme.
