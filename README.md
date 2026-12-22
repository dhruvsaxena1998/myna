# Myna

Myna (said “mai-na”, like the मैना bird) is a macOS menu bar app for voice typing and, later, meeting notes. Speech-to-text runs on your Mac, and Myna runs no AI model of its own: text cleanup uses an AI provider you add.

The app is in beta. Voice typing works today. Meeting notes are planned and not built.

## What works today

- Voice typing with a global hotkey: hold it while you talk and let go to add your words, or tap it twice to keep recording hands-free and press it again to stop. The hotkey can be a key with modifiers, fn, or any of fn ⌃ ⌥ ⇧ ⌘ held alone (one modifier, a set, or Hyper). A modifier keeps the side you pressed when you set it, shown as a small L or R wherever the key shows, so right ⌥ alone leaves left ⌥ free. A press starts listening at once; a quick tap with no second tap adds nothing. Myna keeps listening a moment after you let go, so your last word isn't cut. A shortcut with a key in it needs Input Monitoring, and Settings warns while it's missing.
- Transcribe while you talk (Settings › Understand, on by default, Parakeet TDT v3 (GGUF) only; the switch shows only with that model picked): Myna cuts your dictation at pauses while you talk and transcribes each part then, so the wait after you let go stays short however long you talk. If a part fails, Myna transcribes the whole recording as before.
- A floating pill that shows when Myna is listening, working, done or has failed, in two styles, Capsule and Waveform. Every state is one row, every button is inside the pill, and text that is too long ends in “…”. Liquid Glass (Settings › Experimental) is for the Settings window only; the pill has one flat fill. While you talk, the pill shows the last three lines of your words in a card above it (or below it at the top Positions) when Transcribe while you talk is on; "Show your words as you talk" (Settings › Listen › Pill, on by default) turns the card off. The pill shows on the screen you type on, a new Position moves it at once, and it stays on a screen when your screens change.
- A dictation with no speech in it pastes nothing: a speech check runs first, and the pill says "Didn't hear anything".
- Paste or type: Myna pastes the text and restores your clipboard, or types it letter by letter for apps that block pasting.
- Cleanup by rules: removes um, uh and repeated words, writes numbers as digits, and spells your "Words to remember" the way you want.
- Dictate with cleanup: a second shortcut sends the text through your AI provider's Fast model first. Cleanup styles set the instructions per app. If the provider is slow or fails, Myna pastes the rules result.
- AI providers: add Endpoints, choose a Main and a Fast model, and Test an Endpoint.
- Coding agents can read your meetings, while "Let your coding agents read your meetings" is on in Settings › General: over MCP, or with the `myna` command (`myna list`, `myna search`, `myna transcript`, `myna summary`, each with `--json` for one JSON object, and `--` before a query that starts with `--`). "Install command-line tool" in the same place puts `myna` in `~/.local/bin`. To teach Claude Code, Codex, OpenCode and Pi the command, run `myna skill setup`.
- Voice typing history, and Stats for nerds (experimental, in Settings › Experimental features): where the time went in each dictation and what Myna changed.
- Speech models: Parakeet TDT v3, Whisper large-v3-turbo, and Apple Speech (needs macOS 26 or later). Parakeet v3 and Whisper run on the Mac's GPU with transcribe.cpp. Audio longer than 30 s is cut at pauses before Parakeet or Apple Speech transcribes it. The voice typing model loads a few seconds after launch and stays loaded, unless you set a time under Unload model when idle (Right after each use loads it only on a key press).
- Look & appearance: light or dark, accent colour, see-through panels. Liquid Glass (experimental, macOS 26 or later) uses macOS's own glass.
- An in-app updater with a stable or beta channel.

## Planned

Not built yet. The stories are in [`docs/wiki/product/stories/`](docs/wiki/product/stories/README.md); what's open is in the GitHub milestones and issues.

- Meeting recording and notes, including mute-aware capture. Meeting notes transcribe only the speech, and only speech goes to a speech-to-text Endpoint (Transcribe again with the local model transcribes all audio that isn't silent, to get back speech the check missed)
- Local or cloud per meeting: when a meeting ends and an Endpoint is saved, the pill asks whether to transcribe it on this Mac or with the Endpoint. With no click in 10 s, the default set in Settings › Meeting notes is used. Turn on Ask before writing up to get Skip on that pill, also when meetings use the Local model with no Endpoint: a skipped meeting keeps its recording to write up later.
- Muted in the call, not recorded: while Google Meet or the Gather app shows you muted, your side of the recording is silence and the other side keeps recording. The pill says "Muted in <app>". When the call ends, recording stops at once and the pill asks whether to keep going. When the same app is in a call again within 30 seconds, the pill asks whether to resume that recording or start a new one. Calls on AirPods record the other side cleanly, and a mic that Safari or another WebKit browser turns down during a call is raised back to a normal level.
- Speakers and transcripts
- Browser extension for Google Meet and Teams
- Window video of the call (Settings › Meeting notes › Record the call’s window, off by default): a video of the call app's window, never the whole screen, played in step with the audio on the meeting page. With several windows of the app open, you pick one from previews. A covered or minimised window pauses the picture.
- Screenshots of the meeting window
- Folders
- Summary and transcript cleanup
- Chat
- Transcribe while you talk on more models (#516)

## Install

Apple Silicon Macs on macOS 14.2 or later.

1. Download the DMG from the [latest release](https://github.com/dhruvsaxena1998/myna/releases/latest) and drag Myna.app to Applications. Every release so far is marked pre-release, so if that link shows nothing, open the [releases page](https://github.com/dhruvsaxena1998/myna/releases).
2. The build is self-signed, not notarized. The first time, right-click Myna.app and choose Open.
3. Grant Microphone and Accessibility access when asked. Microphone is for listening; Accessibility is for the hotkey and for pasting or typing into other apps.

Some features above may be on `main` and not in the latest release yet. Dictate with cleanup is one of them at the time of writing.

## Develop

You need:

- macOS 14.2 or later, with Xcode (the app has a Swift part)
- [Rust](https://rustup.rs) (edition 2024, so a recent stable toolchain)
- Node.js and [pnpm](https://pnpm.io)
- [mise](https://mise.jdx.dev), to supply CMake 4.4.5, which the transcribe.cpp build needs: `mise install cmake@4.4.5`

```sh
pnpm install
mise exec cmake@4.4.5 -- pnpm tauri dev      # run the app; port 1420 must be free
pnpm run check                               # type-check the Svelte and TypeScript code
pnpm run test:ui                             # UI tests in headless WebKit, Tauri IPC faked
(cd src-tauri && mise exec cmake@4.4.5 -- cargo test)   # Rust tests
```

- `pnpm tauri dev` starts the Vite dev server on port 1420 and opens the app in the menu bar.
- `pnpm run test:ui` runs Playwright against its own Vite server, on a port between 1500 and 1999 that each checkout gets from its path, so two worktrees can run it at once (`PW_PORT` sets another). A click on an element that never shows fails after 5 s. Install the browser once with `pnpm exec playwright install webkit`.
- `cargo test` skips the tests that need downloaded speech models (they are marked `#[ignore]`).

Before you push code to `main`, run the gate:

```sh
pnpm gate     # the checks of .claude/factory/config.md's Gate table that the changed files can affect; up to 30 minutes
pnpm gate --all  # every check
```

`pnpm install` and worktree setup install a `pre-push` hook that runs `.githooks/pre-push` as committed on your local `main`, so a branch you check out can't change it. That hook lets a code push to `main` through only when the gate passed on the pushed tree, and runs the gate itself when no pass is recorded. A pass of only some checks counts only when it ran against the `main` the push lands on. Pushes to other branches, tags, and pushes that change only `docs/` or `.md` files skip it, unless one of them is `.claude/factory/config.md`, which holds the gate's table.

To see which code the tests run, measure line coverage, one command per layer. Run `mise install` first: `mise.toml` pins `cargo-llvm-cov`. The first Rust run asks to add the `llvm-tools-preview` rustup component.

```sh
pnpm coverage:rust   # Rust tests, per .rs file; builds a second, instrumented copy of the app
pnpm coverage:ui     # UI tests in WebKit, per .svelte and .ts file they load
pnpm coverage:unit   # Node unit tests, per src/lib file they import
```

The output goes to `coverage/`, which git ignores. No coverage number fails the gate. The last measurement and its gaps are in [docs/wiki/testing/coverage.md](docs/wiki/testing/coverage.md).

In a git worktree, run `scripts/worktree-setup.sh` first. See [AGENTS.md](AGENTS.md).

## Repo map

```
src/          SvelteKit UI: Settings, the main window, the pill and the update window
src-tauri/    Rust and Swift: hotkey, audio, speech models, paste, cleanup, updater
docs/         docs/index.html is the clickable design prototype; flow.html, RELEASING.md, ADRs
design/       design tokens (tokens.css), a specimen page, a contrast check
tests/        Playwright UI tests
scripts/      release.sh and worktree-setup.sh
models/       the speech and AI model catalogs
docs/wiki/    the knowledge base: feature pages (docs/wiki/product/stories/), factory pages, research notes
```

Terms are in [GLOSSARY.md](GLOSSARY.md). The design rules are in [DESIGN.md](DESIGN.md). Open [docs/index.html](docs/index.html) in a browser to click through the screens.

## Releasing

Releases are built on the maintainer's Mac with `scripts/release.sh`, run from an annotated version tag. There is no CI release workflow. Steps are in [docs/RELEASING.md](docs/RELEASING.md).
