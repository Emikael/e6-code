#!/bin/zsh
# ENG-456 experiment E11: can an experiment here start an OS sandbox (S4) or a local HTTPS stand-in (S2)?
set -u
date -u +"start %FT%TZ"
echo "--- sandbox-exec with the system's no-network profile, running /usr/bin/true"
sandbox-exec -n no-network /usr/bin/true 2>&1; echo "exit $?"
echo "--- a listening socket on 127.0.0.1"
python3 -I -c "import socket; s=socket.socket(); s.bind(('127.0.0.1', 0)); s.listen(1); print('bound')" 2>&1 | tail -1; echo "exit ${pipestatus[1]}"
date -u +"end %FT%TZ"
