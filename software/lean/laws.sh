#!/usr/bin/env bash
# Build each law on its own, one after the other, with a limit on its time, and print how long each took.
# usage: laws.sh [SECONDS] [NAME...]       after `lake build Aporia`
cd "$(dirname "$0")" || exit 2
limit=${1:-300}
shift
[ $# -gt 0 ] || set -- $(sed 's/import Laws\.//' Laws.lean)
bad=0
for name in "$@"; do
  start=$(date +%s.%N)
  said=$(timeout "$limit" lake build "Laws.$name" 2>&1)
  code=$?
  case $code in 0) word=ok ;; 124) word=TOO-LONG ;; *) word=FAILED ;; esac
  printf '%-10s %6.1f s  %s\n' $word "$(echo "$(date +%s.%N) - $start" | bc)" "$name"
  [ $code = 0 ] || { bad=1 && printf '%s\n' "$said" | grep -A12 'error' | cut -c1-400 | head -60; }
done
exit $bad
