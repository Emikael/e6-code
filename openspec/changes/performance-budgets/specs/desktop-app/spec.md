# desktop-app Specification Delta

## ADDED Requirements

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
