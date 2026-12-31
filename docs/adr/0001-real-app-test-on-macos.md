# ADR 0001: How the real app is tested on macOS

- Status: Accepted
- Date: 2026-12-30
- Story: M0-5 (RNF-SEG-02)

## Context

The app is a Tauri window with a WebKit page. What the page may ask the app, and where it may connect, only exists in the real app: a browser with the same page has other permissions, no proxy of ours and another engine. Before this decision, those limits were proved once, by hand.

macOS has no WebDriver for a page inside an app. Tauri's documentation now recommends WebdriverIO, with a small server that goes inside the app.

## Decision

1. The test build of the app carries the server `tauri-plugin-wdio-webdriver`, behind a Cargo feature. A release build with that feature does not compile.
2. We drive it with our own client, 290 lines over the W3C WebDriver standard, without WebdriverIO.
3. The real app tests only what a browser cannot show: the window, the permissions, the ways out and WebKit itself. The flows of the product are tested with Playwright, in a browser, against the real core.

## Alternatives

Measured on a MacBook Air M1 with macOS 27.3, one run each.

| Alternative | What we found | Why not |
| --- | --- | --- |
| The same server, with WebdriverIO as the runner | Works. 328 npm packages, 106 MB, ten outside our license list. 16.9 s for two small tests | It brings a lot for what we need. Our client ran the whole list of M0-4 in about 10 s |
| The original plugin, `tauri-plugin-webdriver` 0.2.5 | The one we chose is a fork of it. Each has one owner on crates.io | Tauri's documentation points to the fork, and the WebdriverIO project uses it |
| `tauri-driver`, from Tauri | No macOS | Does not run here |
| CrabNebula's driver | On macOS it needs a paid key | A cost and a secret in every check |
| Only Playwright in a browser | Planned for the flows | It does not open the app |
| Control of the screen by macOS (accessibility) | Not tried | It needs permissions on each machine, and cannot ask the page what it may do |

The chosen one: 16 crates that were not here, all with allowed licenses; ready 0.3 to 1.6 s after launch; works with the screen locked; nothing of it in a build without the feature. The story that makes the release checks this again in the finished program, as `just build` does.

## Consequences

- `just check` opens a window, on every machine that runs it.
- While the test app is open, any program on the same Mac can drive it, because the server has no password. The test app never holds a person's data.
- The test build is not byte for byte the app people use: the server adds a script to each page.
- The driver's click is not a person's click. What depends on a real one is checked by hand.
- The server replaces the window's own UI delegate, so a new window (`window.open`), the file panel and the camera and microphone requests cannot be tested in the test build.
- The client is ours to fix. In exchange, one file knows the server, and any other W3C WebDriver server can take its place.

## When to look at it again

- The window does not open on GitHub's machines.
- The plugin gets no release for a new macOS or a new Tauri, or Tauri or Apple offers a driver of its own.
- Our client passes 300 lines, or needs something that WebdriverIO already has.
- Phase 3 starts. The same plugin has servers for Windows and Linux, which we have not tried.
