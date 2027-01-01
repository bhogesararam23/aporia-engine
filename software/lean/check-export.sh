#!/usr/bin/env bash
# One of Lean's checkers on one export, called as `lake check --paranoid` calls it.
#
# usage: check-export.sh CHECKER EXPORT
set -euo pipefail
checker="$1"
export_file="$2"
program="$(dirname "$(elan which lean)")/$checker"
case "$checker" in
    leanchecker*) words=(--silent --from-export "$export_file") ;;
    lean4lean) words=(--import "$export_file") ;;
    nanoda_bin)
        # Lean's own library declares `sorryAx`, so its mere presence is no error: nanoda leaves it out, and a theorem
        # that rests on it then fails. This is the setting `lake check` uses.
        printf '{"use_stdin": false, "export_file_path": "%s", "permitted_axioms": ["propext", "Classical.choice", "Quot.sound"], "unpermitted_axiom_hard_error": false, "num_threads": 4, "nat_extension": true, "string_extension": true}' \
            "$export_file" >"$export_file.json"
        words=("$export_file.json")
        ;;
    *) words=("$export_file") ;;
esac
export LEAN_ABORT_ON_PANIC=1
exec "$program" "${words[@]}"
