#!/usr/bin/env bash
[ "${CLAUDE_CODE_REMOTE:-}" = "true" ] || exit 0
service postgresql start >/dev/null 2>&1
command -v mailpit >/dev/null && ! pgrep -x mailpit >/dev/null && nohup mailpit >/tmp/mailpit.log 2>&1 &
exit 0
