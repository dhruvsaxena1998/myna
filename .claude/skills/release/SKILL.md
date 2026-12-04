---
name: release
description: Cut a new Myna release from main. Bumps the version, checks the README, writes the notes, tags, runs scripts/release.sh in a Rex pane, and checks the published release and update feed. Use when the user says "release", "new release", "ship a beta".
---

# Release Myna

Background: `docs/RELEASING.md` and `scripts/release.sh`. Default to the next beta (`X.Y.Z-beta.N+1`). Ask only if the user said "stable" or named a version.

## 1. Clean start

```sh
git checkout main && git pull --ff-only && git status --porcelain --untracked-files=no
wt list && wt step prune -y --foreground   # merged ones older than a day
```

Stop if the tree is dirty or `main` doesn't fast-forward. Report any worktree that is left with unmerged work; don't delete it. Prune also deletes merged branches that have no worktree.

## 2. What's in it

```sh
LAST=$(git describe --tags --abbrev=0 --match 'v*')
git log --oneline "$LAST"..main
```

Nothing but `chore:` or `docs:`? Tell the user there's nothing to release, and stop.

## 3. README is current

Every user-visible `feat`/`fix` since `$LAST` must be in `README.md` (what works, what's planned). If it's behind, update it, then commit and push `docs: README for <version>` to main.

## 4. Bump the version

Change all four, then check that they agree:
- `package.json` `"version"`
- `src-tauri/tauri.conf.json` `"version"`
- `src-tauri/Cargo.toml` `version =` (the first one)
- `src-tauri/Cargo.lock`: the `version` line right after `name = "myna"`. Find its line number with `grep -n -A1 '^name = "myna"'`; don't run a global replace.

```sh
git commit -qam "chore: release <V>" && git push -q origin main
```

This push changes code, so the `pre-push` hook runs the gate on it (`AGENTS.md`, *Tests*): 15 to 30 minutes. Run it in the background watched by Monitor, with a deadline of 40 minutes.

## 5. Release notes

Write them to a temp file from the commits since `$LAST`, with [`writing-for-humans`](../writing-for-humans/SKILL.md). Take only the section layout from the last tag (`git tag -l --format='%(contents)' "$LAST"`). Use the bullet format below, also when the bullets of an earlier tag use a different format:
- `## <Feature>` sections for the big items, then `## Smaller things`, then `## Fixes`.
- Each bullet: `- **Short name.** What the user can now do, in plain words.` No ticket numbers, file names or internals.
- Mention it when a feature sends data to a model, and where to turn it off.
- Check every line against the code on `main`. Leave out anything reverted, unfinished, or behind a switch nobody can reach.

## 6. Tag

```sh
git tag -a --cleanup=verbatim v<V> -F "$NOTES" && git push -q origin v<V> && git checkout -q v<V>
```

## 7. Run the script in a Rex pane

The script asks for the updater key password, which only the user can type. Open a pane below this one. Capture the status straight after the script, because `$?` from any later command is wrong:

```sh
rex split -b "$REX_BLOCK" --split=below --focus=true -- zsh -ic \
  'cd <repo> && scripts/release.sh v<V>; s=$?; echo; echo "release.sh exited with $s"; exec zsh -i'
```

`rex split` prints the new block id; that's `<pane>` below. Tell the user: "Type the updater key password in the pane below." Then wait with Monitor, using an until-loop on `rex capture -b <pane> --trim | grep -q "release.sh exited with"`. Don't poll by hand. A build takes 4 to 10 minutes.

## 8. Check what was published

All three must pass. The pane's text is not enough:

```sh
gh release view v<V> --json isPrerelease,assets -q '.isPrerelease, .assets[].name'   # .dmg, Myna.app.tar.gz, .sig
gh release download updater -p beta.json -O - | jq -r .version                       # == <V>
```

For a stable release, also check `stable.json`.

## 9. Finish

```sh
git checkout -q main
rex block close <pane>
```

Report the release link, the version in `beta.json`, and that the installed app updates through Settings › General › Updates.

## If it fails

Read the error in the pane and fix the cause. Then follow the RELEASING.md redo: delete the release if one was made, then `git push --delete origin v<V> && git tag -d v<V>`, tag again from step 6 and rerun in a fresh pane (close the old one first; its "exited with" line would end the wait at once). Never mark the release done on a non-zero exit or a feed that's missing the version.
