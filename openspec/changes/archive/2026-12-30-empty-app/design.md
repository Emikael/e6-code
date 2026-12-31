# Design

## Context

- The repository has one crate and one package. No gate reads `apps/`, and `just deps` refuses any manifest there.
- The look comes from `docs/design/decisions.md`: `env`, `ink`, the type scale and the icon in `assets/brand/`. P0-3 measured the approved screens in a Tauri window.
- `docs/03` already chose Tauri 2, React, TypeScript and Vite.

## Goals / Non-Goals

- **Goals:** a window that looks approved from its first frame; a page that can do almost nothing; the same gates for `apps/` as for the rest.
- **Non-Goals:** a structure for the screens of M2; tokens; anything that talks to the core.

## Decisions

### 1. The shape of the app

```text
apps/desktop/
├─ package.json, tsconfig.json, vite.config.ts, index.html
├─ src/                  main.tsx, app.tsx, app.css, fonts/instrument-sans-latin.woff2
└─ src-tauri/            crate e6-desktop, in the root Cargo workspace
   ├─ Cargo.toml, build.rs, src/main.rs
   ├─ tauri.conf.json    name, identifier, window, CSP, icon, minimum macOS
   └─ capabilities/main.json
```

Two shapes for who owns the window:

| | A. Declared in `tauri.conf.json`, painted in `setup` (chosen) | B. Built in Rust with `WebviewWindowBuilder` |
| --- | --- | --- |
| Owner of size, title and title bar | The config file, which its schema checks | Rust code |
| First color | `visible: false`; then theme, paint, show | The builder takes a color, but the theme is only known from a window that exists. So: build hidden, theme, paint, show |
| Rust we write to open it | About 10 lines | About 20 |
| Another platform | A config file per system, no code | `cfg` in Rust for the title bar, which exists only on macOS |
| When it pays off | One window | Windows created while the app runs |

**A wins.** B has the same steps and moves the settings into code. How the window opens, as the prototype runs it:

```rust
// `env` from docs/design/decisions.md, in sRGB. M2-1 generates both from the tokens.
const ENV_DARK: Color = Color(3, 8, 15, 255);
const ENV_LIGHT: Color = Color(208, 223, 234, 255);

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("main").ok_or("no main window")?;
            let env = match window.theme()? {
                Theme::Dark => ENV_DARK,
                _ => ENV_LIGHT,
            };
            window.set_background_color(Some(env))?;
            window.show()?;
            Ok(())
        })
        .run(tauri::generate_context!())
}
```

- An error in `setup` ends the app. It never stays open without a window.
- **The two colors are calculated from the OKLCH tokens.** A color picked from a screenshot is wrong here: a capture is in the color space of that screen.
- **Rejected:** `backgroundColor` in the config, which holds one color for both themes; showing the window only when the page loads, which still flashed in 5 of 6 runs; a separate Cargo workspace in `src-tauri`, the usual Tauri layout, because our gates would not see it.
- **Portability (RNF-POR-01):** there is no `cfg`. The title bar settings are macOS keys of the config. On iOS and Android the window color does nothing, and that app is another one, `apps/mobile`.

### 2. Where the app build runs

| | A. A gate of `just check` (chosen) | B. Only `vite build` in the check | C. Only on GitHub |
| --- | --- | --- | --- |
| Finds a broken page | Yes | Yes | After the push |
| Finds a broken bundle or icon | Yes | No | After the push |
| Time when nothing changed | 6 s for the build | 1 s | None |
| Needs Xcode | Everyone | No one | GitHub only |

**A wins.** A Dependabot PR that raises Tauri can be green in B and leave the app without its icon. It runs after the tests and before `deps`, which stays last because it needs the network.

### 3. The recipes

Only the lines that change:

```just
# The minimum macOS. The Tauri CLI sets it for its own builds; when the others differ, each run recompiles.
export MACOSX_DEPLOYMENT_TARGET := `jq -r .bundle.macOS.minimumSystemVersion apps/desktop/src-tauri/tauri.conf.json`

port := `jq -r '.build.devUrl | split(":") | last' apps/desktop/src-tauri/tauri.conf.json`

check: fmt-check lint types test build deps

# Open the app and reload it on every change
dev:
    @# Vite misses a program that holds the port only on the other of IPv4 and IPv6.
    @! nc -z localhost {{ port }} 2>/dev/null || { echo 'Port {{ port }} is already in use'; exit 1; }
    pnpm --filter @e6-code/desktop exec tauri dev -- --frozen

app := 'target/debug/bundle/macos/E6 Code.app'

# Build "E6 Code.app" for this machine, in target/debug/bundle/macos
build:
    pnpm --filter @e6-code/desktop exec tauri build --debug --bundles app -- --frozen || { rm -rf '{{ app }}'; exit 1; }
    # Without a working actool, Tauri only logs an error and leaves the icon out.
    @plutil -extract CFBundleIconName raw -o - '{{ app }}/Contents/Info.plist' >/dev/null || { rm -rf '{{ app }}'; echo 'E6 Code.app has no icon: select Xcode 26 or later'; exit 1; }
```

- **The icon line is what makes this gate worth having.** With `actool` missing, Tauri's bundler skips the icon and exits with zero. The prototype reproduced it, and this line stops the build and removes that app. By its source, an `actool` older than 26 does the same. It writes `CFBundleIconName` only when the icon was compiled, and it deletes the old bundle first.
- **A failed build leaves no app.** When `actool` runs and fails, `tauri build` stops but has already written the app without its icon.
- **`just dev` looks at the port itself.** Vite binds `localhost` to one of IPv4 and IPv6, and starts even if another program holds the other one.
- **The minimum macOS has one owner,** the Tauri config. The prototype repeated it in the `justfile`.
- **Same patterns, one more folder:** the `[lints]` and `#![allow]` checks, ESLint, the `extends` check of `types`, and the two manifest checks of `deps`. The manifest pattern accepts `apps/<name>/package.json` and `apps/<name>/src-tauri/Cargo.toml`, and nothing else under `apps/`.
- **Vitest:** `include: ["{apps,packages}/**/*.{test,spec}.?(c|m)[jt]s?(x)"]` replaces `dir`, which takes a single folder. It is Vitest's own pattern, so no test file is left out without a word. It starts at the root, so copies in `.claude/worktrees/` stay out.
- **ESLint** ignores `**/dist/`.
- **npm licenses:** `IN($allow[], "Apache-2.0 OR MIT")`. It cannot go in `deny.toml`, whose list holds single licenses. For crates, `cargo-deny` already reads "A or B".
- **Left as it is:** the `link:` pattern of `deps`. The app uses no package of ours yet; the story that adds the first one widens it.
- **`just check` still changes no tracked file.** The Tauri CLI rewrites `Cargo.toml` when its features do not match the config, but `tauri-build` refuses that mismatch in clippy, which runs before. It also adds an empty `features` where there is none, and clippy accepts that, so the manifest already has it.

### 4. What the page may do

```json
"csp": {
  "default-src": "'none'", "script-src": "'self'", "style-src": "'self'",
  "font-src": "'self'", "img-src": "'self'", "connect-src": "ipc: http://ipc.localhost",
  "base-uri": "'none'", "form-action": "'none'", "frame-ancestors": "'none'"
}
```

- **Two permissions:** `core:window:allow-start-dragging` and `core:window:allow-internal-toggle-maximize`. The title bar is over the page, so without them the window cannot be moved. `core:default` is not used.
- **The window cannot leave the app's own page.** The CSP limits what a page loads, not where it goes: in the first build, `location = "https://…"` put a site in the window. An internal Tauri plugin, `keep_page_inside`, now refuses a navigation that is not to the app's own page, or to the page of `just dev`, and the proxy below covers what the plugin does not see. It covers every window, so a new one starts closed too. Rejected: the same rule on the window's builder, which would bring shape B and leave out the next window.
- **Behind it, a web connection of the page goes nowhere.** `"proxyUrl": "http://127.0.0.1:9"` sends the page's connections to a port where nothing listens, so a connection to another machine fails even if the CSP and the plugin miss it. One case they do miss: `<link rel="preconnect">` looked up a name that the page chose, which is enough to send data out. It is one line per window and the Cargo feature `macos-proxy`, with no new crate. Without the feature Tauri ignores the line and says nothing, so the permanent test of M0-5 covers it. This Mac's own addresses do not go through the proxy: `just dev` works, its reload WebSocket included, which is what the core needs in M2-4. A program on this Mac that listened on that port would receive the attempts and could complete them, but it could already use the network by itself. `security` tried a dead proxy and one that closes, hangs or answers with an error, and WebKit never connected directly.
- **The page has no WebRTC, with one limit.** WebRTC sends UDP to a host the page chooses, and neither `connect-src` nor `webrtc 'block'` stops it in WebKit. The proxy does not stop it either. The same plugin takes `RTCPeerConnection` away from every document where WebKit runs its script: the page and its frames without an address. A frame whose address is blocked, by the CSP or by this plugin, keeps an empty document without that script, and code can take WebRTC from there. Only code that is already in our bundle could do it, because the CSP stops any other.

| | A. Take WebRTC away, and record the limit (chosen) | B. Also refuse to create frames, and refuse HTML written as text (Trusted Types) |
| --- | --- | --- |
| Ways to get WebRTC back, of 58 tried (50 without the script) | 24, all through a frame with a blocked address | None |
| What it costs | Nothing | No frame in any screen. `Select` and `ScrollArea` of Radix write a `<style>` as text, so by their source they would fail without a policy for those two texts; so would any library that uses `innerHTML` |

**A for now.** The page has one line of text and no data to send. M2-6 closes the limit with both parts of B, after M2-3 brings Radix and before M2-4 connects the page to the core. The policy names must be limited too, or code in the page could create its own.
- **Every file in `capabilities/` counts.** Tauri enables all of them, so a new file there is a new permission and goes to `security`.
- **What will need a change here:** the core's WebSocket address in `connect-src` (M2-4), and any library that injects a `<style>`, as some parts of Radix and Motion do. The story that needs it decides.
- **`just dev` has no CSP,** because Vite serves the page. The proof is always made in the built app.

### 5. Icon and font

- **Icon:** `bundle.icon` lists `app-icon-512.png` and `E6Code.icon`. macOS draws the second. Tauri does not compile without a PNG and stops at the 1024 px one, `No matching IconType`. A 1024 px image would also add 3.1 MB to the executable.
- **If `.icon` breaks again:** the bundler also accepts an `Assets.car` that is already compiled. It would sit in Git, 4.6 MB, made by hand from the same source.
- **Font:** the Latin file of `@fontsource-variable/instrument-sans` 5.3.1, weights 400 to 700, the one the approved prototype used. It has every letter of English and Portuguese; other alphabets use the system font. Its copyright line reserves no font name, so a reduced file may keep the name.

### 6. Xcode in `just setup`

- `scripts/setup.sh` runs `xcrun actool --version` and wants 26 or later. This finds Xcode missing, too old, not selected or with its license not accepted, because in all four the tool does not answer as it should.
- It goes to the list of what only the person can install, with the App Store page and the `xcode-select` command.
- In `scripts/setup.test.sh`, a fake `xcrun` goes in front of the real one in `/usr/bin`. "Missing" is a fake that fails, not a fake removed, or the test would reach the real one. For the same reason `xcrun` stays out of the list at the top that refuses real tools.

## Evidence so far

- **Measured on 2026-12-30, MacBook Air M1 with 8 GB, macOS 27.3, in a prototype outside the repository that passes `just check`:**
  - Whole `just check`, nothing changed: 20 s, against 16 to 18 s today. From zero: clippy 31 s, tests 30 s, the app 37 s. Another run from zero, on a busy Mac, took 102 s for clippy and tests.
  - Without a common minimum macOS, going from the app build to clippy and back recompiled 19 crates each time, 12 s and 22 s. With it, the second round compiles only `e6-desktop`, and only in the app build, because Vite rewrites the page: clippy 0.6 s, tests 0.6 s, app 6 s.
  - `just dev`: first window in 14 s with the dependencies compiled, a page change in 1 s, a Rust change in 11 s.
  - `target/`: 1.4 GB after the gates, 2.3 GB with the release build and `just dev` too. Release build from zero: 72 s, executable of 11.0 MB.
  - Clippy and tests do not need the page built.
  - First frame: with Tauri's defaults, 200 ms of white or `#282828`. Painted before showing, with the two colors above, the light window is equal to the page from the first frame, and the dark one differs by 2 levels in one channel, which the eye does not see. 3 of 3 runs per theme.
  - CSP: a request to the web and to a file, `eval`, an inline script and a `style` attribute were blocked. Styles set by code work, so React does.
  - Permissions: the app's version, closing the window, changing the title and listening to events were refused; moving the window was accepted. `window.open` returned nothing.
  - Licenses: `Unicode-3.0` is the only one missing, in 19 crates. No advisory. No npm package needs an install script.
  - The bundle has the compiled icon, and macOS draws it for the `.app`. With only the command line tools selected, `just build` exits with non-zero and names the icon.
  - The two new lines of the `justfile`, the minimum macOS from the Tauri config and the icon check, work.
- **Read in the source of the pinned versions, not tried:** an `actool` older than 26; the default menu in English; no CSP in `just dev`; the rewrite of `Cargo.toml` when the features do not match.
- **Calculated:** the contrast of the name: about 17 in the dark theme and 12 in the light one, for a minimum of 4.5.
- **Inferred:** 4 to 6 minutes on GitHub, without a cache. The limit there is 15. Xcode 26.6 is the default on that machine today.
- **Measured later, in the repository's own build:** the page did not leave the app in any of the ways tried, with no request at a local server that received 4 without the plugin. With the plugin switched off, the proxy alone kept a public site out of the window. A preconnect looked up a local test name without the proxy and did not with it. The window moves with the mouse, from an empty area and from the name. A clean clone takes 5 s in `just setup` and 105 s in `just check`, from zero.
- **First numbers of the release build, on the same Mac, busy with other apps:** the name is visible 1.48 s after the launch request, median of five openings (1.16 to 1.82), and the window 1.01 s (0.91 to 1.32). A fresh copy, with none of the app in memory but macOS warm, took 2.02 s. The app has 16.0 MB, and 8.5 MB as a compressed `.dmg`. These openings came before the proxy; the sizes did not change with it.
- **The proxy does not show in the startup time.** The same commit with and without it, in turns: 1.72 s against 1.55 s in five openings each, then 1.52 s (0.66 to 2.11) against 1.60 s (0.63 to 2.37) in eight each, with the order and the folders swapped. The Mac was busy, so a small cost could hide in that range.
- **Beside two reference apps.** In a second round, five openings each in turns: a window written only with AppKit showed the name at 0.47 s (0.31 to 0.93), one with a bare web view at 1.03 s (0.57 to 5.10), and this app at 0.76 s (0.63 to 1.87). The order was always the same, native, web and app, so the app may have started warmer. What it shows: this app was not slower than a bare web view. M0-6 has to say what "cold" means and measure on a quiet Mac.
- **Not seen:** the icon inside the Dock itself. The system reports the approved one for the running app.

## Risks / Trade-offs

Budgets it touches: RNF-PRF-01 (startup) and RNF-PRF-09 (size). M0-6 turns the first into a gate; this story only records both. Threats it touches: "XSS na interface" and "Cadeia de dependências" in `docs/05`.

- [213 crates enter at once] → They are what Tauri is. `just deps` reads each one, and `security` reviews the direct ones.
- [Tauri does not document `.icon`, and a new version drops it] → `just build` fails in the PR that brings it. The way out is in section 5.
- [GitHub changes the default Xcode] → 26 or later is enough. An older one fails at `just setup`.
- [`cargo clippy` run by hand or by an editor does not have the minimum macOS of the `justfile`, and recompiles] → Accepted: slower, never wrong. If it hurts, the setting moves to Cargo's own config.
- [The theme changes while the app is open, and resizing shows the old color at the edge] → Tried: no old color showed. The page itself changes. M2-1 brings the theme choice and repaints the window.
- [Two copies of `env`, in CSS and in Rust] → A comment on each names the other. M2-1 ends it.
- [Two `just dev` at the same time] → The second one fails, because the port is fixed. The Tauri config names the port, so it cannot move alone.
- [WebRTC is still within reach through a blocked frame] → Section 4 says who could use it and when it closes.
- [Someone removes `proxyUrl` or its feature, or adds a window without it] → The comments in `Cargo.toml` and `main.rs` say why they exist, and the permanent test of M0-5 looks for the lookup of a name, with a control that does happen.
- [A debug app has the web inspector] → Only on the machine that built it. The release build does not have it.

## Migration Plan

Nothing to migrate. To undo: revert the PR and run `just setup`. An app opened once leaves small folders named `com.e6code.desktop` in the person's Library, which can be deleted.
