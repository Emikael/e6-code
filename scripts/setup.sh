#!/bin/bash
# Prepares a clone for `just check` (RNF-SEG-04, RNF-MAN-01).
# Global tools are installed only from here, and only after a yes typed in a terminal.
set -uo pipefail
export RUSTUP_AUTO_INSTALL=0
# Inherited, these would change the folder or stop the download below.
unset CDPATH pnpm_config_offline

die() {
  echo "setup: $*" >&2
  exit 1
}

cd "$(dirname "$0")/.." || die "cannot enter the repository root"

read_pin() { # file, sed substitution that prints the version
  local pin
  pin=$(sed -n "$2" "$1")
  [[ $pin =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "cannot read a X.Y.Z version pin from $1"
  echo "$pin"
}

rust_pin=$(read_pin rust-toolchain.toml 's/^channel *= *"\([^"]*\)".*/\1/p') || exit 1
export RUSTUP_TOOLCHAIN=$rust_pin # Wins over `rustup override` and a `rust-toolchain` file.
nextest_min=$(read_pin .config/nextest.toml 's/^nextest-version *=.*required *= *"\([^"]*\)".*/\1/p') || exit 1
pnpm_pin=$(read_pin package.json 's/.*"packageManager": *"pnpm@\([0-9.]*\)[+"].*/\1/p') || exit 1
pnpm_min=10.0.0 # Older ones run install scripts and do not switch to the pinned version.
deny_min=0.22.3 # Written here because cargo-deny has no setting that requires a version.
xcode_min=26.0.0 # The app's icon needs the actool of this Xcode.

older() { # version, minimum
  local i
  local -a have want
  IFS=. read -r -a have <<<"$1"
  IFS=. read -r -a want <<<"$2"
  for i in 0 1 2; do
    ((have[i] < want[i])) && return 0
    ((have[i] > want[i])) && return 1
  done
  return 1
}

report() { # tool, version found, version required, command
  printf '%s\n  found:    %s\n  required: %s\n  command:  %s\n\n' "$@"
}

need() { # tool, found, required, command that setup may run
  report "$@"
  commands+=("$4")
}

need_from_brew() { # tool, found, required, brew verb, official page
  need "$1" "$2" "$3" "brew $4 $1"
  command -v brew >/dev/null || manual+=("$1: Homebrew is not installed, see $5")
}

check_rust() {
  local toolchains components component without=
  if ! command -v rustup >/dev/null; then
    report rustup missing "any, to install Rust $rust_pin" "none, see https://rustup.rs"
    manual+=("rustup: install it from https://rustup.rs")
    return
  fi
  toolchains=$(rustup toolchain list) || die "'rustup toolchain list' failed"
  if awk -v v="$rust_pin" '$1 == v || index($1, v "-") == 1 { found = 1 } END { exit !found }' <<<"$toolchains"; then
    components=$(rustup component list --installed --toolchain "$rust_pin") ||
      die "cannot list the components of Rust $rust_pin"
    for component in rustfmt clippy; do
      grep -q "^$component" <<<"$components" || without="$without $component"
    done
    [ -n "$without" ] || return 0
    without="installed without$without"
  fi
  need "Rust toolchain" "${without:-missing}" "$rust_pin with rustfmt and clippy" \
    "rustup toolchain install $rust_pin --profile minimal --component rustfmt,clippy --no-self-update"
}

check_cargo_tool() { # name, minimum, official page
  local found required="$2 or later"
  if ! command -v "$1" >/dev/null; then
    need_from_brew "$1" missing "$required" install "$3"
    return
  fi
  found=$("$1" --version | sed -n '1s/^[a-z-]* \([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p')
  if [ -z "$found" ] || older "$found" "$2"; then
    need_from_brew "$1" "${found:-unreadable version}" "$required" upgrade "$3"
  fi
}

check_pnpm() {
  local found required="$pnpm_min or later, which switches to $pnpm_pin" page=https://pnpm.io
  if ! command -v pnpm >/dev/null; then
    need_from_brew pnpm missing "$required" install "$page"
    return
  fi
  # Outside the repository, so that pnpm does not switch to (and download) the pinned version.
  found=$(cd / && pnpm --version | sed -n '1s/^\([0-9]*\.[0-9]*\.[0-9]*\).*/\1/p')
  if [ -z "$found" ] || older "$found" "$pnpm_min"; then
    need_from_brew pnpm "${found:-unreadable version}" "$required" upgrade "$page"
  fi
}

# Setup never installs or selects Xcode. actool does not answer when Xcode is missing,
# not selected or has a license still to accept, so asking it covers all of them.
check_xcode() {
  local out found page=https://apps.apple.com/app/xcode/id497799835
  local select="sudo xcode-select --switch /Applications/Xcode.app"
  if out=$(xcrun actool --version 2>&1); then
    found=$(tr -d '[:space:]' <<<"$out" |
      sed -n 's/.*<key>short-bundle-version<\/key><string>\([0-9][0-9.]*\)<\/string>.*/\1/p')
    # actool says X.Y, and older compares X.Y.Z.
    [ -n "$found" ] && ! older "$found.0" "$xcode_min" && return
    found=${found:-unreadable version}
  else
    found=${out%%$'\n'*}
  fi
  report Xcode "$found" "$xcode_min or later" "none, see $page"
  manual+=("Xcode: install or update it from $page, then select it with: $select")
}

check_tools() {
  commands=() # what setup can run after a yes
  manual=()   # what only the person can install
  check_rust
  check_cargo_tool cargo-nextest "$nextest_min" https://nexte.st
  check_cargo_tool cargo-deny "$deny_min" https://embarkstudios.github.io/cargo-deny/
  check_pnpm
  check_xcode
}

check_tools
if [ ${#manual[@]} -gt 0 ]; then
  printf '%s\n' "${manual[@]}" >&2
  die "nothing was installed. Install the above, then run 'just setup' again."
fi
if [ ${#commands[@]} -gt 0 ]; then
  [ -t 0 ] || die "no terminal, nothing was installed. Run 'just setup' in a terminal."
  printf 'Run these commands? [y/N] '
  read -r answer || answer=
  case "$answer" in
    [Yy] | [Yy][Ee][Ss]) ;;
    *) die "nothing was installed." ;;
  esac
  for command_line in "${commands[@]}"; do
    read -r -a argv <<<"$command_line"
    "${argv[@]}" || die "failed: $command_line"
  done
  check_tools
  [ ${#commands[@]} -eq 0 ] || die "still missing or outdated after the install, see above."
fi

echo "Downloading the locked dependencies, into this project and the package caches only."
pnpm install --frozen-lockfile || die "step failed: pnpm install --frozen-lockfile"
cargo fetch --locked || die "step failed: cargo fetch --locked"
echo "setup: done."
