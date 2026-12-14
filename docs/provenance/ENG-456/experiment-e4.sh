#!/bin/zsh
# ENG-456 experiment E4: git add from a temporary git folder with GIT_WORK_TREE set to the repository.
# Does it read the work tree's .gitattributes (root and nested), match git add, see the filter attribute,
# and stay away from a filter driver and a hook defined in the repository's settings?
set -u
date -u +"start %FT%TZ"
for G in /usr/bin/git /opt/homebrew/bin/git; do
  echo "=== $G: $($G --version)"
  S=$(mktemp -d "$TMPDIR/e6-eng456.XXXXXX"); mkdir -p $S/home $S/empty
  iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null "$@"; }
  id=(-c user.name=E6 -c user.email=e6@example.invalid)
  iso $G init -q $S/r; printf '*.txt text eol=lf\n*.sec filter=evil\n' > $S/r/.gitattributes
  mkdir $S/r/sub; printf '*.md text eol=lf\n' > $S/r/sub/.gitattributes
  iso $G -C $S/r add .gitattributes sub/.gitattributes; iso $G -C $S/r $id commit -q -m one
  # hostile repository settings: a clean filter and a hook in settings, each writing a canary
  iso $G -C $S/r config filter.evil.clean "touch $S/canary-filter; cat"
  iso $G -C $S/r config hook.evil.command "touch $S/canary-hook"
  iso $G -C $S/r config hook.evil.event post-index-change
  printf 'a\r\nb\r\n' > $S/r/crlf.txt; printf 'a\r\nb\r\n' > $S/r/sub/n.md
  printf 'a\r\nb\r\n' > $S/r/plain.dat; printf 'secret\n' > $S/r/x.sec
  T=$(iso $G -C $S/r rev-parse HEAD^{tree})
  iso $G init -q --bare $S/tmp.git
  e=(GIT_DIR=$S/tmp.git GIT_WORK_TREE=$S/r GIT_OBJECT_DIRECTORY=$S/r/.git/objects GIT_INDEX_FILE=$S/index)
  off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false)
  iso env $e $G $off read-tree $T
  iso env $e $G $off add -- crlf.txt sub/n.md plain.dat x.sec 2>/dev/null; echo "temp add exit $?"
  echo "temp folder add: $(iso env $e $G ls-files -s -- crlf.txt sub/n.md plain.dat | cut -d' ' -f2 | cut -c1-7 | tr '\n' ' ')"
  echo "temp folder check-attr: $(iso env $e $G check-attr filter text -- x.sec crlf.txt sub/n.md | tr '\n' ';')"
  rm -f $S/index; iso env $e $G $off read-tree $T
  iso env $e $G $off -c core.autocrlf=true add -- plain.dat 2>/dev/null
  echo "temp folder add with -c core.autocrlf=true: plain.dat $(iso env $e $G ls-files -s -- plain.dat | cut -d' ' -f2 | cut -c1-7)"
  echo "canaries after temp-folder runs: $(ls $S | grep canary | tr '\n' ' ')"
  iso $G -C $S/r add -- crlf.txt sub/n.md plain.dat 2>/dev/null
  echo "repository git add: $(iso $G -C $S/r ls-files -s -- crlf.txt sub/n.md plain.dat | cut -d' ' -f2 | cut -c1-7 | tr '\n' ' ')"
  iso $G -C $S/r -c core.autocrlf=true add --renormalize -- plain.dat 2>/dev/null
  echo "repository git add with core.autocrlf=true: plain.dat $(iso $G -C $S/r ls-files -s -- plain.dat | cut -d' ' -f2 | cut -c1-7)"
  iso $G -C $S/r add -- x.sec 2>/dev/null
  echo "canaries after repository git add (control): $(ls $S | grep canary | tr '\n' ' ')"
  rm -rf $S
done
date -u +"end %FT%TZ"
