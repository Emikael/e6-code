#!/bin/zsh
# ENG-456 experiment E6: where the developer-tools git is, who owns each folder on its path,
# whether the user can write any of them, how the gits are signed, what they load, and how
# the /usr/bin/git shim picks a git. Read-only, apart from a scratch folder under $TMPDIR.
# The user's name is printed as <user>.
set -u
U=$(id -un)
show() { ls -lde "$@" 2>&1 | awk '{print $1, $3, $4, $NF}' | sed "s/ $U / <user> /g"; }
chain() { local p=""; show /; for part in ${(s:/:)1}; do p="$p/$part"; show "$p"; done; }
date -u +"start %FT%TZ"
echo "user in group admin: $(id -Gn | tr ' ' '\n' | grep -cx admin)"
echo "--- the developer tools xcode-select names"
echo "xcode-select -p: $(env -i PATH=/usr/bin:/bin xcode-select -p)"
echo "xcrun -f git: $(env -i PATH=/usr/bin:/bin xcrun -f git)"
ls -led /var/db/xcode_select_link | awk '{print $1, $3, $4, $(NF-2), $(NF-1), $NF}'
show /private/var/db
for G in /Applications/Xcode.app/Contents/Developer/usr/bin/git /Library/Developer/CommandLineTools/usr/bin/git; do
  echo "=== $G"
  [ -x $G ] || { echo absent; continue; }
  env -i PATH=/usr/bin:/bin $G --version
  echo "--- every folder from / to the git (ls -lde; a + after the mode marks an ACL)"
  chain $G
  EP=$(env -i PATH=/usr/bin:/bin $G --exec-path); echo "--- exec path: $EP"
  chain "$EP/git-remote-http"; show "$EP/git-remote-https"
  echo "entries under the exec path that are user-owned, group-writable or world-writable: $(find "$EP" \( -user "$(id -u)" -o -perm -0020 -o -perm -0002 \) 2>/dev/null | wc -l | tr -d ' ')"
  echo "--- signing"
  for b in $G "$EP/git-remote-http"; do echo "$b:"; codesign -dv "$b" 2>&1 | grep -E '^(Identifier|CodeDirectory|TeamIdentifier|Signature=)'; done
  echo "--- libraries git-remote-http loads"
  otool -L "$EP/git-remote-http" | tail -n +2 | awk '{print $1}' | tr '\n' ' '; echo
done
echo "--- /usr/lib/libcurl.4.dylib on disk: $([ -e /usr/lib/libcurl.4.dylib ] && echo yes || echo 'no (in the system library cache)')"
echo "--- the /usr/bin/git shim"
show /usr/bin/git; codesign -dv /usr/bin/git 2>&1 | grep -E '^Identifier'
echo "shim, DEVELOPER_DIR=/Library/Developer/CommandLineTools: $(env -i PATH=/usr/bin:/bin DEVELOPER_DIR=/Library/Developer/CommandLineTools /usr/bin/git --exec-path)"
S=$(mktemp -d "$TMPDIR/e6-eng456-e6.XXXXXX"); mkdir -p $S/Dev/usr/bin
print -r -- '#!/bin/sh
echo "fake git ran"' > $S/Dev/usr/bin/git; chmod +x $S/Dev/usr/bin/git
echo "shim, DEVELOPER_DIR=<scratch>/Dev (user-made, holds only usr/bin/git): $(env -i PATH=/usr/bin:/bin DEVELOPER_DIR=$S/Dev /usr/bin/git --version 2>&1 | sed "s|$S|<scratch>|g" | head -1)"
rm -rf $S
echo "=== Homebrew's git, for comparison"
H=/opt/homebrew/bin/git; R=$(readlink -f $H)
for p in /opt/homebrew /opt/homebrew/bin /opt/homebrew/opt; do show $p; done
echo "the git it resolves to: $(ls -led $R | awk '{print $1, $3, $4}' | sed "s/ $U / <user> /g")"
HEP=$(env -i PATH=/usr/bin:/bin $H --exec-path)
echo "its exec path: $(ls -led "$HEP" | awk '{print $1, $3, $4}' | sed "s/ $U / <user> /g")"
codesign -dv "$HEP/git-remote-http" 2>&1 | grep -E '^(CodeDirectory|Signature=)'
echo "libraries git-remote-http loads from /opt/homebrew/opt:"; otool -L "$HEP/git-remote-http" | tail -n +2 | awk '{print $1}' | grep '^/opt/homebrew/opt'
date -u +"end %FT%TZ"
