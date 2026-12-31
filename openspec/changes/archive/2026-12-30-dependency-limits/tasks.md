# Tasks

One local commit per task that changes a file. Nothing is pushed before 5.1. Every deliberate breakage happens in a temporary clone.

## 1. The gate

- [x] 1.1 (`release`) `scripts/setup.sh` asks for `cargo-deny` 0.22.3 or later, and `scripts/setup.test.sh` covers it missing, outdated and without Homebrew. Done when `just test-setup` passes, the new cases fail against the script from `main` (`SETUP_SH=…`), and `just setup` asks nothing on a prepared machine.
- [x] 1.2 (`release`) Write `deny.toml`, the `deps` recipe as the last gate of `check`, the comment at the top of the `justfile` that says only setup downloads, and `Bash(just deps)` in `.claude/settings.json`. Done when `just check` passes and ends with `deps`, the npm license line reads every installed package (126 today), `git status` is clean, and the times of `just deps` and `just check` are noted for the PR.
- [x] 1.3 (`qa`) Break each limit, one at a time, and install the packages again after each change to a `package.json`, or pnpm stops earlier for another reason. Done when each line below exits with non-zero and names the crate, package or advisory, and the original passes again:
  - `e6-protocol` with another license, with none, and without `publish`;
  - `packages/client` and the root `package.json` with another license, and without `private`;
  - a GPL crate as a normal, a development and an optional dependency; a GPL crate with `publish = false` in a folder outside the workspace; a crate from a Git address;
  - an npm package with a forbidden license in `packages/client`, one with no license, a commercial one that pnpm reads as MIT, and one from GitHub, an archive, a linked folder or another registry;
  - a `package.json` and a `Cargo.toml` outside the workspaces, and a crate under `exclude`;
  - a crate with a known vulnerability; an unsound one that only another crate uses; a vulnerable npm package in `packages/client`.
- [x] 1.4 (`qa`) Try the way out and the silent failures. Done when an exception with a future date passes and with a past date fails, an `audit.ignore` entry with a reason and a date passes, an exception without one of them fails, and these three fail: no network (after every other gate ran), `allow` broken into several lines, and `pnpm licenses` or `cargo metadata` dying before the pipe.
- [x] 1.5 (`release`) Add `cargo-deny` to the pinned tools of `check.yml`. Done when that step, run with an isolated home and none of the user's tools on the path, leaves `cargo-deny --version` at 0.22.3, and another valid SHA-256 stops it before unpacking.

## 2. Dependabot and GitHub

- [x] 2.1 (`release`) Write `.github/dependabot.yml` as in design section 5 and the two lines of `.gitattributes`. Done when zizmor 1.33.1, run from a temporary folder after its checksum is verified, reports only the 7-day cooldown, and `git check-attr linguist-generated pnpm-lock.yaml Cargo.lock` says `unset` twice.
- [x] 2.2 (`release`) `scripts/setup-github.sh` turns security updates on and reads them back. Done when `bash scripts/setup-github.sh --check` reports only that line as WRONG.

## 3. Docs

- [x] 3.1 (`docs-i18n`) `AGENTS.md`: rule 7 names `just deps` and `BlueOak-1.0.0`; the command table gets `just deps`; validation step 3 lists licenses and vulnerabilities among today's gates; one line on Dependabot PRs (ASSUMPTION 3). `release.md` and `security.md`: `cargo audit` leaves. Done when the diff shows only those lines.
- [x] 3.2 (`docs-i18n`) `docs/02`, RNF-SEG-04, and the M0-3 line of `docs/backlog.md`: without `cargo-audit`. `docs/03`: where the `cargo-deny` minimum lives. `docs/05`: the "Dependências" gate, the "Cadeia de dependências" threat, the security review rule (ASSUMPTION 3) and "Dependabot semanal". Done when no doc outside the archive asks for `cargo-audit` and `just check` passes.

## 4. Validation (`AGENTS.md`, "Validation of every story")

Step 1 is the design, steps 2 to 4 are section 1, and step 7 does not apply: no hot path, UI or startup changes.

- [x] 4.1 (`release`, step 5) Remove what no requirement needs. Done when `just check` passes and every line of `deny.toml` and `dependabot.yml` has a use the design names.
- [x] 4.2 (`security`, step 6) Try to get a forbidden license, a known vulnerability or a publishable package past the gate, and check what Dependabot can reach. Done when there is no open finding, or each one is fixed and proved again.
- [x] 4.3 (main thread) `openspec validate dependency-limits --strict` passes, and the PR says which task proved each scenario and which ones wait for section 6.
- [x] 4.4 (`reviewer`, step 8) Score the diff with the evidence of sections 1 and 2. Done with 11 of 14 or more and no zero.

## 5. GitHub

- [x] 5.1 (main thread, **after the maintainer allows the push**) Push the branch and open the PR. Done when `just check` is green on GitHub and its log shows `cargo-deny` 0.22.3 installed and every line of `deps`. No deliberate red run: M0-2 proved that a red gate blocks the merge, and each run waits for a Mac.
- [x] 5.2 **The maintainer** runs `bash scripts/setup-github.sh` from this branch. Done when every line of the final check says `ok`.

## 6. After the merge

Dependabot reads its file only on `main`, and this PR changes no lockfile, so none of this can be proved before.

- [x] 6.1 (main thread, reading only) Done when the Dependabot log of the four ecosystems ends without an error, and the first PR has a `build(deps)` or `build(deps-dev)` title, runs `just check` and shows its lockfile diff open. If nothing is outdated, the logs are enough and the rest waits for the first PR.
- [x] 6.2 (main thread) Archive the change and mark M0-3 done with the PR number in `docs/backlog.md`.
