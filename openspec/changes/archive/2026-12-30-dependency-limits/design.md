# Design

## Context

- `just check` is the one check that `main` requires, for everyone. A gate inside it can block every merge.
- On GitHub, `just setup` already needs the npm registry and GitHub. The two vulnerability sources live there too: `pnpm audit` asks the registry, and `cargo-deny` clones the RustSec database from GitHub.
- There is no external crate today, and 156 npm packages, all for development.

## Goals / Non-Goals

- **Goals:** one list of licenses; a new crate or package is covered without anyone remembering; a gate that finds nothing to read fails instead of passing.
- **Non-Goals:** judging whether a dependency is good, which is the proposal's job; finding malicious code nobody has reported.

## Decisions

### 1. Where the gate runs

| | A. One gate at the end of `just check` (chosen) | B. Licenses in `just check`, vulnerabilities in a second recipe that GitHub also runs |
| --- | --- | --- |
| Offline | Every other gate runs, then `deps` fails and says what it could not reach | Green, with vulnerabilities not checked |
| Forgotten locally | Not possible | Found on GitHub, after the wait for a Mac |
| npm or GitHub is down | Merges stop | Merges stop |
| A new advisory, on a PR that did not cause it | Red | Red |
| The docs | As written: vulnerabilities join `just check` (`AGENTS.md`), one required check (`docs/05`) | Both change |

**A wins.** The two differ only on the author's machine, and whoever is offline cannot push either. The gate runs last so that it never hides a format, lint, type or test error.

Also rejected: a warning instead of a failure when there is no network, because it passes in silence.

### 2. The recipe

The recipe grew after `qa`, `security` and `reviewer` each got something past it.

```just
set ignore-comments

check: fmt-check lint types test deps

# Check our manifests, licenses and known vulnerabilities; needs the network
deps:
    # Settings that would hide something from the lines below.
    @! git grep --untracked -niE 'registr(y|ies)|^ *\[? *source|^ *exclude|^ *- *.?!' -- '*.npmrc' '*.cargo/config*' pnpm-workspace.yaml Cargo.toml | sed 's/$/  <- hides a dependency or a crate from this check/' | grep .
    @! { sed -E 's/\{ *id = "[^"]+", reason = "[^"]+", expiry = "[^"]+" *\} *,?//g; s/#.*//' deny.toml | tr -d ' \n' | grep -oE 'ignore=\[[^]]+'; grep -niH 'GHSA-' pnpm-workspace.yaml | grep -vE '# .+ [0-9]{4}-[0-9]{2}-[0-9]{2}'; } | sed 's/$/  <- an exception needs its reason and a date/' | grep .
    # Our own manifests, each one in a workspace.
    @files=$(git ls-files -co --exclude-standard '*Cargo.toml' '*package.json') && ! echo "$files" | grep -vE '^((crates/[^/]+/)?Cargo\.toml|(packages/[^/]+/)?package\.json)$' | sed 's/$/: must be in a workspace, or nothing checks it/' | grep .
    cargo metadata --all-features --frozen --format-version 1 | jq -e '[.packages[] | select(.source == null) | select(.license != "FSL-1.1-ALv2" or .publish != []) | .name] | . == [] or ("must be FSL-1.1-ALv2 with publish = false: \(tojson)\n" | halt_error(1))'
    jq -n -e '[inputs | select(.license != "FSL-1.1-ALv2" or .private != true) | input_filename] | . == [] or ("must be FSL-1.1-ALv2 with private = true: \(tojson)\n" | halt_error(1))' package.json packages/*/package.json
    # npm packages: where each one comes from, then the license it declares and what it carries
    # inside. pnpm only gives the folders: it reads "MIT" out of the text of a commercial license.
    @! grep -nE 'resolution: \{(.*, )?(tarball|directory|repo): |: link:' pnpm-lock.yaml | grep -vE 'version: link:(\.\./|packages/)[^/.]+$' | sed 's/$/  <- must come from the npm registry/' | grep .
    files=$(pnpm licenses list --recursive --json | jq -er '.[][].paths[] + "/package.json"') && echo "$files" | tr '\n' '\0' | xargs -0 \
      jq -n -e --argjson allow "$(sed -n 's/^allow = //p' deny.toml)" \
      '[inputs | {name, license, bundled: (.bundledDependencies // .bundleDependencies // [])} | select((.license | IN($allow[]) | not) or .bundled != [])] | . == [] or ("license not allowed, or carries other packages: \(tojson)\n" | halt_error(1))'
    # Crates: licenses, sources and advisories. Then the advisories of npm.
    cargo deny --locked check advisories licenses sources
    pnpm audit --audit-level low
```

- **Settings that hide something.** With another npm registry the lockfile looks the same and `pnpm audit` asks someone else. With Cargo's `[source]`, crates.io can be replaced. With `exclude`, or a `!` in `pnpm-workspace.yaml`, a folder leaves the workspace and no line below reads it. None is used today, so the first line refuses all of them. The story that needs one changes that line in its proposal.
- **Exceptions.** `cargo-deny` accepts one without a reason or an expiry, and `audit.ignore` holds only an id. The second line takes the complete ones out of `deny.toml` and refuses what is left in `ignore`; for npm it looks for the reason and the date after the id. It also refuses every exception for a withdrawn crate, because `cargo-deny` ignores the expiry of those. The way out there is another version.
- **Our own manifests.** The third check refuses a `Cargo.toml` or `package.json` that no workspace covers, because no other gate would read it. A story that adds a folder, such as M0-4 with `apps/`, adds it there and to the workspace. The crates are read after Cargo resolves the inherited fields, with every feature on, so an optional crate is read too.
- **`.source == null`** means "read from a folder", so that line also refuses a third-party crate copied from somewhere else on the machine. `private` below would skip one with `publish = false`.
- **npm sources.** `cargo-deny` checks where a crate comes from. For npm the lockfile shows it: the `resolution` of a package from the registry has no `tarball`, `directory` or `repo`. A linked folder matters twice, because `pnpm licenses` leaves it out.
- **The license an npm package declares**, not the one `pnpm licenses` reports. When the field is missing or says "SEE LICENSE IN …", pnpm looks for a license name in the text: `survey-creator-core`, a commercial package, came out as MIT. So pnpm only gives the folders, and `jq` reads each `package.json`. It also refuses a package that carries others inside it (`bundledDependencies`), because only the outer license would be read. Tailwind 4 has one, so the story that picks it decides. A package that declares nothing is refused, even with a clear license text; `khroma`, which Mermaid uses, is one. The story that needs such a package decides how to accept it.
- **`--recursive` matters.** Without it, `pnpm licenses` lists [only the current project](https://pnpm.io/cli/licenses), and a GPL package added to `packages/client` did not show up.
- **One license list.** A TOML list of plain strings on one line is also JSON, so `jq` reads the line of `deny.toml`. If someone breaks it into several lines, `jq` gets invalid JSON and fails.
- **`jq -e`** fails when it receives nothing, so a command that dies before the pipe does not pass.
- **Exact match** on the npm license. Any new expression is refused, `(MIT OR GPL-3.0-or-later)` included. Reading "A OR B" properly is code for a case we do not have.
- **`--audit-level low`** is the default, written so that a setting in `pnpm-workspace.yaml` or in the environment cannot raise it.

### 3. `deny.toml`

```toml
[graph]
targets = ["aarch64-apple-darwin"]
all-features = true

# An exception, for 30 days at most:
# ignore = [{ id = "RUSTSEC-0000-0000", reason = "why it does not reach us", expiry = "2027-01-31" }]
[advisories]
unsound = "all"
yanked = "deny"

[licenses]
# Keep on one line: `just deps` reads it for npm too.
allow = ["Apache-2.0", "BlueOak-1.0.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "MIT", "MPL-2.0", "Zlib"]
confidence-threshold = 0.99 # below it, "MIT, but no commercial use" is read as MIT
include-dev = true
private = { ignore = true } # `just deps` checks our own crates
unused-allowed-license = "allow"

[sources]
unknown-git = "deny"
unknown-registry = "deny"
```

- **The defaults are not enough.** They [skip development dependencies](https://embarkstudios.github.io/cargo-deny/checks/licenses/cfg.html) in the license check, only [warn about unknown sources](https://embarkstudios.github.io/cargo-deny/checks/sources/cfg.html), and look for unsound crates only among direct dependencies.
- **`private = { ignore = true }`** skips a crate of ours that refuses publication. The alternative is an exception per crate, about 15 lines by 1.0, and it still lets through a crate of ours declared MIT or publishable.
- **`confidence-threshold`.** A crate without a license field is judged by its text. At the default of 0.8, the MIT text plus "may not be used for commercial purposes" is read as MIT.
- **No `[bans]`.** `Cargo.lock` already fixes the versions, duplicate crates are a matter of size, and build scripts are ASSUMPTION 9.

### 4. When the gate is red and the PR did not cause it

1. **There is a fix, 3 days old or more:** merge the Dependabot security PR, or update by hand, then press "Update branch" on the others.
2. **There is no fix, or it is newer than 3 days,** which pnpm refuses: add an exception, in the blocked PR or in its own.
   - Crate, in `deny.toml`: `ignore = [{ id = "RUSTSEC-…", reason = "…", expiry = "YYYY-MM-DD" }]`. After that date the gate fails again.
   - npm, in `pnpm-workspace.yaml`: `- GHSA-… # reason, YYYY-MM-DD` under `audit.ignore`. No tool reads that date, so the review at the end of each milestone does.
   - If waiting is worse than using a new npm version, `minimumReleaseAgeExclude` accepts that exact version.
3. **Crates and npm at the same time:** each Dependabot PR fixes one side and stays red. Bring the second fix into the first PR.
4. **The source is down:** run it again later. There is nothing to write.

A PR runs with its own files, so the exception that unblocks it can be in it. No change of the GitHub rules is needed.

### 5. Dependabot

| Ecosystem | Weekly update | Security update |
| --- | --- | --- |
| `npm` (also pnpm) | One group | One group |
| `cargo` | One group | One group |
| `github-actions` | Single PR, one action today | Single PR |
| `rust-toolchain` | Single PR | Not covered by alerts |

- Prefix `build` with the scope, which gives `build(deps): …`, or `build(deps-dev): …` for development packages. Majors are ignored with `version-update:semver-major`, which [does not affect security updates](https://github.blog/changelog/2021-05-21-dependabot-version-updates-can-now-ignore-major-minor-patch-releases/).
- No cooldown is written: the default is 3 days, the same limit as `minimumReleaseAge`. zizmor asks for 7 and will say so.
- **One PR for all ecosystems** (`multi-ecosystem-groups`) was rejected: a Rust version with new clippy lints would hold every other update.
- **Lockfiles in the diff:** GitHub hides `pnpm-lock.yaml` and `Cargo.lock` because it treats them as generated. The [documented way](https://docs.github.com/en/repositories/working-with-files/managing-files/customizing-how-changed-files-appear-on-github) to undo it is `-linguist-generated`.

### 6. `cargo-deny` as a tool

- `scripts/setup.sh` holds the minimum, 0.22.3, as it does for pnpm: `cargo-deny` has no setting that requires a version. The nextest function gets a name, a minimum and a page as arguments and serves both.
- One line in `check.yml`, SHA-256 `be9bf38764d7b87998a27cd1897e507161bd6ac18fca12609cb292b6853ba4c9`. The binary sits in a folder inside the archive, so one more line moves it next to the others.

## Evidence so far

- **Measured on a local M1, in isolated copies:**
  - `cargo deny check`: 0.9 s on our workspace and on a 414-crate Tauri graph. The first run downloads 8 MB to Cargo's folder, outside the repository. `pnpm audit`: 0.4 s.
  - The recipe refuses each of these, one at a time, and passes on the untouched copy: our crate or package with another license, without one or publishable; a GPL crate as a normal, development or optional dependency; "MIT AND GPL-3.0-only"; a crate from a Git address; a GPL npm package and one without a license in `packages/client`; a vulnerable crate, an unsound one that only another crate uses, an unmaintained one we use directly, and a vulnerable npm package in `packages/client`.
  - Found by `qa` and `security` in the first version, and refused now: a commercial npm package read as MIT; an npm package from GitHub, an archive or a linked folder; a `package.json` or `Cargo.toml` outside the workspaces; a dependency that brings its own `jq`; a low-severity vulnerability under `auditLevel: critical`; a crate whose MIT text forbids commercial use. A crate under "MIT OR GPL-3.0-only" passes.
  - Found by `reviewer`, and refused now: another npm registry, in `.npmrc` or in `pnpm-workspace.yaml`; crates.io replaced in Cargo's settings; a crate under `exclude`; an override that points to a folder; an npm package that carries others inside; an optional crate read from a folder; a folder where Git does not answer. In its second round: two exceptions on one line, only one of them complete; Cargo's old file name `.cargo/config`; a `!` in `pnpm-workspace.yaml`; a folder given without `link:`. Found while rereading: an exception for a withdrawn crate.
  - An exception with a reason and a date passes. Without one of them it fails, and one for a crate fails again after its date.
  - The 106 recorded cases ran again on the final recipe: 91 are refused, each by the line meant for it, 14 pass because they should, and 1 passes as an accepted risk (`members`, below).
  - `allow` broken into two lines, or empty, fails. Apple's own `jq` 1.7.1 gives the same result as 1.8.2.
  - The same lockfile with three known problems: `cargo-deny` fails on all, `cargo-audit` on one, in 3.9 s.
  - Without a network, `just check` runs every other gate, then fails at `cargo deny` with the address it could not reach. `pnpm audit` works with the offline setting the `justfile` exports.
  - A simulated M0-4 graph: `Unicode-3.0` is the only license missing, no unsound, unmaintained or yanked crate, 39 crates with a build script.
  - `pnpm licenses` lists 126 of the 156 packages. The others are native files for other platforms and are not installed.
- **From the docs, not tried:** everything about Dependabot.
- **Not known:** whether Dependabot raises the Node and pnpm versions in `package.json`. If it does not, they are updated by hand.

## Risks / Trade-offs

No RNF-PRF budget applies. The goal of 15 s for `just check` stays; the new time goes in the PR. Threat it touches: "Cadeia de dependências" in `docs/05`.

- [A license is what the author declares] → Accepted. The proposal line for each new dependency is where a person looks.
- [RustSec does not have every published advisory: a critical one of `tauri-plugin-shell` 2.2.0, GHSA-c9pr-q8gx-3mgp, is missing] → GitHub's own database has it. Its alerts and the security updates cover `Cargo.lock` after the merge, so such a crate is found on `main`, not in the PR.
- [`cargo-deny` does not evaluate `cfg(target_feature = …)` or `cfg(debug_assertions)`, so it skips a dependency that only exists under them] → Accepted. In the simulated M0-4 graph, Cargo and `cargo-deny` list the same crates.
- [An exception lasts more than 30 days, or an npm one passes its date] → Accepted: nothing measures it, the review does. The limit is written next to the format, in `deny.toml` and `pnpm-workspace.yaml`.
- [A PR narrows `members` in `Cargo.toml`, and a crate under `crates/` is no longer read] → Accepted: it is a visible line in the diff, and the crate also leaves the tests.
- [Packages for other systems are not checked] → They are not installed here and do not ship in phase 1. Phases 3 and 4 add their targets.
- [A weekly PR brings a version younger than 3 days, an indirect one or one that the group let in] → Reported by others for [pnpm 11](https://dev.classmethod.jp/en/articles/pnpm-11-minimum-release-age-dependabot-ci-failure/) and for [groups](https://dev.classmethod.jp/en/articles/dependabot-wildcard-group-cooldown-trap/). For npm the check is red at `just setup`; run it again when the version is old enough. For crates nothing refuses it. Accepted: there are none today, and you read the diff.
- [The repository accepts PRs from collaborators only] → GitHub's announcement says Dependabot still opens them. If not, that is found right after the merge (task 6.1) and comes back to you.
- [The advisory database changes and an old `cargo-deny` cannot read it] → The gate fails. Raise the minimum and the pin together.
- [A PR removes the gate or adds an exception, and goes green] → Accepted in M0-2. It is a visible line in the diff.

## Migration Plan

Nothing to migrate. To undo: revert the PR and turn security updates off in the repository settings. `brew uninstall cargo-deny` removes the tool.
