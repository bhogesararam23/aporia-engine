#!/usr/bin/env bash
# Compile each law on its own, with a limit on time and memory, and print how long each took.
# usage: laws.sh [SECONDS] [NAME...]       after `lake build Aporia`
cd "$(dirname "$0")" || exit 2
limit=${1:-300}
shift
one() {
  start=$(date +%s.%N)
  said=$(timeout "$1" lake env lean -M 6000 -DmaxRecDepth=20000 -Dweak.linter.all=false "$2" 2>&1)
  code=$?
  printf '%-10s %6.1f s  %s\n' "$([ $code = 0 ] && echo ok || { [ $code = 124 ] && echo TOO-LONG || echo "FAILED-$code"; })" \
    "$(echo "$(date +%s.%N) - $start" | bc)" "$2"
  [ $code = 0 ] || printf '%s\n' "$said" | grep -A12 'error' | cut -c1-400 | head -60
  return $code
}
export -f one
if [ $# -gt 0 ]; then files=("${@/#/Laws/}") && files=("${files[@]/%/.lean}"); else files=(Laws/*.lean); fi
printf '%s\n' "${files[@]}" | xargs -P 3 -I{} bash -c "one $limit {}"
