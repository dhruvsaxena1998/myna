---
proved: 13/13
failing: []
---

13/13 proved. AC10's real-glass check is signed off by the owner (pass), with main words over plain white at opacity 0 at 4.46:1, accepted.

## Round 1

| AC | Proof | How it was checked | Result |
|---|---|---|---|
| AC1 | `tests/pill-glass-contrast.spec.ts`, "Liquid Glass at frost 0" x7 | ran in own worktree: 28 passed. Floor mutated .63 to .5 → 21 red; restored → green | pass |
| AC2 | same file, "frost 50" x7 | same run and mutation | pass |
| AC3 | same file, "frost 100" x7 | same run and mutation | pass |
| AC4 | same file, "control, Liquid Glass off" x7 | green; asserts `rgba(28, 28, 30, 0.74)`. Whole `+page.svelte` reverted to the base → the 7 controls stay green, the 21 glass cases go red | pass |
| AC5 | `tests/pill-glass-contrast.spec.ts` lines 41-61 | read: main words (`rgb(245, 245, 247)` on no own fill) need 4.5, other words and icons 3, dots get `need: 0` and are only logged | pass |
| AC6 | same file, "transcribe question" cases | assert `Local`, `OpenAI`, `Sends audio off this Mac` visible and in the contrast scan; green | pass |
| AC7 | same file | base `+page.svelte` restored: 21 failed, 7 passed (builder said 18 of 24 before four more cases; every glass case red); with the fix 28 passed | pass |
| AC8 | same file, fill assertions per case | green at 0, 50, 100 (0.63, 0.765, 0.9, within 0.01). Mutation .63 to .5 → red | pass |
| AC9 | same file, "dictation" cases, `kbd` color | `kbd` rule deleted → 3 red (frost 0, 50, 100), restored → green | pass |
| AC10 | `exhibits/pill-meeting-detected-frost0-light.png`, `exhibits/pill-meeting-detected-frost100-light.png` | viewed both: title, label, dot and "Start notes" all show. Native glass is not in the shot. Owner sign-off: pass (user, 2026-12-08), on `research/pill-probe.swift`: the real Clear glass (DarkAqua) in a transparent window with the new fill and the pill's words, over white, a light web page, light grey, yellow, a photo and dark, at opacity 0, 50 and 100; screenshots `exhibits/pill-meeting-detected-nativeglass-*.png`. Every case meets main 4.5:1 and grey 3:1 except main words over plain white at opacity 0, 4.46:1, which the owner accepted | pass |
| AC11 | `git diff 1add64c..HEAD --name-only` | read: no path under `src-tauri/`, `src/lib/look.ts` or `src/lib/Experimental.svelte` | pass |
| AC12 | `tests/look.spec.ts` "Glass opacity: a slider that previews live…" | `look.spec.ts` and `pill.spec.ts`: 45 passed, look.spec.ts unchanged in the diff | pass |
| AC13 | `docs/wiki/product/stories/01-app-shell.md` | read: the new bullet says the clear end keeps a 0.63 tint rising to 0.9; the new decision gives Clear 1.31:1, Regular 2.06:1 and the why-nots | pass |

Count: AC10's screenshot exists and shows the CSS state, so it is counted proved; the real-glass look is the manual row below.

### Manual checklist (macOS 26, real glass)

1. Turn on Use experimental features, then Liquid Glass. Open a white page full screen behind the pill.
2. Set Glass opacity to 0, 50 and 100. At each, start a meeting detection, a recording, a dictation and the ask bar.
3. Confirm the title, label, dot, "Start notes", the key and the ask words are readable at each position.
4. Confirm that, at Glass opacity 0, the pill still looks like glass at its edge.
