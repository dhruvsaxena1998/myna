# 14: Release and auto-update

Tracked in GitHub: [milestone “14 · Release and auto-update”](https://github.com/dhruvsaxena1998/myna/milestone/5) and [#70](https://github.com/dhruvsaxena1998/myna/issues/70).
**GitHub:** milestone "14 · Release and auto-update"
**Spec stories:** 4
**Depends on:** 01

Cut a release by pushing a tag; installed copies of Myna find it, download it and update themselves.

> Planned in the [auto-update map](https://github.com/dhruvsaxena1998/myna/issues/70). Facts and sources: [updater and signing facts](../../research/auto-update/02-updater-facts.md).

**Code:** Rust `update.rs`, `notify.rs`; UI `src/routes/update/`, `src/lib/updates.svelte.ts`; release `scripts/release.sh`; tests `tests/update.spec.ts`, `tests/about.spec.ts`, Rust tests in `update.rs`.

## How it works today

- Myna checks for new releases on its [Channel](../../../../GLOSSARY.md#updates). Beta gets betas and newer stable releases, stable gets stable releases only, and a new install starts on the channel of its build. ([PR #85](https://github.com/dhruvsaxena1998/myna/pull/85), [commit](https://github.com/dhruvsaxena1998/myna/commit/1b456edf4227a4a020ab270f5f19f71d9b6702ae))
- Settings › General › Updates has the [Update mode](../../../../GLOSSARY.md#updates): Check and download, the default, Check only, or Off, where only Check for updates checks. ([PR #85](https://github.com/dhruvsaxena1998/myna/pull/85), [commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f))
- Check frequency sets the automatic checks to at launch and daily, daily, or weekly. A relaunch before the next check is due still shows an update that the last check found. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2d52e698da5ef54274635cd7a1d952cee959c8f9))
- The update row in Settings › General has one button for each state: Check for updates, View update, or Restart to update. ([commit](https://github.com/dhruvsaxena1998/myna/commit/6437ec2ffb4d8be07eac8f27ed38d1706335183f))
- The Software update window shows What's new from the release notes and the buttons for the state: Later and Download and restart, a progress bar with Cancel, Restart now, OK, or Close and Try again. ([PR #86](https://github.com/dhruvsaxena1998/myna/pull/86), [commit](https://github.com/dhruvsaxena1998/myna/commit/538e41b732caddde81363ae9d86758e93a8a333b))
- The window opens from the button, the notification or the menubar item. An automatic check never opens it, and stays quiet when it fails, so the next check tries again. ([PR #86](https://github.com/dhruvsaxena1998/myna/pull/86), [PR #85](https://github.com/dhruvsaxena1998/myna/pull/85))
- Myna sends one macOS notification per version, when the update is available in Check only or ready in Check and download. The menubar shows Update available or Restart to update while an update waits. ([commit](https://github.com/dhruvsaxena1998/myna/commit/bcd335aaec30ededbaffef2b995a00b2b9726253))
- A release is cut on the maintainer's Mac: an annotated `v*` tag, then `scripts/release.sh`, which builds, signs and publishes the DMG and the update files and rewrites the update feeds. ([PR #120](https://github.com/dhruvsaxena1998/myna/pull/120), [commit](https://github.com/dhruvsaxena1998/myna/commit/889d89d9745b4b444c19291deed5194e40fd3a1c))

### Requirements

- Myna never installs an update while you dictate or record. Restart now waits and says "Finish recording first". ([PR #85](https://github.com/dhruvsaxena1998/myna/pull/85), [PR #86](https://github.com/dhruvsaxena1998/myna/pull/86))
- An update that fails its signature check is never installed, and Myna always shows that failure, also after an automatic check. ([commit](https://github.com/dhruvsaxena1998/myna/commit/1b456edf4227a4a020ab270f5f19f71d9b6702ae))
- Myna never offers an older version, also after you switch from beta to stable. ([PR #85](https://github.com/dhruvsaxena1998/myna/pull/85))
- A beta release never goes into the stable feed. ([PR #84](https://github.com/dhruvsaxena1998/myna/pull/84), [commit](https://github.com/dhruvsaxena1998/myna/commit/889d89d9745b4b444c19291deed5194e40fd3a1c))

### Decisions

- **Releases are built and published by a script on the maintainer's Mac, not by CI.** Why: GitHub's macOS runners never picked up the release job in three tries. Why not CircleCI: it needed a work account. ([PR #120](https://github.com/dhruvsaxena1998/myna/pull/120), [PR #119](https://github.com/dhruvsaxena1998/myna/pull/119))
- **Every release is signed with the same self-signed certificate.** Why: macOS ties the Microphone and Accessibility grants to the signature, so the same certificate keeps those grants across updates. ([PR #120](https://github.com/dhruvsaxena1998/myna/pull/120), [updater and signing facts](../../research/auto-update/02-updater-facts.md))
- **Versions read `X.Y.Z` or `X.Y.Z-beta.N`.** Why: the updater compares versions as semver, where `beta2` sorts above every `beta.N`. ([PR #84](https://github.com/dhruvsaxena1998/myna/pull/84), [commit](https://github.com/dhruvsaxena1998/myna/commit/a2300341f2899da9fc83f29635c9dbf3fdb7cfcf))
- **The release notes are the message of the annotated tag.** Why: the release must have its notes when the script writes the feed from it. Why not notes typed into GitHub afterwards: the tag push was the only step, so no later step could add them. ([PR #84](https://github.com/dhruvsaxena1998/myna/pull/84))
- **The `updater` release that holds the feeds is a pre-release.** Why: GitHub marks the newest release that is not a pre-release as Latest, so the repo showed "Update feeds" as the latest release. ([PR #115](https://github.com/dhruvsaxena1998/myna/pull/115), [commit](https://github.com/dhruvsaxena1998/myna/commit/9ebaa207f45783576df87a2d1db0790922f2787a))
- **Update requests give up a connection after 4 seconds.** Why: some networks drop one of GitHub's download addresses, and each check or download then waited about 75 seconds. ([commit](https://github.com/dhruvsaxena1998/myna/commit/2d52e698da5ef54274635cd7a1d952cee959c8f9))
- **What's new renders the notes as Markdown with raw HTML turned off.** Why: the notes come from the feed and are not trusted. Why not a renderer of Myna's own: a widely reviewed library does it in three lines. ([PR #86](https://github.com/dhruvsaxena1998/myna/pull/86))

## Plan (history)

### Stories
- As a user, I want to install from a DMG and have Myna keep itself up to date, so that I never re-download DMGs.
- As a user, I want to choose how much Myna does on its own about updates, and whether I get betas.
- As a user, I want to see what's new before I restart.

### Done when
- [ ] Pushing a `v*` tag builds, signs and publishes a release; nothing else does
- [ ] An installed beta finds, downloads and installs the next beta, and Microphone and Accessibility stay allowed
- [ ] About, the update pop-up, the notification and the menubar item match `docs/index.html`
- [ ] A teammate installs on a clean Mac

### Decisions
- Releases come from GitHub Releases of the public repo, cut only by pushing a `v*` tag from your machine. `-beta.N` tags are the beta Channel, plain tags stable.
- Feeds live on one fixed release, tag `updater`: `stable.json` and `beta.json`, rewritten by the workflow on every release. Beta also gets newer stable releases; stable never sees betas. The feed URL is picked at runtime in Rust (`UpdaterBuilder::endpoints`), never from JS.
- Versions are semver with a dotted pre-release (`0.0.2-beta.1`). `0.0.1-beta2` sorts above every `beta.N`, so the first updater build is `0.0.2-beta.1` or later. Never downgrade, including when switching beta → stable.
- Signing: a self-signed code-signing certificate (10-year validity, same `.p12` forever) so TCC grants survive updates. The workflow imports it itself; Tauri's `APPLE_CERTIFICATE` import rejects self-signed certs. A paid Developer ID comes later and resets permissions once.
- Update mode: Check and download (default), Check only, Off. Automatic modes check at launch and every 24 h. Off checks only from the button.
- New installs start on their build's Channel; switchable in About.
- Notify = one macOS notification per version (permission asked the first time there is one), plus a lasting menubar item and the About row. The pop-up opens from the button, the menubar item or the notification, never on its own in the automatic modes.
- The pop-up shows the newest release's notes only, written as the annotated tag's message (Markdown, `git tag -a --cleanup=verbatim`), which becomes the release body and the feed's `notes`. Buttons: Later, Download and restart, Restart now, OK, Try again, Close. No Skip.
- Installing happens on Restart now, never at quit (not built into the updater), and never while dictating or recording.
- Automatic modes fail quietly and retry at the next check; a manual check shows the error; a bad signature is always shown.

### Tickets
1. Updater key and signing certificate (human): create both, store in the password manager and GitHub secrets, record the public key
2. Release workflow: `v*` tag → build → sign with the self-signed cert → GitHub Release with updater artifacts → rewrite `stable.json` / `beta.json` on the `updater` release; version moves to dotted pre-releases
3. Updater core and About: `tauri-plugin-updater`, Channel feed chosen in Rust, Update mode and Channel saved, launch + 24 h checks, download then install on restart, never while busy; About's Version row, Update mode and Channel rows
4. Update pop-up: its own small window with What's new (rendered Markdown) and every button state
5. Notification and menubar item: once per version, permission on first use, both open the pop-up
6. Fresh-install and update check (human): install a beta on a clean Mac, publish the next beta, update in place, permissions kept
