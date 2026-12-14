#!/bin/zsh
# ENG-456 experiment E7: moving the branch and the index after a commit, when a committed file is
# changed in the work tree but not staged and another file is staged. Both gits, scratch folders.
# Round 3 adds a path the commit adds, one it removes, and the user's staged entries outside the commit.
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
  # Round 3: the commit adds d, changes a and removes c; the user has staged a change to b, a new e and the removal of
  # f, none of them in the commit. One update-index run per step, entries read with ls-files -s.
  for method in cacheinfo-no-add cacheinfo-add index-info-no-add index-info-add index-lock-held \
      put-back-no-add put-back-add; do
    echo "--- round 3: $method"
    S=$(mktemp -d "$TMPDIR/e6-eng456-e7.XXXXXX"); mkdir -p $S/home $S/empty
    R=$S/r; iso $G init -q -b main $R
    for p in a b c f; do echo one > $R/$p; done; iso $G -C $R add a b c f; iso $G -C $R $id commit -q -m one
    echo two > $R/a; rm $R/c; echo new > $R/d                          # E6 commits these three
    echo two > $R/b; echo new > $R/e; iso $G -C $R add b e; iso $G -C $R rm -q f   # the user's, not in the commit
    OLD=$(iso $G -C $R rev-parse HEAD); OLDTREE=$(iso $G -C $R rev-parse HEAD^{tree})
    iso $G -C $R ls-files -s > $S/before
    echo "before: $(iso $G -C $R ls-files -s | awk '{print $4}' | tr '\n' ' ')"
    BA=$(iso $G -C $R hash-object -w a); BD=$(iso $G -C $R hash-object -w d)
    T=$(iso env GIT_INDEX_FILE=$S/idx $G -C $R read-tree $OLDTREE; iso env GIT_INDEX_FILE=$S/idx $G -C $R update-index --add --cacheinfo 100644,$BA,a --cacheinfo 100644,$BD,d --force-remove c; iso env GIT_INDEX_FILE=$S/idx $G -C $R write-tree)
    NEW=$(echo e6 | iso $G -C $R $id commit-tree $T -p $OLD)
    Z=0000000000000000000000000000000000000000
    step2() { iso $G -C $R $off update-index "$@" --force-remove c --cacheinfo 100644,$BA,a --cacheinfo 100644,$BD,d 2>&1 | sed "s|$S|<scratch>|g"; echo "update-index exit ${pipestatus[1]}"; }
    info() { printf '0 %s\tc\n100644 %s\ta\n100644 %s\td\n' $Z $BA $BD | iso $G -C $R $off update-index "$@" --index-info 2>&1 | sed "s|$S|<scratch>|g"; echo "update-index exit ${pipestatus[1]}"; }
    unchanged() { iso $G -C $R ls-files -s | cmp -s - $S/before && echo yes || echo no; }
    case $method in
      cacheinfo-no-add) step2; echo "index as before: $(unchanged)";;
      cacheinfo-add) step2 --add;;
      index-info-no-add) info; echo "index as before: $(unchanged)";;
      index-info-add) info --add;;
      index-lock-held) : > $R/.git/index.lock; step2 --add; echo "index as before: $(unchanged)"; rm $R/.git/index.lock;;
      put-back-*)
        # the branch moves meanwhile, without touching the index
        iso $G -C $R update-ref refs/heads/main $(echo moved | iso $G -C $R $id commit-tree $OLDTREE -p $OLD); step2 --add
        iso $G -C $R $off update-ref refs/heads/main $NEW $OLD 2>&1 | sed "s|$S|<scratch>|g"; echo "update-ref exit ${pipestatus[1]}"
        RA=$(awk '$4=="a"{print $2}' $S/before); RC=$(awk '$4=="c"{print $2}' $S/before)
        [ $method = put-back-add ] && pb=(--add) || pb=()
        iso $G -C $R $off update-index $pb --cacheinfo 100644,$RA,a --cacheinfo 100644,$RC,c --force-remove d 2>&1 | sed "s|$S|<scratch>|g"; echo "put back exit ${pipestatus[1]}"
        echo "index as before: $(unchanged)";;
    esac
    case $method in
      cacheinfo-add|index-info-add) iso $G -C $R $off update-ref refs/heads/main $NEW $OLD; echo "update-ref exit $?"
        echo "index vs the new commit: $(iso $G -C $R diff-index --cached --name-status $NEW | tr '\t\n' '  ')";;
    esac
    echo "status after: $(iso $G -C $R status --porcelain | tr '\n' ' ')"
    rm -rf $S
  done
done
date -u +"end %FT%TZ"
