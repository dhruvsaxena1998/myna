#!/bin/sh
# Installs the push hook (factory job 437, Q16): an untracked pre-push in the hooks folder that the main checkout and
# every worktree share. It runs .githooks/pre-push as committed on the local main, so no checked-out branch can change
# what runs on a push or add a hook. Never sets core.hooksPath: a relative one runs the checked-out branch's files.
# Run by scripts/worktree-setup.sh and by `pnpm install`. Safe to re-run. Outside a git checkout it does nothing.
set -eu
git rev-parse --git-dir >/dev/null 2>&1 || exit 0
# A .githooks hooks path, set by older setups, is removed from this repo's config. Any other one, or one in the global
# or system config (other repos read those), makes git skip the hook, so the install fails rather than say it is
# installed (Q19).
for scope in worktree local; do
  [ "$(git config "--$scope" core.hooksPath 2>/dev/null || true)" != .githooks ] || git config "--$scope" --unset core.hooksPath || true
done
if left=$(git config --show-scope --get-all core.hooksPath); then
  printf '%s\n' "$left" | while IFS="$(printf '\t')" read -r scope value; do
    echo "push hook: not installed: core.hooksPath is set to \"$value\" at $scope scope, so git would skip the hook." >&2
    echo "  Remove it (git config --$scope --unset core.hooksPath), then run scripts/install-hook.sh again." >&2
  done
  exit 1
fi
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
