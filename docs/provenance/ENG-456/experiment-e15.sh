#!/bin/zsh
# ENG-456 experiment E15 (fix round 4, S1): a commit made in a repository folder that is on its default branch, or on
# no branch, goes on a new branch. Which `update-ref --stdin` transaction makes the branch at the new commit and moves
# HEAD to it at once, while it checks that HEAD still resolves to the commit the sheet showed. Each case starts from a
# new repository whose index already holds the new commit's tree. Scratch folders go under $E15_SCRATCH, else $TMPDIR.
set -u
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
S=$(mktemp -d "${E15_SCRATCH:-$TMPDIR}/e6-eng456-e15.XXXXXX"); trap 'rm -rf $S' EXIT
off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false)
san() { sed -e "s#$S#<scratch>#g"; }
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home GIT_CONFIG_NOSYSTEM=1 GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@e GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@e "$@"; }
date -u +"start %FT%TZ"; echo "=== $($G --version)"
mkdir -p $S/home
fresh() {
  rm -rf $S/r; iso $G init -q -b main $S/r; echo a > $S/r/a.txt; iso $G -C $S/r add a.txt; iso $G -C $S/r commit -q -m one
  O=$(iso $G -C $S/r rev-parse HEAD); echo b > $S/r/a.txt; iso $G -C $S/r add a.txt
  T=$(iso $G -C $S/r write-tree); N=$(iso $G -C $S/r commit-tree $T -p $O -m two <<< "")
}
show() { echo "   HEAD names $(iso $G -C $S/r symbolic-ref -q --no-recurse HEAD || echo 'no branch'), main is $(iso $G -C $S/r symbolic-ref -q --no-recurse refs/heads/main >/dev/null && echo 'a symref!' || echo 'a branch') at $(iso $G -C $S/r rev-parse --short main) (old $(echo $O | cut -c1-7), new $(echo $N | cut -c1-7)), e6/task $(iso $G -C $S/r rev-parse -q --verify --short e6/task || echo none)"; }
tx() { local out; out=$(printf "$2" | iso $G -C $S/r update-ref --stdin 2>&1); echo "$1: exit $? [$(echo $out | tr '\n' ' ')]" | san; show; }
fresh; tx "v1) create + symref-update HEAD oid <main's value>, no option" "start\ncreate refs/heads/e6/task $N\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
fresh; tx "w1) create + no-deref verify main + no-deref symref-update HEAD ref main" "start\ncreate refs/heads/e6/task $N\noption no-deref\nverify refs/heads/main $O\noption no-deref\nsymref-update HEAD refs/heads/e6/task ref refs/heads/main\ncommit\n"
fresh; tx "w2) create + no-deref symref-update HEAD ref main, verify main last" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task ref refs/heads/main\nverify refs/heads/main $O\ncommit\n"
fresh; tx "w3) create + no-deref symref-update HEAD oid <main's value>" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
fresh; tx "w4) create + no-deref symref-update HEAD ref main, nothing on main" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task ref refs/heads/main\ncommit\n"
fresh; tx "w5a) first transaction: create + verify main + no-deref symref-verify HEAD main" "start\ncreate refs/heads/e6/task $N\nverify refs/heads/main $O\noption no-deref\nsymref-verify HEAD refs/heads/main\ncommit\n"
tx "w5b) second transaction: no-deref symref-update HEAD ref main" "start\noption no-deref\nsymref-update HEAD refs/heads/e6/task ref refs/heads/main\ncommit\n"
fresh; M=$(iso $G -C $S/r commit-tree $T -p $O -m moved <<< ""); iso $G -C $S/r update-ref refs/heads/main $M $O
tx "w5a with main moved after the sheet" "start\ncreate refs/heads/e6/task $N\nverify refs/heads/main $O\noption no-deref\nsymref-verify HEAD refs/heads/main\ncommit\n"
fresh; M=$(iso $G -C $S/r commit-tree $T -p $O -m moved <<< ""); iso $G -C $S/r update-ref refs/heads/main $M $O
tx "w3 with main moved after the sheet" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
fresh; iso $G -C $S/r branch other; iso $G -C $S/r symbolic-ref HEAD refs/heads/other
tx "w3 with HEAD on another branch at the same commit" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
echo "   other $(iso $G -C $S/r rev-parse --short other)"
fresh; iso $G -C $S/r branch e6/task
tx "w3 with the new name taken" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
fresh; iso $G -C $S/r $off checkout -q --detach main
tx "w3 with no branch checked out" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
fresh; tx "w3 then the status" "start\ncreate refs/heads/e6/task $N\noption no-deref\nsymref-update HEAD refs/heads/e6/task oid $O\ncommit\n"
echo "   status: [$(iso $G -C $S/r status --porcelain | tr '\n' ' ')]; HEAD's reflog: $(iso $G -C $S/r reflog -1 --format=%gs HEAD)"
date -u +"end %FT%TZ"
