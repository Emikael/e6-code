#!/bin/zsh
# ENG-456 experiment E14 (fix round 4, M1): point 5's commit and point 6's push for a task in a linked worktree.
#   a) the folders git names for a linked worktree, and the gitdir file under the shared git folder
#   b) point 5 as ed6085c has it (work tree and git folder of the repository folder) for a worktree task
#   c) point 5 with three folders: the task's folder as work tree, its git folder (--git-dir) for the index and HEAD,
#      the shared git folder (--git-common-dir) for objects, refs and info/attributes
#   d) point 6's token folder with alternates naming the shared git folder's objects, and naming the task's git folder's
# file:// stands in for GitHub. Scratch folders go under $E14_SCRATCH, else $TMPDIR.
set -u; setopt NO_BG_NICE
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
S=$(mktemp -d "${E14_SCRATCH:-$TMPDIR}/e6-eng456-e14.XXXXXX"); S=${S:A}
mkdir -p $S/home $S/empty $S/tmpl $S/tmp $S/data
san() { sed -e "s|$S|<scratch>|g"; }
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty TMPDIR=$S/tmp GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file "$@"; }
id=(-c user.name=E6 -c user.email=e6@example.invalid)
who=(GIT_AUTHOR_NAME=E6 GIT_AUTHOR_EMAIL=e6@example.invalid GIT_COMMITTER_NAME=E6 GIT_COMMITTER_EMAIL=e6@example.invalid GIT_AUTHOR_DATE=2026-12-15T00:00:00Z GIT_COMMITTER_DATE=2026-12-15T00:00:00Z)
off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false)
blob() { iso $G hash-object --stdin <<< "$1" | cut -c1-7; }
entry() { iso env GIT_DIR=$1 $G $off ls-files -s -- $2 | awk '{print $2}' | cut -c1-7; }
# The repository: main with a.txt and b.txt, an info/attributes rule; a linked worktree on task-1
R=$S/repo; iso $G init -q -b main $R
printf 'one\n' > $R/a.txt; printf 'bee\n' > $R/b.txt; echo '*.txt text eol=lf' > $R/.git/info/attributes
iso $G -C $R add -A; iso $G -C $R $id commit -q -m base
iso $G -C $R $off worktree add -q -b task-1 $S/task main
W=$S/task
# The user's own work in the repository folder: a staged a.txt and an unstaged edit of it on top
printf 'staged in the folder\n' > $R/a.txt; iso $G -C $R add a.txt; printf 'unstaged in the folder\n' > $R/a.txt
# The task's changes in its worktree: a.txt changed, c.txt new
printf 'task change\n' > $W/a.txt; printf 'new\n' > $W/c.txt
state() { # <label>
  echo "$1: folder HEAD $(iso $G -C $R symbolic-ref -q HEAD || echo detached), main $(iso $G -C $R rev-parse --short main), task-1 $(iso $G -C $R rev-parse --short task-1); folder index a.txt $(entry $R/.git a.txt), c.txt $(entry $R/.git c.txt), folder file a.txt: $(cat $R/a.txt); task index a.txt $(entry $GD a.txt), c.txt $(entry $GD c.txt)"
}

echo "--- a) the folders, asked in the task's folder"
GD=$(iso $G -C $W rev-parse --path-format=absolute --git-dir); CD=$(iso $G -C $W rev-parse --path-format=absolute --git-common-dir)
echo "--git-dir: $GD" | san; echo "--git-common-dir: $CD" | san
echo "the same, without --path-format: $(iso $G -C $W rev-parse --git-dir --git-common-dir | tr '\n' ' ' | san)"
echo "in the repository folder: $(iso $G -C $R rev-parse --path-format=absolute --git-dir --git-common-dir | tr '\n' ' ' | san)"
echo "the task's .git: $(cat $W/.git | san); its git folder's gitdir file: $(cat $GD/gitdir | san); commondir file: $(cat $GD/commondir)"
echo "entries of the task's git folder: $(ls -A $GD | tr '\n' ' ')"
state "before"
OLD=$(iso $G -C $W rev-parse HEAD); BASE_TREE=$(iso $G -C $W rev-parse 'HEAD^{tree}')

build() { # <tmp> <work tree> <objects for the press or ""> <attributes source> <paths...> -> tree
  local T=$1 WT=$2 OBJ=$3 ATTR=$4; shift 4
  rm -rf $T; iso $G init -q --bare --template=$S/tmpl $T; mkdir -p $T/info
  [ -f $ATTR ] && cp $ATTR $T/info/attributes
  local e=(GIT_DIR=$T GIT_WORK_TREE=$WT); if [ -n "$OBJ" ]; then e+=(GIT_OBJECT_DIRECTORY=$OBJ); else e+=(GIT_ALTERNATE_OBJECT_DIRECTORIES=$CD/objects); fi
  iso env $e $G $off read-tree $BASE_TREE && iso env $e $G $off add -- "$@" 2>&1 | san && iso env $e $G $off write-tree
}
commit3() { # <git folder for index and HEAD> <tree> -> moves the branch, as point 5's steps 1 to 3
  local D=$1 TREE=$2 NEW
  NEW=$(iso env GIT_DIR=$D GIT_OBJECT_DIRECTORY=$CD/objects $who $G $off commit-tree --no-gpg-sign $TREE -p $OLD -m task <<< "")
  iso env GIT_DIR=$D $G $off update-index --add --cacheinfo 100644,$(iso env GIT_DIR=$D $G rev-parse ${TREE}:a.txt),a.txt --cacheinfo 100644,$(iso env GIT_DIR=$D $G rev-parse ${TREE}:c.txt),c.txt
  iso env GIT_DIR=$D $G $off update-ref refs/heads/task-1 $NEW $OLD && echo "update-ref: moved task-1 to $(echo $NEW | cut -c1-7)"
}
backup() { cp $R/.git/index $S/index-folder; cp $GD/index $S/index-task; }
restore() { cp $S/index-folder $R/.git/index; cp $S/index-task $GD/index; iso $G -C $R update-ref refs/heads/task-1 $OLD; printf 'unstaged in the folder\n' > $R/a.txt; }
backup

echo "--- b) point 5 as ed6085c has it: work tree and git folder of the repository folder"
echo "git add of the task's new c.txt in the repository folder: $(build $S/tb $R "" $R/.git/info/attributes a.txt c.txt | head -1)"
TREE_B=$(build $S/tb $R $CD/objects $R/.git/info/attributes a.txt | tail -1)
echo "the tree from a.txt alone holds a.txt $(iso env GIT_DIR=$CD $G rev-parse ${TREE_B}:a.txt | cut -c1-7) (the folder's unstaged edit is $(blob 'unstaged in the folder'), the task's change is $(blob 'task change'))"
commit3b() { # point 5's steps 2 and 3 with the repository's git folder, for the one path
  local NEW=$(iso env GIT_DIR=$R/.git $who $G $off commit-tree --no-gpg-sign $TREE_B -p $OLD -m task <<< "")
  iso env GIT_DIR=$R/.git $G $off update-index --add --cacheinfo 100644,$(iso env GIT_DIR=$CD $G rev-parse ${TREE_B}:a.txt),a.txt
  iso env GIT_DIR=$R/.git $G $off update-ref refs/heads/task-1 $NEW $OLD && echo "update-ref: moved task-1 to $(echo $NEW | cut -c1-7)"
}
commit3b 2>&1 | san
state "after b"
echo "the task's status: [$(iso $G -C $W $off status --porcelain | tr '\n' ' ')]; the folder's status: [$(iso $G -C $R $off status --porcelain | tr '\n' ' ')]"
restore; state "put back"

echo "--- c) three folders: the task's folder, its git folder, the shared git folder"
TREE_C=$(build $S/tc $W "" $CD/info/attributes a.txt c.txt | tail -1)
tv() { iso env GIT_DIR=$S/tc GIT_ALTERNATE_OBJECT_DIRECTORIES=$CD/objects $G rev-parse "${TREE_C}:$1" | cut -c1-7; }
echo "the sheet's tree holds a.txt $(tv a.txt) (the task's change is $(blob 'task change')), c.txt $(tv c.txt) (new is $(blob new)); the shared folder has the tree after drawing: $(iso env GIT_DIR=$CD $G cat-file -e $TREE_C 2>/dev/null && echo yes || echo no)"
TREE_P=$(build $S/tp $W $CD/objects $CD/info/attributes a.txt c.txt | tail -1)
echo "built again on the press, into the shared objects: $([ $TREE_P = $TREE_C ] && echo same tree || echo DIFFERENT tree)"
commit3 $GD $TREE_P 2>&1 | san
state "after c"
echo "the task's status: [$(iso $G -C $W $off status --porcelain | tr '\n' ' ')]; the folder's status: [$(iso $G -C $R $off status --porcelain | tr '\n' ' ')]"
echo "the folder's index file unchanged: $(cmp -s $S/index-folder $R/.git/index && echo yes || echo no)"
NEW=$(iso $G -C $R rev-parse task-1)

echo "--- d) point 6's token folder"
GH=$S/gh.git; iso $G init -q --bare -b main $GH; iso $G -C $R $off push -q file://$GH main 2>&1 | san
tokenpush() { # <alternates line> <label>
  local F=$(mktemp -d "$S/data/token.XXXXXX"); iso $G init -q --bare --template=$S/tmpl $F
  printf '[core]\n\trepositoryformatversion = 0\n\tbare = true\n' > $F/config; echo "$1" > $F/objects/info/alternates
  local out; out=$(iso env GIT_DIR=$F $G $off -c core.alternateRefsCommand=/usr/bin/true push --porcelain --no-verify --no-signed --no-recurse-submodules --end-of-options file://$GH ${NEW}:refs/heads/task-1 2>&1)
  echo "$2: exit $?; $(echo $out | grep -E '^(!|\*|=| |error|fatal)' | head -2 | tr '\n' ' ' | san); GitHub's task-1: $(iso $G --git-dir=$GH rev-parse -q --verify --short task-1 || echo none)"
}
tokenpush "$GD/objects" "alternates naming the task's git folder's objects ($([ -d $GD/objects ] && echo exists || echo 'no such folder'))"
tokenpush "$CD/objects" "alternates naming the shared git folder's objects"

rm -rf $S
date -u +"end %FT%TZ"
