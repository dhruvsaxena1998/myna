#!/bin/sh
# Starts the Rust test build of a worktree in the background, at low priority, and returns at once. A factory job
# runs it at intake, so the cold compile (about 5 min) happens while the spec stages run, not at the first test run.
# Usage: scripts/warm-build.sh <worktree>. Log: <worktree>/.scratch/warm-build.log. `wt remove --reap` stops it.
set -eu
wt=${1:?usage: scripts/warm-build.sh <worktree>}
cd "$wt"
mkdir -p .scratch
nohup nice -n 10 cargo test --no-run --manifest-path src-tauri/Cargo.toml >.scratch/warm-build.log 2>&1 </dev/null &
echo "warm build: started, pid $!, log .scratch/warm-build.log"
