set minimum-version := '1.60.0'

# `just setup` downloads and asks before a global install; `just deps` also needs the network.
export RUSTUP_AUTO_INSTALL := "0"
export pnpm_config_offline := "true"
export pnpm_config_frozen_lockfile := "true"

# The environment wins over `rustup override` and a `rust-toolchain` file, so the pin always applies.
export RUSTUP_TOOLCHAIN := `sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml`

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

# Run every gate, stopping at the first failure; changes nothing
check: fmt-check lint types test deps

# Check formatting without writing
fmt-check:
    cargo fmt --all --check
    pnpm exec prettier --check .

# Lint Rust and TypeScript
lint: lint-rust lint-ts

# Run clippy, with every warning denied
lint-rust:
    @for f in crates/*/Cargo.toml; do grep -A1 '^\[lints\]$' "$f" | grep -qx 'workspace = true' || echo "$f: must have [lints] with workspace = true"; done | { ! grep .; }
    @! grep -rn --include='*.rs' '#!\[allow' crates | sed 's/$/  <- use #![expect(…, reason = "…")]/' | grep .
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --frozen

# Run ESLint, with no warnings allowed
lint-ts:
    pnpm exec eslint --config eslint.config.js --max-warnings 0 packages '*.config.{js,ts}'

# Type-check every package with the shared options; fails when there is none
types:
    @! grep -L '^ *"extends": "../../tsconfig.base.json"' packages/*/tsconfig.json | sed 's/$/: must extend tsconfig.base.json/' | grep .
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

# Check our manifests, licenses and known vulnerabilities; needs the network
deps:
    cargo metadata --frozen --format-version 1 | jq -e '[.packages[] | select(.source == null) | select(.license != "FSL-1.1-ALv2" or .publish != []) | .name] | if . == [] then true else error("must be FSL-1.1-ALv2 with publish = false: \(join(", "))") end'
    pnpm --recursive --include-workspace-root exec jq -e '.license == "FSL-1.1-ALv2" and .private == true' package.json
    pnpm licenses list --recursive --json | jq -e --argjson allow "$(sed -n 's/^allow = //p' deny.toml)" 'del(.[$allow[]]) | if . == {} then true else error("license not allowed: \(map_values(map(.name)))") end'
    cargo deny --locked check advisories licenses sources
    pnpm audit
