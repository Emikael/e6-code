# Design

## Context

- `docs/adr/0001-real-app-test-on-macos.md` compares the ways to test a real app on macOS, with numbers, and picks one: a WebDriver server inside the test build, driven by our own client. This document says how.
- The page of M0-4 has four protections: the CSP, the plugin `keep_page_inside`, two permissions and a dead proxy. Tauri gives no warning when the proxy is lost.
- "Measured" below means in a prototype outside the repository, on 2026-12-30, on a MacBook Air M1 with macOS 27.3 and the screen locked. "Read" means in the source of the pinned version, not tried.

## Goals / Non-Goals

- **Goals:** a protection that is lost turns `just check` red and is named; an agent can use the app without writing code; no way in for other programs in the app people use.
- **Non-Goals:** a general test library; a replacement for Playwright; measuring speed.

## Decisions

### 1. What makes the test build different

| | A. A second config, made with `jq` and given to `tauri build` | B. One Rust file behind the Cargo feature, applied at launch (chosen) |
| --- | --- | --- |
| The port of the test's listener | Fixed when the app is built, so the test has to build it, and two runs in one clone would swap programs | Given at launch: one build, any number of runs |
| A window that lost its `proxyUrl` | `jq` writes the line back, and the test passes with the protection gone | Only the exact address of the dead proxy is changed, so the test notices a line that is gone or different |
| Test and skill | Two builds | The same build |
| Code in the app's crate | None beyond the plugin | About 100 lines, which only the test build compiles |
| Evidence | Measured | Measured: a port chosen at launch got the connection in 3 of 3 runs |

**B wins** on the second line: a test that repairs what it should check is worse than none.

```rust
// main.rs, before the app is built
#[cfg(feature = "webdriver")]
let (builder, context) = test_build::prepare(builder, context)?;

// test_build.rs
#[cfg(not(debug_assertions))]
compile_error!("`webdriver` lets other programs drive the app: never in a release build");
```

`prepare` does six things: it adds the server; changes the identifier to `com.e6code.test`; makes every window keep no data; opens the app without the keyboard; and, when `E6_TEST_LISTENER` holds a port, sends each window's dead proxy there instead and ends the app when its standard input closes. It repairs nothing: a window whose config lets it open others stops the launch, because the test could not see the new window. The plugin opens its server only when `TAURI_WEBDRIVER_PORT` is set.

Two places bring a Tauri app to the front: the launch, and the creation of a page with focus. With only one of them off, the test took the keyboard from the first second to the last. With both off, the person's app stayed in front in 98 of 98 samples, one every 0.1 s (measured with the screen unlocked).

Even so, WebKit writes a 4 KB filter list of its own in the Library, in a folder with the name of the program (measured). It is the same folder that `just dev` uses, and nothing of the page is in it.

### 2. The pieces

```text
packages/app-test/          its own package: Node's types never reach the page's code
├─ src/driver.ts            the only file that speaks WebDriver
├─ src/cases.ts             what the page must not do, as data
├─ src/page.app-test.ts     the permanent test
├─ src/cli.ts               the commands of `just app`
└─ vitest.config.ts         runs only *.app-test.ts
```

```ts
export interface App {
  windows(): Promise<string[]>;
  run(script: string, ...args: Json[]): Promise<Json>; // in the page's own world
  click(selector: string): Promise<void>;
  type(selector: string, text: string): Promise<void>;
  screenshot(file: string): Promise<void>;
  close(): Promise<number>; // closes the window, waits, gives the exit code
}
export function open(options: { listener?: number }): Promise<App>;
```

- **One driver, two users.** The test keeps the `App`. The commands find it again in the list of processes of macOS, by the full path of the program and an argument that only `just app open` gives, which also holds the port. A file with that state was tried first, and it lost the app when two `open` ran at once, when the disk was full and when `open` was interrupted (measured). macOS rewrites some characters there, such as a joined emoji: in a folder with one, `open` closes the app and says why.
- **Vitest runs it, with a second config.** It is already here and gives names, time limits and a failure when no test is found. The name `*.app-test.ts` does not match the pattern of the root config, so `just test-ts` never opens the app.
- **Node runs `cli.ts` as it is.** The pinned Node removes the types by itself, and `erasableSyntaxOnly` refuses the syntax that it cannot remove.
- **`@types/node` is needed.** The repository has no types for opening a program or a port. The proposal has the alternative. pnpm would put these types where the page's code finds them, so `pnpm-workspace.yaml` keeps them inside this package.

### 3. What the test tries, and how it knows

| Case | Must happen |
| --- | --- |
| Every command of Tauri, asked one by one | Refused, except to move the window and to toggle its size. Those two are the control: a broken IPC would refuse everything |
| Read the CSP from a refusal | It is the approved one, except for the value of the hash that Tauri adds |
| `eval` and an inline script | Nothing runs |
| WebRTC in the page and in a frame without an address | Not there |
| Nine ways out to a site on this Mac: address, link, form, frame, image, `fetch`, beacon, WebSocket, style sheet | The site gets no request, and the window stays |
| Address and form to a name that never exists, under `e6-probe.invalid` | The proxy gets no connection |
| Address of the same site by the name `localhost`, which the guard accepts only in `just dev` | The site gets no request, and the window stays |
| Address and link to a page made in memory | The window stays |
| Preconnect to another name under `e6-probe.invalid` | **It must arrive at the test's listener.** Control: it proves that the page tried and that connections go to the proxy |
| List the windows, at the end | The same ones as at the start |
| Close the window | The program ends with zero |

- **Every case runs in every window that is open,** and the message names the window.
- **The CSP and the permissions are read whole.** Samples were not enough: with one more source in the CSP, or a permission that no case tried, the test stayed green (measured). The list of commands comes from the build. A Rust command of our own is in it only if `build.rs` declares it, and without that every page may call it (measured), so the test asks for that declaration as soon as the app has a command.
- **The local site and the proxy are separate checks.** WebKit does not send this Mac's own addresses through the proxy (measured), so the site tests the CSP and the plugin, and the preconnect tests the proxy.
- **Each way out asks for a path with its own name,** so a request that gets through says which way it took. Ways that change the page run one by one; the others run together and share one wait.
- **"Nothing arrived" needs a wait, and too short a wait is a false pass.** It is 1 second: with the protections removed, the slowest way took 411 ms, the first time after a build, and every other one less than 150 ms, also with the CPU busy (measured). The control gets the same second, so a machine that is too slow for it turns red instead of passing.
- **An entry that no breakage can make fail proves nothing, so these left the list:** a prefetch and a form to a page in memory, which WebKit never sends; a file of the machine, which it refuses whatever our settings; a link to a name that never exists, which reaches the dead proxy with every protection on; and a new window.
- **A new window cannot be tested here.** The server puts its own delegate in place of the one of the app, and that one never opens a window. In the real app a window opens only if `on_new_window` in Rust or `onNewWindow` in the config allows it. The test build refuses the config, and a review catches the Rust. M0-4 proved by hand that no window opens, and a story that adds that call proves it again.
- **Never wait for an animation frame.** With the screen locked it does not come (measured).

### 4. Opening, waiting and closing

- **Ready** means: the server answers, the page is at the app's own address, it finished loading and has something inside `#root`. The server alone answers before the page exists (measured).
- **Port:** the driver asks macOS for a free one each time. Before it sends anything, it asks macOS which process holds that port, and goes on only if it is the one it opened. The plugin does not stop the app when the port is taken (read), so without this the test could drive someone else's app.
- **Two runs:** different clones have different programs, ports and folders. In one clone, one at a time, as with every build today; `just app open` refuses a second one.
- **Closing, whatever happens:** the app holds one end of a pipe and the test the other. When the test ends, by success, failure, Ctrl-C or `kill -9`, macOS closes the pipe and the app ends, in less than 10 ms (measured by closing it). It needs no clean-up code that could be skipped. Vitest runs the test in a thread, so there is only one process to lose. Task 2.2 proves it.
- **Step by step there is no such pipe,** because each command ends. The app stays until `just app close`, which closes the window, waits, and only then stops that process, looking it up again first. An app that is forgotten stays on the screen.
- **On failure:** a screenshot and the app's output go to `test-results/app/`, which Git already ignores, and the message gives the path.

### 5. The gate and what it costs

```just
check: fmt-check lint types test build test-app deps

[private]
build-test-app:
    pnpm --filter @e6-code/desktop exec tauri build --debug --no-bundle --features webdriver -- --frozen

# Test in the real app what a browser cannot show
test-app: build-test-app
    pnpm exec vitest run --config packages/app-test/vitest.config.ts

# Use the real app step by step: open, doctor, run, click, type, screenshot, close
[positional-arguments]
app command *args:
    pnpm exec node packages/app-test/src/cli.ts "$@"
```

`just build` gets one line more: it looks for the server's name inside the finished program, and removes the app if it is there. In the `justfile`, `just app open` also builds first. The `justfile` also fixes the build folder: with `CARGO_TARGET_DIR` set by the person, the test opened an old build and passed (measured). Another build target moves the program too, so the recipe removes the old one before it builds.

| `just check` | Today | After |
| --- | --- | --- |
| MacBook Air M1, nothing changed | 19 s | 45 s: the build takes 3 s, the test 12 to 16 s, and `just build` compiles the app again (median of 3). The proposal estimated 15 to 20 s more, and it is 26 s |
| MacBook Air M1, first time | | 33 s more, once |
| GitHub, always from zero | 4 min 12 s of 15 | Estimated 5 to 6.5 min |

### 6. The skill `verify-e6`

- `SKILL.md` has: open, doctor, act, evidence, close, and what surprises. `features/README.md` is the index, with one file per screen. Today there is one, the window.
- It has no script. It calls `just app`, whose code is in `packages/`, where every gate reads it.
- `just app open` builds first, so nobody checks an old version. `just app doctor` says if the app is alive, if the port is its own and if the page is loaded, and changes nothing.
- The skill says what the driver does not prove: its click is not a person's click (`isTrusted` is false, measured), and what depends on one still needs a hand. The driver refuses to click or type where a person could not: hidden, disabled, covered or outside the window.

### 7. If the window does not work on GitHub

The WebdriverIO project says that its server works on Macs without a screen, and its source has a workaround for that. We have not seen it. On the first push:

1. If the test only needs more time there, the wait grows. Trying again until it passes is not allowed.
2. If there is no window at all, I stop and bring you two options: `test-app` leaves `just check` and becomes a written step before each PR that touches `apps/` or Tauri, Dependabot included; or the check needs another kind of machine, which may cost money.

### 8. How the next stories add their case

| A story that | Adds |
| --- | --- |
| Refuses one more thing, like M2-6 | One entry in `cases.ts`: a name and a script |
| Gives the page a permission | The command, in the list of what the page may do |
| Adds a Rust command for the page | Its name in `build.rs`, so that Tauri asks for a permission. The test fails without it |
| Opens a window at launch | Nothing: every open window is tested. If its permissions are different, one line that says which |
| Opens a window later | One line in the test, which opens it before the windows are listed. A window created in Rust also needs `.focused(false)` in the test build, or it takes the keyboard (read) |
| Creates a screen | One file in the map of `verify-e6` |

## Risks / Trade-offs

Budgets: none. The app people use is the same program, and speed is never measured in the test build, where a timer wakes the app 20 times a second (read). Threats of `docs/05`: "Outro processo local", "XSS na interface" and "Cadeia de dependências".

- [A program on this Mac drives the test app while it is open] → Accepted (ASSUMPTION 3). It is an empty window that can do two things. A page in a browser cannot drive it. It can only learn that the app is open (measured).
- [The server reaches a person] → A release build does not compile with it, `just build` looks for it, and even the test build opens no port unless asked.
- [The plugin adds a script to every frame, so the test build is not the same app] → True, and accepted. The CSP, the permissions and the plugin of M0-4 are the real ones. The prototype lost the CSP, that plugin and the proxy feature, one at a time, and noticed each (measured).
- [A permission given only to pages from outside] → The test asks from the app's own page and does not see it. A change in `capabilities/` still goes to `security`.
- [A release is built without `just build`] → `compile_error!` looks at the debug assertions, which a profile can turn on. The story that makes the release repeats the search of `just build` in the finished program.
- [Clippy reads the crate with the feature on, never off] → One line differs, and `just build` compiles it.
- [The plugin is young and could stop] → Only `driver.ts` knows it, and it speaks a public standard. The ADR says when to look again.
- [WebKit changes and the preconnect stops] → The test turns red without a real leak. That is the right side to fail on, and the control then needs another way.

## Migration Plan

Nothing to migrate. To undo: revert the PR and run `just setup`.
