# Proposal

Story: **M0-3 Dependency limits**. Covers RNF-SEG-04 and the package half of RNF-LIC-01. The license of the native skills comes with `just skills` (M4).

## Why

Nothing stops a dependency with a forbidden license or a known vulnerability, and nothing notices when one of our own packages loses its license or becomes publishable. This change makes `just check` refuse all three, and lets Dependabot propose the updates.

## What Changes

- `just deps`, a new gate at the end of `just check`: our own manifests, licenses, sources and known vulnerabilities, for crates and npm packages. It needs the network.
- `deny.toml`: the license list, used for both ecosystems, and what `cargo-deny` refuses.
- `scripts/setup.sh` asks for `cargo-deny`; `check.yml` installs it with a pinned SHA-256.
- `.github/dependabot.yml`: weekly updates, grouped. `scripts/setup-github.sh` turns security updates on.
- `.gitattributes`: GitHub shows lockfile changes open in the diff.
- `.claude/settings.json`: one line that allows `just deps`.
- `AGENTS.md`, two sub-agent files, `docs/02`, `docs/03`, `docs/05` and `docs/backlog.md`: a line or two each.

An estimated 150 lines. It fits one PR.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: adds what `just check` refuses in dependencies and how updates arrive. Two requirements change: "Check runs every gate" and "Packages declare the license and stay private".

## Impact

No product code. `just check` no longer passes without a network.

| Dependency | Reason | Alternatives | License | Maintenance |
| --- | --- | --- | --- | --- |
| `cargo-deny` 0.22.3 or later | Licenses, sources and vulnerabilities of crates in one tool | `cargo-audit`: vulnerabilities only (ASSUMPTION 6) | MIT or Apache-2.0 | Active, 2026-12-03 |
| `jq` | Reads the npm licenses and our manifests | A script or an npm package: more code to maintain | MIT | Comes with macOS 26 and with the GitHub runner; nothing to install |
| zizmor 1.33.1 | Checks the workflow and the Dependabot file once, from a temporary folder | None | MIT | Active |

## Out of scope

- `Unicode-3.0`, which 19 crates of a simulated M0-4 graph need: it enters with them, in M0-4.
- Narrowing `cargo test *`, `git diff *` and similar agent permissions, suggested in M0-2. Dropped, not postponed: an agent that can edit a test and run `just test` already runs any code.
- Updating the pinned archives in `check.yml` and the minimum tool versions. Dependabot does not cover them; they stay by hand, at the end of each milestone.
- Other platforms: phases 3 and 4.

## Assumptions

Answer "all" or by number. The first five change how you work; the others are details.

1. **The gate is part of `just check` and needs the network.** Reason: a gate that runs only on GitHub is found after the wait for a Mac. Cost: offline, `just check` runs everything else and then fails; and a new advisory turns every open PR red until it is handled. Nobody bypasses it, you included.
2. **The way out is a written exception**, which you approve by merging. For a crate: reason and expiry, 30 days at most. For npm: reason and date in a comment, because pnpm has no expiry. Cost: an npm exception can be forgotten, so the review at the end of each milestone reads them.
3. **A green Dependabot PR needs only you**: no story, no proposal, no sub-agent. You read the lockfile diff and clear the PR body in the merge box, or its release notes become the commit message on `main`. A red one, a new license or an exception follows the normal path. Reason: the review costs more than a patch update is worth. Cost: `security` sees these updates only at the end of the milestone.
4. **One PR per ecosystem per week, minor and patch only.** Reason: each PR waits for a Mac, and again when another merges first. Cost: major versions wait for the end of the milestone, where `AGENTS.md` already puts updates.
5. **Security updates on, one PR per ecosystem.** You run `bash scripts/setup-github.sh` once. Reason: the gate refuses every advisory at once, so a PR that fixes one of two stays red. Cost: these PRs may arrive on any day.

Details:

6. **`cargo-deny` alone, without `cargo-audit`.** This changes the text of RNF-SEG-04, `docs/05` and the backlog. Reason: same database, and in our test it failed on three problems where `cargo-audit` failed on one. Cost: a single tool reads the database.
7. **Strict from the start.** Any severity blocks, in development tools too. For crates, also those marked unsound or yanked, and unmaintained ones we use directly. Only what installs or builds on Apple silicon is checked. Reason: no hit today, nor in the simulated M0-4 graph. Cost: a small problem in ESLint's tree can block a merge.
8. **The license list is rule 7 of `AGENTS.md` plus `BlueOak-1.0.0`.** Reason: ESLint already brings two packages with it, and it is permissive. npm licenses must match exactly, so the first "A or B" one needs its own entry. Cost: a new license is always a line for you to approve.
9. **No list of crates allowed to have a build script.** M0-1 left this to us. Reason: the gate would see the script after clippy ran it, macros run code the same way and no list covers them, and M0-4 would start with about 36 names approved in bulk. Cost: a crate that gains a build script in an update is not pointed out.
