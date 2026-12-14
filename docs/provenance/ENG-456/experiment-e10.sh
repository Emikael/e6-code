#!/bin/zsh
# ENG-456 experiment E10: a temporary git folder that borrows the objects of a SHA-256 repository,
# a shallow clone and a partial clone. Both gits, scratch folders, file:// as the remote.
set -u
date -u +"start %FT%TZ"
for G in /Library/Developer/CommandLineTools/usr/bin/git /opt/homebrew/bin/git; do
  echo "=== $($G --version)"
  S=$(mktemp -d "$TMPDIR/e6-eng456-e10.XXXXXX"); mkdir -p $S/home $S/empty $S/tmpl
  iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file "$@"; }
  id=(-c user.name=E6 -c user.email=e6@example.invalid)
  san() { sed "s|$S|<scratch>|g"; }
  folder() { local F=$(mktemp -d "$S/f.XXXXXX"); iso $G init -q --bare --template=$S/tmpl "$@" $F; echo $F; }
  echo "--- a) SHA-256"
  iso $G init -q -b main --object-format=sha256 $S/r256; echo a > $S/r256/a; iso $G -C $S/r256 add a; iso $G -C $S/r256 $id commit -q -m one
  echo "the repository's format: $(iso $G -C $S/r256 config --get extensions.objectFormat)"
  T=$(iso $G -C $S/r256 rev-parse HEAD^{tree})
  for fmt in default sha256; do
    if [ $fmt = default ]; then F=$(folder); else F=$(folder --object-format=sha256); fi
    echo "$S/r256/.git/objects" > $F/objects/info/alternates
    out=$(iso env GIT_DIR=$F GIT_INDEX_FILE=$S/idx-$fmt $G read-tree $T 2>&1); echo "folder made with $fmt format: read-tree exit $?: $(echo $out | san | head -1)"
  done
  echo "--- b) shallow: a clone of depth 1, E6 Code's commit on top, then rev-list and push from a folder that borrows its objects"
  iso $G init -q --bare -b main $S/gh.git; iso $G clone -q file://$S/gh.git $S/w 2>/dev/null
  for i in 1 2 3; do echo $i > $S/w/f; iso $G -C $S/w add f; iso $G -C $S/w $id commit -q -m c$i; done; iso $G -C $S/w push -q origin main
  iso $G clone -q --depth 1 file://$S/gh.git $S/rs
  echo "shallow file in the repository: $([ -f $S/rs/.git/shallow ] && echo yes || echo no)"
  echo e6 > $S/rs/g; B=$(iso $G -C $S/rs hash-object -w g)
  T=$(iso env GIT_INDEX_FILE=$S/i2 $G -C $S/rs read-tree HEAD^{tree}; iso env GIT_INDEX_FILE=$S/i2 $G -C $S/rs update-index --add --cacheinfo 100644,$B,g; iso env GIT_INDEX_FILE=$S/i2 $G -C $S/rs write-tree)
  C=$(echo e6 | iso $G -C $S/rs $id commit-tree $T -p HEAD); M=$(iso $G -C $S/rs rev-parse HEAD)
  for copy in no yes; do
    F=$(folder); echo "$S/rs/.git/objects" > $F/objects/info/alternates
    [ $copy = yes ] && cp $S/rs/.git/shallow $F/shallow
    out=$(iso env GIT_DIR=$F $G rev-list $C --not $M 2>&1); echo "shallow file copied: $copy; rev-list C --not main: exit $?, $(echo $out | wc -l | tr -d ' ') line(s): $(echo $out | san | head -1 | cut -c1-90)"
    out=$(iso env GIT_DIR=$F $G rev-list $C 2>&1); echo "shallow file copied: $copy; rev-list C (whole history): exit $?: $(echo $out | san | tail -1 | cut -c1-90)"
    out=$(iso env GIT_DIR=$F $G push --porcelain --no-verify --end-of-options file://$S/gh.git ${C}:refs/heads/topic-$copy 2>&1); echo "shallow file copied: $copy; push exit $?: $(echo $out | san | grep -E '^(\*|!|error|fatal)' | head -1)"
  done
  echo "--- c) partial: a clone with --filter=blob:none"
  iso $G -C $S/w $id commit -q --allow-empty -m empty; iso $G -C $S/w push -q origin main
  iso $G --git-dir=$S/gh.git config uploadpack.allowFilter true
  iso $G clone -q --filter=blob:none file://$S/gh.git $S/rp
  echo "partial-clone keys in the repository: $(iso $G -C $S/rp config --get-regexp '^(extensions\.|remote\.origin\.(promisor|partialclonefilter))' | tr '\n' ' '); promisor packs: $(ls $S/rp/.git/objects/pack/*.promisor | wc -l | tr -d ' ')"
  OLD=$(iso $G -C $S/rp rev-parse HEAD~3:f 2>/dev/null)
  F=$(folder); echo "$S/rp/.git/objects" > $F/objects/info/alternates
  out=$(iso env GIT_DIR=$F $G cat-file -p $OLD 2>&1); echo "an old blob from a folder that borrows its objects: exit $?: $(echo $out | san | head -1)"
  out=$(iso env GIT_NO_LAZY_FETCH=1 $G -C $S/rp cat-file -p $OLD 2>&1); echo "the same blob in the repository with GIT_NO_LAZY_FETCH=1: exit $?: $(echo $out | san | head -1)"
  out=$(iso $G -C $S/rp cat-file -p $OLD 2>&1); echo "the same blob in the repository without it (it fetches): exit $?: $(echo $out | san | head -1)"
  rm -rf $S
done
date -u +"end %FT%TZ"
