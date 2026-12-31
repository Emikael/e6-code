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
- **WHEN** a tool is missing and the machine has no supported installer for it, or the tool is one that setup never installs, such as Xcode
- **THEN** setup prints the tool's official installation page and exits with non-zero

#### Scenario: Xcode is there but cannot be used
- **WHEN** Xcode is older than the minimum, or only its command line tools are selected
- **THEN** setup says what it found and what it needs, changes nothing and exits with non-zero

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
`just check` SHALL run the format, lint, type and test gates of both languages over every crate, package and app, in a fixed order, then build the app, then test the real app, then run the dependency gate. It SHALL stop at the first failure with a non-zero exit and the name of the gate. (RNF-MAN-01, RNF-SEG-04)

#### Scenario: Everything is correct
- **WHEN** `just check` runs in a prepared clone without errors
- **THEN** every gate runs and it exits with zero

#### Scenario: A gate fails
- **WHEN** the code has a format, lint, type or test error
- **THEN** `just check` exits with non-zero and names the gate and the file

#### Scenario: The app does not build
- **WHEN** every other gate passes and "E6 Code.app" cannot be built with its icon
- **THEN** `just check` exits with non-zero at the build

#### Scenario: The real app fails its test
- **WHEN** the app builds and one case of the real app test fails
- **THEN** `just check` exits with non-zero at that gate and the dependency gate does not run

#### Scenario: A test run finds no tests
- **WHEN** the tests of one language, or of the real app, are missing or not found
- **THEN** `just check` exits with non-zero

#### Scenario: There is no network
- **WHEN** `just check` runs without a network and the code has no error
- **THEN** the format, lint, type and test gates, the build and the real app test pass, and it exits with non-zero at the dependency gate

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
`just check` SHALL reject `unwrap` and `expect` outside tests and `unsafe` code in Rust, and `any` and non-null assertions in TypeScript, in every crate, package and app. (RNF-MAN-01)

#### Scenario: A shortcut in product code
- **WHEN** product code uses one of the rejected forms
- **THEN** `just check` exits with non-zero and points to the line

#### Scenario: A crate or package skips the shared rules
- **WHEN** a crate, package or app is added without the shared rules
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

### Requirement: Every pull request to main is checked on a clean machine
Each push to a pull request that targets `main` SHALL run `just setup`, `just check` and then `just bench` on a clean Apple silicon Mac hosted by GitHub, whatever files it changes. Any step that fails SHALL fail the check. (RNF-SEG-04, RNF-MAN-01, RNF-PRF-01, RNF-PRF-02)

#### Scenario: The change is correct
- **WHEN** a pull request passes every gate and every limit
- **THEN** the `just check` check succeeds on its latest commit

#### Scenario: A gate fails
- **WHEN** a pull request has a format, lint, type or test error
- **THEN** the check fails and its log names the gate and the file

#### Scenario: The app is over a limit
- **WHEN** every gate passes, and the app is over a limit or could not be measured
- **THEN** the check fails, and its log shows the numbers or the reason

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

### Requirement: The real app is tested on every change
`just check` SHALL open the app in the system's web view, with the window settings, permissions and CSP of the app people use. It SHALL try from the page what the `desktop-app` specification refuses, except what cannot fail in the test build (a new window) or in WebKit (a file of the machine), and SHALL fail when one of these gets through or when it cannot tell. It SHALL need no network. (RNF-SEG-02, RNF-MAN-01)

#### Scenario: Every door is closed
- **WHEN** the page can only do what `desktop-app` allows
- **THEN** the gate passes and the app is closed

#### Scenario: A protection is lost
- **WHEN** the CSP, a permission, the window's setting for new windows, the navigation guard or the proxy changes and the page can do more
- **THEN** the gate exits with non-zero and names what changed or what the page could do

#### Scenario: A new window opens without the protections
- **WHEN** the app opens one more window at launch and it lacks one of them
- **THEN** the gate exits with non-zero and names the window

#### Scenario: The test cannot see
- **WHEN** the one connection that must reach the test's own listener does not arrive
- **THEN** the gate exits with non-zero, even if nothing else went wrong

#### Scenario: The app does not open
- **WHEN** the app ends by itself, or does not show its page in time
- **THEN** the gate exits with non-zero and says which of the two happened

### Requirement: A test run leaves nothing open or changed
The app that the test opens SHALL end with the test, however the test ends, and SHALL NOT read or write the data of the installed app or of `just dev`. Two runs in different clones SHALL NOT disturb each other. (RNF-SEG-02, RNF-MAN-01)

#### Scenario: The test is interrupted
- **WHEN** the test is stopped with Ctrl-C, or its process is killed
- **THEN** the app it opened ends within 5 seconds

#### Scenario: A test fails
- **WHEN** one case fails
- **THEN** the app closes, and a screenshot and the app's output stay in a folder that the message names

#### Scenario: Two runs at the same time
- **WHEN** two clones run the test at the same time on one machine
- **THEN** each one drives its own app and both pass

#### Scenario: Someone is typing in another app
- **WHEN** the test opens its app while a person uses another one
- **THEN** the person's app stays in front and keeps the keyboard

#### Scenario: Another program answers on the port
- **WHEN** the port of the test belongs to a program that is not the app it opened
- **THEN** the test exits with non-zero and names the port, without driving the other program

### Requirement: An agent can use the real app step by step
`just app` SHALL open the test build, say whether it can be driven, act on its page, save a screenshot and close it, one command at a time, with the app open in between. It SHALL act only on the app it opened in that clone, never by program name. (RNF-MAN-01)

#### Scenario: A whole visit
- **WHEN** someone opens the app, acts on the page, takes a screenshot and closes the app, each with its own command
- **THEN** every command exits with zero, the app is gone, and the screenshot is still there

#### Scenario: The app is already open
- **WHEN** someone opens it again in the same clone
- **THEN** the command exits with non-zero and says how to close the first one

#### Scenario: The opening is interrupted
- **WHEN** the command that opens the app is stopped before the page is ready
- **THEN** the command that closes the app still finds it and ends it

#### Scenario: There is no app to drive
- **WHEN** a command runs and the app was never opened, or ended in the meantime
- **THEN** it exits with non-zero and says so

#### Scenario: Another E6 Code is open
- **WHEN** someone closes the test app while the installed app or `just dev` is open
- **THEN** only the test app ends

### Requirement: One command measures the app against its limits
`just bench` SHALL build the app in release, measure its opening and its frames in the system's web view, and exit with non-zero when a number is over its limit: the one that `desktop-app` sets or, on GitHub, the one of that machine. It SHALL show the median, the smallest, the largest and the limit of each number, and the first opening apart, without judging it. The limits SHALL be in one file of the repository. It SHALL NOT be part of `just check`. (RNF-PRF-01, RNF-PRF-02)

#### Scenario: Everything is within the limits
- **WHEN** every median is within its limit
- **THEN** the command shows the table and exits with zero

#### Scenario: A number is over its limit
- **WHEN** the opening or a gesture is over a limit
- **THEN** the command shows every number, marks each one that is over with its requirement id, and exits with non-zero

#### Scenario: It runs on GitHub
- **WHEN** GitHub runs the command
- **THEN** the opening has a limit of its own for that machine, 2.5 s, the frames have 10% of tolerance, and the table shows the limits that were used

### Requirement: A measurement that did not happen never passes
When `just bench` cannot measure, it SHALL say so with the reason and exit with non-zero. It SHALL NOT show a pass, and SHALL NOT call it a limit that was exceeded. (RNF-PRF-01, RNF-PRF-02)

#### Scenario: The screen is locked
- **WHEN** the command runs with the screen locked
- **THEN** it says so and opens no window

#### Scenario: Something covers the window
- **WHEN** the page of the app is hidden during a measure
- **THEN** the command says that the window was covered

#### Scenario: The app gives no answer
- **WHEN** the app ends by itself, or its page gives no frame or no report in 20 seconds
- **THEN** the command says which of these happened, and the app is closed

#### Scenario: The gesture did not happen
- **WHEN** the window does not follow the resize
- **THEN** the command says so, whatever the number of frames

#### Scenario: Not even a still page is smooth
- **WHEN** the page shows less than 58 frames per second while nothing happens
- **THEN** the command says that this display does not show 60, or that the page works while it is still

### Requirement: Measuring leaves nothing open or changed
The app that `just bench` opens SHALL end with the command, however the command ends, SHALL NOT take the keyboard, and SHALL NOT read or write the data of the installed app or of `just dev`. (RNF-SEG-02, RNF-MAN-01)

#### Scenario: The command is interrupted
- **WHEN** the command is stopped with Ctrl-C, or its process is killed
- **THEN** the app it opened ends within 5 seconds

#### Scenario: Someone is typing in another app
- **WHEN** the command opens its window while a person uses another app
- **THEN** the window stays on top until the end, and the person's app keeps the keyboard
