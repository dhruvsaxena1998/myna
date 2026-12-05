#!/bin/bash
# The local gate (`pnpm gate`): every check of .claude/factory/config.md's Gate table, in order, each with its
# deadline, stopping at the first failure. A pass on a clean tree records the tree in the gate record, which the
# pre-push hook (.githooks/pre-push) reads. Reads config.md only, never config.local.md (factory job 437, Q9).
set -u
cd "$(git rev-parse --show-toplevel)" || exit 1
cfg=.claude/factory/config.md
[ -f "$cfg" ] || { echo "gate: $cfg not found, no check to run" >&2; exit 1; }

# One line per row: check<TAB>command<TAB>minutes, or ERR<TAB>message. Header and separator rows are skipped.
rows=$(awk -F'|' '
  /^## / { on = ($0 ~ /^## Gate[[:space:]]*$/); next }
  on && /^\|/ {
    if (++n <= 2) next
    name = $2; gsub(/^[[:space:]]+|[[:space:]]+$/, "", name)
    if (!match($3, /`[^`]+`/)) { print "ERR\trow \"" name "\" has no command in backticks"; next }
    cmd = substr($3, RSTART + 1, RLENGTH - 2)
    if (!match($4, /[0-9]+(\.[0-9]+)?[[:space:]]*min/)) { print "ERR\trow \"" name "\" has no deadline in minutes"; next }
    min = substr($4, RSTART, RLENGTH); sub(/[[:space:]]*min$/, "", min)
    print name "\t" cmd "\t" min
  }' "$cfg")
[ -n "$rows" ] || { echo "gate: $cfg has no Gate table with a check, no check to run" >&2; exit 1; }
if bad=$(printf '%s\n' "$rows" | grep '^ERR	'); then
  printf '%s\n' "$bad" | cut -f2- | sed "s|^|gate: $cfg: |" >&2
  exit 1
fi

# Runs a command in its own process group. At the deadline: TERM to the group and to every descendant (one that
# made its own group too, like Playwright's webServer), 2 s, KILL, exit 124. INT, TERM or HUP to the wrapper (Ctrl-C)
# stop them the same way and exit 130, 143 or 129. The same wrapper is in .claude/agents/factory-builder.md.
deadline() {
  perl -e 'use POSIX; $t=shift; sub stop{alarm 0; exit $_[0] unless $p; my(%c,@d,@q); for(`ps -A -o pid=,ppid=`){my($i,$j)=split; push @{$c{$j}},$i} @q=($p); while(@q){my $x=shift @q; push @d,$x; push @q,@{$c{$x}||[]}} kill TERM=>-$p,@d; select undef,undef,undef,2; kill KILL=>-$p,@d; waitpid $p,0; exit shift} $SIG{ALRM}=sub{stop(124)}; $SIG{INT}=sub{stop(130)}; $SIG{TERM}=sub{stop(143)}; $SIG{HUP}=sub{stop(129)}; $m=POSIX::SigSet->new(SIGINT,SIGTERM,SIGHUP); sigprocmask(SIG_BLOCK,$m); $p=fork // die; if(!$p){$SIG{$_}="DEFAULT" for qw(ALRM INT TERM HUP); sigprocmask(SIG_UNBLOCK,$m); setpgrp 0,0; exec @ARGV or exit 127} sigprocmask(SIG_UNBLOCK,$m); alarm $t; waitpid $p,0; $s=$?; kill KILL=>-$p; exit($s & 127 ? 128+($s & 127) : $s >> 8)' "$@"
}

# A pass is recorded only for a tree that was clean and unchanged from the first check to the last.
start_tree=$(git rev-parse 'HEAD^{tree}' 2>/dev/null)
start_dirty=$(git status --porcelain)

while IFS=$'\t' read -r name cmd min; do
  secs=$(awk -v m="$min" 'BEGIN { s = int(m * 60 + 0.5); print (s < 1 ? 1 : s) }')
  echo "gate: $name: $cmd"
  start=$(date +%s)
  deadline "$secs" sh -c "$cmd" </dev/null
  code=$?
  took=$(( $(date +%s) - start ))
  if [ "$code" -ne 0 ]; then
    [ "$code" -eq 124 ] && echo "$name: fail (${took}s, stopped at the deadline of $min min)" || echo "$name: fail (${took}s, exit $code)"
    echo "gate failed: $name"
    exit 1
  fi
  echo "$name: pass (${took}s)"
done <<EOF
$rows
EOF

echo "gate passed"
if [ -n "$start_dirty" ] || [ -n "$(git status --porcelain)" ]; then
  echo "the pass is not recorded: the tree has changes that are not committed (git status --porcelain)"
elif [ "$(git rev-parse 'HEAD^{tree}')" != "$start_tree" ]; then
  echo "the pass is not recorded: a commit changed the tree while the checks ran"
else
  echo "$start_tree" > "$(git rev-parse --git-path gate-passed)" && echo "the pass is recorded for tree $(git rev-parse --short "$start_tree")"
fi
