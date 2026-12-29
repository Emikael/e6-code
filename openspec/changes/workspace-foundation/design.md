# Design

## Context

See `proposal.md` for the why. What shapes the approach:

- `AGENTS.md` already fixes the interface (`just`), the layout (`crates/`, `packages/`) and most of the code rules.
- Phase 1 runs on Apple silicon Macs only. The reference machine is an M1 with 8 GB.
- Agents run commands here too. Whatever an agent may run without a question is part of the attack surface.
- Three tools download things silently by default: rustup installs a missing toolchain, pnpm switches to the pinned pnpm, and pnpm reinstalls outdated dependencies before it runs a command.

## Goals / Non-Goals

**Goals:** global installs happen in one place and after a yes; a new crate or package is covered by the rules without anyone remembering; each pin has one home.

**Non-Goals:** a sandbox for agents; `just check` running `openspec`, which is a separate global tool; recipes for code that does not exist yet.

## Decisions

### 1. How tools are provided

| | A. `scripts/setup.sh` (chosen) | B. mise manages every tool |
| --- | --- | --- |
| Pins | In each tool's own file; the script reads them | One `mise.toml`, exact for every tool |
| New global tool | None | mise, plus shell activation or `mise exec` |
| Clone or worktree | Works as is | The config must be trusted first |
| Agents and editors | Use the `cargo` and `pnpm` already on the path | Without activation, silently use another version |
| Weak point | `just` and `cargo-nextest` have a minimum, not an exact version; about 100 lines of shell to maintain | One more supplier in the chain, for pins that rustup and pnpm already enforce |
| Windows and Linux | Install commands need a branch per system | Works |

**A wins** because rustup and pnpm already pin the parts that change results: compiler, runtime, dependencies. B would add a tool to pin the two that matter least, and E6 creates many worktrees, each needing trust. Review this in phase 3, or if the script passes six global tools.

### 2. How `just setup` asks

`just setup` calls `scripts/setup.sh`, written for the bash 3.2 that macOS ships.

1. Read the pins from `rust-toolchain.toml`, `package.json` and `.config/nextest.toml`.
2. Look for rustup, the toolchain with rustfmt and clippy, `cargo-nextest` and pnpm, with read-only commands. `pnpm --version` runs outside the repository so that it does not switch versions.
3. If something is missing, print tool, version found, version required and command. The commands are `brew install`, `brew upgrade` or `rustup toolchain install <pin>`. The version is written out because, without it, `RUSTUP_TOOLCHAIN` or a `rust-toolchain` file would change what is installed. `--no-self-update` keeps rustup itself as it is. Without Homebrew or rustup, print the official page. Never pipe a download into a shell.
4. If standard input is not a terminal, stop with non-zero. Otherwise ask once, `Run these commands? [y/N]`, run them and repeat step 2.
5. Run `pnpm install --frozen-lockfile` and `cargo fetch --locked`, saying first that they download into the project and the package caches only.

`[confirm]` from `just` was rejected: `just --yes` skips it, and it cannot tell a prepared machine from an unprepared one. `just` itself cannot be installed by `just setup`, so the README asks for it first and `set minimum-version` refuses an old one.

The script is tested by `scripts/setup.test.sh`, part of `just test`. It puts fake `brew`, `rustup`, `pnpm` and `cargo-nextest` on the path that record every call, and uses the system `script` command for the terminal cases.

### 3. Names and content

| | Real names (chosen) | `crates/example`, `packages/example` |
| --- | --- | --- |
| Later work | M1-1 continues in the same folders | M1-1 deletes them and repeats the setup |
| Risk | Someone reads the content as a design decision | None |

The content repeats what `docs/03` already settles and nothing more:

- `e6-protocol`: the protocol version constant and a function that says whether a peer's version is supported.
- `packages/client` (`@e6-code/client`): a function that builds the loopback WebSocket address from a port and refuses an invalid port. It is not a protocol type, so RNF-MAN-02 holds.

Packages of this repository refer to each other with `workspace:`, so a package with the same name on the registry is never fetched.

### 4. Recipes

```text
setup      scripts/setup.sh
fmt        cargo fmt, prettier --write
check      fmt-check -> lint -> types -> test
  fmt-check  cargo fmt --check, prettier --check
  lint       lint-rust (clippy) -> lint-ts (eslint)
  types      tsc in every package
  test       test-rust (nextest, doctests) -> test-ts (vitest) -> test-setup (setup.test.sh)
```

- One after the other, stopping at the first failure. `just` prints the recipe that failed. Running the Cargo and pnpm groups in parallel was considered and dropped: each gate takes about 1 s, mixed output hides the cause, and both groups compete for 8 GB once Tauri arrives. Adding `[parallel]` later is one line.
- `cargo test --doc` is separate because nextest does not run doctests.
- `types` uses `pnpm --recursive exec tsc`, not a script per package: a missing script is skipped in silence, a missing `tsconfig.json` is an error. For that reason the root has only `tsconfig.base.json`: `tsc` would pick up a root `tsconfig.json` for a package without its own. The recipe also refuses a package whose `tsconfig.json` does not extend `tsconfig.base.json`, which would escape every shared option, and a run that finds no package.
- Nothing but `just setup` downloads. The justfile exports `RUSTUP_AUTO_INSTALL=0` and makes pnpm offline and its lockfile frozen; without the last one, a new pnpm pin rewrites `pnpm-lock.yaml`. The Cargo gates that resolve dependencies use `--frozen`. `RUSTUP_TOOLCHAIN` is set from the pin, because it wins over `rustup override` and a `rust-toolchain` file.
- ESLint receives explicit paths, so ignored local folders never enter.

### 5. Pins and supply chain

| What | Where |
| --- | --- |
| Rust 1.101.0, minimal profile, rustfmt, clippy | `rust-toolchain.toml` |
| `just` minimum 1.60.0 | `justfile`, `set minimum-version` |
| `cargo-nextest` minimum 0.9.154 | `.config/nextest.toml` |
| pnpm 12.30.1, Node 26.15.1 (`onFail: "download"`, checksum in the lockfile) | `package.json` |
| npm packages, exact versions | `package.json`, `pnpm-lock.yaml` |
| `minimumReleaseAge: 4320`, `verifyDepsBeforeRun: error`, empty `allowBuilds` | `pnpm-workspace.yaml` |

- `verifyDepsBeforeRun` defaults to `install`, which would let `just check` install packages and rewrite the lockfile. `error` makes it fail instead.
- Setting `minimumReleaseAge` makes it strict. The default only prefers older versions.
- The pinned pnpm is still fetched by any pnpm of another version (`pmOnFail: download`). `error` was rejected because Homebrew only offers the newest pnpm, so contributors could not match the pin. Setup asks for pnpm 10 or later: older ones run install scripts and do not switch.

### 6. Rules as lints

- **Rust**, in `[workspace.lints]`: deny `unsafe_code`, `unwrap_used`, `expect_used`, `allow_attributes`, `allow_attributes_without_reason`. `clippy.toml` allows `unwrap` and `expect` in tests. The two rules about attributes are `forbid`, or an `#![allow]` of the rule itself would turn it off. The others stay `deny`, because `forbid` would refuse an exception with a reason.
- **Why the last lint:** `allow_attributes` alone accepts `#[expect(…)]` with no reason, which silences a rule just as well.
- **Inheritance:** a crate without `[lints] workspace = true` escapes every rule. Cargo only warns about it, and denying that lint in `[workspace.lints.cargo]` changes nothing, because the crate at fault does not read that table. `lint-rust` sets `CARGO_BUILD_WARNINGS=deny`, which turns the warning into a failure, and refuses a crate whose `[lints]` table does not say `workspace = true`.
- **TypeScript:** ESLint recommended plus typescript-eslint `strictTypeChecked`, `noInlineConfig: true` and zero warnings. Without `noInlineConfig`, `eslint-disable` passes. `--config` names the root file, or a config inside a package would replace it.
- **Compiler:** `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `noImplicitOverride`, `noFallthroughCasesInSwitch`, `verbatimModuleSyntax` in `tsconfig.base.json`.
- **Inner attributes:** `allow_attributes` ignores `#![allow]`, so `lint-rust` refuses it by text. `#![expect]` works and fails when it hides nothing.
- **Limit:** these gates catch mistakes, not someone who wants to get around them. Still accepted, each as a visible line in the diff: a package that turns one compiler option off, an `allow` inside `cfg_attr`, and an empty or meaningless reason. The review of the diff covers them.
- **Biome** was rejected: faster and a single tool, but without an equivalent to the full set of rules that need types.

### 7. Skills and notice

The seven OpenSpec skills are committed as generated. The MIT notice goes in `THIRD-PARTY-NOTICES.md` at the root, because `openspec update` rewrites the skills folder. Agents follow these files as instructions, so `security` reads them once and later updates are reviewed as a diff.

That reading found two things the skills lead to. `openspec feedback` opens a public issue with the user's GitHub login, and every `openspec` command sends usage data. `.claude/settings.json` therefore allows only the `openspec` commands the skills use to read or to write a change, denies `feedback` and `install`, and turns the telemetry off for agents. Allowing `openspec *` was not enough: `openspec --no-color feedback` went around the deny rule.

## Evidence so far

A throwaway trial outside the repository, with Rust 1.99.0 and 1.100.1.

- **Rust, failed as wanted:** `unwrap()`, `#[allow]`, `#[expect]` without a reason, `#[expect]` that hides nothing, bad format, failing test, a crate without the shared lints, a manifest changed without `Cargo.lock` under `--frozen`, and a pinned toolchain that is not installed under `RUSTUP_AUTO_INSTALL=0` (nothing was downloaded). `#[expect]` with a reason passed, as wanted.
- **TypeScript, failed as wanted:** `any`, `@ts-ignore`, `eslint-disable`, type error, failing Vitest test, a package without `tsconfig.json`, a manifest changed without its lockfile and `node_modules` removed under `verifyDepsBeforeRun: error` (nothing was installed), a package newer than 3 days, a package with an install script (the script did not run).
- **Not tested in the trial:** `just`, `cargo-nextest`, Rust 1.101.0, `setup.sh`, the narrower agent permissions. The implementation proved them; the evidence is in the PR.

## Performance budget

No RNF-PRF budget applies: nothing here ships. Goal (ASSUMPTION 9): `just check` in 15 s or less on a warm 8 GB M1. Measured in the PR, not enforced.

## Risks / Trade-offs

- [`Bash(just *)` lets an agent run `just --command <anything>` without a question, around the deny list] → One allow rule per recipe, without a wildcard. An agent can still edit a recipe and run it, as it can edit a test today; the diff review covers that. The older rules `cargo test *`, `cargo clippy *` and similar give the same power through `--config`, and `git diff --output` writes a file. They are left as they were for the maintainer to decide.
- [An agent with a terminal can answer yes to `just setup`] → The terminal is a barrier, not proof of a person. Golden rule 6 still applies. No recipe may push, publish or install globally without this question.
- [rustup downloads 470 MB when someone runs `cargo` outside `just`] → `RUSTUP_AUTO_INSTALL=0` in the justfile and in `.claude/settings.json`. Editors and other CLIs are not covered; the README gives `rustup set auto-install disable`.
- [A compromised npm package] → Exact versions, lockfile with checksums, 3-day wait, no Git or tarball sub-dependencies, few packages. M0-3 adds the audits.
- [A dependency's install script] → Blocked by pnpm, and an unlisted one fails the installation. Cargo has no such block: a crate's `build.rs` runs. There are no external crates yet; M0-3 owns that limit.
- [TypeScript stays one major behind] → Move when typescript-eslint accepts 7.x.
- [The skills use symbolic links, which Windows may not create] → Phase 3.

## Migration Plan

Nothing to migrate. To undo: revert the PR, delete `target/` and `node_modules/`, then `brew uninstall just cargo-nextest` and `rustup toolchain uninstall 1.101.0`.
