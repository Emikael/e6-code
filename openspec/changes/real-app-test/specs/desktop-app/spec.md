# desktop-app Specification Delta

## ADDED Requirements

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
