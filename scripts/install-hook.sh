#!/bin/sh
# Installs the push hook (factory job 437, Q16): an untracked pre-push in the hooks folder that the main checkout and
# every worktree share. It runs .githooks/pre-push as committed on the local main, so no checked-out branch can change
# what runs on a push or add a hook. Never sets core.hooksPath: a relative one runs the checked-out branch's files.
# Run by scripts/worktree-setup.sh and by `pnpm install`. Safe to re-run.
set -eu
[ "$(git config --local core.hooksPath || true)" != .githooks ] || git config --local --unset core.hooksPath
dir=$(git rev-parse --git-common-dir)/hooks
hook=$dir/pre-push
if [ -f "$hook" ] && ! grep -q 'myna-push-hook' "$hook"; then
  echo "push hook: $hook is someone else's, left as it is"
  exit 0
fi
mkdir -p "$dir"
cat > "$hook" <<'HOOK'
#!/bin/sh
# myna-push-hook, written by scripts/install-hook.sh: runs .githooks/pre-push as committed on the local main.
hook=$(git show refs/heads/main:.githooks/pre-push 2>/dev/null) || exit 0
exec bash -c "$hook" pre-push "$@"
HOOK
chmod +x "$hook"
echo "push hook: installed"
