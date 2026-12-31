# desktop-app Specification

## Purpose

The desktop app as a person sees it on macOS: the window, its look from the first frame, its icon, and how little its page is allowed to do.

## Requirements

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

### Requirement: No other program can drive the app a person receives
The app that a person receives SHALL have no way for another program to drive its page. The server the tests use SHALL exist only in the test build, SHALL open only when asked at launch, and SHALL answer only programs of the same machine. A release build with that server SHALL fail. (RNF-SEG-02)

#### Scenario: The app is built
- **WHEN** `just build` produces "E6 Code.app"
- **THEN** nothing of the server is in it, and if something is, the build exits with non-zero and leaves no app

#### Scenario: Someone builds a release with the server
- **WHEN** a release build turns the test option on
- **THEN** it does not compile, and the error says why

#### Scenario: The test build is opened by hand
- **WHEN** the test build opens and nobody asked for the server
- **THEN** it opens no port

#### Scenario: A web page tries to reach the server
- **WHEN** the test app is open and a page in a browser sends a request to its server
- **THEN** the page cannot drive the app or read an answer from it

### Requirement: The app opens fast
On a MacBook Air M1, a release build that was closed a moment before SHALL show its page and be free to respond in up to 1 s, as the median of 5 openings one right after the other. After a longer time closed, it SHALL take less than 2 s. The launch sequence does not count in either. (RNF-PRF-01)

#### Scenario: Opened again right away
- **WHEN** the app is closed and opened 5 times, one right after the other
- **THEN** the median time from the launch to a drawn page with a free loop is up to 1 s

#### Scenario: Opened after a long time closed
- **WHEN** a person measures the opening by hand before a release, with the app closed for a while
- **THEN** the page is ready in less than 2 s

#### Scenario: The page takes too long to mount
- **WHEN** a change makes the median of the 5 openings pass 1 s
- **THEN** the change is over the limit, even if it stays under 2 s

### Requirement: The app stays smooth in every gesture
On a MacBook Air M1, each gesture SHALL run at 55 frames per second or more, with 95% of its frames in up to 32 ms, each one as the median of 5 measures. Today the only gesture is resizing the window. (RNF-PRF-02)

#### Scenario: The window is resized
- **WHEN** the size of the window changes on every frame for 2 seconds
- **THEN** the page keeps both limits

#### Scenario: Every frame is a little late
- **WHEN** the page is busy for 30 ms in each frame, so 95% of them are within 32 ms but only 33 are shown per second
- **THEN** the gesture is over the limit

### Requirement: The app a person receives runs no script from outside
The app that a person receives SHALL have no way to run a script given at launch. The code that does it SHALL exist only in the measuring build, which SHALL have its own identifier and keep no data. (RNF-SEG-02)

#### Scenario: The app is built
- **WHEN** `just build` produces "E6 Code.app"
- **THEN** nothing of the measuring code is in it, and if something is, the build exits with non-zero and leaves no app

#### Scenario: The measuring build is opened by hand
- **WHEN** the measuring build opens and nobody gave it a script
- **THEN** it ends with an error and shows no window
