#!/usr/bin/env bash
# The proofs about the compiled Rust itself, by the model checker Kani. usage: scripts/kani.sh, from anywhere.
#
# Needs Kani: `cargo install --locked kani-verifier && cargo kani setup`. Harnesses run one after the other, because a
# solver may take several gigabytes, and the one for a product takes some minutes.
set -euo pipefail
cd "$(dirname "$0")/.."

# The four operations make and handle "no number" on purpose, which Kani's own check for it would call an error.
cargo kani -p aporia-kernel --no-overflow-checks -Z unstable-options
cargo kani -p aporia-proof
