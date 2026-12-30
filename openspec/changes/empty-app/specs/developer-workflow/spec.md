# developer-workflow Specification Delta

## ADDED Requirements

### Requirement: One command opens the app and one builds it
`just dev` SHALL open the app and show each change by itself. `just build` SHALL produce an "E6 Code.app" that opens on the same machine and has its icon. Neither SHALL install or download anything. (RNF-MAN-01)

#### Scenario: A file changes while the app is open
- **WHEN** `just dev` is running and a file of the page or of the Rust side changes
- **THEN** the window shows the change without another command

#### Scenario: The port is taken
- **WHEN** `just dev` starts and another program uses its port
- **THEN** it exits with non-zero and names the port

#### Scenario: The icon cannot be compiled
- **WHEN** Xcode is missing, too old or not selected
- **THEN** `just build` exits with non-zero and names the icon, instead of producing an app without it

## MODIFIED Requirements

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
- **WHEN** a tool is missing and the machine has no supported installer for it, or the tool is one that setup never installs, such as Xcode
- **THEN** setup prints the tool's official installation page and exits with non-zero

#### Scenario: Xcode is there but cannot be used
- **WHEN** Xcode is older than the minimum, or only its command line tools are selected
- **THEN** setup says what it found and what it needs, changes nothing and exits with non-zero

### Requirement: Check runs every gate
`just check` SHALL run the format, lint, type and test gates of both languages over every crate, package and app, in a fixed order, then build the app, then run the dependency gate. It SHALL stop at the first failure with a non-zero exit and the name of the gate. (RNF-MAN-01, RNF-SEG-04)

#### Scenario: Everything is correct
- **WHEN** `just check` runs in a prepared clone without errors
- **THEN** every gate runs and it exits with zero

#### Scenario: A gate fails
- **WHEN** the code has a format, lint, type or test error
- **THEN** `just check` exits with non-zero and names the gate and the file

#### Scenario: The app does not build
- **WHEN** every other gate passes and "E6 Code.app" cannot be built with its icon
- **THEN** `just check` exits with non-zero at the build

#### Scenario: A test run finds no tests
- **WHEN** the tests of one language are missing or not found
- **THEN** `just check` exits with non-zero

#### Scenario: There is no network
- **WHEN** `just check` runs without a network and the code has no error
- **THEN** the format, lint, type and test gates and the build pass, and it exits with non-zero at the dependency gate

### Requirement: Check refuses unsafe shortcuts
`just check` SHALL reject `unwrap` and `expect` outside tests and `unsafe` code in Rust, and `any` and non-null assertions in TypeScript, in every crate, package and app. (RNF-MAN-01)

#### Scenario: A shortcut in product code
- **WHEN** product code uses one of the rejected forms
- **THEN** `just check` exits with non-zero and points to the line

#### Scenario: A crate or package skips the shared rules
- **WHEN** a crate, package or app is added without the shared rules
- **THEN** `just check` exits with non-zero and names it

### Requirement: Dependencies have an allowed license and a known source
`just check` SHALL reject a third-party crate or npm package, direct or indirect, for development too, whose license is unknown or is not in the repository's single list, or that does not come from crates.io or the npm registry. An npm package that offers a choice of licenses SHALL pass only when the repository accepts that exact text. It covers what is installed or built on Apple silicon. (RNF-LIC-01, RNF-SEG-04)

#### Scenario: The license is not allowed
- **WHEN** a dependency of any crate, package or app brings a license outside the list
- **THEN** `just check` exits with non-zero and names the dependency and its license

#### Scenario: The npm package offers a choice of licenses
- **WHEN** an npm package declares a choice, such as "Apache-2.0 OR MIT"
- **THEN** it passes if the repository accepts that exact text, and any other choice exits with non-zero

#### Scenario: The license is unknown
- **WHEN** an npm package does not declare a license, or a crate brings neither a license field nor a license text that can be recognized
- **THEN** `just check` exits with non-zero and names the dependency

#### Scenario: The dependency comes from somewhere else
- **WHEN** a crate comes from a Git address or another registry, or an npm package from a Git address, an archive or a folder, or a setting points to another registry
- **THEN** `just check` exits with non-zero and shows where it comes from

#### Scenario: The list cannot be read
- **WHEN** the license list is empty, or either list cannot be read
- **THEN** `just check` exits with non-zero
