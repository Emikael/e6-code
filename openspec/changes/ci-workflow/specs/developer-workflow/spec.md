# developer-workflow Specification Delta

## ADDED Requirements

### Requirement: Every pull request to main is checked on a clean machine
Each push to a pull request that targets `main` SHALL run `just setup` and `just check` on a clean Apple silicon Mac hosted by GitHub, whatever files it changes. Any step that fails SHALL fail the check. (RNF-SEG-04, RNF-MAN-01)

#### Scenario: The change is correct
- **WHEN** a pull request passes every gate
- **THEN** the `just check` check succeeds on its latest commit

#### Scenario: A gate fails
- **WHEN** a pull request has a format, lint, type or test error
- **THEN** the check fails and its log names the gate and the file

#### Scenario: The machine cannot be prepared
- **WHEN** a download fails, or a tool is older than the repository's minimum
- **THEN** the check fails at that step and the gates do not run

#### Scenario: The pull request targets another branch
- **WHEN** a pull request starts from another open one and targets its branch
- **THEN** no check runs, and after its target changes to `main` the merge stays blocked until a new push passes

### Requirement: Main accepts only a checked change
`main` SHALL accept a pull request only after GitHub Actions reports `just check` as passed on its latest commit, with the current `main` included in the branch. No person SHALL be exempt. (RNF-SEG-04, RNF-MAN-01)

#### Scenario: The check did not pass
- **WHEN** the check failed, was cancelled, is running or never started
- **THEN** the merge is blocked for everyone, the maintainer included

#### Scenario: Main moved after the check
- **WHEN** another pull request merged after the check passed
- **THEN** the merge is blocked until the branch includes the new `main` and the check passes again

#### Scenario: Something else reports the same name
- **WHEN** another app, or a token from outside GitHub Actions, reports `just check` as passed
- **THEN** the report does not count and the merge stays blocked

#### Scenario: The rule was changed on GitHub
- **WHEN** the rule is missing, its name, source or up-to-date setting differs from the repository's, or someone may bypass it
- **THEN** `scripts/setup-github.sh --check` names the difference and exits with non-zero

### Requirement: The check runs with minimal trust
The workflow SHALL use no secret and a read-only token that is not left in the clone, SHALL name each action by its full commit SHA, and SHALL verify the SHA-256 of each archive it downloads before unpacking it. (RNF-SEG-04)

#### Scenario: A downloaded archive changed
- **WHEN** the SHA-256 of an archive differs from the pinned one
- **THEN** the check fails before that archive is unpacked

#### Scenario: An action is not pinned
- **WHEN** a workflow names an action by a tag or a branch
- **THEN** GitHub refuses to run it and the check does not pass
