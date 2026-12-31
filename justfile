set minimum-version := '1.60.0'
set ignore-comments

# `just setup` downloads and asks before a global install; `just deps` also needs the network.
export RUSTUP_AUTO_INSTALL := "0"
export pnpm_config_offline := "true"
export pnpm_config_frozen_lockfile := "true"

# The environment wins over `rustup override` and a `rust-toolchain` file, so the pin always applies.
export RUSTUP_TOOLCHAIN := `sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml`

# The minimum macOS. The Tauri CLI sets it for its own builds; when the others differ, each run recompiles.
export MACOSX_DEPLOYMENT_TARGET := `jq -r .bundle.macOS.minimumSystemVersion apps/desktop/src-tauri/tauri.conf.json`

# The recipes below and the tests look for what was built in this folder.
export CARGO_TARGET_DIR := justfile_directory() / 'target'

port := `jq -r '.build.devUrl | split(":") | last' apps/desktop/src-tauri/tauri.conf.json`

[private]
default:
    @just --list

# Install what a clone needs; asks before any global install
setup:
    scripts/setup.sh

# Format Rust and everything Prettier covers
fmt:
    cargo fmt --all
    pnpm exec prettier --write .

# Open the app and reload it on every change
dev:
    @# Vite misses a program that holds the port only on the other of IPv4 and IPv6.
    @! nc -z localhost {{ port }} 2>/dev/null || { echo 'Port {{ port }} is already in use'; exit 1; }
    pnpm --filter @e6-code/desktop exec tauri dev -- --frozen

app := 'target/debug/bundle/macos/E6 Code.app'

# Build "E6 Code.app" for this machine, in target/debug/bundle/macos
build:
    @# With another build target or name, Tauri writes elsewhere and the lines below would check the old app.
    @rm -rf '{{ app }}'
    pnpm --filter @e6-code/desktop exec tauri build --debug --bundles app -- --frozen || { rm -rf '{{ app }}'; exit 1; }
    @[ -d '{{ app }}' ] || { echo 'Tauri did not write E6 Code.app where this recipe looks: check productName and the build target'; exit 1; }
    # Without a working actool, Tauri only logs an error and leaves the icon out.
    @plutil -extract CFBundleIconName raw -o - '{{ app }}/Contents/Info.plist' >/dev/null || { rm -rf '{{ app }}'; echo 'E6 Code.app has no icon: select Xcode 26 or later'; exit 1; }
    # The test build's server lets other programs drive the app, and the measuring build runs a script given at launch. Only status 1, not found, passes: an unreadable program fails.
    @grep -qaE 'TAURI_WEBDRIVER_PORT|wdio.webdriver|E6_BENCH_SCRIPT' '{{ app }}/Contents/MacOS/e6-desktop'; [ $? -eq 1 ] || { rm -rf '{{ app }}'; echo 'E6 Code.app has code of the test or measuring build: `webdriver` and `bench` must not be default features'; exit 1; }

[private]
build-test-app:
    @# With another build target, Cargo writes elsewhere and the test would open the old program.
    @rm -f target/debug/e6-desktop
    pnpm --filter @e6-code/desktop exec tauri build --debug --no-bundle --features webdriver -- --frozen

# Run every gate, stopping at the first failure; changes no tracked file
check: fmt-check lint types test build test-app deps

# Check formatting without writing
fmt-check:
    cargo fmt --all --check
    pnpm exec prettier --check .

# Lint Rust and TypeScript
lint: lint-rust lint-ts

# Run clippy, with every warning denied
lint-rust:
    @for f in crates/*/Cargo.toml apps/*/src-tauri/Cargo.toml; do grep -A1 '^\[lints\]$' "$f" | grep -qx 'workspace = true' || echo "$f: must have [lints] with workspace = true"; done | { ! grep .; }
    @! grep -rn --include='*.rs' '#!\[allow' crates apps | sed 's/$/  <- use #![expect(…, reason = "…")]/' | grep .
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --frozen

# Run ESLint, with no warnings allowed
lint-ts:
    pnpm exec eslint --config eslint.config.js --max-warnings 0 apps packages '*.config.{js,ts}'

# Type-check every package with the shared options; fails when there is none
types:
    @! grep -L '^ *"extends": "../../tsconfig.base.json"' apps/*/tsconfig.json packages/*/tsconfig.json | sed 's/$/: must extend tsconfig.base.json/' | grep .
    pnpm --recursive --fail-if-no-match exec tsc

# Run the Rust, TypeScript and setup tests
test: test-rust test-ts test-setup

# Run the Rust tests and doctests
test-rust:
    cargo nextest run --workspace --all-features --frozen
    cargo test --doc --workspace --all-features --frozen

# Run the TypeScript tests
test-ts:
    pnpm exec vitest run

# Test scripts/setup.sh against fake tools
test-setup:
    /bin/bash scripts/setup.test.sh

# Test in the real app what a browser cannot show
test-app: build-test-app
    pnpm exec vitest run --config packages/app-test/vitest.config.ts

# Measure the opening and the frames of a release build; needs the screen unlocked
bench:
    @# With another build target, Cargo writes elsewhere and the command would measure the old program.
    @rm -f target/release/e6-desktop
    pnpm --filter @e6-code/desktop exec tauri build --no-bundle --features bench -- --frozen
    pnpm exec node packages/app-test/src/bench.ts

# Use the real app step by step: open, doctor, run, click, type, screenshot, close
[positional-arguments]
app command *args:
    # The other commands act on the app that is open, so a build would change nothing for them.
    @[ "$1" != open ] || '{{ just_executable() }}' build-test-app
    @pnpm exec node packages/app-test/src/cli.ts "$@"

# Check our manifests, licenses and known vulnerabilities; needs the network
deps:
    # Settings that would hide something from the lines below.
    @! git grep --untracked -niE 'registr(y|ies)|^ *\[? *source|^ *exclude|^ *- *.?!' -- '*.npmrc' '*.cargo/config*' pnpm-workspace.yaml Cargo.toml | sed 's/$/  <- hides a dependency or a crate from this check/' | grep .
    @! { sed -E 's/\{ *id = "[^"]+", reason = "[^"]+", expiry = "[^"]+" *\} *,?//g; s/#.*//' deny.toml | tr -d ' \n' | grep -oE 'ignore=\[[^]]+'; grep -niH 'GHSA-' pnpm-workspace.yaml | grep -vE '# .+ [0-9]{4}-[0-9]{2}-[0-9]{2}'; } | sed 's/$/  <- an exception needs its reason and a date/' | grep .
    # Our own manifests, each one in a workspace.
    @files=$(git ls-files -co --exclude-standard '*Cargo.toml' '*package.json') && ! echo "$files" | grep -vE '^((crates/[^/]+/|apps/[^/]+/src-tauri/)?Cargo\.toml|((apps|packages)/[^/]+/)?package\.json)$' | sed 's/$/: must be in a workspace, or nothing checks it/' | grep .
    cargo metadata --all-features --frozen --format-version 1 | jq -e '[.packages[] | select(.source == null) | select(.license != "FSL-1.1-ALv2" or .publish != []) | .name] | . == [] or ("must be FSL-1.1-ALv2 with publish = false: \(tojson)\n" | halt_error(1))'
    jq -n -e '[inputs | select(.license != "FSL-1.1-ALv2" or .private != true) | input_filename] | . == [] or ("must be FSL-1.1-ALv2 with private = true: \(tojson)\n" | halt_error(1))' package.json apps/*/package.json packages/*/package.json
    # npm packages: where each one comes from, then the license it declares and what it carries
    # inside. pnpm only gives the folders: it reads "MIT" out of the text of a commercial license.
    # A choice of licenses passes only as the exact text here: the list in deny.toml holds single ones.
    @! grep -nE 'resolution: \{(.*, )?(tarball|directory|repo): |: link:' pnpm-lock.yaml | grep -vE 'version: link:(\.\./|packages/)[^/.]+$' | sed 's/$/  <- must come from the npm registry/' | grep .
    files=$(pnpm licenses list --recursive --json | jq -er '.[][].paths[] + "/package.json"') && echo "$files" | tr '\n' '\0' | xargs -0 \
      jq -n -e --argjson allow "$(sed -n 's/^allow = //p' deny.toml)" \
      '[inputs | {name, license, bundled: (.bundledDependencies // .bundleDependencies // [])} | select((.license | IN($allow[], "Apache-2.0 OR MIT") | not) or .bundled != [])] | . == [] or ("license not allowed, or carries other packages: \(tojson)\n" | halt_error(1))'
    # Crates: licenses, sources and advisories. Then the advisories of npm.
    cargo deny --locked check advisories licenses sources
    pnpm audit --audit-level low
