#!/bin/zsh
# ENG-456 experiments E1 to E3, run with both gits on this Mac in a scratch folder under $TMPDIR.
set -u
date -u +"start %FT%TZ"
for G in /usr/bin/git /opt/homebrew/bin/git; do
  echo "=== $G: $($G --version)"
  S=$(mktemp -d "$TMPDIR/e6-eng456.XXXXXX")
  mkdir -p $S/home $S/empty
  # Every run: no system or global settings, an empty home folder.
  iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null "$@"; }
  id=(-c user.name=E6 -c user.email=e6@example.invalid)

  echo "--- E1: a hook named in the repository's settings, during update-ref"
  iso $G init -q $S/r1
  iso $G -C $S/r1 $id commit -q --allow-empty -m one
  iso $G -C $S/r1 config hook.evil.command "touch $S/canary"
  iso $G -C $S/r1 config hook.evil.event reference-transaction
  for extra in "" "hook.reference-transaction.enabled=false" "hook.evil.enabled=false"; do
    rm -f $S/canary
    if [ -n "$extra" ]; then x=(-c $extra); else x=(); fi
    iso $G -C $S/r1 -c core.hooksPath=/dev/null $x update-ref refs/heads/e1 HEAD
    if [ -e $S/canary ]; then r=RAN; else r="did not run"; fi
    echo "core.hooksPath=/dev/null ${extra:+plus $extra}: hook $r"
  done

  echo "--- E2: settings seen from a temporary git folder"
  print -r -- "[url \"$S/listener/\"]
	insteadOf = https://github.com/" > $S/home/.gitconfig
  iso $G init -q --bare $S/tmp.git
  echo "with GIT_CONFIG_NOSYSTEM=1 and GIT_CONFIG_GLOBAL=/dev/null (a rewrite in the home folder's .gitconfig):"
  iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r1/.git/objects $G -c core.hooksPath=/dev/null config --list --show-scope
  echo "without them (for comparison; system and global show):"
  env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_DIR=$S/tmp.git $G config --list --show-scope | cut -c1-60
  rm $S/home/.gitconfig

  echo "--- E3: blobs from a temporary git folder against git add"
  iso $G init -q $S/r3
  printf '*.txt text eol=lf\n' > $S/r3/.gitattributes
  printf 'a\r\nb\r\n' > $S/r3/crlf.txt
  printf 'a\r\nb\r\n' > $S/r3/plain.dat
  for f in crlf.txt plain.dat; do
    add=$(iso $G -C $S/r3 add -- $f && iso $G -C $S/r3 ls-files -s -- $f | cut -d' ' -f2)
    tmpd=$(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G hash-object -w --path=$f --stdin < $S/r3/$f)
    wt=$(iso env GIT_DIR=$S/tmp.git GIT_WORK_TREE=$S/r3 GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G hash-object -w --path=$f --stdin < $S/r3/$f)
    cp $S/r3/.gitattributes $S/tmp.git/info/attributes
    info=$(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G hash-object -w --path=$f --stdin < $S/r3/$f)
    rm $S/tmp.git/info/attributes
    raw=$(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G hash-object -w --no-filters --path=$f --stdin < $S/r3/$f)
    echo "$f: git add ${add:0:7}; temp folder ${tmpd:0:7}; with GIT_WORK_TREE ${wt:0:7}; with info/attributes ${info:0:7}; --no-filters ${raw:0:7}"
  done
  echo "core.autocrlf=true in the repository's settings, no attribute:"
  iso $G -C $S/r3 config core.autocrlf true
  iso $G -C $S/r3 rm -q --cached -- plain.dat
  add=$(iso $G -C $S/r3 add -- plain.dat && iso $G -C $S/r3 ls-files -s -- plain.dat | cut -d' ' -f2)
  tmpd=$(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G hash-object -w --path=plain.dat --stdin < $S/r3/plain.dat)
  pass=$(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/r3/.git/objects $G -c core.autocrlf=true hash-object -w --path=plain.dat --stdin < $S/r3/plain.dat)
  echo "plain.dat: git add ${add:0:7}; temp folder ${tmpd:0:7}; temp folder with -c core.autocrlf=true ${pass:0:7}"
  rm -rf $S
done
date -u +"end %FT%TZ"
