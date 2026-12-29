set minimum-version := '1.60.0'

# Cargo must not download a toolchain on its own: `just setup` asks first.
export RUSTUP_AUTO_INSTALL := "0"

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
check: fmt-check lint types test

# Check formatting without writing
fmt-check:
    cargo fmt --all --check
    pnpm exec prettier --check .

# Lint Rust and TypeScript
lint: lint-rust lint-ts

# Run clippy, with every warning denied
lint-rust:
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --frozen

# Run ESLint, with no warnings allowed
lint-ts:
    pnpm exec eslint --max-warnings 0 packages '*.config.{js,ts}'

# Type-check every package with the shared options; fails when there is none
types:
    @! grep -L '"extends": "../../tsconfig.base.json"' packages/*/tsconfig.json | sed 's/$/: must extend tsconfig.base.json/' | grep .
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
