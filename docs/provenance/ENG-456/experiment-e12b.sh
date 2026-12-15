#!/bin/zsh
# ENG-456 experiment E12b (fix round 4, N3), on the token git: where the helper and its reset are given, and whether a
# git that a transport program starts gets the helper. E12's part b run three ways through the same stand-in transport:
#   i)   the reset and the helper both with -c (as E12 and point 6)
#   ii)  the helper through GIT_CONFIG_COUNT, the reset with -c (the first try of E12 b, not in E12's log)
#   iii) the reset and the helper both through GIT_CONFIG_COUNT
# Each run also asks `git config --get-all` for the two keys in the run's own settings. The token is a fake value.
set -u; setopt NO_BG_NICE
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
HERE=${0:A:h}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
S=$(mktemp -d "${E12_SCRATCH:-$TMPDIR}/e6-eng456-e12b.XXXXXX")
mkdir -p $S/home $S/empty $S/tmpl $S/bin $S/data $S/tmp
san() { sed -e "s|$S|<scratch>|g"; }
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty TMPDIR=$S/tmp GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file "$@"; }
off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false -c http.extraHeader= -c http.followRedirects=false -c core.alternateRefsCommand=/usr/bin/true)
HELPER='f() { test "$1" = get || return 0; test -p /dev/fd/3 || return 0; t=$(/bin/cat <&3); test -n "$t" || return 0; printf "username=x-access-token\npassword=%s\nquit=1\n" "$t"; }; f'
iso $G init -q --bare -b main $S/r0.git
F=$(mktemp -d "$S/data/token.XXXXXX"); iso $G init -q --bare --template=$S/tmpl $F
printf '[core]\n\trepositoryformatversion = 0\n\tbare = true\n' > $F/config; echo "$S/r0.git/objects" > $F/objects/info/alternates
# The stand-in transport: lists the helper settings its own git sees, then asks git credential fill once.
cat > $S/bin/git-remote-e6test <<EOF
#!/bin/sh
echo "transport: its git's credential.helper values: [\$("\$E12_GIT" config --get-all credential.helper | tr '\n' '|')] credential.https://github.com.helper values: \$("\$E12_GIT" config --get-all credential.https://github.com.helper | wc -l | tr -d ' ')" >&2
printf 'protocol=https\nhost=github.com\n\n' | "\$E12_GIT" credential fill 2>&1 | grep -E '^(username|password|quit)=|^fatal' >&2
exit 1
EOF
chmod +x $S/bin/git-remote-e6test
run() { # <label> <env assignments...> -- <git -c options...>
  local label=$1; shift; local envs=(); while [ "$1" != "--" ]; do envs+=("$1"); shift; done; shift
  echo "$label"
  iso env PATH=$S/bin:/usr/bin:/bin GIT_DIR=$F E12_GIT=$G GIT_ALLOW_PROTOCOL=e6test $envs python3 -I $HERE/experiment-e9-core.py fake-token-e12b $G $off "$@" ls-remote e6test::x -- /usr/bin/true 2>&1 | grep -v -E '^(fatal|error): (could not read from remote|Could not read from remote)' | san
}
echo "--- i) reset and helper both with -c"
run "i)" -- -c credential.helper= -c "credential.https://github.com.helper=!$HELPER"
echo "--- ii) helper through GIT_CONFIG_COUNT, reset with -c"
run "ii)" GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=credential.https://github.com.helper "GIT_CONFIG_VALUE_0=!$HELPER" -- -c credential.helper=
echo "--- iii) reset and helper both through GIT_CONFIG_COUNT"
run "iii)" GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=credential.helper GIT_CONFIG_VALUE_0= GIT_CONFIG_KEY_1=credential.https://github.com.helper "GIT_CONFIG_VALUE_1=!$HELPER" --
echo "--- ii) again, the top-level git's own view, with no transport: git credential fill under the same settings"
printf 'protocol=https\nhost=github.com\n\n' | iso env GIT_DIR=$F GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=credential.https://github.com.helper "GIT_CONFIG_VALUE_0=!$HELPER" python3 -I $HERE/experiment-e9-core.py fake-token-e12b $G -c credential.helper= credential fill -- /usr/bin/true 2>&1 | grep -E '^(username|password|quit)=|^fatal|^core' | san
rm -rf $S
date -u +"end %FT%TZ"
