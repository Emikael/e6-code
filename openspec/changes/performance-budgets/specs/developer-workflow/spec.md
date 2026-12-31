# developer-workflow Specification Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
