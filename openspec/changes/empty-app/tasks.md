# Tasks

One local commit per task that changes a file. Nothing is pushed before 6.1. Every deliberate breakage and every probe happens in a temporary clone. From 1.1 until 2.2, `just check` stops at `deps`, which does not know `apps/` yet.

## 1. The app

- [x] 1.1 (`frontend`) The page of `apps/desktop`: `package.json`, `tsconfig.json`, `vite.config.ts`, `index.html` and `src/`, with the font file. `apps/*` joins `pnpm-workspace.yaml`, and `THIRD-PARTY-NOTICES.md` gets the font's origin, version, SHA-256, copyright and full license. Done when `vite build` and `tsc` pass for the package, the built page asks for nothing outside `dist/`, and the SHA-256 in the notice is the one of the file.
- [x] 1.2 (`rust-core`, after 1.1) `src-tauri/` as in design sections 1, 4 and 5, in the root Cargo workspace, and `assets/brand/app-icon-512.png` reduced from `app-icon.png`. Done when the app opens with the first frame painted, `cargo clippy` passes for `e6-desktop` with every warning denied, the bundle has `Assets.car` and `CFBundleIconName`, and `tauri.conf.json` has the identifier the maintainer approved.

## 2. Setup and gates

- [x] 2.1 (`release`, may run beside 1.1) `scripts/setup.sh` asks for Xcode 26 or later, as in design section 6. `scripts/setup.test.sh` covers it missing, too old and with only the command line tools selected. Done when `just test-setup` passes, the new cases fail against the script from `main` (`SETUP_SH=…`), and `just setup` asks nothing on a prepared machine.
- [x] 2.2 (`release`, after 1.2 and 2.1) The `justfile`, `eslint.config.js`, `vitest.config.js`, `deny.toml` and the two lines of `.claude/settings.json`, as in design section 3. Done when `just check` passes with `build` before `deps`, `git status` is clean after it, a second round of `just build`, `just lint-rust` and `just test-rust` compiles only `e6-desktop`, and only in `just build`, and the times are noted for the PR.

## 3. Proof

- [x] 3.1 (`qa`) Break each gate under `apps/`, one at a time. Done when each line below exits with non-zero and names the file, app or dependency, and the original passes again:
  - in Rust: a clippy warning, an `unwrap`, an `#![allow]`, a manifest without `[lints] workspace = true`, and a failing test;
  - in TypeScript: an `any`, a type error, a `tsconfig.json` that does not extend the base, and a failing test in a `.test.ts` and in a `.test.tsx`;
  - format: one Rust and one TypeScript file;
  - manifests: another license, no `publish = false` and no `private`; a `Cargo.toml` in `apps/desktop/`, and a `package.json` in `apps/desktop/src-tauri/`;
  - dependencies: a GPL crate and a GPL npm package used only by the app, and an npm package that declares `MIT OR Apache-2.0`;
  - the bundle: a broken `E6Code.icon`, and a page that does not compile.
- [x] 3.2 (`qa`) Look at the built app in both themes. Done when screenshots or a recording show:
  - every frame before the page has the color of the page, within 3 of 255 levels per channel, in 3 openings per theme;
  - the name in Instrument Sans, with contrast of at least 4.5, on a machine without the font installed;
  - the window at 1440 × 900, not smaller than 1100 × 700, with the three buttons where `docs/design/screens/queue-dark.webp` has them;
  - the window moved with the mouse and enlarged with a double click;
  - the page in the new colors after the theme changes, and what the window's edge does during a resize;
  - the approved icon in the Finder and in the Dock. The Dock under `just dev` is only noted.
- [x] 3.3 (`qa`) Try the commands where they can fail. Done when all of these hold:
  - under `just dev`, a page change and a Rust change appear without another command, and a second `just dev` exits with non-zero and names the port;
  - with `DEVELOPER_DIR` pointing to the command line tools, `just build` exits with non-zero and names the icon, and `just setup` says what it needs and changes nothing;
  - without a network, `just check` passes every gate until `deps`;
  - in a clean clone, `just setup` and `just check` pass and `git status` is clean.
- [x] 3.4 (`qa`) Put a probe script in the page of the built app. Done when it shows each of these refused: a request to the web and to a file, `eval`, a script written into the page, a `style` attribute, `window.open`, leaving the page for another address, and the commands that read the version, close the window, change its title and listen to events. Moving the window and toggling its size are accepted.

## 4. Docs

- [x] 4.1 (`docs-i18n`) `AGENTS.md`: `Unicode-3.0` in rule 7; `just dev` and `just build` in the commands that exist, with `e6d` joining `just dev` in M1-2; the app build in validation step 3. `README.md`: Xcode 26 among the needs, the two commands, and no more "There is no app to run yet". Done when the diff shows only those lines.
- [x] 4.2 (`docs-i18n`) The product docs. Done when no doc outside the archive has `dev.e6code.app`, the diff shows only the lines below, and `just check` passes:
  - `docs/03`: the identifier in the data folder, and Xcode's minimum in `scripts/setup.sh`;
  - `docs/05`: `just build` in the table of gates;
  - `docs/design/decisions.md`: line 700, with what was proved and the compiled `.car` as the way out, and `app-icon-512.png` in the icon table;
  - `docs/backlog.md`: M2-1 generates the two colors in Rust, M2-2 includes the macOS menu, M0-5 includes the permission test, and a new M12 line for the licenses inside the app.

## 5. Validation (`AGENTS.md`, "Validation of every story")

Step 1 is the design, and steps 2 to 4 are sections 1 to 3.

- [x] 5.1 (main thread, step 5) Remove what no requirement needs. Done when `just check` passes and every line of `tauri.conf.json`, `main.json` and `vite.config.ts` has a use the design names.
- [x] 5.2 (`security`, step 6, mandatory) Review the capability, the CSP and the dependencies, and try to get past them from the page. Done when there is no open finding, or each one is fixed and proved again, or accepted by the maintainer with a story that closes it.
- [x] 5.3 (`performance`, step 7) Record the first numbers of the app. There is no baseline to compare. Done when the PR has the startup time of five openings of the release build and its size, next to RNF-PRF-01 and RNF-PRF-09, with the way they were measured. The gate comes in M0-6.
- [x] 5.4 (main thread) `openspec validate empty-app --strict` passes, and the PR says which task proved each scenario.
- [x] 5.5 (`reviewer`, step 8) Score the diff with the evidence of sections 1 to 3. Done with 11 of 14 or more and no zero.

## 6. GitHub

- [ ] 6.1 (main thread, **after the maintainer allows the push**) Push the branch and open the PR. Done when `just check` is green on GitHub, its log shows "E6 Code.app" built with its icon, and the run took less than its 15 minutes. If it took more than 10, say so in the PR: the limit or a cache is then a decision for the maintainer.

## 7. After the merge

- [ ] 7.1 (main thread) Archive the change and mark M0-4 done with the PR number in `docs/backlog.md`.
