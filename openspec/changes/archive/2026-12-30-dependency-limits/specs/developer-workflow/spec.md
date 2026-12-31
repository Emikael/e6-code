# developer-workflow Specification Delta

## ADDED Requirements

### Requirement: Dependencies have an allowed license and a known source
`just check` SHALL reject a third-party crate or npm package, direct or indirect, for development too, whose license is unknown or is not in the repository's single list, or that does not come from crates.io or the npm registry. It covers what is installed or built on Apple silicon. (RNF-LIC-01, RNF-SEG-04)

#### Scenario: The license is not allowed
- **WHEN** a dependency of any crate or package brings a license outside the list
- **THEN** `just check` exits with non-zero and names the dependency and its license

#### Scenario: The license is unknown
- **WHEN** an npm package does not declare a license, or a crate brings neither a license field nor a license text that can be recognized
- **THEN** `just check` exits with non-zero and names the dependency

#### Scenario: The dependency comes from somewhere else
- **WHEN** a crate comes from a Git address or another registry, or an npm package from a Git address, an archive or a folder, or a setting points to another registry
- **THEN** `just check` exits with non-zero and shows where it comes from

#### Scenario: The list cannot be read
- **WHEN** the license list is empty, or either list cannot be read
- **THEN** `just check` exits with non-zero

### Requirement: Known vulnerabilities are refused
`just check` SHALL reject a locked crate or npm package with a vulnerability of any severity published in RustSec or by the npm registry, and a crate that is marked unsound or was withdrawn by its author. For crates, it covers what is built on Apple silicon. The only way to accept an advisory SHALL be an exception in the repository with its reason and a date, which for a crate is its expiry. A withdrawn crate SHALL have no exception. (RNF-SEG-04)

#### Scenario: A dependency is vulnerable
- **WHEN** a direct or indirect dependency has an advisory there
- **THEN** `just check` exits with non-zero and names the dependency and the advisory

#### Scenario: There is no fix yet
- **WHEN** the repository has an exception for that advisory, with a reason and a date
- **THEN** `just check` passes, and for a crate it fails again after that date

#### Scenario: The exception is incomplete
- **WHEN** an exception has no reason or no date, or is for a withdrawn crate
- **THEN** `just check` exits with non-zero and shows the line

#### Scenario: The advisories cannot be reached
- **WHEN** the network or the source of the advisories is down
- **THEN** `just check` exits with non-zero and says what it could not reach

### Requirement: Dependency updates arrive as pull requests
Dependabot SHALL propose, once a week, the minor and patch updates of the npm packages, the crates, the actions and the Rust toolchain, grouped by ecosystem, and SHALL propose the fix of a known vulnerability as soon as it can. Each proposal SHALL pass the same check as any other pull request, and a person SHALL merge it. (RNF-SEG-04)

#### Scenario: Updates are available
- **WHEN** the weekly run finds minor or patch updates in one ecosystem
- **THEN** it opens one pull request for them, with a Conventional Commit title and the lockfile changes visible in the diff

#### Scenario: A vulnerability has a fix
- **WHEN** an advisory with a fixed version affects a locked dependency
- **THEN** Dependabot opens a pull request with the fix without waiting for the weekly run

#### Scenario: An update breaks a gate
- **WHEN** the proposed update fails `just check`
- **THEN** the merge is blocked

#### Scenario: Security updates were turned off on GitHub
- **WHEN** the repository setting is off
- **THEN** `scripts/setup-github.sh --check` names it and exits with non-zero

## MODIFIED Requirements

### Requirement: Check runs every gate
`just check` SHALL run the format, lint, type and test gates of both languages in a fixed order, then the dependency gate, and SHALL stop at the first failure with a non-zero exit and the name of the gate. (RNF-MAN-01, RNF-SEG-04)

#### Scenario: Everything is correct
- **WHEN** `just check` runs in a prepared clone without errors
- **THEN** every gate runs and it exits with zero

#### Scenario: A gate fails
- **WHEN** the code has a format, lint, type or test error
- **THEN** `just check` exits with non-zero and names the gate and the file

#### Scenario: A test run finds no tests
- **WHEN** the tests of one language are missing or not found
- **THEN** `just check` exits with non-zero

#### Scenario: There is no network
- **WHEN** `just check` runs without a network and the code has no error
- **THEN** the format, lint, type and test gates pass, and it exits with non-zero at the dependency gate

### Requirement: Packages declare the license and stay private
Every crate and npm package of this repository SHALL declare `FSL-1.1-ALv2` and refuse publication, `just check` SHALL reject one that does not, and third-party files copied into the repository SHALL keep their copyright and license notice. (RNF-LIC-01)

#### Scenario: A manifest breaks the rule
- **WHEN** a crate or package of this repository, the root one included, has another license, has none or accepts publication
- **THEN** `just check` exits with non-zero and names it

#### Scenario: A manifest is outside the workspaces
- **WHEN** a `Cargo.toml` or `package.json` is in a folder that no workspace covers, or a crate is excluded from its workspace
- **THEN** `just check` exits with non-zero and names the file or the setting

#### Scenario: Someone tries to publish
- **WHEN** a publish command runs for a crate or a package
- **THEN** it is refused and nothing is uploaded

#### Scenario: Vendored skills are regenerated
- **WHEN** the OpenSpec skills are regenerated by their tool
- **THEN** their copyright and license notice stays in the repository
