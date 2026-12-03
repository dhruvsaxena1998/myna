# Updater and signing facts

Researched 2026-11-04 for ticket 02 (the issue “Updater and signing facts” (milestone 14 · Release and auto-update)). Myna is on `tauri` 2.12.5 (`src-tauri/Cargo.lock`), version `0.0.1-beta2`, no `bundle.macOS.entitlements`, `hardenedRuntime` left at its default.

Sources are Tauri's own source and docs, and Apple's docs and DTS posts. Where I ran a command on this Mac to check a claim, it says "tested". Tests used a throwaway keychain and a toy C binary under `/tmp`. Nothing touched the real keychain or TCC database. Whatever I could not confirm is marked **unconfirmed**.

Source key:
- `updater.rs`, `config.rs`, `lib.rs`: [plugins-workspace `v2` branch, `plugins/updater/src`](https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/updater/src)
- JS API: [`guest-js/index.ts`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/guest-js/index.ts)
- Docs: [Tauri v2 updater plugin](https://v2.tauri.app/plugin/updater/), [macOS signing](https://v2.tauri.app/distribute/sign/macos/)
- Action: [tauri-action `dev`](https://github.com/tauri-apps/tauri-action/tree/dev)

---

## 1. Updater: channels, versions, notes, download, install

### Pointing each install at its own feed at runtime

Yes, from Rust. `UpdaterBuilder::endpoints(Vec<Url>)` replaces the `endpoints` value from `tauri.conf.json` ([updater.rs `endpoints`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)). Endpoints are tried in order and the first valid release wins. On release builds a non-HTTPS URL is rejected.

The JS `check()` cannot do this. Its options are `headers`, `timeout`, `proxy` and `target` ([index.ts `CheckOptions`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/guest-js/index.ts)). The docs say the endpoint, pubkey and version comparator overrides are Rust-only "for security reasons" ([docs](https://v2.tauri.app/plugin/updater/)). Myna would pick the URL in Rust from the Channel setting:

```rust
app.updater_builder()
   .endpoints(vec![url_for_channel.parse()?])?
   .build()?
   .check().await?
```

Still needed in config: `plugins.updater.pubkey`. A config `endpoints` list is optional when the code sets endpoints, since `build()` only fails with `EmptyEndpoints` when neither route sets any.

The endpoint URL accepts `{{current_version}}`, `{{target}}`, `{{arch}}` and `{{bundle_type}}`. Static files such as `stable.json` need none of them. An unused template variable is harmless.

### Feed format

Static file, per the [docs](https://v2.tauri.app/plugin/updater/):

```json
{ "version": "", "notes": "", "pub_date": "", "platforms": { "darwin-aarch64": { "signature": "", "url": "" } } }
```

- `version` and each platform's `url` and `signature` are required. `notes` and `pub_date` (RFC 3339) are optional.
- `signature` is the file's contents, not a path or URL.
- Tauri validates the whole file before it compares versions, so every platform entry must be valid.
- Target lookup tries `darwin-aarch64-app` first, then `darwin-aarch64` (`updater.rs`, `get_urls`).
- A feed where `version` is not newer returns "no update", not an error.

### Version comparison

- Default rule: `release.version > current_version`, comparing `semver::Version` values ([updater.rs `update_from_release`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)). A leading `v` is tolerated.
- Under semver, `0.2.0-beta.1 < 0.2.0` ([semver.org, rule 11](https://semver.org/#spec-item-11)). So a beta user is offered the matching stable, and a stable user on `0.2.0` is not offered `0.2.0-beta.1`.
- Never downgrade: this is already the default. Two ways to loosen it exist (`allowDowngrades` in config, or a custom `version_comparator`), and Myna should use neither. A custom comparator replaces the default entirely and also overrides `allowDowngrades` ([config.rs docs for `allow_downgrades`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/config.rs)).
- Optional hardening: `requireSignedVersion` (default `false`). It compares the `version` in the feed with the version Tauri recorded inside the update's signature, so a tampered feed cannot pair a high version number with an older signed build. The source comment says that, with it off, an attacker can serve an old signature. It rejects releases signed before the CLI started recording versions, which does not apply to a project with no releases yet. Worth turning on from the first release.

**Contradicts an assumption, in part: pre-release names matter.** The repo's current version is `0.0.1-beta2` (no dot). Semver compares pre-release identifiers piece by piece, split on dots. `beta2` against `beta.1`: the first pieces are `beta2` and `beta`, and `beta` is a prefix of `beta2`, so `beta` sorts lower. Result: `0.0.1-beta.1`, `0.0.1-beta.9` and every later `0.0.1-beta.N` all compare **lower** than the installed `0.0.1-beta2`, and that build is never offered an update to them. This is my reading of the semver rule; I did not run it through the Rust crate. The plan to use `-beta.N` tags is right (`beta.10 > beta.9` only holds with the dot, since otherwise `beta10 < beta9` as text). The first `-beta.N` build has to be `0.0.2-beta.1` or higher, or `0.0.1-beta2` installs are stranded.

Related channel point: a beta user on `0.3.0-beta.2` only moves to the stable `0.3.0` if `beta.json` also points at it. The release workflow should write both feeds when it publishes a stable tag. Otherwise beta users stay on the last beta until the next beta.

### Notes carry Markdown

`notes` is passed through as a string into `Update.body` (`updater.rs`, `body: release.notes`). Tauri neither parses nor strips it. Rendering it is Myna's job. The Tauri docs say only that `notes` holds "notes about the update".

Where the text comes from when `tauri-action` builds `latest.json`: its `releaseBody` **input**, not the release's existing body ([upload-version-json.ts](https://github.com/tauri-apps/tauri-action/blob/dev/src/upload-version-json.ts) takes `body`, which [index.ts](https://github.com/tauri-apps/tauri-action/blob/dev/src/index.ts) reads from the `releaseBody` input). A workflow that writes its own `stable.json` / `beta.json` can read the real release body with `gh release view`, so no `tauri-action` input trick is needed.

### Separate download and install, and installing at quit

- Rust: `Update::download(on_chunk, on_finish) -> Vec<u8>` downloads and verifies the signature. `Update::install(bytes)` verifies again and installs. `download_and_install` just runs both ([updater.rs](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)).
- JS: `update.download()`, `update.install()` and `update.downloadAndInstall()` all exist ([index.ts](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/guest-js/index.ts)). The docs show the JS call after `downloadAndInstall` is `relaunch()`, and say restarting immediately is not required ([docs](https://v2.tauri.app/plugin/updater/)).
- "Download now, restart later" works. On macOS `install` swaps the bundle on disk while the old process keeps running, and a relaunch is needed afterwards (the `download_and_install` doc comment: "macOS / Linux: You need to relaunch the app").
- "Install at quit" is not a built-in. If Myna wants it, it has to keep the downloaded bytes (or the JS `Update` resource) and call `install` from its own exit handler. I did not check how `RunEvent::ExitRequested` interacts with a long install, so treat quit-time install as **unconfirmed**. The simpler design is: download in the background, install on the user's "Restart now".
- `on_before_exit` exists but is only for Windows, run just before the Windows installer starts. It is not a quit hook on macOS.

---

## 2. Replacing the app outside /Applications, and App Translocation

How `install` replaces the app on macOS (`install_inner` in [updater.rs](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)):

1. The target is the `.app` found from `current_exe()` (`extract_path_from_executable`), wherever it runs from.
2. It unpacks the `.app.tar.gz` into a temp directory **on the same volume as the app**: the system temp dir if that volume matches, otherwise the folder next to the app. If neither is on the app's volume it refuses before touching anything (`TempDirNotOnSameMountPoint`).
3. It swaps the old and new bundles atomically (`renamex_np` with `RENAME_SWAP`). If the file system cannot swap, it falls back to two renames and restores the old app on failure.
4. Only on a **permission error** does it ask for administrator rights, through an AppleScript `do shell script ... with administrator privileges` prompt. Other errors are returned.
5. It runs `touch` on the app.

So `~/Applications`, the Desktop and Downloads work like `/Applications`, with no prompt, when the user owns the folder. `/Applications` is usually writable by admin users, so that case needs no prompt either. A non-admin user, or an app owned by root, gets the password prompt.

App Translocation:

- What it is, per Apple DTS (Quinn): "Gatekeeper path randomisation ... When you run a newly downloaded app, the system executes the app from a randomised path." The exact conditions "are not documented and have changed over time." Moving the app with Finder "cleared the state that triggered app translocation." There is no supported way to detect translocation or to find the original path ([Apple forums, App Translocation Notes](https://developer.apple.com/forums/thread/724969)).
- Apple's Platform Security Guide is said to describe the location as read-only. I did not re-read that page, so the read-only part is **unconfirmed from a primary source**.
- Effect on the updater: **unconfirmed by test, and the Tauri source does not mention translocation.** By reading the code: a translocated app reports its randomised path from `current_exe()`, so the updater would try to swap a bundle inside that mount. If the mount is read-only the swap fails. The code asks for admin rights only on `PermissionDenied`; a read-only error probably falls through to the rename fallback and then returns an error. I expect a failed update, not a corrupted app, since the swap and fallback restore the old app on failure. I have not reproduced this. Checking it needs a real quarantined download, which I did not do here.
- What triggers it for Myna: only a quarantined app launched from where it was unpacked. The updater's own download goes through `reqwest` and nothing in the source sets a quarantine attribute, so an app installed by an update is not re-translocated. That is my reading, not tested.
- Practical mitigations, from Apple's notes and the usual practice: ship a DMG (already in `targets`), so the user drags the app to Applications, which clears the state. The updater could also detect that the app path starts with `/private/var/folders/` and `AppTranslocation` and show "Move Myna to Applications first" instead of a failed install. Apple says no supported detection exists, so this would be a heuristic.

---

## 3. Self-signed certificate: TCC grants, creating it, CI import

### Do Microphone, Accessibility and Screen Recording grants survive?

Expected yes, if the certificate and the code signing identifier stay the same. **Not tested end to end** (the TCC database is protected and prompts need the GUI).

What the primary sources say:
- macOS records an app's designated requirement (DR) when it grants a privacy permission, and checks that a new version still satisfies it. Apple's own example is the microphone across an update from 1.2 to 1.3 ([TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)).
- Ad-hoc code "has a DR but it's tied to that specific version of the code", so the grant is lost on each update (TN3127; Apple DTS in [forum thread 795739](https://developer.apple.com/forums/thread/795739)).
- DTS recommends "a stable code-signing identity, ideally one issued by Apple" (same thread). A self-signed one is not what DTS recommends, and Apple does not say it works. TN3127 does not cover the DR of a self-signed certificate.

What I tested: signing a toy binary with a self-signed code-signing certificate (`codesign --options runtime -i com.test.host`) and reading back its DR:

```
designated => identifier "com.test.host" and certificate leaf = H"2afd3b6035ed43fa5761e7f88449584b00797a89"
```

A second binary signed with the same certificate and identifier got the same DR text. So the DR is stable across builds, which is the property TCC needs. It is tied to the leaf certificate's hash.

Consequences:
- Keep the same `.p12` forever. A new certificate with the same name has a different hash and a different DR, so every permission resets once.
- The certificate expires, and renewing it changes the hash. Give it a long life (10 years below).
- Keep the code signing identifier fixed (it defaults to the bundle id `com.dhruvsaxena.myna`).

### Creating the certificate (tested on macOS, OpenSSL 3)

```sh
cat > cert.cnf <<'E'
[req]
distinguished_name=dn
x509_extensions=ext
prompt=no
[dn]
CN=Myna Self-Signed
[ext]
basicConstraints=critical,CA:false
keyUsage=critical,digitalSignature
extendedKeyUsage=critical,codeSigning
E
openssl req -x509 -newkey rsa:2048 -nodes -keyout k.pem -out c.pem -days 3650 -config cert.cnf
openssl pkcs12 -export -inkey k.pem -in c.pem -out myna.p12 -passout pass:<pw> \
  -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1
base64 -i myna.p12 | pbcopy   # value for the GitHub secret
```

- The `-keypbe/-certpbe/-macalg` flags matter: a plain OpenSSL 3 export failed to import with "MAC verification failed". Tauri's own importer passes `-f pkcs12` explicitly for that reason ([keychain.rs `import_certificate`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-macos-sign/src/keychain.rs)), but a hand-written step should use the legacy flags.
- Keychain Access's "Certificate Assistant" is the GUI route and gives the same result.
- The certificate shows `CSSMERR_TP_NOT_TRUSTED` in `security find-identity -p codesigning` and 0 "valid" identities. `codesign -s "Myna Self-Signed" --keychain <kc>` signed fine anyway (tested).
- `spctl -a` rejects the result (tested). Gatekeeper treats it as unidentified-developer code, so first launch needs the user to approve it in System Settings > Privacy & Security. This is true of any build without a Developer ID and notarization.

### Importing into a GitHub Actions macOS runner for `tauri build`

**Important: Tauri's `APPLE_CERTIFICATE` route does not accept this certificate.** When `APPLE_CERTIFICATE` and `APPLE_CERTIFICATE_PASSWORD` are set, Tauri imports the `.p12` into a temp keychain and then looks for a certificate whose name starts with an Apple prefix (`Apple Development:`, `Developer ID Application:`, `Apple Distribution:` and similar) and that has an Organizational Unit (the Team ID). A self-signed `CN=Myna Self-Signed` has neither, so it fails with `ResolveSigningIdentity` / `CertificateMissingOrganizationUnit` ([identity.rs](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-macos-sign/src/keychain/identity.rs), [keychain.rs `with_certificate_file`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-macos-sign/src/keychain.rs)). I read this in the source; I did not run `tauri build` with it.

Route that avoids it: leave `APPLE_CERTIFICATE` unset, import the key yourself, and give Tauri only the name. With only `APPLE_SIGNING_IDENTITY` (or `bundle.macOS.signingIdentity`) set, Tauri takes the plain-name path (`Keychain::with_signing_identity`) and runs `codesign --force -s "<name>" --options runtime [--entitlements f] <path>` with no `--keychain` argument ([keychain.rs `sign`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-macos-sign/src/keychain.rs)). That needs the temp keychain on the search list. The import step, following Tauri's [documented CI steps](https://v2.tauri.app/distribute/sign/macos/) and the commands I ran:

```yaml
- name: Import signing certificate
  env:
    CERT_P12_BASE64: ${{ secrets.SELF_SIGNED_P12_BASE64 }}
    CERT_PASSWORD: ${{ secrets.SELF_SIGNED_P12_PASSWORD }}
  run: |
    KC=$RUNNER_TEMP/build.keychain-db
    echo "$CERT_P12_BASE64" | base64 --decode > $RUNNER_TEMP/c.p12
    security create-keychain -p tmp "$KC"
    security set-keychain-settings -lut 3600 "$KC"
    security unlock-keychain -p tmp "$KC"
    security import $RUNNER_TEMP/c.p12 -k "$KC" -P "$CERT_PASSWORD" -T /usr/bin/codesign
    security set-key-partition-list -S apple-tool:,apple: -s -k tmp "$KC"
    security list-keychains -d user -s "$KC" $(security list-keychains -d user | tr -d '"')
# then: APPLE_SIGNING_IDENTITY="Myna Self-Signed" tauri build
```

Everything except the last two lines I ran in a throwaway keychain (`create`, `unlock`, `import -T codesign`, `set-key-partition-list`, `find-identity`). Adding the keychain to the search list on a runner and having `tauri build` find it by name I did **not** run, since changing the user's search list here was out of bounds. `codesign --keychain` by name did work.

Other Tauri notes:
- `hardenedRuntime` defaults to `true` ([tauri-utils config.rs](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-utils/src/config.rs)), so the app is already built with `--options runtime`.
- No notarization variables means no notarization. Tauri's doc says a free Apple account cannot notarize.

---

## 4. `disable-library-validation` with a self-signed hardened app

Works, and it is **required** here. Tested with a hardened-runtime toy binary signed by the self-signed certificate, loading a separately signed dylib with `dlopen`:

| Host signing | Dylib signing | Result |
| --- | --- | --- |
| hardened, no entitlement | ad-hoc | **fails**: "mapping process and mapped file (non-platform) have different Team IDs" |
| hardened, no entitlement | same self-signed certificate | **fails**, same message |
| hardened + `com.apple.security.cs.disable-library-validation` | ad-hoc | **loads** |

So library validation rejects even a dylib signed by the same self-signed certificate, because a self-signed certificate has no Team ID to match. A ONNX Runtime dylib downloaded at run time (story 03.9) needs the entitlement under this signing setup. It would also need it under a Developer ID, unless the library is signed with the same Team ID (a downloaded third-party dylib is not).

What Apple says ([entitlement docs](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.disable-library-validation)): library validation blocks libraries not signed by Apple or by the same Team ID as the main executable. "Gatekeeper runs extra security checks on programs that have it disabled." In the App Translocation notes Apple's DTS calls library validation the best defence against loading malicious code, so this is a deliberate weakening.

Does it change anything for updates?
- The updater's own checks do not depend on it: it verifies a minisign signature over the `.app.tar.gz` before installing.
- It does not change the DR, so it does not affect TCC persistence. The entitlements are part of the signature but not of the DR text I printed (the DR had no entitlement term).
- Tauri applies the entitlements file at signing time: set `bundle.macOS.entitlements` to a plist; `codesign --entitlements` is passed (keychain.rs `sign`). No entitlements file exists in the repo today (a search for `entitlements` found nothing).
- Gatekeeper's extra check applies on first launch. With a self-signed certificate the user is already approving it manually. I could not test the extra check against a notarized build. For later notarization with this entitlement: **unconfirmed**.

---

## 5. What gets uploaded, and the fixed `updater` release

### With `createUpdaterArtifacts`

Set `bundle.createUpdaterArtifacts: true` in `tauri.conf.json` and export `TAURI_SIGNING_PRIVATE_KEY` (path or content) and optionally `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. `.env` files do not work for these ([docs](https://v2.tauri.app/plugin/updater/)). Generate the key with `tauri signer generate -w ~/.tauri/myna.key`.

On macOS the build produces, next to the usual bundles:
- `Myna.app.tar.gz` (the updater bundle)
- `Myna.app.tar.gz.sig` (its minisign signature; this text goes into the feed's `signature`)

plus the `.dmg` because `targets` has `app` and `dmg`. The tar.gz is made from the already-signed `.app` ([updater_bundle.rs](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/updater_bundle.rs)). The Tauri signing key is separate from the Apple/self-signed certificate. The updater also needs the `updater:default` capability and `tauri-plugin-updater` registered, neither present today.

### What `tauri-action` uploads

Reading [index.ts](https://github.com/tauri-apps/tauri-action/blob/dev/src/index.ts), [upload-release-assets.ts](https://github.com/tauri-apps/tauri-action/blob/dev/src/upload-release-assets.ts) and the [README inputs](https://github.com/tauri-apps/tauri-action#readme):
- It creates or finds a GitHub release for `tagName` (or `releaseId`) and uploads the bundles it built: DMG, `.app.tar.gz`, and the `.sig` (`uploadUpdaterSignatures` defaults to true).
- With `uploadUpdaterJson` (default true) it also writes **`latest.json`** to **that same release**. It merges `platforms` from any existing `latest.json` on the release, sets `version` from the app version and `notes` from the `releaseBody` input, and points each `url` at the GitHub asset API URL (`.../releases/assets/<id>`). If `releaseId` is used without `tagName`, URLs point at `releases/latest/download/...`.
- It has no concept of `stable.json` / `beta.json` or of one fixed release. For this design set `uploadUpdaterJson: false`, or skip the action.

### Plain `tauri build` plus `gh`

Also workable and simpler to reason about, since the feed logic is yours anyway. A workflow on a `v*` tag can:

1. Build with the import step above and the two Tauri env vars.
2. Create the tag's release (`gh release create`, `--prerelease` when the tag has `-beta.`) and upload the DMG, `.app.tar.gz`, `.sig`.
3. Build the feed JSON (`version` from the tag, `notes` from `gh release view <tag> --json body -q .body`, `pub_date` now, `platforms.darwin-aarch64` with `url` = the tag release's asset download URL and `signature` = the `.sig` file contents).
4. Overwrite the feed on the fixed `updater` release: `gh release upload updater beta.json --clobber`, and for a stable tag also `stable.json` and `beta.json`. `--clobber` replaces an asset of the same name (documented in `gh release upload --help`; I did not run it here). The `updater` release is created once by hand, marked as a pre-release or left latest as wanted.

URL note: GitHub's `releases/download/<tag>/<file>` links work for public repos and need no token. The updater sends `Accept: application/octet-stream` for the download, so the API asset URLs `tauri-action` writes also work ([updater.rs, download headers](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)). The feed itself is fetched with `Accept: application/json`. Feed URLs for a fixed release are `https://github.com/dhruvsaxena1998/myna/releases/download/updater/stable.json` (and `beta.json`). I did not fetch one, since none exists yet. GitHub serves these through a redirect, which the updater's HTTP client should follow; **unconfirmed** until tried.

---

## Summary of things that contradict the planning assumptions

1. **Per-channel feed URLs at runtime**: holds, but only from Rust (`UpdaterBuilder::endpoints`). The JS `check()` cannot set them.
2. **`-beta` versions compare correctly**: holds for `-beta.N` against stable, with one trap. The current `0.0.1-beta2` sorts **above** `0.0.1-beta.N`, so it would never be offered those. Start the dotted tags from a higher version.
3. **Self-signed certificates keep TCC grants**: plausible and consistent with Apple's description of DRs (tested: the DR is `identifier ... and certificate leaf = H"<hash>"`, stable for a fixed certificate), but not tested against TCC, and Apple's DTS recommends Apple-issued identities. The grant breaks if the certificate is ever replaced or expires and is re-created.
4. **Not asked, but it changes the plan**: Tauri's `APPLE_CERTIFICATE` CI import rejects a certificate with no Apple-style name and Team ID, so the workflow needs its own keychain step and `APPLE_SIGNING_IDENTITY` by name.
5. `tauri-action` writes `latest.json` onto the tag's release, not `stable.json` / `beta.json` on a fixed release, and takes `notes` from its own input.
