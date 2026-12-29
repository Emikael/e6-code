# Tasks

One local commit per task. "Break" means: change it in a throwaway copy, see the failure, discard the copy.

## 1. Start

- [x] 1.1 **Human approval, global install:** the maintainer runs `brew install just`. Nothing else is installed by hand. Done when `just --version` prints 1.60.0 or later.
- [x] 1.2 (`release`) Commit the OpenSpec skills and links as generated, add `THIRD-PARTY-NOTICES.md` with the MIT notice and the source, and ignore `.serena/`. Done when `git ls-files -s .claude/skills` lists 7 links (mode 120000), `openspec update` with CLI 2.4.2 leaves `git status` clean, and `git check-ignore .serena` prints the path.
- [x] 1.3 (`security`) Read the 7 skills as instructions agents will follow. Done when the report lists every command they run and finds no download, push or credential access, or names the file and line.
- [x] 1.4 (`release`, the human confirms the edit) In `.claude/settings.json`, replace `Bash(just *)` with one rule, without a wildcard, for each recipe of design section 4, and set `RUSTUP_AUTO_INSTALL=0` in `env`. This comes before the Rust pin, so no agent triggers the download. Done when, in a new session, `just --command true` asks and `just check` does not (it fails, because there is no `justfile` yet).

## 2. Setup

- [x] 2.1 (`release`) Add the pins of design section 5, the npm development dependencies and the lockfile. Done when `pnpm install --frozen-lockfile` passes twice, `pnpm exec node --version` prints v26.15.1, and `node --version` outside the repository is the same as before.
- [x] 2.2 (`qa`) Write `scripts/setup.test.sh` with fake tools: all present, missing without a terminal, answer piped in, answer no, empty answer, answer yes, outdated tool, failed installation, failed download, no Homebrew. Done when it runs and fails because `setup.sh` does not exist.
- [x] 2.3 (`release`) Write `scripts/setup.sh` and the `justfile` with `setup`, `minimum-version` and `RUSTUP_AUTO_INSTALL=0`. Done when every case of 2.2 passes under `/bin/bash`, and the real `just setup < /dev/null`, with `cargo-nextest` and Rust 1.101.0 still missing, prints both commands, exits with non-zero, and `rustup toolchain list` and `brew list` are the same before and after.
- [x] 2.4 **Human approval, global install:** the maintainer runs `just setup` in a terminal and answers yes (`cargo-nextest`, and about 470 MB for Rust 1.101.0). Done when a second `just setup` asks nothing and exits with zero.

## 3. Rust

- [x] 3.1 (`rust-core`) Add the Cargo workspace, the lints and `crates/e6-protocol` with unit tests and one doctest, plus the recipes `lint-rust` and `test-rust`, and add `cargo fetch --locked` to `setup.sh`. Done when both recipes pass on Rust 1.101.0 with `Cargo.lock` committed, `just setup` still exits with zero, and `cargo publish --dry-run -p e6-protocol` is refused.
- [x] 3.2 (`rust-core`) Prove the lints. Done when each break fails `just lint-rust`: `unwrap()`, `expect()`, `unsafe`, `#[allow]`, `#[expect]` without a reason, `#[expect]` that hides nothing, and a second crate without `[lints] workspace = true`.

## 4. TypeScript

- [x] 4.1 (`frontend`) Add the TypeScript, ESLint, Prettier and Vitest configuration and `packages/client` with tests, plus the recipes `lint-ts`, `types` and `test-ts`. Done when the three pass and the manifest has `"private": true` and `FSL-1.1-ALv2`.
- [x] 4.2 (`frontend`) Prove the rules. Done when each break fails its recipe: `any`, a non-null assertion, `@ts-ignore`, `@ts-expect-error` without a description, `eslint-disable`, a type error, and a second package without `tsconfig.json`.

## 5. Check and docs

- [x] 5.1 (`release`) Add `fmt`, `fmt-check`, `lint`, `test`, `test-setup` and `check`, in the order of design section 4. Done when `just check` exits with zero, `just --list` shows a description for each public recipe, and `git status` is the same before and after.
- [x] 5.2 (`docs-i18n`) `AGENTS.md`: command table with the story that brings each missing recipe, exceptions with a written reason, `.agents/skills/` and `THIRD-PARTY-NOTICES.md` in the map. Done when every recipe the table marks as available appears in `just --list`, and the reverse.
- [x] 5.3 (`docs-i18n`) `README.md`: how to build, from `brew install just` to `just check`, and `rustup set auto-install disable`. Done when task 6.1 follows only these steps.
- [x] 5.4 (`docs-i18n`) `docs/03-architecture.md`: the stack points to the files that hold the pins, and the tree gains the new folders. `docs/backlog.md`: the coverage gate in the M1-2 line (P0-4 is closed by #14, not here). Done when `git diff` shows only those lines and no version number is repeated in `docs/`.

## 6. Validation (`AGENTS.md`, "Validation of every story")

Step 1 (shape) is this design. Step 7 (performance) does not apply; 6.1 only records the time.

- [x] 6.1 (`qa`, steps 3 and 4) Follow the README in a new `git clone`. Done when `just setup` and `just check` exit with zero, `git status` is clean, and the PR has the output and the median of 5 warm `just check` runs against the 15 s goal.
- [x] 6.2 (`qa`, step 6) In that clone, break one thing at a time and run `just check`: Rust format, TypeScript format, failing Rust test, failing doctest, failing Vitest test, no tests in one language, npm manifest changed without its lockfile, Cargo manifest changed without its lockfile, `node_modules` removed, toolchain pin changed to a version that is not installed, `just` and `cargo-nextest` minimums raised above the installed versions. Done when each exits with non-zero, names the cause, installs nothing and leaves both lockfiles unchanged.
- [x] 6.3 (`qa`, step 6) Try an npm version published less than 3 days ago, and a local test package with an install script. Done when both installations fail and the script did not run.
- [x] 6.4 (`release`, step 5) Remove duplication, unused settings and comments that repeat the code. Done when `just check` still passes and every configuration line has a use the design or a test names.
- [x] 6.5 (`security`, step 6) Review `setup.sh`, the pnpm settings, the agent permissions and the new dependencies. Done when there is no open finding, or each one is fixed and proved again.
- [x] 6.6 (`reviewer`, step 8) Score the diff. Done with 11 of 14 or more and no zero.
- [ ] 6.7 `openspec validate workspace-foundation --strict` passes, and every scenario of the spec points to the task or test that proved it in the PR description.

## Workflow follow-up

- Step 9: ask the maintainer before pushing and opening the PR. CI does not exist until M0-2, so 6.1 stands in for it.
- Archive the change and mark M0-1 as done with the PR number in `docs/backlog.md`.
