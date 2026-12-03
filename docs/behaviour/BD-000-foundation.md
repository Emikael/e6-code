# BD-000: project foundation

Version 2: the release app identifier changed. Spec: [Platform](../SPEC.md#platform). Feature: none; every later slice builds on it.

## Goal

A developer clones the repository, follows the README, and gets a running E6 Code window, passing tests, passing
checks and a macOS app build. Every pull request runs the same checks on GitHub. There are no product screens yet.

## What the user sees

- The app opens one window titled "E6 Code".
- The window shows the name "E6 Code" and the app's version, centred, and nothing else.
- The window follows the system's light or dark appearance and changes when the system setting changes.
- Closing the window quits the app.

## What the app guarantees

- **Its own identity.** Release builds use the app identifier `com.e6code.desktop`. Development builds use a different
  identifier, so they never share data with a release build. The app reads and writes only its own folders in the
  standard macOS locations for that identifier, never another application's folders.
- **Local and quiet.** At start, the app makes no network requests and sends no telemetry.
- **Not published.** Every Rust crate in the repository sets `publish = false`. Every npm package in it is private.
- **Licences.** Every dependency passes the licence policy in the [clean-room rules](../clean-room-rules.md). One
  command checks the Rust and npm dependencies offline after they are fetched, and fails on any denied licence.

## Developer commands

The README documents one command for each of these, run from a fresh clone on macOS:

1. Install the dependencies.
2. Start the app in development mode.
3. Run all tests, Rust and UI.
4. Run all checks: formatting, lint, type checks and the licence check.
5. Build a macOS app bundle. It is unsigned for now.

## Continuous integration

- GitHub Actions runs on every pull request and on every push to `main`, on a macOS runner.
- One job installs, runs the checks and the tests, and builds the bundle. Any failure fails the run.
- The workflow token has read-only repository permissions. Third-party actions are pinned to a full commit SHA.
- The workflow uses no secrets, the checkout doesn't keep the token, and the install uses the lockfile only.

## Acceptance criteria

1. On a fresh clone, the README's install command and then its start command open a window titled "E6 Code" that
   shows "E6 Code" and the version from the app's own version setting.
2. With the system appearance set to dark, the window is dark. Switching to light while the app runs makes it light,
   without a restart.
3. The test command runs at least one Rust test and one UI test, and they pass. Each test was seen failing before its
   code was written.
4. The check command passes on the branch. A sample dependency with a denied licence (GPL-3.0-only, for example) makes
   the licence check fail. The sample isn't committed; the pull request says how it was tried.
5. Each Rust crate has `publish = false`, and each npm package is marked private.
6. The build command produces an `.app` bundle with the identifier `com.e6code.desktop`. A development run uses a different
   identifier.
7. No network request leaves the app at start. The pull request says how this was checked.
8. The CI workflow runs on the pull request and passes. Its token has read-only contents permission, and every
   third-party action is pinned to a commit SHA.
9. `docs/provenance/BD-000.md` exists, with the implementer's part filled in (see the clean-room rules).

## Choices for the implementer to propose

Propose these in `docs/decisions/0001-foundation.md`, with a short reason each. The maintainer approves them in review.

- The UI framework (TypeScript), the JavaScript package manager and runtime for tooling, and the test, lint and format
  tools for both sides.
- The repository layout.
- How development builds get their own identifier.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

Product screens, the design system and colours, stored data, app signing and notarisation, app updates, a crash
reporter, and the third-party notices file.
