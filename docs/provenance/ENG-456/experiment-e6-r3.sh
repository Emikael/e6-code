#!/bin/zsh
# ENG-456 experiment E6, fix round 3: the folder `xcode-select --print-path` names, in this session's environment,
# with an empty environment, and with DEVELOPER_DIR set to a folder that doesn't exist. Read-only.
set -u
date -u +"start %FT%TZ"
out=$(/usr/bin/xcode-select --print-path 2>&1); echo "session environment: $out, exit $?"
out=$(env -i /usr/bin/xcode-select --print-path 2>&1); echo "env -i: $out, exit $?"
out=$(env -i DEVELOPER_DIR=/nonexistent-e6 /usr/bin/xcode-select --print-path 2>&1)
echo "env -i DEVELOPER_DIR=/nonexistent-e6: $out, exit $?"
date -u +"end %FT%TZ"
