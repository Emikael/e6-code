# desktop-app Specification Delta

## Purpose

The desktop app as a person sees it on macOS: the window, its look from the first frame, its icon, and how little its page is allowed to do.

## ADDED Requirements

### Requirement: The app opens one window in the approved look
The app SHALL open one window called "E6 Code", 1440 × 900 when the screen has room and never smaller than 1100 × 700. It SHALL show its name in Instrument Sans, in the `ink` color over the `env` color of the system theme. The font SHALL come inside the app. (RNF-UX-02)

#### Scenario: The system uses the dark theme
- **WHEN** the app opens with macOS in the dark theme
- **THEN** the window shows the name in the dark `ink` over the dark `env`

#### Scenario: The system uses the light theme
- **WHEN** the app opens with macOS in the light theme
- **THEN** the window shows the name in the light `ink` over the light `env`

#### Scenario: The theme changes while the app is open
- **WHEN** the person changes the macOS theme
- **THEN** the page changes to the colors of the new theme without a restart

#### Scenario: The machine does not have the font
- **WHEN** Instrument Sans is not installed and there is no network
- **THEN** the name still shows in Instrument Sans

#### Scenario: The window cannot be prepared
- **WHEN** the app fails before it can show the window
- **THEN** it ends with an error, and no process stays open without a window

### Requirement: The window opens in its own color
From the first frame a person can see until the page is drawn, the window SHALL have the `env` color of the system theme, with no white or gray in between. (RNF-UX-02)

#### Scenario: Opening in each theme
- **WHEN** the app opens in the light theme, and then in the dark one
- **THEN** a person sees no change of color between the first frame and the page

### Requirement: The app carries the approved icon
macOS SHALL draw the icon approved in P0-6 for "E6 Code.app", in the Finder and in the Dock. (RNF-UX-02)

#### Scenario: The app is in a folder
- **WHEN** a person looks at "E6 Code.app" in the Finder
- **THEN** the approved icon is there, not a generic one

#### Scenario: The app is running
- **WHEN** the built app is open
- **THEN** the Dock shows the same icon

### Requirement: The page can only do what the window needs
In the built app, the page SHALL load only files that come inside the app, SHALL NOT reach another machine except through the WebRTC limit below, and SHALL NOT run a script written into the page. It SHALL be able to ask the app for two things only: to move the window and to toggle its size. (RNF-SEG-02)

#### Scenario: The page tries to reach an address
- **WHEN** code in the page requests a web address or a file of the machine
- **THEN** the request is blocked

#### Scenario: The page prepares a connection
- **WHEN** code in the page asks the system to connect to an address before using it
- **THEN** nothing leaves the machine, not even the lookup of the name

#### Scenario: Text turns into code
- **WHEN** a script is written into the page, or text is evaluated as code
- **THEN** it does not run

#### Scenario: The page asks for something else
- **WHEN** code in the page asks the app to close the window, change its title, read the app's version or listen to its events
- **THEN** the app refuses

#### Scenario: The page tries to open another window
- **WHEN** code in the page opens a new window
- **THEN** no window appears

### Requirement: The window stays on the app's own page
In the built app and under `just dev`, the window SHALL never show a page from another machine, nor one made while the app runs, in place of the app's own page. Trying SHALL send nothing out. (RNF-SEG-02)

#### Scenario: The page tries to leave the app
- **WHEN** code in the page, a link or a redirect goes to a web address, or to a page made while the app runs
- **THEN** the window stays on the app's own page, and no request leaves the machine

### Requirement: The page has no WebRTC
In the built app, the page SHALL NOT have WebRTC, which sends data to any host without a request, in its own document or in a frame without an address: no `src` and no `srcdoc`, or `about:blank`. Known limit: code in the page can still take it from a frame whose address is blocked, `srcdoc` included. (RNF-SEG-02)

#### Scenario: The page looks for WebRTC
- **WHEN** code looks for `RTCPeerConnection` in the page, or in a frame without an address that it makes
- **THEN** it is not there
