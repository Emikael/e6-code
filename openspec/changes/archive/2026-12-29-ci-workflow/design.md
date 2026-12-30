# Design

## Context

- `just setup` installs nothing without a terminal, by spec. A runner has none, so the tools must be there before it.
- The repository already requires a full SHA for every action, a read-only workflow token, squash merges and no direct push to `main`, with no bypass.
- The [`macos-26` runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) has 3 CPUs (M1), 7 GB of memory and 14 GB of disk. It has rustup, Node, git and curl. It lacks `just`, `cargo-nextest`, pnpm and our Rust version.

## Goals / Non-Goals

- **Goals:** the same command on both sides, with no gate that exists only in CI; the least outside code in the job.
- **Non-Goals:** speed work before there is something slow; protection against a collaborator who wants to cheat.

## Decisions

### 1. Where the tools come from

| | A. Release archives with SHA-256 (chosen) | B. Actions pinned by SHA |
| --- | --- | --- |
| Outside code in the job | The three tools | The three tools, plus `taiki-e/install-action`, `pnpm/action-setup` and what they download |
| Updates | By hand, rarely: a version and a checksum | By Dependabot after M0-3, often: a new action commit to review |

**A wins**: the versions are the ones the repository already states, the minimum of `just` and nextest and the pin of pnpm. They change rarely, and each run also proves that the two minimums work. A forgotten update cannot pass in silence: `just` and nextest refuse to run and name the version they need. pnpm fetches the version in `package.json` by itself.

Also rejected: `brew install`, the shortest, because the versions move by themselves; and a CI mode in `setup.sh`, because it would be a way around the question setup must ask.

| Archive | SHA-256 |
| --- | --- |
| `just-1.60.0-aarch64-apple-darwin.tar.gz` | `e106705404a9d8a6309378437503bc32d5e81c60afb194996ea8079f0936debd` |
| `cargo-nextest-0.9.154-universal-apple-darwin.tar.gz` | `0418664e66de28e13d9e2cf8c3e0db947b2f59c6d5133c593538aef4e23f4ca8` |
| `pnpm-darwin-arm64.tar.gz` (12.30.1; `pnpm` needs the `dist` folder beside it) | `b122680cd2a0c6278567d03318348d4bc7236f59d51b4e875ee433386a6df747` |

### 2. The workflow

```yaml
on: { pull_request: { branches: [main] } }
permissions: { contents: read }
concurrency: { group: "check-${{ github.event.pull_request.number }}", cancel-in-progress: true }
defaults: { run: { shell: bash } } # adds pipefail
jobs:
  check:
    name: just check # the name the rule requires
    runs-on: macos-26
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with: { persist-credentials: false }
      - name: Install the pinned tools # download, verify, unpack, add to the path
      - run: rustup toolchain install --no-self-update # reads rust-toolchain.toml
      - run: just setup
      - run: just check
```

- No path filter and no `if`. A skipped workflow leaves the check [pending and blocks the merge](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/troubleshooting-required-status-checks), as does `[skip ci]` in a commit; a skipped job reports success and lets it through.
- `pull_request` tests the [merge of the branch with its base](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows). With the branch up to date, that is the tree the squash puts on `main`.
- Only PRs that target `main` run. A check belongs to a commit, and changing the target of a PR does not start a new run, so a green result earned on top of another branch would still count for `main`. A PR that started from another one gets its check with the first push after it targets `main`.
- No other job may be called `just check`: [names must be unique](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches), and the rule does not see which workflow a job belongs to.

### 3. The rule

```json
{ "type": "required_status_checks", "parameters": {
    "strict_required_status_checks_policy": true, "do_not_enforce_on_create": false,
    "required_status_checks": [{ "context": "just check", "integration_id": 15368 }] } }
```

15368 is GitHub Actions. `setup-github.sh` adds `required_status_checks` to the "main rules" line, plus two checks: one reads back the name, the source and the up-to-date setting, the other that nobody can bypass the rules.

### 4. Proof on GitHub

1. Push the branch and open the PR. Wait for green.
2. The maintainer runs `bash scripts/setup-github.sh`. Not before step 1: an app can be chosen as the source only after it [reported a check](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets), and a wrong name would block everything.
3. Push a commit with one badly formatted file. Wait for red and a blocked merge.
4. Push its revert. Wait for green and a merge that is allowed again.

Each push waits for the previous run, or the cancellation would hide the red. The squash leaves none of these commits on `main`.

## Evidence so far

- **Measured**, on a local M1 with an isolated home and no cache: tools, `just setup` (12 s) and `just check` (13 s) passed in 37 s in total, `git status` was clean, and a badly formatted file exited with 1.
- **Measured on GitHub:** the first run passed in 37 s, after 5 minutes waiting for a Mac. A badly formatted file failed in 25 s, after 10 minutes waiting, with the file named in the log and the merge blocked. After the revert it passed in 42 s and the merge was allowed.
- **Broken on purpose**, in the local rehearsal: a well-formed but wrong SHA-256 for each archive stopped the job before unpacking it.
- **Read back only:** the block after `main` moves, the refusal of another source and the refusal of an unpinned action. Trying them needs a second PR, a second app and one more push.
- **From GitHub's docs, not tried:** a PR that targets another branch gets no check, and changing its target does not start one.

## Risks / Trade-offs

No RNF-PRF budget applies. Threat it touches: "Cadeia de dependências" in `docs/05`, a compromised action or tool.

- [A PR weakens the workflow, the `justfile` or a test, and still goes green] → Accepted (ASSUMPTION 5). The human reads the diff. Review this before outsiders can open PRs.
- [A workflow on a pushed branch asks for `statuses: write` and reports `just check` itself] → Accepted. It needs write access, which only the owner has, and a red run still blocks. Pinning the workflow file is a rule for organizations only.
- [Rust has a version pin and no SHA-256 here] → Accepted. rustup verifies what it downloads against its own manifest, over TLS.
- [Older `curl` versions exit with 0 after a failed download when `--retry` is set] → The checksum line stops the step, because the file is missing or incomplete. Never remove it.
- [GitHub has no free Mac] → It happened in two of the first five attempts: GitHub cancelled the job after 15 minutes in the queue, before any step. The merge stays blocked and the run is started again by hand.
- [GitHub retires `macos-26`] → The PR that changes the label runs with its own workflow, so it can pass by itself.

## Migration Plan

The rule goes live before the merge, in step 2 of section 4. To undo it, the maintainer takes the rule out of `.github/rulesets/main.json` locally and runs `bash scripts/setup-github.sh`. That needs no merge, so a broken check cannot lock the repository. Then revert the PR.
