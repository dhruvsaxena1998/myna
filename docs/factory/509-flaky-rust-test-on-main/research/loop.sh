#!/usr/bin/env bash
# #509 loop: runs one test in 16 copies at once, ROUNDS times, and counts where them.wav's sound started.
# One copy alone almost always passes; 16 at once load the machine the way the gate does.
# Usage (from anywhere in the repo): loop.sh [rounds] [test]
set -u
rounds=${1:-3}
name=${2:-meeting::tests::them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source}
cd "$(git rev-parse --show-toplevel)/src-tauri"
bin=$(cargo test --lib --no-run --message-format=json 2>/dev/null | grep -o '"executable":"[^"]*myna_lib[^"]*"' | cut -d'"' -f4)
for _ in $(seq "$rounds"); do
  for _ in $(seq 16); do ("$bin" "$name" --exact --include-ignored 2>&1 | grep -o 'not [0-9]*\|1 passed') & done
  wait
done | sort | uniq -c
