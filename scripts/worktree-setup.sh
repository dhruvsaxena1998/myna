#!/bin/zsh
# Make a fresh git worktree build and test like the main checkout. Safe to re-run.
# What it copies and what it leaves out: AGENTS.md, Worktrees.
set -eu
cd "$(git rev-parse --show-toplevel)"
main=$(cd "$(git rev-parse --git-common-dir)/.." && pwd)
# The pre-push hook (.githooks/pre-push). Shared config, so this covers the main checkout and every worktree.
git config core.hooksPath .githooks
[ "$main" != "$PWD" ] || { echo "this is the main checkout, nothing to do"; exit 0; }

if [ -e .env.local ]; then echo ".env.local: present"
elif [ -f "$main/.env.local" ]; then cp "$main/.env.local" .env.local && echo ".env.local: copied"
else echo ".env.local: none in the main checkout"; fi

# A new worktree is a new path, so mise asks to trust its mise.toml (node lts + pnpm) again.
mise trust -q mise.toml

# whisper-rs-sys needs cmake; mise has no global version, so pin the installed one here.
if grep -qs '^cmake *=' mise.local.toml; then echo "cmake: already pinned"
else
  v=$(mise ls --installed --json cmake 2>/dev/null | grep -o '"version": *"[^"]*"' | tail -1 | sed 's/.*"\([^"]*\)"$/\1/')
  # TOML allows one [tools] table: a hand-made one gets the pin under its header.
  if [ -n "$v" ] && grep -qs '^\[tools\]' mise.local.toml; then
    awk -v pin="cmake = \"$v\"" '{ print } /^\[tools\]/ && !done { print pin; done = 1 }' mise.local.toml > mise.local.toml.tmp &&
      mv mise.local.toml.tmp mise.local.toml && echo "cmake: pinned $v"
  elif [ -n "$v" ]; then printf '[tools]\ncmake = "%s"\n' "$v" >> mise.local.toml; echo "cmake: pinned $v"
  else echo "cmake: not installed in mise, run: mise install cmake"; fi
fi

# The main checkout's [env] section (usage export, factory SKILL.md, Usage): its line up to the next [ line.
if grep -qs '^\[env\]' mise.local.toml; then echo "env: already set"
elif section=$(awk '/^\[/ { on = ($1 == "[env]") } on' "$main/mise.local.toml" 2>/dev/null) && [ -n "$section" ]; then
  printf '%s\n' "$section" >> mise.local.toml; echo "env: copied"
else echo "env: none in the main checkout"; fi
[ ! -f mise.local.toml ] || mise trust -q mise.local.toml

if [ -d node_modules ]; then echo "node_modules: present"; else pnpm install --frozen-lockfile --silent && echo "node_modules: installed"; fi
