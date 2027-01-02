#!/usr/bin/env bash
# Every law of the catalogue, written out as C, built by gcc and by clang and compared with the model bit for bit
# on this machine's processor; then the flag that breaks one of them. See documentation/compile.md.
#
#   scripts/check-c.sh            # needs target/release/aporia, gcc and clang
set -euo pipefail
cd "$(dirname "$0")/.."
aporia="${APORIA:-target/release/aporia}"

# One line for each law that is not the same; xargs fails if any is.
printf '%s\n' domains/*/*.ap |
    xargs -P "$(nproc)" -I{} sh -c '
        said=$("$1" compile "$2" --check --cc gcc --cc clang 2>&1) || { printf "%s\n%s\n" "$2" "$said"; exit 1; }
    ' sh "$aporia" {}
echo "$(ls domains/*/*.ap | wc -l) laws: the C gives the same bits as the model with gcc and clang on $(uname -m)"

# Young's inequality, proven for every real a and b, is broken by a fused multiply-add. GCC fuses on AArch64
# without being asked, and on x86-64 when it is told that the processor has the instruction.
case "$(uname -m)" in
x86_64) first="gcc -O2 -ffp-contract=fast -march=native" ;;
*) first="gcc -O2" ;;
esac
status=0
said=$("$aporia" flags domains/inequalities/young-inequality.ap --cc gcc --cc clang) || status=$?
printf '%s\n' "$said"
[ "$status" = 1 ]
grep -qxF "First to change a verdict: $first" <<<"$said"
