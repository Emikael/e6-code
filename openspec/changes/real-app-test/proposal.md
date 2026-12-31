# Proposal

Story: **M0-5 Real app test**. Covers RNF-SEG-02, by testing in the real app what M0-4 closed. The new gate, its dependencies and the skill also touch RNF-MAN-01, RNF-SEG-04 and RNF-LIC-01.

## Why

M0-4 closed the page: two permissions, no way out to the network. That was proved once, by hand. If a Tauri update or a new line in the config opens it again, nothing notices. This change makes `just check` open the real app and try those doors every time, and gives every agent a way to open, use and photograph the app.

## What Changes

- A test build of the app, with a small server inside that lets a test drive the page. A release build with that server does not compile, and `just build` refuses an app that carries it.
- `packages/app-test/`: our driver, the permanent test and the commands an agent uses.
- `just test-app`, a new gate of `just check` between `build` and `deps`. `just app <command>` opens the app, checks it, acts on it, takes a screenshot and closes it.
- The skill `verify-e6` in `.agents/skills/`, linked in `.claude/skills/`, with a map of what the app has today: one window.
- `docs/adr/0001-real-app-test-on-macos.md`, the first ADR.
- The OpenSpec skills go from 2.4.2 to 2.5.0, in a commit of their own.
- A few lines each in `AGENTS.md`, `CLAUDE.md`, `README.md`, `.claude/settings.json`, the `qa` sub-agent, `docs/03`, `docs/05` and `docs/backlog.md`.

An estimated 600 written lines, without the lockfiles and the OpenSpec skills. It fits one PR.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-app`: adds that no other program can drive the app a person receives.
- `developer-workflow`: adds the test of the real app, what a test run leaves behind, and the step-by-step commands. "Check runs every gate" changes.

## Impact

The app that people receive does not change: without the test option, nothing of the server is in the program (measured). `Cargo.lock` goes from 375 to 394 packages, and `deny.toml` stays as it is (measured).

| Dependency | Reason | Alternatives | License | Maintenance |
| --- | --- | --- | --- | --- |
| `tauri-plugin-wdio-webdriver` 2.0.0, only in the test build | The server that drives the page. macOS has none of its own | See the ADR | MIT | WebdriverIO project, 2026-12-19. A new major version of a fork |
| `@types/node` 26.6.12, development only | Our driver opens a program and a port, and TypeScript has no types for that here | Plain JavaScript, which no gate would type-check | MIT, and so is the one package it brings | Active |

## Out of scope

- Flows of the product: Playwright in a browser with the real core, M2-4.
- Startup and frame budgets: M0-6. It cannot use this driver, because the driver never exists in a release build.
- Closing the rest of WebRTC: M2-6, which adds its case to this test.
- Windows and Linux (phase 3), and the iPhone (phase 2).
- The icon and the `.app` package, which `just build` already checks.

## Assumptions

Answer "all" or by number. The first four change how you work or are hard to undo.

1. **We drive the real app with our own small client, not with WebdriverIO.** Both talk to the same server inside the app. Reason: WebdriverIO brings 328 packages, and ten of them do not pass our license rule. Cost: about 150 lines that are ours to maintain. The ADR has the numbers.
2. **`just check` opens the app on your screen every time, for about 10 seconds.** Reason: a green Dependabot PR is merged without anyone opening the app. Cost: an estimated 15 to 20 s more on a MacBook Air M1, and 1 to 2 minutes more on GitHub, where the limit is 15 and today it takes 4 min 12 s. We do not know yet if the window takes the keyboard from you. The story finds out, and if it does, the test build opens without asking for focus.
3. **While the test app is open, any program on the same Mac can control it.** Reason: the server has no password. It holds nothing of yours: it is an empty window, with another identifier and no saved data. From M2-4 on, the test build must open its own core in its own folder, never yours. That goes into the M2-4 line of the backlog.
4. **If the window does not work on GitHub's machine, I stop and you choose.** We only find out at the first push. The test is never skipped in silence. Section 7 of the design has the options.

Details:

5. **`@types/node` enters, for development only.** Reason and alternative in the table above.
6. **The test build differs from the app in five things, written in one Rust file that only this build has:** the server, the identifier, no saved data, the address of the proxy, and closing together with the test. Everything else comes from the real config.
7. **The test opens the program itself, not the `.app` package.** Reason: the page, the window and the permissions are the same, and packaging it again adds nothing to what the test looks at.
8. **Screenshots and the app's output stay in `test-results/app/`, on the machine that ran the test, outside Git.** On GitHub, a failure shows only text. Reason: uploading files needs one more action from outside. Alternative: add it if a failure there cannot be understood.
9. **The OpenSpec update joins this story, with only the six skills we use.** The new version also makes six others, and they stay out. Alternative: a PR of its own, which keeps `main` cleaner, because the merge turns this whole story into one commit.
