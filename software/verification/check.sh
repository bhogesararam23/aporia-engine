#!/usr/bin/env bash
# Prove and try the four operations of rounding.h, and make sure that a wrong text would be noticed.
#
# usage: check.sh [all]      needs a C++ compiler, CBMC and CaDiCaL (`apt install cbmc cadical`)
#
# Without `all` the proof that takes longest is left out: that a sum is not only safe but the nearest bound.
set -euo pipefail
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
march=$([ "$(uname -m)" = x86_64 ] && echo -march=x86-64-v3 || true)
build() { c++ -O3 $march -pthread "$1/every_pair.cpp" -o "$2"; }

echo "== every pair of numbers of 16 bits, and every root"
build . "$out/every_pair"
"$out/every_pair"

echo "== three wrong texts, each of which has to be refused"
wrong() {
    mkdir -p "$out/$1"
    cp every_pair.cpp rounding.h "$out/$1/"
    sed -i "$2" "$out/$1/rounding.h"
    if cmp -s rounding.h "$out/$1/rounding.h"; then echo "$1: nothing was changed"; exit 1; fi
    build "$out/$1" "$out/$1/every_pair"
    if "$out/$1/every_pair" 64 >"$out/$1/said"; then echo "$1 was not noticed"; exit 1; fi
    echo "$1: $(cat "$out/$1/said")"
}
wrong "no step after a sum" 's/return error > 0 ? next_up(s) : s;/return s;/'
wrong "no care for small products" 's/if (SIZE(p) < SMALL) {/if (0) {/'
wrong "a quotient without the sign of its divisor" 's/(b > 0 ? rest > 0 : rest < 0)/(rest > 0)/'

echo "== CBMC: for every number at once"
goals="3 1"
[ "${1:-}" = all ] && goals="3 1 2"
for goal in $goals; do
    (
        cbmc sum.c "-DGOAL=$goal" --external-sat-solver cadical >"$out/goal$goal" 2>&1 || true
        grep -q "VERIFICATION SUCCESSFUL" "$out/goal$goal" && echo ok >"$out/ok$goal"
    ) &
done
wait
for goal in $goals; do
    grep -E "assertion|Runtime Solver" "$out/goal$goal"
    [ -e "$out/ok$goal" ] || { echo "goal $goal is not proven"; tail -20 "$out/goal$goal"; exit 1; }
done
echo "all of it holds"
