#!/bin/bash
# Hook for UserPromptSubmit, Stop, SubagentStart and SubagentStop (.claude/settings.json): appends the event to the
# claimed factory job's log. Never prints: stdout of UserPromptSubmit becomes session context. Always exits 0.
command -v node >/dev/null 2>&1 && node "$(dirname "$0")/factory-log.mjs" >/dev/null 2>&1
exit 0
