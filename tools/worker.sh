#!/usr/bin/env bash
# Worker for tools/run-cycle.py: reads the task prompt on stdin and runs it with Claude Code.
#
#   UN_WORKER=tools/worker.sh python3 tools/run-cycle.py cycles/<n>
#
# The model is $UN_MODEL (default: sonnet), also for subagents. When the worker ends
# without the final JSON report the runner needs, the same session is asked once for the
# report alone; without this the runner discards work that is otherwise complete.
set -u
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
model=${UN_MODEL:-sonnet}
export CLAUDE_CODE_SUBAGENT_MODEL=${CLAUDE_CODE_SUBAGENT_MODEL:-$model}
id=$(python3 -c 'import uuid; print(uuid.uuid4())')
out=$(claude -p --model "$model" --session-id "$id")
printf '%s\n' "$out"
if ! printf '%s' "$out" | python3 "$here/has-report.py"; then
    claude -p --model "$model" --resume "$id" 'Your last message did not end with the required final JSON object ({"status": "DONE", ...} or {"status": "BLOCKED", ...}) described at the end of the task. Do not change any file now. Reply with exactly that one JSON object, reporting the work you did, and nothing else.'
fi
