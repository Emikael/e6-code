# developer-workflow Specification Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
