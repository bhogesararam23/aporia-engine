#!/usr/bin/env bash
# Drive one of the committed demonstration projects with a REAL model, and summarise how it went.
# This is issue #87's missing evidence: everything else about the provider is tested against a scripted
# transcript or a local mock, and a scripted transcript cannot misbehave the way a model does.
#
#   scripts/live-model.sh ENDPOINT MODEL [PROJECT] [-- extra aporia agent flags]
#
# ENDPOINT is any OpenAI-compatible chat-completions base (`http://127.0.0.1:8081/v1` for a local
# llama.cpp, vLLM or llama-cpp-python server, or an `https://.../v1` service). MODEL is the name the server
# lists. PROJECT is one of examples/agent-demo (Python, the default), agent-demo-node, agent-demo-rust.
#
# With llama.cpp, use its own server and the model's own chat template: `llama-server -m MODEL.gguf --jinja
# --temp 0 -np 1 -c 20480`, and pass `-- --context-limit-kb 52` so that the conversation fits (about 4 bytes to a
# token, plus the tool descriptions). llama-cpp-python's server can return a call as text (run 21).
#
# A key, if the endpoint needs one, goes in the environment variable named by APORIA_LIVE_KEY_ENV (default
# APORIA_LIVE_KEY); it is passed by NAME to --api-key-env and is never printed or written to the record.
#
# The record is left under target/live-model/<timestamp>/ for the pull request, and the summary is printed.
set -euo pipefail
cd "$(dirname "$0")/.."
endpoint="${1:?usage: live-model.sh ENDPOINT MODEL [PROJECT] [-- extra flags]}"
model="${2:?usage: live-model.sh ENDPOINT MODEL [PROJECT] [-- extra flags]}"
project="${3:-examples/agent-demo}"
shift 3 2>/dev/null || shift $#
[ "${1:-}" = "--" ] && shift
exec_program=python3
objective="find out why the estimate is wrong, fix it, and check the fix"
case "$project" in
  *node*) exec_program=node ;;
  *rust*) exec_program=cargo ;;
esac
out="target/live-model/$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"
cargo build --release -p aporia-cli >/dev/null
key_flags=()
key_env="${APORIA_LIVE_KEY_ENV:-APORIA_LIVE_KEY}"
if [ -n "${!key_env:-}" ]; then
  key_flags=(--api-key-env "$key_env")
fi
set +e
./target/release/aporia agent "$project" --objective "$objective" \
  --provider "$endpoint" --model "$model" "${key_flags[@]}" \
  --allow-exec "$exec_program" --allow-write --batch \
  --max-turns "${APORIA_LIVE_TURNS:-45}" --max-tool-calls "${APORIA_LIVE_CALLS:-80}" \
  --timeout "${APORIA_LIVE_TIMEOUT_MS:-14400000}" --provider-timeout "${APORIA_LIVE_PROVIDER_TIMEOUT_MS:-1500000}" \
  --workdir "$out/inv" "$@" | tee "$out/console.txt"
status=$?
set -e
record="$(ls -d "$out"/inv/*/ | head -1)"
echo
echo "exit status $status; record: $record"
python3 scripts/live_summary.py "$record"
