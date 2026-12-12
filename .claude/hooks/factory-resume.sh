#!/bin/bash
# SessionStart hook (matcher compact|clear, .claude/settings.json): lists the factory's active jobs so a session
# whose context just shrank reads its job's files again (.claude/skills/factory/SKILL.md, Handoff).
# Prints ids, stages and paths only: the output becomes session context, so never a title or a file's contents.
# Always exits 0: a non-zero exit shows the user a "hook failed" notice.

# Job state lives in the main checkout's factory/state/ (the first worktree listed), even when the session runs in a linked worktree.
worktrees=$(git -C "${CLAUDE_PROJECT_DIR:-$PWD}" worktree list --porcelain 2>/dev/null | sed -n 's/^worktree //p')
main=$(printf '%s\n' "$worktrees" | sed -n 1p)
[ -n "$main" ] && [ -d "$main/factory/state" ] || exit 0

# A frontmatter value from its `key: value` line, without a trailing ` # …` comment or surrounding quotes.
value() {
  awk -v k="$1:" 'NR == 1 { if ($0 != "---") exit; next }
    $0 == "---" { exit }
    index($0, k) == 1 {
      v = substr($0, length(k) + 1); sub(/[ \t]#.*$/, "", v); gsub(/^[ \t]+|[ \t]+$/, "", v)
      if (v ~ /^".*"$/ || v ~ /^\x27.*\x27$/) v = substr(v, 2, length(v) - 2)
      print v; exit }' "$2"
}
plain() { case $1 in '' | *[!A-Za-z0-9_-]*) return 1 ;; esac; }

# A function, not inline in $( ): macOS /bin/bash 3.2 can't parse `case` inside a command substitution.
list() { for state in "$main"/factory/state/*/state.md; do
  [ -f "$state" ] || continue
  id=$(value id "$state") slug=$(value slug "$state") stage=$(value stage "$state")
  waiting=$(value waiting "$state") worktree=$(value worktree "$state")
  case $stage in spec | enrich | proof | tests | build | review | pr) ;; *) continue ;; esac
  plain "$id" && plain "$slug" && plain "$waiting" || continue
  # The folder and worktree are printed too, so each must be what git and the id say it is, not free text.
  [ "$(basename "$(dirname "$state")")" = "$id" ] || continue
  printf '%s\n' "$worktrees" | grep -qxF -- "$worktree" || continue
  line="$id: stage $stage, waiting $waiting; state $state; pack $worktree/docs/factory/$id-$slug/"
  handoff=${state%state.md}handoff.md
  [ -f "$handoff" ] && line="$line; handoff $handoff"
  printf '%s\n' "$line"
done; }

jobs=$(list | sort -t: -k1,1n -k1,1)

[ -n "$jobs" ] && printf '%s\n%s\n' \
  "Factory jobs in progress. If this session is the foreman of one of them, read its state, pack and handoff before your next action on it." \
  "$jobs"
exit 0
