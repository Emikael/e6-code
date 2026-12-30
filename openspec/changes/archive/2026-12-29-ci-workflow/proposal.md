# Proposal

Story: **M0-2 CI**. Covers the "in every PR" half of RNF-SEG-04 and gives RNF-MAN-01 the place where it will block a merge. The audits (M0-3) and the coverage limit (M1-2) come later.

## Why

Today `just check` runs only on the author's machine, and nothing stops a pull request that never ran it. This change runs it on a clean Mac at GitHub and makes `main` refuse a pull request without it.

## What Changes

- `.github/workflows/check.yml`: one job, `just check`, on every pull request to `main`. It installs the pinned tools, then runs `just setup` and `just check`.
- `.github/rulesets/main.json`: one more rule. The `just check` job must pass on the latest commit, and the branch must be up to date with `main`.
- `scripts/setup-github.sh`: reads that rule back, as it does for the other settings.
- `AGENTS.md`, `.claude/agents/release.md`, `docs/03-architecture.md`, `docs/05-test-and-security-plan.md` and `docs/backlog.md`: a line or two each.

An estimated 60 lines of workflow, rule and script. It fits one PR.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: adds where the check runs, what `main` accepts and what the check may touch. No existing requirement changes.

## Impact

No product code. Every later PR waits for one run and, when another PR merges first, needs an update and a second run. No secret, no cost: standard runners are free for public repositories.

| Dependency | Reason | License | Maintenance |
| --- | --- | --- | --- |
| `actions/checkout` 7.0.1 | Clones the PR; the only action | MIT | Active, by GitHub |
| `just` 1.60.0, `cargo-nextest` 0.9.154, pnpm 12.30.1 | Already required since M0-1; the runner does not have them | CC0-1.0; Apache-2.0; MIT | Active |
| actionlint 1.7.12, zizmor 1.33.1 | Check the workflow once, from a temporary folder; not installed | MIT | Active |

## Out of scope

- `cargo deny`, audits and Dependabot: M0-3. Suggested for the same story: narrowing the older agent permissions, such as `cargo test *`.
- Building the app and any cache: M0-4. Release workflows: M12. Linux and Windows: phase 3. Intel: never.
- The contributor agreement check (ASSUMPTION 10).

## Assumptions

Answer "all" or by number. The first five change how you work; the others are details.

1. **One action, no third-party ones.** Tools come from their official release archives, each with a pinned SHA-256. Reason: no outside code gets into the job through an action. Cost: these versions are raised by hand.
2. **Runs only on pull requests to `main`, and the branch must be up to date with it.** Reason: the tree that was tested is then the tree that lands, so a run on `main` would repeat it. Cost: one "Update branch" click and a new run when another PR merges first.
3. **Nobody bypasses the check, you included**, and only GitHub Actions can report it. Reason: the current rules already have no bypass. The way out of a broken check is in the design, "Migration Plan".
4. **One approval for the GitHub proof**: open the PR, you apply the rule, push a broken commit, push its revert (design, section 4). Any other push asks again. The PR opens before the `reviewer` verdict, because the real run exists only there.
5. **A PR can weaken its own check**, by editing the workflow or the `justfile`. Accepted. Reason: only collaborators open PRs, and you read every diff before merging.

Details:

6. **No cache.** Reason: 37 s without one in a local rehearsal, and a cache is one more thing a PR could poison. M0-4 measures again.
7. **`macos-26`, not `macos-latest`.** Reason: it is the app's minimum system, and the label does not move to the next macOS by itself.
8. **15-minute limit, and a new push cancels the older run** of the same PR. Reason: a stuck run should not hold one of the 5 macOS slots.
9. **actionlint and zizmor are not a gate.** Reason: one short workflow. Decide again when a second one arrives.
10. **The contributor agreement check becomes story M12-2** in the backlog. Reason: `AGENTS.md` promises it and no story owns it; `CLA.md` does not exist yet, and outsiders cannot open PRs until then.
