# 0001: Foundation choices

Status: approved by the maintainer on 2026-12-03: all nine choices below, as proposed. Task ENG-408, for
[BD-000](../behaviour/BD-000-foundation.md) version 2, which changed the release identifier to `com.e6code.desktop`.
The points under "Added during the build" came after the approval and are not covered by it.

BD-000 asks for tools that are widely used and well documented. Where a pick is not the most common option, its reason
says what it buys.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| UI framework | React 19, written in TypeScript | MIT | Shipped | The most widely used UI library, with the deepest documentation. Later slices need long lists, diff and code views and a terminal, and React has the most mature options for those. | Svelte 5 (MIT). Smaller bundles, but a smaller ecosystem for those views. |
| Package manager | pnpm 12 | MIT | Dev-only | A strict `node_modules` that refuses imports the package doesn't declare, lockfile-only installs, and `pnpm licenses list --prod` and `--dev`, which split shipped from dev-only packages for the licence check. | npm (Artistic-2.0). It ships with Node, but its hoisted `node_modules` lets code import packages it never declared. |
| Runtime for tooling | Node.js 26 LTS ("Lithium": LTS since 2026-10-28, maintenance from 2027-10-20, end 2029-04-30) | MIT | Dev-only | The runtime that Vite, Vitest, ESLint and the Tauri CLI document and test against. 26 is the newest LTS line. | Bun (MIT). Faster, but the tools above document Node first. Node 24 is already in maintenance. |
| Rust tests | `cargo test` (built in) | MIT OR Apache-2.0 | Dev-only | No extra tool, and enough for one crate. | cargo-nextest (Apache-2.0 OR MIT). A faster runner that pays off only with many crates. |
| UI tests | Vitest 5, React Testing Library 16, jsdom 31 | MIT, MIT, MIT | Dev-only | Vitest reuses the bundler's config and TypeScript handling. Testing Library tests what the user sees, not component internals. | Jest 30 (MIT). Needs its own TypeScript and ES module setup next to the bundler's. |
| Rust lint and format | clippy with warnings as errors, rustfmt with its default style | MIT OR Apache-2.0 | Dev-only | Both ship with the Rust toolchain and are the standard. | clippy's `pedantic` group as errors. Too noisy for a new codebase. |
| UI lint, format and type checks | ESLint 10 with typescript-eslint 8 and eslint-plugin-react-hooks 7, Prettier 3, and `tsc --noEmit` | MIT for each; TypeScript is Apache-2.0 | Dev-only | The most widely used and documented set. The React team ships its hook rules as an ESLint plugin. | Biome 2 (MIT OR Apache-2.0). One fast tool with fewer dependencies, but it doesn't run the React team's own hook rules, and fewer guides cover it. |
| Repository layout | Tauri's standard layout: the UI in `src/` at the root, the Rust app crate in `src-tauri/`, and a root Cargo workspace | — | — | Tauri's guides then apply as written. The root workspace lets later Rust crates go in `crates/` without moving the app. | A monorepo with `apps/`, `packages/` and `crates/`. Too much structure for one app. |
| Development identifier | `pnpm dev` runs `tauri dev --config src-tauri/tauri.dev.conf.json`. That file sets `identifier` to `com.e6code.desktop.dev`. The main config keeps `com.e6code.desktop` for release builds. | — | — | Tauri merges a `--config` file into the main config (JSON Merge Patch, RFC 7396). The identifier is the bundle ID and also names the webview's data folder, so a development run never shares data with a release build. A Rust test checks that the two identifiers differ. | Switching data folders in code on debug builds. The bundle ID and the webview's data would still be shared. |

Repository layout:

```text
.
├── package.json          private; the five developer commands
├── pnpm-lock.yaml
├── Cargo.toml            workspace, members = ["src-tauri"]
├── Cargo.lock
├── rust-toolchain.toml
├── deny.toml             Rust licence policy
├── index.html, vite.config.ts, tsconfig.json, eslint.config.js
├── src/                  UI (TypeScript, React) and its tests
├── src-tauri/            Rust app crate (publish = false), tauri.conf.json, tauri.dev.conf.json, capabilities/
├── scripts/              npm licence check, not-published check, placeholder icon, development runner
├── .github/workflows/    CI
└── docs/
```

## What follows from these

- **Tauri 2.13**: the `tauri` crate 2.13, `tauri-build` 2.8, and the `@tauri-apps/api` and `@tauri-apps/cli` packages
  2.13, all Apache-2.0 OR MIT. Tauri 3 is still alpha.
- **TypeScript 6.0** (Apache-2.0), not 7. typescript-eslint 8.74 supports TypeScript below 6.1.
- **Bundler**: Vite 8 with `@vitejs/plugin-react` 6, both MIT and dev-only.
- **Licence check**: `pnpm check:licences`, which is also part of `pnpm check`.
  - Rust: cargo-deny 0.22 (MIT OR Apache-2.0), run offline. Our own crates are skipped as private. Every Rust dependency
    counts as shipped.
  - npm: a small script over `pnpm licenses list --json`. It runs once with `--prod` against the allow list and once
    with `--dev` against the dev-only deny list. It reads SPDX expressions with `spdx-expression-parse` (MIT).
- **Pins**: Node 26.14.0 in `.node-version`, pnpm 12.25.1 in `packageManager`, and Rust 1.100.1 with rustfmt and
  clippy in `rust-toolchain.toml`.
- **Setup versus install**:
  - One-time machine setup in the README: Xcode Command Line Tools, rustup, Node 26, pnpm 12, and
    `cargo install --locked cargo-deny`.
  - The install command, `pnpm install`, installs the npm packages from the lockfile. It then runs
    `cargo fetch --locked`, so the Rust crates are local for the offline licence check.
- **CI**: one job on a macOS runner.
  - `actions/checkout`, `actions/setup-node` and `pnpm/action-setup` are pinned to commit SHAs.
  - Rust comes from the runner's rustup through `rust-toolchain.toml`, and cargo-deny from `cargo install --locked`.
  - The token has `contents: read`, the checkout uses `persist-credentials: false`, and the job uses no secrets.
- **Transitive licences**: the licences above are those of the direct dependencies only. Any licence the check finds
  outside the policy goes to the maintainer for a ruling; it does not become a local exception. The results of the
  first run are under "Added during the build".

## Added during the build

These came after the approval. They follow the clean-room rules or fail closed, and the maintainer reviews them in the
pull request.

- **Unknown and custom licences fail for dev-only packages too.** The rules let dev-only packages use "any licence
  except" a list. A package with no licence, "UNLICENSED", "SEE LICENSE IN", a `LicenseRef-` licence or an expression
  that isn't SPDX fails, because the check can't tell what it allows.
- **OFL-1.1 and CC-BY-4.0 fail for shipped packages.** The rules allow them only for fonts and npm data packages. The
  check can't tell what kind a package is, so such a package needs a ruling.
- **A not-published check.** `pnpm check:private`, part of `pnpm check`, fails when an npm package isn't private or a
  crate doesn't set `publish = false`. It reads `pnpm ls --recursive` and `cargo metadata --no-deps`.
- **Only our own crates skip the Rust licence check.** cargo-deny skips every crate that sets `publish = false`,
  wherever it comes from. `scripts/check-rust-licences.ts` runs cargo-deny and fails when such a crate isn't listed in
  `[workspace] members` of the workspace manifest. That covers a path or git dependency outside the workspace, and a
  path dependency inside the workspace folder, which cargo makes a member without it being listed. The script reads
  the list in one plain form only (`members = ["…"]` in a `[workspace]` table, no wildcards) and fails on any other.
- **No licence exceptions outside `deny.toml`.** cargo-deny also reads exceptions from `deny.exceptions.toml`,
  `.deny.exceptions.toml` and `.cargo/deny.exceptions.toml`. Tried with sample workspaces, version 0.22.2 reads them
  in the folder it starts from (that of `--manifest-path`, else the current one) and in every folder above it. The
  script fails when one is in the start folder or a folder above it up to the workspace folder, and a test checks that
  the repository root has none. Folders above the workspace folder, outside the repository, aren't checked.
- **The Rust licence check covers every target platform.** `deny.toml` sets no target filter, so the crates that Tauri
  uses only on other platforms (Linux, Windows, Android, iOS) are checked too, not only the macOS ones.
- **CI details.** The runner is `macos-26` (arm64), a fixed version rather than `macos-latest`. cargo-deny is pinned to
  0.22.2. Rust is installed in its own step with `rustup show active-toolchain || rustup toolchain install`, because
  rustup 1.28 and later no longer install the toolchain on first use. There is no build cache.
- **A placeholder icon.** `scripts/make-placeholder-icon.ts` writes a plain grey square to
  `assets/icon-placeholder.png`. `pnpm tauri icon` converted it to the two icon files the bundle uses.
- **Development runs start from a development bundle.** This completes the choice "Development identifier" above.
  Setting the identifier alone wasn't enough: `tauri dev` runs the bare executable, and a run outside the sandbox
  showed WebKit naming its data folders after the executable (`~/Library/WebKit/e6-code`, `~/Library/Caches/e6-code`).
  macOS takes an app's identifier from the bundle it runs from. So `tauri.dev.conf.json` also sets `build.runner`, which
  has cargo start the app through `scripts/run-in-dev-bundle.sh`. The script puts the built executable in
  `target/debug/E6 Code Dev.app`, whose `Info.plist` has the identifier from `tauri.dev.conf.json`, and runs it from
  there. The release config sets no runner, and `tauri build` runs nothing.
  - Rejected: `bundle.macOS.infoPlist` in the development config. `tauri dev` doesn't use it; tried.
  - Rejected: a `src-tauri/Info.plist` with the development identifier. Tauri merges that file into every bundle, so
    the release bundle would get it too.
  - Rejected: a cargo runner in `.cargo/config.toml`. Cargo would use it for every run, `cargo test` included.

First run of the licence check, 2026-12-03:

- npm: 4 shipped packages and 218 dev-only packages, none denied. Dev-only packages under MPL-2.0 (lightningcss and its
  macOS binary), CC-BY-4.0 (caniuse-lite) and CC-BY-3.0 (spdx-exceptions) are allowed for dev-only use.
- Rust: 405 crates from crates.io, all with an allowed licence. cargo-deny checked the 238 in the Apple-silicon macOS
  build. The build sandbox couldn't fetch the other 167, which other targets use (Linux, Windows, Android, iOS,
  WebAssembly and others), so their licences were read by hand: 57 from their packaged manifests and 110 from the
  licence field on crates.io. CI runs the full `cargo deny` check. Shipped crates under MPL-2.0, used unmodified:
  cssparser, cssparser-macros, dtoa-short, option-ext and selectors.

## Sources

- npm registry metadata (versions, licences, engines, peer ranges): https://registry.npmjs.org/
- crates.io metadata for tauri, tauri-build, cargo-deny and cargo-nextest: https://crates.io/
- Node.js release schedule: https://github.com/nodejs/Release/blob/main/schedule.json and
  https://nodejs.org/dist/index.json
- Node.js licence: https://github.com/nodejs/node/blob/main/LICENSE
- Rust licences: https://www.rust-lang.org/policies/licenses
- Current stable Rust: https://static.rust-lang.org/dist/channel-rust-stable.toml
- Tauri configuration files and `--config`: https://v2.tauri.app/develop/configuration-files/
- Tauri CLI: https://v2.tauri.app/reference/cli/
- Tauri `identifier`, `build.runner` and `bundle.macOS.infoPlist`: https://v2.tauri.app/reference/config/
- Cargo runners, `--config` and config-relative paths: https://doc.rust-lang.org/cargo/reference/config.html
- Tauri macOS bundle and `src-tauri/Info.plist`: https://v2.tauri.app/distribute/macos-application-bundle/
- rustup toolchain install: https://github.com/rust-lang/rustup/blob/main/CHANGELOG.md
- GitHub macOS runner images: https://github.com/actions/runner-images
