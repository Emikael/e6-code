#!/bin/zsh
# ENG-456 experiment E8: the E1 hostile settings against the token git, for a push and a fetch,
# run from a folder E6 Code makes and, as a control, in the repository; which programs the token git
# starts (the fake GitHub's side runs with GIT_TRACE unset); and keys planted in that folder's config. file:// stands in for GitHub (GIT_ALLOW_PROTOCOL=file).
set -u
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
S=$(mktemp -d "$TMPDIR/e6-eng456-e8.XXXXXX"); mkdir -p $S/home $S/empty $S/canary $S/tmpl
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file "$@"; }
id=(-c user.name=E6 -c user.email=e6@example.invalid)
san() { sed "s|$S|<scratch>|g"; }
EVENTS=(pre-push reference-transaction post-index-change push-to-checkout post-checkout post-merge pre-auto-gc post-rewrite fsmonitor-watchman)
# the fake GitHub, with a pull request head
iso $G init -q --bare -b main $S/gh.git
iso $G clone -q file://$S/gh.git $S/other; echo base > $S/other/f; iso $G -C $S/other add f; iso $G -C $S/other $id commit -q -m base; iso $G -C $S/other push -q origin main
echo pr > $S/other/p; iso $G -C $S/other add p; iso $G -C $S/other $id commit -q -m pr; iso $G -C $S/other push -q origin HEAD:refs/pull/1/head
echo pr2 > $S/other/q; iso $G -C $S/other add q; iso $G -C $S/other $id commit -q -m pr2; iso $G -C $S/other push -q origin HEAD:refs/pull/2/head
# the user's repository, at main, with hostile settings
iso $G clone -q file://$S/gh.git $S/r; R=$S/r
mkdir -p $S/hooksdir; print -r -- "#!/bin/sh
touch $S/canary/hooksdir-\$(basename \$0)" > $S/hooksdir/x; chmod +x $S/hooksdir/x
for e in $EVENTS; do ln -s x $S/hooksdir/$e; done
print -r -- "#!/bin/sh
touch $S/canary/settings-\$1" > $S/hook.sh; chmod +x $S/hook.sh
iso $G -C $R config core.hooksPath $S/hooksdir
iso $G -C $R config core.fsmonitor "$S/hook.sh fsmonitor"
iso $G -C $R config core.alternateRefsCommand "$S/hook.sh alternateRefsCommand"
iso $G -C $R config credential.helper "!$S/hook.sh credential"
for e in $EVENTS; do iso $G -C $R config hook.evil-$e.command "$S/hook.sh $e"; iso $G -C $R config hook.evil-$e.event $e; done
# E6 Code's commit on top of main
echo e6 > $R/g; B=$(iso $G -C $R hash-object -w g)
T=$(iso env GIT_INDEX_FILE=$S/idx $G -C $R read-tree HEAD^{tree}; iso env GIT_INDEX_FILE=$S/idx $G -C $R update-index --add --cacheinfo 100644,$B,g; iso env GIT_INDEX_FILE=$S/idx $G -C $R write-tree)
C=$(echo e6 | iso $G -C $R $id commit-tree $T -p HEAD)
off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false -c credential.helper= -c http.extraHeader= -c http.followRedirects=false -c http.sslVerify=true -c http.proxy=)
for e in $EVENTS; do off+=(-c hook.$e.enabled=false); done
pushargs=(push --porcelain --no-verify --no-signed --no-recurse-submodules --end-of-options file://$S/gh.git)
fetchargs=(fetch --no-tags --no-recurse-submodules --no-auto-maintenance --no-write-commit-graph --refmap= --end-of-options file://$S/gh.git)
state() { echo "objects: $(find $1/objects -type f ! -path '*/info/*' | wc -l | tr -d ' ') files, refs: $(iso $G --git-dir=$1 for-each-ref --format='%(refname)' | tr '\n' ' ')"; }
canaries() { echo "canaries: $(ls $S/canary | tr '\n' ' ')"; rm -f $S/canary/*(N); }
rm -f $S/canary/*(N)
echo "--- the repository before: $(state $R/.git)"
echo "--- control: push and fetch run in the repository, hooks off by folder and by event only"
iso $G -C $R $off $pushargs ${C}:refs/heads/topic-control >/dev/null 2>&1; echo "push exit $?"; canaries
iso $G -C $R $off $fetchargs refs/pull/1/head:refs/e6-control/pull/1/head >/dev/null 2>&1; echo "fetch exit $?"; canaries
off2=($off); for e in $EVENTS; do off2+=(-c hook.evil-$e.enabled=false); done
iso $G -C $R $off2 $pushargs ${C}:refs/heads/topic-control2 >/dev/null 2>&1; echo "push with every hook name off too: exit $?"; canaries
echo "--- the repository before E6 Code's runs: $(state $R/.git)"
echo "--- E6 Code's folder: mkdtemp, mode 0700, init with an empty template, its own config, the repository's objects as an alternate"
F=$(mktemp -d "$S/push.XXXXXX"); echo "mode: $(stat -f %Lp $F)"
iso $G init -q --bare --template=$S/tmpl $F
printf '[core]\n\trepositoryformatversion = 0\n\tbare = true\n' > $F/config
echo "$R/.git/objects" > $F/objects/info/alternates
echo "files in the folder: $(cd $F && find . -type f | sort | tr '\n' ' ')"
cp $F/config $S/config.e6
echo "--- push from E6 Code's folder"
iso env GIT_DIR=$F GIT_NO_REPLACE_OBJECTS=1 GIT_TRACE=$S/trace-push $G $off ${pushargs[1,-3]} --receive-pack='env -u GIT_TRACE git-receive-pack' ${pushargs[-2,-1]} ${C}:refs/heads/topic 2>&1 | san; echo "push exit ${pipestatus[1]}"; canaries
echo "programs the token git started: $(grep -E 'run_command:' $S/trace-push | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +//' | san | sort -u | tr '\n' ';')"
echo "fake GitHub topic: $(iso $G --git-dir=$S/gh.git rev-parse refs/heads/topic) (C is $C)"
echo "--- fetch of pull/2/head into E6 Code's folder"
iso env GIT_DIR=$F GIT_NO_REPLACE_OBJECTS=1 GIT_NO_LAZY_FETCH=1 GIT_TRACE=$S/trace-fetch $G $off ${fetchargs[1,-3]} --upload-pack='env -u GIT_TRACE git-upload-pack' ${fetchargs[-2,-1]} refs/pull/2/head:refs/e6/pull/2/head 2>&1 | san; echo "fetch exit ${pipestatus[1]}"; canaries
echo "programs the token git started: $(grep -E 'run_command:' $S/trace-fetch | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +//' | san | sort -u | tr '\n' ';')"
echo "E6 Code's folder after: $(state $F)"
echo "the repository after (refs/remotes and the control refs aside): $(state $R/.git)"
echo "--- the same fetch with -c core.alternateRefsCommand=true"
iso env GIT_DIR=$F GIT_TRACE=$S/trace-fetch2 $G $off -c core.alternateRefsCommand=true ${fetchargs[1,-3]} --upload-pack='env -u GIT_TRACE git-upload-pack' ${fetchargs[-2,-1]} +refs/pull/2/head:refs/e6/pull/2/again >/dev/null 2>&1; echo "fetch exit $?"; canaries
echo "programs the token git started: $(grep -E 'run_command:' $S/trace-fetch2 | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +//' | san | sort -u | tr '\n' ';')"
echo "--- keys planted in the folder's config after E6 Code wrote it"
printf '[http "https://github.com/o/r"]\n\tproxy = http://127.0.0.1:9\n\tsslVerify = false\n\textraHeader = X-Planted: 1\n[hook "planted"]\n\tcommand = %s planted\n\tevent = pre-push\n' "$S/hook.sh" >> $F/config
echo "config --get-urlmatch http https://github.com/o/r, with the command's -c list:"
iso env GIT_DIR=$F $G $off config --get-urlmatch http https://github.com/o/r | san
iso env GIT_DIR=$F $G $off $pushargs ${C}:refs/heads/topic-planted >/dev/null 2>&1; echo "push with the planted hook: exit $?"; canaries
iso $G init -q --bare $S/elsewhere.git
printf '[url "file://%s/elsewhere.git"]\n\tinsteadOf = file://%s/gh.git\n' "$S" "$S" >> $F/config
iso env GIT_DIR=$F $G $off $pushargs ${C}:refs/heads/topic-rewritten >/dev/null 2>&1; echo "push after a planted insteadOf rule: exit $?; elsewhere.git got: $(iso $G --git-dir=$S/elsewhere.git for-each-ref --format='%(refname)' | tr '\n' ' ')"; canaries
echo "E6 Code's byte check before the run: $(cmp -s $S/config.e6 $F/config && echo unchanged || echo 'changed: the run is refused')"
rm -rf $S
date -u +"end %FT%TZ"
