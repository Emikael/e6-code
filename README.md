# E6 Code

E6 Code is a desktop app where AI coding agents work in your repositories. You pick a repository, hand work to your
agents, watch and steer them, review what they changed, and merge the pull requests, all in one place.

**Status: early development.** The app shell is in place: the window with its dock and an empty content column, in
light and dark, with the standard macOS menus, plus tests, checks and CI. The window opens at the size and place it had
when the app quit. There are no product screens and no release yet. The product spec is in
[docs/SPEC.md](docs/SPEC.md).

## What it will do

- Keep your repositories in one dock, each in its own space with its agents, pull requests and code.
- Run several agents in parallel, each in the repository folder or in its own git worktree.
- Let you watch an agent at work, steer it, and go back to an earlier point.
- Show the pull requests that wait for you, with a suggested review order and agent reviews.
- Work with the AI providers you already use (Claude, Codex, Grok, Gemini and others) through their own tools.

Release 1 is a macOS app for one person, with GitHub repositories.

## Development

E6 Code is a [Tauri 2](https://v2.tauri.app/) app: a Rust core in `src-tauri/` and a React UI in `src/`. It builds
on macOS.

### One-time setup

1. Install the Xcode Command Line Tools: `xcode-select --install`.
2. Install Rust with [rustup](https://rustup.rs/). The repository pins the version in `rust-toolchain.toml`; run
   `rustup toolchain install` in the clone to get it.
3. Install [Node.js](https://nodejs.org/) 26 (the version in `.node-version`) and [pnpm](https://pnpm.io/installation)
   12 (the version in `packageManager` in `package.json`).
4. Install cargo-deny for the licence check: `cargo install --locked cargo-deny@0.22.2`.

### Commands

Run these from the repository root.

| Task | Command |
|---|---|
| Install the dependencies | `pnpm install` |
| Start the app in development mode | `pnpm dev` |
| Start it with no stored data | `pnpm dev:fresh` |
| Run all tests, Rust and UI | `pnpm test` |
| Run all checks: formatting, lint, type checks and the licence check | `pnpm check` |
| Check the dependencies for known vulnerabilities and unknown sources (needs the network) | `pnpm check:advisories` |
| Build a macOS app bundle (unsigned) | `pnpm bundle` |

- `pnpm install` installs the npm packages from the lockfile, then fetches the Rust crates, so the licence check can
  run offline.
- `pnpm dev` runs the app from `target/debug/E6 Code Dev.app`, a bundle with the identifier `com.e6code.desktop.dev`.
  Its data folders are named after that identifier, so it never shares data with a release build
  (`com.e6code.desktop`). Every debug build keeps its data in the development folder, also when
  `target/debug/e6-code` runs on its own; only a release build, such as `pnpm bundle` makes, uses the release folder.
- Development runs keep their data in `~/Library/Application Support/com.e6code.desktop.dev/`. For now that is
  `window.json`, the window's size and place, a `set-aside/` folder with copies of data the app couldn't use, and
  `instance.lock`, an empty file that marks the copy that runs. Release builds use
  `~/Library/Application Support/com.e6code.desktop/`.
- One copy runs at a time for each identifier: starting a second one brings the first one's window to the front, and
  the second quits. A development run and a release build can run side by side.
- `pnpm dev:fresh` starts a development run with no stored data. It moves the stored data, unchanged, to
  `set-aside/window-fresh-start-<n>.json` in the development folder, so you can put it back. It never touches a
  release build's data.
- `pnpm check` also checks that no npm package or crate in the repository can be published. The licence check skips
  our own crates, and fails when a crate outside the Cargo workspace sets `publish = false`.
- `pnpm bundle` writes `target/release/bundle/macos/E6 Code.app`. CI then checks it with
  `node scripts/check-bundle.ts "target/release/bundle/macos/E6 Code.app" dist`: its icon is the art's, byte for byte,
  and it holds no font file.
- Development builds keep the web inspector and the page's right-click menu, which holds Inspect Element. Release
  builds have neither.
- The art in `assets/` is copied unchanged from `docs/design/art/`, and a test checks each file's SHA-256 against
  `docs/design/art/SHA256SUMS`. Every colour the app draws comes from `src/theme/values.css`.
- `pnpm format` fixes the formatting that `pnpm check` reports.

## Licence

E6 Code is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE). Anyone may run, adapt and pass
it on, as long as it is not for commercial gain. For a commercial licence, contact contact@e6code.com.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
