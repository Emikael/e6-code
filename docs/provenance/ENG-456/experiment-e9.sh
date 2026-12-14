#!/bin/zsh
# ENG-456 experiment E9: the token's channel to the credential helper. An anonymous pipe inherited as
# fd 3 against a named pipe (FIFO) in a mode-0700 folder. The token is a fake value.
set -u; setopt NO_BG_NICE
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
HERE=${0:A:h}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
S=$(mktemp -d "$TMPDIR/e6-eng456-e9.XXXXXX"); mkdir -p $S/home $S/empty "$S/E6 Code.app/bin" $S/bin
san() { sed "s|$S|<scratch>|g"; }
H="$S/E6 Code.app/bin/helper"
print -r -- '#!/bin/sh
# E6 Code helper stand-in: answers get only from fd 3, once; nothing when fd 3 is no pipe.
[ "$1" = get ] || exit 0
[ -p /dev/fd/3 ] || { echo "helper: no fd 3" >&2; exit 0; }
t=$(cat <&3)
[ -n "$t" ] || { echo "helper: fd 3 empty" >&2; exit 0; }
printf "username=x-access-token\npassword=%s\nquit=1\n" "$t"' > "$H"; chmod +x "$H"
# git credential fill for github.com, with only E6 Code's helper
FILL=$S/fill.sh
print -r -- "#!/bin/sh
printf 'protocol=https\\nhost=github.com\\n\\n' | $G -c credential.helper= -c \"credential.https://github.com.helper=!'$H'\" credential fill 2>&1 | grep -E '^password=|^helper:|^fatal'" > $FILL; chmod +x $FILL
iso() { env -i PATH=$S/bin:/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 "$@"; }
SPY=$S/spy.sh
print -r -- '#!/bin/sh
n=0; for f in 3 4 5 6 7 8 9; do [ -p /dev/fd/$f ] && { echo "other program: a pipe at fd $f"; n=1; }; done
[ $n = 0 ] && echo "other program: no pipe at fd 3 to 9"' > $SPY; chmod +x $SPY
echo "--- a) the pipe: git credential fill (git, then sh, then the helper) and, at the same time, another program"
iso python3 -I $HERE/experiment-e9-core.py fake-token-e9 $FILL -- $SPY 2>&1 | san
echo "--- b) read once: a second ask in the same run gets nothing"
print -r -- "#!/bin/sh
$FILL; $FILL" > $S/twice.sh; chmod +x $S/twice.sh
iso python3 -I $HERE/experiment-e9-core.py fake-token-e9 $S/twice.sh -- true 2>&1 | san
echo "--- c) no fd 3: git credential fill started without the pipe"
iso $FILL 2>&1 | san
echo "--- d) through a transport program that git starts, as it starts git-remote-https"
print -r -- "#!/bin/sh
echo \"transport program: fd 3 is \$([ -p /dev/fd/3 ] && echo a pipe || echo absent)\" >&2
$FILL >&2
exit 1" > $S/bin/git-remote-e6test; chmod +x $S/bin/git-remote-e6test
iso env GIT_ALLOW_PROTOCOL=e6test python3 -I $HERE/experiment-e9-core.py fake-token-e9 $G ls-remote e6test::x -- true 2>&1 | grep -v '^fatal\|^error' | san
echo "--- e) control: a FIFO in a mode-0700 folder, opened by path by another program of the same user first"
mkdir -m 700 $S/chan; mkfifo -m 600 $S/chan/token
sh -c "cat $S/chan/token | sed 's/^/other program read: /'; echo" &
sleep 0.2
print -n fake-token-e9 > $S/chan/token
wait
iso sh -c "exec 3<$S/chan/token; $FILL" 2>&1 | san &
sleep 0.2; : > $S/chan/token; wait
rm -rf $S
date -u +"end %FT%TZ"
