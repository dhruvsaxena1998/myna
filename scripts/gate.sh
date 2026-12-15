#!/bin/bash
# The local gate (`pnpm gate`): the checks of .claude/factory/config.md's Gate table that the changed files can
# affect, in order, each with its deadline, stopping at the first failure. `--all` runs every check. A pass on a clean
# tree records "<tree> <base> <scope>" in the gate record, which the pre-push hook (.githooks/pre-push) reads. Reads
# config.md only, never config.local.md (factory job 437, Q9).
set -u
all_reason=""
[ "${1:-}" = --all ] && all_reason="--all"
cd "$(git rev-parse --show-toplevel)" || exit 1
cfg=.claude/factory/config.md
[ -f "$cfg" ] || { echo "gate: $cfg not found, no check to run" >&2; exit 1; }

# One line per row: check<TAB>command<TAB>minutes<TAB>patterns, or ERR<TAB>message. Header and separator rows are
# skipped. Patterns are the backtick spans of *Runs when the diff touches*, joined by spaces: none means every change.
rows=$(awk -F'|' '
  /^## / { on = ($0 ~ /^## Gate[[:space:]]*$/); next }
  on && /^\|/ {
    if (++n <= 2) next
    name = $2; gsub(/^[[:space:]]+|[[:space:]]+$/, "", name)
    if (!match($3, /`[^`]+`/)) { print "ERR\trow \"" name "\" has no command in backticks"; next }
    cmd = substr($3, RSTART + 1, RLENGTH - 2)
    if (!match($4, /[0-9]+(\.[0-9]+)?[[:space:]]*min/)) { print "ERR\trow \"" name "\" has no deadline in minutes"; next }
    min = substr($4, RSTART, RLENGTH); sub(/[[:space:]]*min$/, "", min)
    pats = ""; rest = $5
    while (match(rest, /`[^`]+`/)) { pats = pats (pats == "" ? "" : " ") substr(rest, RSTART + 1, RLENGTH - 2); rest = substr(rest, RSTART + RLENGTH) }
    print name "\t" cmd "\t" min "\t" pats
  }' "$cfg")
[ -n "$rows" ] || { echo "gate: $cfg has no Gate table with a check, no check to run" >&2; exit 1; }
if bad=$(printf '%s\n' "$rows" | grep '^ERR	'); then
  printf '%s\n' "$bad" | cut -f2- | sed "s|^|gate: $cfg: |" >&2
  exit 1
fi

# The base: $GATE_BASE, else where HEAD left origin/main, else where it left main. None found: every check runs.
if [ -n "${GATE_BASE:-}" ]; then
  base=$(git rev-parse -q --verify "$GATE_BASE^{commit}" 2>/dev/null) || base=""
else
  base=$(git merge-base HEAD origin/main 2>/dev/null || git merge-base HEAD main 2>/dev/null) || base=""
fi

# Changed files: committed and uncommitted since the base, and untracked. Files under docs/ and top-level .md files
# don't count. A nested .md file counts: tests read files under .claude/ and src/.
changed=""; gate_file=""
if [ -n "$base" ]; then
  changed=$({ git diff --no-renames --name-only "$base"; git ls-files --others --exclude-standard; } | sort -u)
  # A change to the gate itself, config.md included, runs every check. Checked before the filter drops any file.
  gate_file=$(printf '%s\n' "$changed" | grep -x -F -m1 -e scripts/gate.sh -e .githooks/pre-push -e "$cfg")
  changed=$(printf '%s\n' "$changed" | grep -v -e '^docs/' -e '^[^/]*\.md$')
fi

# Which rows run. A row runs when a changed file matches one of its patterns (bash `case` globs, `*` matches `/`),
# or when it has no pattern. Every row runs on --all, no base, no changed file, a change to the gate itself, or a
# changed file that no row's patterns match.
if [ -z "$all_reason" ]; then
  if [ -z "$base" ]; then all_reason="no base commit found (GATE_BASE, origin/main or main)"
  elif [ -n "$gate_file" ]; then all_reason="a change to the gate itself ($gate_file)"
  elif [ -z "$changed" ]; then all_reason="no changed file"
  fi
fi
if [ -z "$all_reason" ]; then
  # One pass over the changed files: each file is matched against each row, and a row keeps the first file that
  # matched it.
  names=(); cmds=(); mins=(); pats=(); trigger=()
  while IFS=$'\t' read -r name cmd min pat; do
    names+=("$name"); cmds+=("$cmd"); mins+=("$min"); pats+=("$pat"); trigger+=("")
  done <<ROWS
$rows
ROWS
  set -f # the patterns are globs for `case`, not for file names
  while IFS= read -r f; do
    hit=""
    for i in "${!names[@]}"; do
      if [ -z "${pats[$i]}" ]; then hit=1; [ -n "${trigger[$i]}" ] || trigger[$i]=$f; continue; fi
      for p in ${pats[$i]}; do
        case $f in $p) hit=1; [ -n "${trigger[$i]}" ] || trigger[$i]=$f; break ;; esac
      done
    done
    [ -n "$hit" ] || { all_reason="$f matches no row's patterns"; break; }
  done <<FILES
$changed
FILES
  set +f
fi
if [ -n "$all_reason" ]; then
  scope=all
  echo "gate: running every check: $all_reason"
else
  run_rows=""; run_names=""; skipped=""
  for i in "${!names[@]}"; do
    if [ -n "${trigger[$i]}" ]; then
      run_rows="$run_rows${names[$i]}	${cmds[$i]}	${mins[$i]}
"
      run_names="$run_names${run_names:+, }${names[$i]} (${trigger[$i]})"
    else
      skipped="$skipped${skipped:+, }${names[$i]}"
    fi
  done
  rows=${run_rows%
}
  scope=partial
  [ -n "$skipped" ] || scope=all
  echo "gate: changed files: $(printf '%s\n' "$changed" | wc -l | tr -d ' '); running: $run_names; skipped: ${skipped:-none}${skipped:+ (no changed file matches)}"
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

while IFS=$'\t' read -r name cmd min _; do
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
  echo "$start_tree ${base:-none} $scope" > "$(git rev-parse --git-path gate-passed)" && echo "the pass ($scope) is recorded for tree $(git rev-parse --short "$start_tree")"
fi
