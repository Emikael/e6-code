# developer-workflow Specification

## Purpose

Takes a contributor or a coding agent from a clean clone to a verified change with two commands, with the same pinned versions for everyone and no unasked change to the machine.

## Requirements

### Requirement: Setup prepares a clean clone
`just setup` SHALL leave a clean clone ready for `just check`, with the project runtime and the locked dependencies installed and no tracked file changed. Running it again SHALL succeed. (RNF-SEG-04, RNF-MAN-01)

#### Scenario: Every global tool is present
- **WHEN** `just setup` runs in a clean clone on a machine with every required tool
- **THEN** it exits with zero and `just check` passes
- **AND** `git status` reports no change

#### Scenario: Setup runs twice
- **WHEN** `just setup` runs again in a prepared clone
- **THEN** it exits with zero, asks nothing and changes no tracked file

#### Scenario: A download fails
- **WHEN** the network fails while dependencies are downloaded
- **THEN** setup exits with non-zero and shows the step that failed
- **AND** a later run with the network back completes

### Requirement: Setup asks before changing the machine
`just setup` SHALL list each missing or outdated global tool with the required version and the exact install command, and SHALL install only after a person answers yes in a terminal. (RNF-SEG-04)

#### Scenario: The person accepts
- **WHEN** a tool is missing and the person answers yes
- **THEN** setup runs the commands it showed, checks the versions again and continues

#### Scenario: The person does not accept
- **WHEN** the answer is empty or anything other than yes
- **THEN** setup installs nothing and exits with non-zero

#### Scenario: There is no terminal
- **WHEN** a tool is missing and setup runs without a terminal, even with an answer piped in
- **THEN** it prints the tool and its command, installs nothing and exits with non-zero

#### Scenario: An installation fails
- **WHEN** an accepted install command fails or leaves an outdated version
- **THEN** setup stops, names the tool and exits with non-zero

#### Scenario: Setup cannot install the tool
- **WHEN** a tool is missing and the machine has no supported installer for it
- **THEN** setup prints the tool's official installation page and exits with non-zero

### Requirement: Versions are pinned
The repository SHALL fix the exact version of the Rust toolchain, the JavaScript runtime, the package manager and every direct npm dependency, SHALL commit the lockfile of each ecosystem, and SHALL state a minimum version for the other tools. (RNF-SEG-04)

#### Scenario: Two clones
- **WHEN** two people prepare the same commit on different days
- **THEN** both get the same toolchain, runtime and dependency versions

#### Scenario: A dependency changes without its lockfile
- **WHEN** a manifest changes and its lockfile does not
- **THEN** `just setup` and `just check` exit with non-zero and leave the lockfile as it was

#### Scenario: A tool is older than the minimum
- **WHEN** the command runner or the test runner is older than the stated minimum
- **THEN** the command refuses to run and states the required version

### Requirement: Risky npm packages are refused
Dependency resolution SHALL refuse an npm version published less than 3 days ago, and a dependency's install script SHALL NOT run unless the repository lists that package. (RNF-SEG-04)

#### Scenario: The version is too new
- **WHEN** someone adds an npm version published less than 3 days ago
- **THEN** the installation fails and names the package

#### Scenario: An unlisted package has an install script
- **WHEN** a dependency that is not listed brings an install script
- **THEN** the script does not run and the installation fails naming the package

### Requirement: Check runs every gate
`just check` SHALL run the format, lint, type and test gates of both languages in a fixed order, and SHALL stop at the first failure with a non-zero exit and the name of the gate. (RNF-MAN-01)

#### Scenario: Everything is correct
- **WHEN** `just check` runs in a prepared clone without errors
- **THEN** every gate runs and it exits with zero

#### Scenario: A gate fails
- **WHEN** the code has a format, lint, type or test error
- **THEN** `just check` exits with non-zero and names the gate and the file

#### Scenario: A test run finds no tests
- **WHEN** the tests of one language are missing or not found
- **THEN** `just check` exits with non-zero

### Requirement: Check only reads
`just check` SHALL NOT modify a tracked file and SHALL NOT install a global tool, a Rust toolchain or a dependency. (RNF-SEG-04)

#### Scenario: A file is badly formatted
- **WHEN** `just check` finds a badly formatted file
- **THEN** it reports the file and leaves it unchanged

#### Scenario: The pinned toolchain is missing
- **WHEN** the pinned Rust toolchain is not installed
- **THEN** `just check` exits with non-zero, names the toolchain and downloads nothing

#### Scenario: Dependencies are missing or outdated
- **WHEN** the installed npm dependencies do not match the lockfile
- **THEN** `just check` exits with non-zero and installs nothing

### Requirement: Check refuses unsafe shortcuts
`just check` SHALL reject `unwrap` and `expect` outside tests and `unsafe` code in Rust, and `any` and non-null assertions in TypeScript, in every crate and package. (RNF-MAN-01)

#### Scenario: A shortcut in product code
- **WHEN** product code uses one of the rejected forms
- **THEN** `just check` exits with non-zero and points to the line

#### Scenario: A crate or package skips the shared rules
- **WHEN** a crate or package is added without the shared rules
- **THEN** `just check` exits with non-zero and names it

### Requirement: Bypassing a rule needs a written reason
`just check` SHALL reject an inline bypass of a Rust or type rule that has no written reason, and SHALL reject every inline bypass of a TypeScript lint rule. (RNF-MAN-01)

#### Scenario: Bypass without a reason
- **WHEN** code silences a Rust or type rule without saying why
- **THEN** `just check` exits with non-zero and points to the line

#### Scenario: The bypass is no longer needed
- **WHEN** a bypass with a reason no longer hides any error
- **THEN** `just check` exits with non-zero and points to the line

#### Scenario: Inline lint comment
- **WHEN** a TypeScript file turns a lint rule off in a comment
- **THEN** the rule still applies and `just check` exits with non-zero

### Requirement: Packages declare the license and stay private
Every crate and npm package SHALL declare `FSL-1.1-ALv2` and refuse publication, and third-party files copied into the repository SHALL keep their copyright and license notice. (RNF-LIC-01)

#### Scenario: Someone tries to publish
- **WHEN** a publish command runs for a crate or a package
- **THEN** it is refused and nothing is uploaded

#### Scenario: Vendored skills are regenerated
- **WHEN** the OpenSpec skills are regenerated by their tool
- **THEN** their copyright and license notice stays in the repository
