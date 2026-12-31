#!/bin/bash
# Tests scripts/setup.sh (RNF-SEG-04, RNF-MAN-01) against fake tools. Installs nothing.
#
#   bash scripts/setup.test.sh
#   SETUP_SH=/path/to/setup.sh bash scripts/setup.test.sh
set -u

unset CDPATH
SETUP_SH=${SETUP_SH:-$(cd "$(dirname "$0")" && pwd -P)/setup.sh}
if [ ! -f "$SETUP_SH" ]; then
  echo "setup.test: $SETUP_SH does not exist" >&2
  exit 1
fi
for tool in brew rustup cargo cargo-nextest cargo-deny pnpm; do
  if [ -e "/usr/bin/$tool" ] || [ -e "/bin/$tool" ]; then
    echo "setup.test: a real $tool is in /usr/bin or /bin, so the fakes cannot isolate it" >&2
    exit 1
  fi
done

tmp=$(mktemp -d "${TMPDIR:-/tmp}/setup-test.XXXXXX") || exit 1
tmp=$(cd "$tmp" && pwd -P)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 130' INT TERM

LIMIT=10
PROMPT='Run these commands? [y/N]'
PNPM_INSTALL='pnpm install --frozen-lockfile'
CARGO_FETCH='cargo fetch --locked'
PASSED=0
FAILED=0

# One program plays every tool, chosen by the name it is linked as. Links, because
# macOS checks each new executable file on its first run, which is slow.
cat >"$tmp/fake" <<'FAKE'
#!/bin/bash
tool=${0##*/}
c=$(cd "${0%/*}/.." && pwd -P)
s=$c/state
printf '%s|%s|%s|%s\n' "$tool" "$*" "$(pwd -P)" \
  "${RUSTUP_AUTO_INSTALL-unset} ${RUSTUP_TOOLCHAIN-unset} ${pnpm_config_offline-unset}" >>"$c/calls"
host=aarch64-apple-darwin

fail_if() {
  [ ! -e "$s/$1" ] && return
  echo "FAKE-FAILURE simulated" >&2
  exit 1
}

case "$tool $*" in
  "brew install cargo-nextest" | "brew upgrade cargo-nextest")
    fail_if brew_fail
    [ -e "$s/brew_stale" ] || echo 0.9.400 >"$s/nextest_version"
    [ -e "$c/bin/cargo-nextest" ] || ln "$0" "$c/bin/cargo-nextest"
    echo "FAKE-BREW-DONE"
    ;;
  "brew install cargo-deny" | "brew upgrade cargo-deny")
    fail_if brew_fail
    echo 0.22.3 >"$s/deny_version"
    [ -e "$c/bin/cargo-deny" ] || ln "$0" "$c/bin/cargo-deny"
    ;;
  "brew install pnpm")
    fail_if brew_fail
    ln "$0" "$c/bin/pnpm"
    ;;
  "brew upgrade pnpm") echo 12.0.0 >"$s/pnpm_version" ;;
  "rustup toolchain list") cat "$s/toolchains" ;;
  "rustup component list --installed --toolchain "*) cat "$s/components-$5" ;;
  "rustup toolchain install "[0-9]*" --profile minimal --component rustfmt,clippy --no-self-update")
    v=$3
    echo "$v-$host" >>"$s/toolchains"
    printf '%s\n' "clippy-$host" "rustfmt-$host" >"$s/components-$v"
    ;;
  "cargo-nextest --version")
    v=$(cat "$s/nextest_version")
    printf 'cargo-nextest %s (0000000 2026-11-30)\nrelease: %s\nhost: %s\n' "$v" "$v" "$host"
    ;;
  "cargo-deny --version") echo "cargo-deny $(cat "$s/deny_version")" ;;
  "pnpm --version") cat "$s/pnpm_version" ;;
  "xcrun actool --version")
    if [ -e "$s/actool_error" ]; then
      cat "$s/actool_error" >&2
      exit 72
    fi
    # The shape of the real answer: an XML plist, the key and its value on two lines.
    printf '<plist version="1.0">\n<dict>\n\t<key>bundle-version</key>\n\t<string>25509</string>\n'
    printf '\t<key>short-bundle-version</key>\n\t<string>%s</string>\n</dict>\n</plist>\n' "$(cat "$s/actool_version")"
    ;;
  "pnpm install --frozen-lockfile") fail_if pnpm_fail ;;
  "cargo fetch --locked") fail_if cargo_fail ;;
  *)
    echo "fake $tool: unexpected arguments: $*" >&2
    exit 1
    ;;
esac
FAKE
chmod +x "$tmp/fake"

write_pins() { # rust channel, nextest minimum, pnpm version
  printf '[toolchain]\nchannel = "%s"\nprofile = "minimal"\ncomponents = ["rustfmt", "clippy"]\n' "$1" >"$repo/rust-toolchain.toml"
  printf 'nextest-version = { required = "%s" }\n' "$2" >"$repo/.config/nextest.toml"
  printf '{\n  "private": true,\n  "packageManager": "pnpm@%s"\n}\n' "$3" >"$repo/package.json"
}

# Every tool present and up to date. The pins differ from the repository's real
# ones, so a script with a pin written into it fails.
new_case() {
  dir=$tmp/case$((PASSED + FAILED))
  repo="$dir/fixture repo"
  ERR=
  RC=
  CWD=$repo
  SCRIPT=scripts/setup.sh
  mkdir -p "$dir/bin" "$dir/state" "$dir/home" "$dir/elsewhere/scripts" "$repo/scripts" "$repo/.config"
  for tool in brew rustup cargo cargo-nextest cargo-deny pnpm xcrun curl wget sudo; do
    ln "$tmp/fake" "$dir/bin/$tool"
  done
  cp "$SETUP_SH" "$repo/scripts/setup.sh"
  write_pins 1.73.2 0.9.207 9.8.7
  printf '1.73.2-aarch64-apple-darwin (active)\n' >"$dir/state/toolchains"
  printf '%s-aarch64-apple-darwin\n' clippy rustfmt >"$dir/state/components-1.73.2"
  nextest_at 0.9.207
  deny_at 0.22.3
  echo 10.0.0 >"$dir/state/pnpm_version"
  xcode_at 27.3
}

rust_install() { echo "rustup toolchain install $1 --profile minimal --component rustfmt,clippy --no-self-update"; }
nextest_at() { echo "$1" >"$dir/state/nextest_version"; }
deny_at() { echo "$1" >"$dir/state/deny_version"; }
xcode_at() { echo "$1" >"$dir/state/actool_version"; }
drop_toolchain() { # a look-alike version stays, so a loose name match is caught
  echo '11.73.2-aarch64-apple-darwin (default)' >"$dir/state/toolchains"
  rm "$dir/state/components-1.73.2"
}
without() { rm -f "$dir/bin/$1"; }
flag() { : >"$dir/state/$1"; }
unflag() { rm -f "$dir/state/$1"; }
fail() { ERR="$ERR
       $1"; }

snapshot() { (cd "$repo" && find . -type f -exec cksum {} + | sort); }

begin_run() {
  : >"$dir/calls"
  rm -f "$dir/rc" "$dir/ended" "$dir/out"
  before=$(snapshot)
}

# Rules that hold for every run, whatever the case.
end_run() {
  local tool args cwd env pin
  pin=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$repo/rust-toolchain.toml")
  [ "$before" = "$(snapshot)" ] || fail "setup changed files in the repository"
  while IFS='|' read -r tool args cwd env; do
    [ "$env" = "0 $pin unset" ] || fail "RUSTUP_AUTO_INSTALL, RUSTUP_TOOLCHAIN, pnpm_config_offline were '$env' for: $tool $args"
    case "$tool $args" in
      "pnpm --version")
        case "$cwd/" in "$repo/"*) fail "pnpm --version ran inside the repository" ;; esac
        ;;
      "rustup toolchain install "* | "$PNPM_INSTALL" | "$CARGO_FETCH")
        [ "$cwd" = "$repo" ] || fail "'$tool $args' ran in $cwd, not in the repository root"
        ;;
    esac
  done <"$dir/calls"
}

# env -i keeps the real HOME and PATH away from the script. The last three variables
# would send it to another folder, toolchain or an offline install if it kept them.
limited() {
  env -i HOME="$dir/home" PATH="$dir/bin:/usr/bin:/bin" TERM=dumb TMPDIR="$tmp" \
    CDPATH="$dir/elsewhere" RUSTUP_TOOLCHAIN=nightly pnpm_config_offline=true \
    /usr/bin/perl -e 'alarm shift; exec @ARGV or exit 127' "$LIMIT" "$@"
}

run() { # standard input is not a terminal
  begin_run
  (cd "$CWD" && limited /bin/bash "$SCRIPT") </dev/null >"$dir/out" 2>&1
  RC=$?
  [ "$RC" != 142 ] || fail "timed out after ${LIMIT}s"
  end_run
}

# Types the answer once the question shows up, then holds the terminal open.
type_answer() {
  local n=0 answer=$1
  while [ ! -e "$dir/ended" ] && [ "$n" -lt $((LIMIT * 20)) ]; do
    if [ -n "$answer" ] && grep -qF "$PROMPT" "$dir/out" 2>/dev/null; then
      printf '%b' "$answer"
      answer=
    fi
    sleep 0.05
    n=$((n + 1))
  done
}

# With a second argument, the script reads a pipe while its output stays on the terminal.
run_tty() { # answer (printf escapes), command line
  begin_run
  type_answer "$1" | {
    cd "$CWD" && limited /usr/bin/script -q /dev/null /bin/bash -c \
      "${2:-/bin/bash '$SCRIPT'}; echo \$? >\"\$0\"" "$dir/rc" >"$dir/out" 2>&1
    : >"$dir/ended"
  }
  RC=$(cat "$dir/rc" 2>/dev/null) || { RC=timeout && fail "timed out, or the terminal closed early"; }
  end_run
}

expect_ok() { [ "$RC" = 0 ] || fail "exit code $RC, wanted 0"; }
expect_refused() { [ "$RC" != 0 ] && [ "$RC" != timeout ] || fail "exit code $RC, wanted non-zero"; }

# Every recorded call that is not a read-only query, in order.
expect_changes() {
  local want got
  want=$(printf '%s\n' "$@")
  got=$(awk -F'|' '{ print $1 " " $2 }' "$dir/calls" |
    grep -vE '^(rustup toolchain list|rustup component list --installed --toolchain [^ ]+|cargo-nextest --version|cargo-deny --version|pnpm --version|xcrun actool --version)$')
  [ "$got" = "$want" ] || fail "changes: wanted [$(echo $want)], got [$(echo $got)]"
}

expect_prepared() { expect_changes "$@" "$PNPM_INSTALL" "$CARGO_FETCH"; }

expect_nothing_installed() { # times asked
  expect_refused
  expect_prompts "$1"
  expect_changes
}

expect_out() {
  local text
  for text in "$@"; do
    grep -qF -- "$text" "$dir/out" || fail "output lacks: $text"
  done
}

expect_after_failure() { # text that must show up after a fake printed its marker
  awk 'seen { print } /FAKE-/ { seen = 1 }' "$dir/out" | grep -qF -- "$1" ||
    fail "output lacks '$1' after the failed step"
}

expect_prompts() {
  local n
  n=$(grep -oF -- "$PROMPT" "$dir/out" | wc -l | tr -d ' ')
  [ "$n" = "$1" ] || fail "asked $n times, wanted $1"
}

result() {
  if [ -z "$ERR" ]; then
    PASSED=$((PASSED + 1))
    echo "ok   $1"
  else
    FAILED=$((FAILED + 1))
    echo "FAIL $1$ERR"
    tail -n 8 "$dir/out" | tr -d '\r' | sed 's/^/       | /'
  fi
}

new_case
nextest_at 0.10.1
deny_at 0.100.0
run
expect_ok
expect_prompts 0
expect_prepared
result "all tools present and newer than the minimum, no terminal"

new_case
without cargo-nextest
run
expect_nothing_installed 0
expect_out cargo-nextest missing 0.9.207 "brew install cargo-nextest"
result "missing tool without a terminal: printed, not installed"

new_case
without cargo-nextest
run_tty 'y\n' "echo y | /bin/bash '$SCRIPT'"
expect_nothing_installed 0
result "answer piped in installs nothing"

for answer in '\n' 'n\n' 'yes please\n'; do
  new_case
  without cargo-nextest
  run_tty "$answer"
  expect_nothing_installed 1
  result "answer '${answer%\\n}' installs nothing"
done

new_case
without cargo-nextest
run_tty 'y\n'
expect_ok
expect_prompts 1
expect_prepared "brew install cargo-nextest"
run_tty 'y\n'
expect_ok
expect_prompts 0
expect_prepared
result "yes installs and continues, a second run asks nothing"

new_case
drop_toolchain
without cargo-nextest
without cargo-deny
without pnpm
run_tty 'yes\n'
expect_ok
expect_prompts 1
expect_out 0.9.207 0.22.3 9.8.7 "$(rust_install 1.73.2)" "brew install cargo-nextest" "brew install cargo-deny" "brew install pnpm"
expect_prepared "$(rust_install 1.73.2)" "brew install cargo-nextest" "brew install cargo-deny" "brew install pnpm"
result "several tools missing: all listed, one question"

new_case
write_pins 1.73.2 0.9.154 9.8.7
nextest_at 0.9.99
run_tty 'y\n'
expect_ok
expect_out 0.9.99 0.9.154
expect_prepared "brew upgrade cargo-nextest"
result "0.9.99 is older than 0.9.154 and is upgraded"

new_case
without cargo-deny
run
expect_nothing_installed 0
expect_out cargo-deny missing "0.22.3 or later" "brew install cargo-deny"
run_tty 'y\n'
expect_ok
expect_prompts 1
expect_prepared "brew install cargo-deny"
result "missing cargo-deny: installed only after a yes"

new_case
deny_at 0.22.2
run_tty 'y\n'
expect_ok
expect_out 0.22.2 "0.22.3 or later"
expect_prepared "brew upgrade cargo-deny"
result "cargo-deny older than the minimum is upgraded"

new_case
without brew
without cargo-deny
run_tty 'y\n'
expect_nothing_installed 0
expect_out https://embarkstudios.github.io/cargo-deny/
result "no Homebrew: cargo-deny page, nothing installed"

new_case
echo 9.15.9 >"$dir/state/pnpm_version"
run_tty 'y\n'
expect_ok
expect_out 9.15.9 "10.0.0 or later"
expect_prepared "brew upgrade pnpm"
result "pnpm 9 does not switch to the pinned version and is upgraded"

new_case
echo rustfmt-aarch64-apple-darwin >"$dir/state/components-1.73.2"
run_tty 'y\n'
expect_ok
expect_out clippy
expect_prepared "$(rust_install 1.73.2)"
result "missing component is installed"

new_case
without cargo-nextest
without pnpm
flag brew_fail
run_tty 'y\n'
expect_refused
expect_changes "brew install cargo-nextest"
expect_after_failure cargo-nextest
result "install command fails: stops and names the tool"

new_case
nextest_at 0.9.100
flag brew_stale
run_tty 'y\n'
expect_refused
expect_changes "brew upgrade cargo-nextest"
expect_after_failure cargo-nextest
result "install leaves an old version: stops and names the tool"

new_case
flag pnpm_fail
run
expect_refused
expect_changes "$PNPM_INSTALL"
expect_after_failure "pnpm install"
unflag pnpm_fail
run
expect_ok
expect_prepared
result "pnpm install fails, a later run completes"

new_case
flag cargo_fail
run
expect_refused
expect_prepared
expect_after_failure "cargo fetch"
result "cargo fetch fails and is named"

new_case
without brew
without cargo-nextest
without pnpm
run_tty 'y\n'
expect_nothing_installed 0
expect_out https://nexte.st https://pnpm.io
result "no Homebrew: official pages, nothing installed"

new_case
without rustup
without cargo
run_tty 'y\n'
expect_nothing_installed 0
expect_out https://rustup.rs
result "no rustup: official page, nothing installed"

new_case
write_pins 1.66.4 0.9.311 7.6.5
without pnpm
CWD=$dir/elsewhere
SCRIPT=$repo/scripts/setup.sh
run_tty 'YES\n'
expect_ok
expect_out 1.66.4 0.9.311 7.6.5
expect_prepared "$(rust_install 1.66.4)" "brew upgrade cargo-nextest" "brew install pnpm"
result "pins are read from the files, run from another directory"

new_case
write_pins stable 0.9.207 9.8.7
run_tty 'y\n'
expect_nothing_installed 0
expect_out rust-toolchain.toml
result "unreadable pin stops and names the file"

XCODE_PAGE=https://apps.apple.com/app/xcode/id497799835
XCODE_SELECT='sudo xcode-select --switch /Applications/Xcode.app'

new_case
xcode_at 26.0
run
expect_ok
expect_prompts 0
expect_prepared
result "Xcode 26.0, the minimum, is accepted"

# Xcode missing answers the same way: xcrun cannot give actool.
new_case
echo 'xcrun: error: unable to find utility "actool", not a developer tool or in PATH' >"$dir/state/actool_error"
run_tty 'y\n'
expect_nothing_installed 0
expect_out Xcode 'unable to find utility "actool"' "26.0.0 or later" "$XCODE_PAGE" "$XCODE_SELECT"
result "only the command line tools selected: said, nothing changed"

new_case
xcode_at 16.4
run
expect_nothing_installed 0
expect_out Xcode 16.4 "26.0.0 or later" "$XCODE_PAGE" "$XCODE_SELECT"
result "Xcode older than the minimum: said, nothing changed"

new_case
xcode_at ''
run
expect_nothing_installed 0
expect_out Xcode "unreadable version" "$XCODE_PAGE"
result "Xcode with a version that cannot be read is refused"

new_case
xcode_at 16.4
without cargo-nextest
drop_toolchain
run_tty 'y\n'
expect_nothing_installed 0
expect_out "$XCODE_PAGE" "brew install cargo-nextest" "$(rust_install 1.73.2)"
result "old Xcode and missing tools: all listed, nothing installed"

echo
echo "setup.test: $PASSED passed, $FAILED failed"
[ "$FAILED" -eq 0 ]
