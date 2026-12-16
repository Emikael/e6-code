#!/bin/zsh
# ENG-456 experiment E12, on the token git:
#   a) the credential helper as a /bin/sh snippet in the command's settings, with no program file, fed by an anonymous
#      pipe at fd 3; which sh git starts for it
#   b) a same-user stand-in during a run: pipes, FIFOs and sockets it can find, ps -E; the token in git's trace
#   c) a commondir file planted in E6 Code's folder; E6 Code's whole-folder check
#   d) URL-scoped keys planted in the folder's config and in a commondir target, against E6 Code's URL-scoped -c list
#   e) the empty values over the network to github.com, with no token (the session's proxy variables are passed on)
#   f) programs named by a bare name (alternateRefsCommand) and the PATH git searches
#   g) a push from a partial clone (blob:none) out of E6 Code's folder
# The token is a fake value. Scratch folders go under $E12_SCRATCH, else $TMPDIR. file:// stands in for GitHub.
set -u; setopt NO_BG_NICE
G=${1:-/Library/Developer/CommandLineTools/usr/bin/git}
HERE=${0:A:h}
date -u +"start %FT%TZ"; echo "=== $($G --version)"
S=$(mktemp -d "${E12_SCRATCH:-$TMPDIR}/e6-eng456-e12.XXXXXX")
mkdir -p $S/home $S/empty $S/tmpl $S/bin $S/bin-sh $S/bin-true $S/data $S/tmp $S/canary
san() { sed -e "s|$S|<scratch>|g" -e 's#//[^/@ ]*@#//<cred>@#g'; }
iso() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/empty TMPDIR=$S/tmp GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=file "$@"; }
id=(-c user.name=E6 -c user.email=e6@example.invalid)
canaries() { echo "canaries: $(ls $S/canary | tr '\n' ' ')"; rm -f $S/canary/*(N); }
progs() { grep -E 'run_command:' $1 | sed -E 's/^[0-9:.]+ +[a-z-]+\.c:[0-9]+ +//' | san | sort -u | tr '\n' ';'; }
off=(-c core.hooksPath=/dev/null -c core.fsmonitor=false -c credential.helper= -c http.extraHeader= -c http.followRedirects=false -c http.sslVerify=true -c http.proxy= -c core.alternateRefsCommand=/usr/bin/true)
# E6 Code's folder: mkdtemp in the data folder, mode 0700, empty template, its own config, the repository's objects
newfolder() { # <repository git dir> -> prints the folder
  local F=$(mktemp -d "$S/data/token.XXXXXX")
  iso $G init -q --bare --template=$S/tmpl $F
  printf '[core]\n\trepositoryformatversion = 0\n\tbare = true\n' > $F/config
  echo "$1/objects" > $F/objects/info/alternates
  echo $F
}
# E6 Code's check: every folder it made lists only the entries it wrote, and every file has the bytes it wrote
manifest() {
  local d f
  for d in . objects objects/info objects/pack refs refs/heads refs/tags; do echo "$d: $(cd $1/$d 2>/dev/null && ls -A | tr '\n' ' ')"; done
  for f in HEAD config objects/info/alternates; do echo "$f $(shasum -a 256 < $1/$f | cut -c1-16)"; done
}
check() { # <folder> <manifest written> -> unchanged | changed
  if [ "$(manifest $1)" = "$(cat $2)" ]; then echo "unchanged"; else echo "changed: the run is refused ($(diff <(cat $2) <(manifest $1) | grep '^>' | san | tr '\n' ' '))"; fi
}

echo "--- a) the helper as a /bin/sh snippet, fed by fd 3 (git credential fill, as git-remote-https asks for it)"
HELPER='f() { test "$1" = get || return 0; test -p /dev/fd/3 || return 0; t=$(/bin/cat <&3); test -n "$t" || return 0; printf "username=x-access-token\npassword=%s\nquit=1\n" "$t"; }; f'
print -r -- "the setting: credential.https://github.com.helper=!$HELPER"
cred=(GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=credential.helper GIT_CONFIG_VALUE_0= GIT_CONFIG_KEY_1=credential.https://github.com.helper "GIT_CONFIG_VALUE_1=!$HELPER")
cat > $S/fill.sh <<'EOF'
#!/bin/sh
printf 'protocol=https\nhost=github.com\n\n' | "$E12_GIT" credential fill 2>&1 | grep -E '^(username|password|quit)=|^fatal'
EOF
chmod +x $S/fill.sh
printf '#!/bin/sh\ntouch %s/canary/sh-found-on-PATH\nexec /bin/sh "$@"\n' "$S" > $S/bin-sh/sh; chmod +x $S/bin-sh/sh
echo "a1) with the pipe; an sh stand-in first on PATH"
iso env PATH=$S/bin-sh:/usr/bin:/bin E12_GIT=$G $cred python3 -I $HERE/experiment-e9-core.py fake-token-e12 $S/fill.sh -- /usr/bin/true 2>&1 | san; canaries
echo "a2) a second ask in the same run"
printf '#!/bin/sh\n%s/fill.sh; %s/fill.sh\n' "$S" "$S" > $S/twice.sh; chmod +x $S/twice.sh
iso env E12_GIT=$G $cred python3 -I $HERE/experiment-e9-core.py fake-token-e12 $S/twice.sh -- /usr/bin/true 2>&1 | san
echo "a3) without fd 3"
iso env E12_GIT=$G $cred $S/fill.sh 2>&1 | san

echo "--- b) a same-user stand-in during a run that asks for the token through a transport program"
iso $G init -q --bare -b main $S/r0.git
F=$(newfolder $S/r0.git)
cat > $S/bin/git-remote-e6test <<EOF
#!/bin/sh
echo "transport: fd 3 is \$([ -p /dev/fd/3 ] && echo a pipe || echo absent); token in its arguments: \$(echo "\$0 \$*" | grep -c fake-token-e12), in its environment: \$(/usr/bin/env | grep -c fake-token-e12)" >&2
$S/fill.sh >&2
$S/fill.sh >&2
/bin/sleep 1
exit 1
EOF
chmod +x $S/bin/git-remote-e6test
cat > $S/standin.sh <<EOF
#!/bin/sh
/bin/sleep 0.4
n=0; for f in 3 4 5 6 7 8 9; do [ -p /dev/fd/\$f ] && { echo "stand-in: a pipe at fd \$f"; n=1; }; done
[ \$n = 0 ] && echo "stand-in: no pipe at fd 3 to 9"
for d in $F $F/objects $F/objects/info $F/refs $S/data $S/tmp; do
  echo "stand-in: FIFOs and sockets in \$d: \$(ls -lA "\$d" | grep -c '^[ps]')"
done
echo "stand-in: ps -E -ww -ax: \$(/bin/ps -E -ww -ax -o command 2>&1 | head -1)"
EOF
chmod +x $S/standin.sh
iso env PATH=$S/bin:/usr/bin:/bin GIT_DIR=$F GIT_TRACE=$S/trace-b E12_GIT=$G GIT_ALLOW_PROTOCOL=e6test python3 -I $HERE/experiment-e9-core.py fake-token-e12 $G $off "-c" "credential.https://github.com.helper=!$HELPER" ls-remote e6test::x -- $S/standin.sh 2>&1 | grep -v -E '^(fatal|error):' | san
echo "the fake token in git's trace (every program it started, with arguments and settings): $(grep -c fake-token-e12 $S/trace-b) line(s)"
echo "programs git started: $(progs $S/trace-b)"

echo "--- c) a commondir file planted in E6 Code's folder"
URL=https://github.com/o/r.git
planted() { printf '[http "%s"]\n\tproxy = http://127.0.0.1:9\n\tsslCAInfo = %s/planted-ca.pem\n\tsslCAPath = %s/planted-ca\n\tcurloptResolve = github.com:443:127.0.0.1\n\tcookieFile = %s/planted-cookies\n\tsaveCookies = true\n\textraHeader = X-Planted: 1\n\tfollowRedirects = true\n[http "https://*.com"]\n\tsslVerify = false\n' "$URL" "$S" "$S" "$S"; }
iso $G init -q --bare $S/x.git; planted >> $S/x.git/config
F=$(newfolder $S/r0.git); manifest $F > $S/manifest-c; cp $F/config $S/config-c
echo "$S/x.git" > $F/commondir
echo "config bytes alone: $(cmp -s $S/config-c $F/config && echo unchanged || echo changed)"
echo "config --get-urlmatch http $URL, unscoped -c list:"
iso env GIT_DIR=$F $G $off config --get-urlmatch http $URL | san
echo "E6 Code's whole-folder check: $(check $F $S/manifest-c)"

echo "--- d) URL-scoped keys against E6 Code's URL-scoped -c list"
scoped=(-c http.$URL.proxy= -c http.$URL.sslVerify=true -c http.$URL.sslCAInfo=/etc/ssl/cert.pem -c http.$URL.sslCAPath=/var/empty -c http.$URL.curloptResolve= -c http.$URL.cookieFile= -c http.$URL.saveCookies=false -c http.$URL.extraHeader= -c http.$URL.followRedirects=false)
echo "d1) keys in the commondir target, scoped list too:"
iso env GIT_DIR=$F $G $off $scoped config --get-urlmatch http $URL | san
F=$(newfolder $S/r0.git); manifest $F > $S/manifest-d; planted >> $F/config
echo "d2) the same keys appended to the folder's own config, unscoped list only:"
iso env GIT_DIR=$F $G $off config --get-urlmatch http $URL | san
echo "d3) the same, scoped list too:"
iso env GIT_DIR=$F $G $off $scoped config --get-urlmatch http $URL | san
echo "d4) every value of the multi-valued keys, scoped list too: curloptResolve [$(iso env GIT_DIR=$F $G $off $scoped config --get-all http.$URL.curloptResolve | san | tr '\n' '|')] extraHeader [$(iso env GIT_DIR=$F $G $off $scoped config --get-all http.$URL.extraHeader | tr '\n' '|')]"
echo "E6 Code's whole-folder check: $(check $F $S/manifest-d)"

echo "--- e) over the network to github.com, no token: ls-remote of the factory repository (public) from a new folder"
# This session reaches the network only through its own proxy, which refused runs under env -i (Proxy CONNECT aborted,
# before TLS). So these runs keep the session's environment, minus SSL_CERT_FILE, with HOME in scratch, no system or
# global config, and -c credential.helper= first, which resets the credential helpers the session's environment names.
REAL=https://github.com/Emikael/e6-code.git
printf 'not a certificate\n' > $S/planted-ca.pem; mkdir -p $S/planted-ca
ca=(-c http.$REAL.sslCAInfo=/etc/ssl/cert.pem -c http.$REAL.sslCAPath=/var/empty)
try() { # <label> <planted key line or ""> <-c list...>
  local label=$1 extra=$2; shift 2
  local F=$(newfolder $S/r0.git); [ -n "$extra" ] && printf '[http "%s"]\n\t%s\n' "$REAL" "$extra" >> $F/config
  local out; out=$(env -u SSL_CERT_FILE HOME=$S/home XDG_CONFIG_HOME=$S/empty GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_DIR=$F perl -e 'alarm 40; exec { $ARGV[0] } @ARGV or die' $G -c credential.helper= "$@" ls-remote --heads $REAL 2>&1)
  echo "$label: exit $?, $(echo $out | grep -c -E '^[0-9a-f]{40}') ref line(s); $(echo $out | grep -v -E '^[0-9a-f]{40}' | san | head -1 | cut -c1-150)"
}
echo "the token git's defaults (GIT_TRACE_CURL): $(env -u SSL_CERT_FILE HOME=$S/home GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null GIT_TERMINAL_PROMPT=0 GIT_DIR=$(newfolder $S/r0.git) GIT_TRACE_CURL=$S/curl GIT_TRACE_CURL_NO_DATA=1 perl -e 'alarm 40; exec { $ARGV[0] } @ARGV or die' $G -c credential.helper= ls-remote --heads $REAL >/dev/null 2>&1; grep -E 'Info: +CA(file|path):' $S/curl | sed -E 's/.*Info: +//' | tr '\n' ' '; rm -f $S/curl)"
echo "root-owned values: $(ls -ld /etc/ssl/cert.pem /private/etc/ssl/cert.pem /var/empty | awk '{print $1, $3, $4, $NF}' | tr '\n' ';') entries in /var/empty: $(ls -A /var/empty | wc -l | tr -d ' ')"
try "e0 no keys" ""
try "e1 http.<url>.sslCAInfo= and sslCAPath= (empty)" "" -c http.$REAL.sslCAInfo= -c http.$REAL.sslCAPath=
try "e2 planted sslCAInfo, no E6 Code key" "sslCAInfo = $S/planted-ca.pem"
try "e3 planted sslCAInfo, E6 Code's CA keys" "sslCAInfo = $S/planted-ca.pem" $ca
try "e4 planted sslCAPath, E6 Code's CA keys" "sslCAPath = $S/planted-ca" $ca
try "e5 planted proxy 127.0.0.1:9, no E6 Code key" "proxy = http://127.0.0.1:9"
try "e6 planted proxy 127.0.0.1:9, E6 Code's http.<url>.proxy= (empty)" "proxy = http://127.0.0.1:9" -c http.$REAL.proxy=
try "e7 no planted key, E6 Code's http.proxy= (empty, unscoped)" "" -c http.proxy=

echo "--- f) programs named by a bare name: core.alternateRefsCommand during a fetch into E6 Code's folder"
iso $G init -q --bare -b main $S/gh.git
iso $G clone -q file://$S/gh.git $S/w 2>/dev/null; echo base > $S/w/f; iso $G -C $S/w add f; iso $G -C $S/w $id commit -q -m base; iso $G -C $S/w push -q origin main
echo pr > $S/w/p; iso $G -C $S/w add p; iso $G -C $S/w $id commit -q -m pr; iso $G -C $S/w push -q origin HEAD:refs/pull/1/head
iso $G clone -q file://$S/gh.git $S/r
printf '#!/bin/sh\ntouch %s/canary/true-found-on-PATH\n' "$S" > $S/bin-true/true; chmod +x $S/bin-true/true
fetchargs=(fetch --no-tags --no-recurse-submodules --no-auto-maintenance --no-write-commit-graph --refmap= --upload-pack='env -u GIT_TRACE git-upload-pack' --end-of-options file://$S/gh.git)
for v in true /usr/bin/true; do
  F=$(newfolder $S/r/.git)
  iso env PATH=$S/bin-true:/usr/bin:/bin GIT_DIR=$F GIT_NO_LAZY_FETCH=1 GIT_TRACE=$S/trace-f $G ${off[1,-3]} -c core.alternateRefsCommand=$v $fetchargs refs/pull/1/head:refs/e6/pull/1/head >/dev/null 2>&1
  echo "core.alternateRefsCommand=$v, a stand-in true first on PATH: fetch exit $?; $(canaries)"
  echo "programs git started: $(progs $S/trace-f)"; rm -f $S/trace-f
done

echo "--- g) a push from a partial clone (blob:none) out of E6 Code's folder"
for i in 1 2 3; do echo $i > $S/w/f; iso $G -C $S/w add f; iso $G -C $S/w $id commit -q -m c$i; done; iso $G -C $S/w push -q origin main
iso $G --git-dir=$S/gh.git config uploadpack.allowFilter true
iso $G clone -q --filter=blob:none file://$S/gh.git $S/rp
echo "promisor packs: $(ls $S/rp/.git/objects/pack/*.promisor | wc -l | tr -d ' '); objects missing in the repository: $(iso env GIT_NO_LAZY_FETCH=1 $G -C $S/rp rev-list --objects --missing=print main | grep -c '^?')"
echo e6 > $S/rp/g; B=$(iso env GIT_NO_LAZY_FETCH=1 $G -C $S/rp hash-object -w g)
T=$(iso env GIT_NO_LAZY_FETCH=1 GIT_INDEX_FILE=$S/idx $G -C $S/rp read-tree main^{tree}; iso env GIT_NO_LAZY_FETCH=1 GIT_INDEX_FILE=$S/idx $G -C $S/rp update-index --add --cacheinfo 100644,$B,g; iso env GIT_NO_LAZY_FETCH=1 GIT_INDEX_FILE=$S/idx $G -C $S/rp write-tree)
C=$(echo e6 | iso env GIT_NO_LAZY_FETCH=1 $G -C $S/rp $id commit-tree $T -p main); echo "E6 Code's commit: $([ -n "$C" ] && echo made || echo not made)"
F=$(newfolder $S/rp/.git)
out=$(iso env GIT_DIR=$F GIT_NO_LAZY_FETCH=1 $G rev-list $C --not $(iso $G -C $S/rp rev-parse main) 2>&1); echo "rev-list C --not main: exit $?, $(echo $out | wc -l | tr -d ' ') line(s)"
out=$(iso env GIT_DIR=$F GIT_NO_LAZY_FETCH=1 GIT_TRACE=$S/trace-g $G $off push --porcelain --no-verify --receive-pack='env -u GIT_TRACE git-receive-pack' --end-of-options file://$S/gh.git ${C}:refs/heads/topic-partial 2>&1)
echo "push exit $?: $(echo $out | grep -E '^(\*|!|=|error|fatal)' | san | head -2 | tr '\n' ' ')"
echo "fake GitHub topic-partial is C: $([ "$(iso $G --git-dir=$S/gh.git rev-parse refs/heads/topic-partial 2>/dev/null)" = "$C" ] && echo yes || echo no)"
echo "programs git started: $(progs $S/trace-g)"
rm -rf $S
date -u +"end %FT%TZ"
