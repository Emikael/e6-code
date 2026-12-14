#!/bin/zsh
# ENG-456 experiment E7: moving the branch and the index after a commit, when a committed file is
# changed in the work tree but not staged and another file is staged. Both gits, scratch folders.
set -u
date -u +"start %FT%TZ"
for G in /Library/Developer/CommandLineTools/usr/bin/git /opt/homebrew/bin/git; do
  echo "=== $($G --version)"
  for method in read-tree-m read-tree-m-two-trees refresh-then-read-tree cacheinfo-after-branch cacheinfo-before-branch; do
    S=$(mktemp -d "$TMPDIR/e6-eng456-e7.XXXXXX"); mkdir -p $S/home $S/empty
    iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 "$@"; }
    id=(-c user.name=E6 -c user.email=e6@example.invalid)
    R=$S/r; iso $G init -q -b main $R
    echo one > $R/a; echo one > $R/b; echo one > $R/c; iso $G -C $R add a b c; iso $G -C $R $id commit -q -m one
    echo two > $R/a                                   # changed, not staged: E6 commits it
    echo two > $R/b; iso $G -C $R add b               # the user's staged change, not in E6's commit
    rm $R/c                                           # deleted, not staged: E6 commits the deletion
    OLD=$(iso $G -C $R rev-parse HEAD); OLDTREE=$(iso $G -C $R rev-parse HEAD^{tree})
    # E6's commit, built in a temporary index from the old tree: a from the work tree, c removed
    BLOB=$(iso $G -C $R hash-object -w a)
    T=$(iso env GIT_INDEX_FILE=$S/idx $G -C $R read-tree $OLDTREE; iso env GIT_INDEX_FILE=$S/idx $G -C $R update-index --cacheinfo 100644,$BLOB,a; iso env GIT_INDEX_FILE=$S/idx $G -C $R update-index --force-remove c; iso env GIT_INDEX_FILE=$S/idx $G -C $R write-tree)
    NEW=$(echo e6 | iso $G -C $R $id commit-tree $T -p $OLD)
    echo "--- $method"
    off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false)
    case $method in
      read-tree-m) iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; iso $G -C $R $off read-tree -m $T; echo "exit $?";;
      read-tree-m-two-trees) iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; iso $G -C $R $off read-tree -m $OLDTREE $T; echo "exit $?";;
      refresh-then-read-tree) iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; iso $G -C $R $off update-index -q --refresh; iso $G -C $R $off read-tree -m $T; echo "exit $?";;
      cacheinfo-after-branch) iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; iso $G -C $R $off update-index --cacheinfo 100644,$BLOB,a --force-remove c; echo "exit $?";;
      cacheinfo-before-branch) iso $G -C $R $off update-index --cacheinfo 100644,$BLOB,a --force-remove c; echo "exit $?, status between: $(iso $G -C $R status --porcelain | tr '\n' ' ')"; iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; echo "update-ref exit $?";;
    esac
    echo "status after: $(iso $G -C $R status --porcelain | tr '\n' ' ')"
    echo "a staged: $(iso $G -C $R diff --cached --name-status -- a | tr '\t\n' '  ')| b staged: $(iso $G -C $R diff --cached --name-status -- b | tr '\t\n' '  ')| c in index: $(iso $G -C $R ls-files -- c | wc -l | tr -d ' ')"
    rm -rf $S
  done
  echo "--- cacheinfo-before-branch when the branch moved meanwhile, then the recorded entries put back"
  S=$(mktemp -d "$TMPDIR/e6-eng456-e7.XXXXXX"); mkdir -p $S/home $S/empty
  R=$S/r; iso $G init -q -b main $R
  echo one > $R/a; echo one > $R/b; iso $G -C $R add a b; iso $G -C $R $id commit -q -m one
  echo two > $R/a
  OLD=$(iso $G -C $R rev-parse HEAD); OLDBLOB=$(iso $G -C $R rev-parse :a); BLOB=$(iso $G -C $R hash-object -w a)
  NEW=$(echo e6 | iso $G -C $R $id commit-tree $(iso $G -C $R rev-parse HEAD^{tree}) -p $OLD)
  iso $G -C $R $id commit -q --allow-empty -m "moved meanwhile"
  iso $G -C $R $off update-index --cacheinfo 100644,$BLOB,a
  iso $G -C $R $off update-ref refs/heads/main $NEW $OLD 2>&1 | sed "s|$S|<scratch>|g"; echo "update-ref exit ${pipestatus[1]}"
  iso $G -C $R $off update-index --cacheinfo 100644,$OLDBLOB,a; echo "put back, status: $(iso $G -C $R status --porcelain | tr '\n' ' ')"
  rm -rf $S
done
date -u +"end %FT%TZ"
