#!/bin/zsh
# ENG-456 experiment E13, on the token git: does any program that git starts during a run with the token hold the
# token in its arguments or its environment?
# GIT_EXEC_PATH names a folder of loggers (experiment-e13-logger.c), one for each program git starts by name, each
# compiled with that program's real path. A logger writes its fd 3, arguments and whole environment to a file of its
# own, then runs the real program with the same arguments and environment. The core's git is started through one too.
# git starts the credential helper as /bin/sh by its full path, where no logger can stand, so the helper gets a probe
# in front: a logger that runs nothing, given the shell's script, with the shell's environment. The helper's only
# other program is /bin/cat, with no arguments and the shell's environment.
# Each run carries two canaries, one in the environment and one in a -c setting. Every record must show both, so a
# record without the token is one that would have shown it.
#   a) a push over https, the token asked for before the first request (http.proactiveAuth=basic), with github.com
#      resolved to 127.0.0.1, so no request leaves this Mac
#   b) a push through a stand-in transport that asks git credential fill twice, as a transport would after a refusal
# The token is a fake value. Every run is under env -i. Usage: E13_SCRATCH=<a scratch folder> zsh experiment-e13.sh
set -u; setopt NO_BG_NICE
: ${E13_SCRATCH:?set E13_SCRATCH to a scratch folder}
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
HERE=${0:A:h}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
X=$(env -i PATH=/usr/bin:/bin $G --exec-path)
S=$(mktemp -d "$E13_SCRATCH/e6-eng456-e13.XXXXXX")
mkdir -p $S/home $S/empty $S/tmpl $S/wrap $S/probe $S/data $S/tmp $S/logs/a $S/logs/b
san() { sed -e "s|$S|<scratch>|g" -e "s|$X|<git-core>|g"; }
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty TMPDIR=$S/tmp GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 "$@"; }
id=(-c user.name=E6 -c user.email=e6@example.invalid)
TOKEN=fake-token-e13 CENV=canary-env-e13 CARG=canary-arg-e13

logger() { # <file> <real program, or - for a probe>
  /usr/bin/cc -O1 -Wall -DLOGBASE="\"$S/logs\"" -DREAL="\"$2\"" -o $1 $HERE/experiment-e13-logger.c || exit 1
}
logger $S/wrap/git $G
logger $S/wrap/git-remote-https $X/git-remote-https
logger $S/wrap/git-remote-e6test $S/standin.sh
logger $S/probe/probe -
echo "loggers in the exec path: $(cd $S/wrap && ls | tr '\n' ' ')"

# the repository: bare, with one commit made by plumbing (this session's sandbox refuses writes to a .git/config)
iso $G init -q --bare --template=$S/tmpl $S/src.git
B=$(echo e13 | iso $G --git-dir=$S/src.git hash-object -w --stdin)
T=$(printf '100644 blob %s\tf\n' $B | iso $G --git-dir=$S/src.git mktree)
SHA=$(iso $G --git-dir=$S/src.git $id commit-tree -m e13 $T)
echo "the commit to push: $(iso $G --git-dir=$S/src.git cat-file -t $SHA)"
# E6 Code's folder, as in E12: mkdtemp, empty template, its own config, the repository's objects
newfolder() {
  local F=$(mktemp -d "$S/data/token.XXXXXX")
  iso $G init -q --bare --template=$S/tmpl $F
  printf '[core]\n\trepositoryformatversion = 0\n\tbare = true\n' > $F/config
  echo "$S/src.git/objects" > $F/objects/info/alternates
  echo $F
}

HELPER='f() { test "$1" = get || return 0; test -p /dev/fd/3 || return 0; t=$(/bin/cat <&3); test -n "$t" || return 0; printf "username=x-access-token\npassword=%s\nquit=1\n" "$t"; }; f'
URL=https://github.com/o/r.git
cfg=(-c credential.helper= -c "credential.https://github.com.helper=!$S/probe/probe \"\$0\" \"\$@\"; $HELPER"
  -c http.extraHeader= -c http.followRedirects=false
  -c http.$URL.proxy= -c http.$URL.sslVerify=true -c http.$URL.sslCAInfo=/etc/ssl/cert.pem -c http.$URL.sslCAPath=/var/empty
  -c http.$URL.curloptResolve= -c http.$URL.cookieFile= -c http.$URL.saveCookies=false -c http.$URL.extraHeader=
  -c http.$URL.followRedirects=false -c core.alternateRefsCommand=/usr/bin/true -c core.hooksPath=/dev/null
  -c core.fsmonitor=false -c e6.canary=$CARG)
envs=(GIT_NO_REPLACE_OBJECTS=1 GIT_NO_LAZY_FETCH=1 GIT_EXEC_PATH=$S/wrap E13_CANARY=$CENV)
limit=(/usr/bin/perl -e 'alarm 60; exec { $ARGV[0] } @ARGV or die')

records() { # <run>
  local f n=0 tok=0 both=0 t ce ca exe fd3 args label
  for f in $S/logs/$1/*(N); do
    n=$((n + 1))
    t=$(grep -c -- $TOKEN $f); ce=$(grep -c -- $CENV $f); ca=$(grep -c -- $CARG $f)
    [ $t -gt 0 ] && tok=$((tok + 1)); [ $ce -gt 0 ] && [ $ca -gt 0 ] && both=$((both + 1))
    exe=$(sed -n 's/^exe //p' $f); fd3=$(sed -n 's/^fd3 //p' $f)
    label=${exe:t}; [ "$exe" = - ] && label="the helper's /bin/sh, through the probe"
    args=$(sed -n 's/^argv\[[1-9][0-9]*\] //p' $f | san | awk '/^-c$/ {c++; getline; next} {print} END {if (c) print "(and " c " -c settings)"}' | cut -c1-60 | tr '\n' ' ')
    print -r -- "  $label: $args| fd 3 $fd3 | $(grep -c '^env ' $f) variables | lines with the token $t, the env canary $ce, the -c canary $ca"
  done
  echo "  records: $n; with the token: $tok; with both canaries: $both"
}
progs() { grep -E 'trace: (run_command|exec|built-in):' $1 | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +trace: //' | san | cut -c1-100; }

echo "--- a) a push over https, the token asked for before the first request; github.com resolved to 127.0.0.1"
F=$(newfolder); echo a > $S/logs/current
iso env $envs GIT_ALLOW_PROTOCOL=https GIT_DIR=$F GIT_TRACE=$S/trace-a GIT_TRACE_CURL=$S/curl-a GIT_TRACE_CURL_NO_DATA=1 $limit python3 -I $HERE/experiment-e9-core.py $TOKEN \
  $S/wrap/git $cfg -c http.$URL.curloptResolve=github.com:443:127.0.0.1 -c http.proactiveAuth=basic \
  push --no-verify $URL ${SHA}:refs/heads/e13 -- /usr/bin/true 2>&1 | san
echo "programs in git's trace:"; progs $S/trace-a
echo "records:"; records a
echo "the fake token in git's trace: $(grep -c -- $TOKEN $S/trace-a) line(s), in curl's trace: $(grep -c -- $TOKEN $S/curl-a) line(s)"
echo "curl's trace, its notes and the headers sent:"
grep -E '== Info:|=> Send header' $S/curl-a | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +//' | san | cut -c1-110

echo "--- b) a push through a stand-in transport that asks git credential fill twice"
cat > $S/standin.sh <<EOF
#!/bin/sh
# speaks no protocol: asks for the token twice, as a transport would after a refusal, and stops
for i in 1 2; do printf 'protocol=https\nhost=github.com\n\n' | git credential fill > $S/fill-\$i.out 2>&1; done
exit 1
EOF
chmod +x $S/standin.sh
F=$(newfolder); echo b > $S/logs/current
iso env $envs GIT_ALLOW_PROTOCOL=e6test GIT_DIR=$F GIT_TRACE=$S/trace-b $limit python3 -I $HERE/experiment-e9-core.py $TOKEN \
  $S/wrap/git $cfg push --no-verify e6test::x ${SHA}:refs/heads/e13 -- /usr/bin/true 2>&1 | grep -v -E '^(fatal|error):' | san
for i in 1 2; do echo "credential fill $i: $(grep -c "^password=$TOKEN\$" $S/fill-$i.out) line(s) with the token as the password; $(grep -v '^password=' $S/fill-$i.out | tr '\n' ' ')"; done
echo "programs in git's trace:"; progs $S/trace-b
echo "records:"; records b
echo "the fake token in git's trace: $(grep -c -- $TOKEN $S/trace-b) line(s)"
date -u +"end %FT%TZ"
