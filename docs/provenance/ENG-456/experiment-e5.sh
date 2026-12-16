#!/bin/zsh
# ENG-456 experiment E5, with both gits, in a scratch folder under $TMPDIR:
#  a) a credential helper at a path with a space, as an absolute path and as "!" with a quoted path; exact host match
#  b) building the tree in a temporary object folder that borrows the repository's objects; modes and links
#  c) hash-object --path run from inside the work tree
set -u
date -u +"start %FT%TZ"
for G in /usr/bin/git /opt/homebrew/bin/git; do
  echo "=== $G: $($G --version)"
  S=$(mktemp -d "$TMPDIR/e6-eng456.XXXXXX"); mkdir -p $S/home $S/empty
  iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 "$@"; }
  id=(-c user.name=E6 -c user.email=e6@example.invalid)

  echo "--- E5a: a credential helper at a path with a space"
  mkdir -p "$S/E6 Code.app/bin"; H="$S/E6 Code.app/bin/helper"
  print -r -- '#!/bin/sh
touch "$(dirname "$0")/ran-$1"
if [ "$1" = get ]; then printf "username=x-access-token\npassword=fake-value\nquit=1\n"; fi' > "$H"; chmod +x "$H"
  iso $G init -q --bare $S/c.git
  q() { printf "protocol=https\nhost=$1\n\n" | iso env GIT_DIR=$S/c.git $G -c credential.helper= -c "credential.https://github.com.helper=$2" credential fill 2>&1 | grep -E "^password=|fatal|not found" | sed "s|$S|<scratch>|g" | head -2; }
  echo "absolute path, github.com: $(q github.com "$H" | tr '\n' ' ')"
  rm -f "$S/E6 Code.app/bin/ran-get"
  echo "! and single-quoted path, github.com: $(q github.com "!'$H'" | tr '\n' ' ') ran-get: $([ -e "$S/E6 Code.app/bin/ran-get" ] && echo yes || echo no)"
  rm -f "$S/E6 Code.app/bin/ran-get"
  for h in api.github.com github.com.example.invalid gist.github.com; do
    echo "! and quoted path, host $h: $(q $h "!'$H'" | tr '\n' ' ') ran-get: $([ -e "$S/E6 Code.app/bin/ran-get" ] && echo yes || echo no)"
    rm -f "$S/E6 Code.app/bin/ran-get"
  done

  echo "--- E5b: the tree in a temporary object folder"
  iso $G init -q $S/r; printf '*.txt text eol=lf\n' > $S/r/.gitattributes
  iso $G -C $S/r add .gitattributes; iso $G -C $S/r $id commit -q -m one
  iso $G -C $S/r config core.filemode false
  printf 'a\r\nb\r\n' > $S/r/crlf.txt; printf '#!/bin/sh\n' > $S/r/run.sh; chmod +x $S/r/run.sh; ln -s crlf.txt $S/r/link
  P=(crlf.txt run.sh link)
  T=$(iso $G -C $S/r rev-parse HEAD^{tree})
  before=$(iso $G -C $S/r count-objects -v | grep -E '^(count|in-pack):' | tr '\n' ' ')
  iso $G init -q --bare $S/tmp.git; mkdir -p $S/tmpobj
  off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false)
  build() { # $1 object folder, $2 alternates or "", $3 index, rest: -c settings
    od=$1; alt=$2; ix=$3; shift 3
    e=(GIT_DIR=$S/tmp.git GIT_WORK_TREE=$S/r GIT_OBJECT_DIRECTORY=$od GIT_INDEX_FILE=$ix)
    [ -n "$alt" ] && e+=(GIT_ALTERNATE_OBJECT_DIRECTORIES=$alt)
    iso env $e $G $off "$@" read-tree $T && iso env $e $G $off "$@" add -- $P 2>/dev/null && iso env $e $G "$@" write-tree
  }
  t1=$(build $S/tmpobj $S/r/.git/objects $S/i1 -c core.filemode=false)
  after=$(iso $G -C $S/r count-objects -v | grep -E '^(count|in-pack):' | tr '\n' ' ')
  echo "repository objects before: $before after the temporary build: $after"
  echo "temporary objects written: $(iso env GIT_DIR=$S/tmp.git GIT_OBJECT_DIRECTORY=$S/tmpobj $G count-objects -v | grep '^count:')"
  t2=$(build $S/r/.git/objects "" $S/i2 -c core.filemode=false)
  t0=$(build $S/r/.git/objects "" $S/i0)
  iso $G -C $S/r add -- $P 2>/dev/null; t3=$(iso $G -C $S/r write-tree)
  echo "trees: temporary object folder ${t1:0:7}; repository object folder ${t2:0:7}; repository git add ${t3:0:7}; without -c core.filemode=false ${t0:0:7}"
  echo "modes in the repository's git add: $(iso $G -C $S/r ls-files -s -- $P | cut -d' ' -f1,3 | tr '\t\n' '  ')"
  echo "modes without -c core.filemode=false: $(iso env GIT_DIR=$S/tmp.git GIT_INDEX_FILE=$S/i0 $G ls-files -s -- $P | cut -d' ' -f1,3 | tr '\t\n' '  ')"

  echo "--- E5c: hash-object --path from inside the work tree"
  in=$(cd $S/r && iso env GIT_DIR=$S/tmp.git GIT_WORK_TREE=$S/r GIT_OBJECT_DIRECTORY=$S/tmpobj $G hash-object --path=crlf.txt --stdin < $S/r/crlf.txt)
  out=$(iso env GIT_DIR=$S/tmp.git GIT_WORK_TREE=$S/r GIT_OBJECT_DIRECTORY=$S/tmpobj $G hash-object --path=crlf.txt --stdin < $S/r/crlf.txt)
  echo "crlf.txt: inside ${in:0:7}; outside ${out:0:7}; repository git add $(iso $G -C $S/r ls-files -s -- crlf.txt | cut -d' ' -f2 | cut -c1-7)"
  rm -rf $S
done
date -u +"end %FT%TZ"
