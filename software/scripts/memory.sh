#!/usr/bin/env bash
# Is there undefined behaviour in the `unsafe` code, the assembly or the C (#287)? usage: scripts/memory.sh [miri|valgrind|asan|c]
#
# Without an argument all four. Needs nightly Rust with the components `miri` and `rust-src`, valgrind, and a C++ compiler.
#
# - Miri: the two places where Rust of ours handles pointers that it made itself, the hand-over of a text to
#   WebAssembly and the buffers of the sum of products. Miri cannot run system calls or assembly.
# - valgrind: every read and write of the assembly. It does not emulate the processor's rounding modes, so the test
#   that it runs asks for no number to be right.
# - AddressSanitizer: the crates that hold `unsafe` code, with the system calls of the sandbox.
# - The C text of `software/verification` with the sanitizers for addresses and undefined behaviour.
set -euo pipefail
cd "$(dirname "$0")/.."
which=${1:-all}
host=$(rustc -vV | sed -n 's/^host: //p')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

if [ "$which" = all ] || [ "$which" = miri ]; then
    echo "== Miri"
    cargo +nightly miri test -p aporia-web --lib
    cargo +nightly miri test -p aporia-kernel --test memory
fi

if [ "$which" = all ] || [ "$which" = valgrind ]; then
    echo "== valgrind"
    built=$(cargo test --release -p aporia-kernel --test memory --no-run --message-format=json |
        python3 -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable"):
        print(m["executable"])')
    valgrind --error-exitcode=9 --leak-check=no -q "$built" -q
fi

if [ "$which" = all ] || [ "$which" = asan ]; then
    echo "== AddressSanitizer"
    export RUSTFLAGS=-Zsanitizer=address RUSTDOCFLAGS=-Zsanitizer=address
    cargo +nightly test --release --target "$host" -p aporia-kernel -p aporia-web -p aporia-hardening
    # The sandbox refuses `ptrace`, which the leak check needs; and its launcher is process 1, which ignores a
    # signal that it has no handler for, which the sanitizer's own handlers would change. Two tests give a program a
    # limit on its address space, under which the sanitizer cannot start: they run without it in the normal tests.
    ASAN_OPTIONS=detect_leaks=0:handle_segv=0:handle_sigbus=0:handle_sigill=0:handle_sigfpe=0:handle_abort=0 \
        cargo +nightly test --release --target "$host" -p aporia-sandbox -- \
        --skip a_task_limit_stops_thread_creation --skip unbounded_allocation_stops_at_the_memory_limit
    unset RUSTFLAGS RUSTDOCFLAGS
fi

if [ "$which" = all ] || [ "$which" = c ]; then
    echo "== the C text, with the sanitizers"
    flags="-fsanitize=address,undefined -fno-sanitize-recover=all -g"
    march=$([ "$(uname -m)" = x86_64 ] && echo -march=x86-64-v3 || true)
    # shellcheck disable=SC2086
    c++ -O1 $march $flags -pthread verification/every_pair.cpp -o "$work/every_pair"
    "$work/every_pair" 64
    APORIA_CFLAGS="$flags" cargo test --release -p aporia-kernel --test against_c
fi
echo "no memory error was found"
