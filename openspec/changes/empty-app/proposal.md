# Proposal

Story: **M0-4 Empty app**. Covers RNF-SEG-02 for the first window, and extends RNF-SEG-04, RNF-LIC-01 and RNF-MAN-01 to `apps/`. The look serves RNF-UX-02.

## Why

There is no app yet, so nothing after this story has a window to work in, and no gate looks at `apps/`. This change opens the first window in the approved look, with the least permission it can have, and makes `just check` cover it.

## What Changes

- `apps/desktop/`: a Tauri 2 app with React and Vite. One window, the `env` color, the name "E6 Code" in Instrument Sans, the icon from P0-6.
- `just dev` opens the app and reloads it. `just build` makes "E6 Code.app" and becomes a gate of `just check`, before `deps`.
- Clippy, ESLint, types, tests and `just deps` cover `apps/`.
- `just setup` checks for Xcode 26 or later.
- `deny.toml` and rule 7 of `AGENTS.md` accept `Unicode-3.0`.
- `assets/brand/app-icon-512.png`, a smaller copy that Tauri needs, and the font's notice in `THIRD-PARTY-NOTICES.md`.
- `.claude/settings.json`: one line each for `just dev` and `just build`.
- `AGENTS.md`, `README.md`, `docs/03`, `docs/05`, `docs/design/decisions.md` and `docs/backlog.md`: a few lines each.

An estimated 350 written lines, plus about 100 of the font's license and two lockfiles. It fits one PR. `Cargo.lock` goes from 1 to about 375 packages, and 213 of them reach the macOS build. Review the dependency table instead of the lockfile.

## Capabilities

### New Capabilities

- `desktop-app`: the window, its first frame, its icon and what its page may do.

### Modified Capabilities

- `developer-workflow`: adds the two commands that open and build the app. Four requirements change: "Setup asks before changing the machine", "Check runs every gate", "Check refuses unsafe shortcuts" and "Dependencies have an allowed license and a known source".

## Impact

First product code. The core does not exist yet, so the window talks to nothing.

| Dependency | Reason | Alternatives | License | Maintenance |
| --- | --- | --- | --- | --- |
| `tauri` 2.13.1, `tauri-build` 2.8.1 | The base chosen in `docs/03` | Electron: heavier, rejected there | Apache-2.0 or MIT | Active, 2026-12. Version 3 is in alpha |
| `@tauri-apps/cli` 2.13.1 | `just dev` and `just build` | The same tool from crates.io: a global install that each Mac compiles | Apache-2.0 or MIT | Active |
| `react`, `react-dom` 19.3.1 | The interface library chosen in `docs/03` | Plain HTML now, thrown away in M2 | MIT | Active, 2026-10-14 |
| `vite` 8.4.6, `@vitejs/plugin-react` 6.4.0 | Build and reload the page, as chosen in `docs/03`. Vitest already brings this Vite | Another bundler: a second one next to Vitest's | MIT | Active, 2026-12-24 and 2026-12-22 |
| `@types/react` 19.3.4, `@types/react-dom` 19.3.0 | Types, for development only | None | MIT | Active |
| Instrument Sans, one 30 KB file | The approved font | The npm package (ASSUMPTION 4) | OFL-1.1 | A file, nothing to update |
| Xcode 26 or later, a tool | Compiles the icon | A compiled icon in Git (ASSUMPTION 2) | Apple's, not distributed | Already on the GitHub runner |

## Out of scope

- The core (`e6d`), its WebSocket and starting it from the app: M1-2 and M2-4.
- Tokens, theme choice, languages, components and `packages/ui`: M2-1 to M2-3.
- Commit Mono: it comes with the first screen that shows code or, at the latest, with M2-1.
- Opening animation, menu bar icon, updater, notifications and window memory.
- A real signature and notarization, and any download: M12. The app here is signed only for the machine that built it.
- Automated tests of the window: M0-5. Startup and frame budgets as a gate: M0-6.

## Assumptions

Answer "all" or by number. The first five are hard to undo or change how you work; the others are details.

1. **The app's identifier is `com.e6code.desktop`.** It names the data folder, the Keychain items and the permissions macOS remembers. Reason: it follows the project's domain, and Tauri warns against `dev.e6code.app`, which `docs/03` has today, because macOS reads a folder that ends in `.app` as an application. Alternative: another name under `com.e6code`. Cost: after 1.0 it cannot change without leaving people's data behind.
2. **`just check` builds the app, and everyone who works here needs Xcode 26 or later.** `just setup` says how to install it and never installs it. Reason: a green Dependabot PR is merged without anyone opening the app, and Tauri has already broken this icon format once. Cost: 2 to 4 s more when nothing changed, an estimated 4 to 6 minutes in total on GitHub, and a large download for a contributor who only touches Rust. Alternatives: only `vite build` in the check, 1 s, which misses the icon and the bundle; or the compiled icon in Git, 4.6 MB, which needs no Xcode but can fall behind its source.
3. **`Unicode-3.0` joins rule 7 and `deny.toml`.** Reason: 19 crates that Tauri brings use it. It is permissive, like MIT, and only asks to keep the notice. Alternative: an exception for each of the 19 crates.
4. **The font is a file in the repository, with its notice.** `OFL-1.1` does not join rule 7. Reason: rule 7 is about packages, and this is one file that does not change. Its license allows shipping it inside the app, under FSL and later under Apache-2.0. Alternative: the npm package, which needs `OFL-1.1` in the list and brings updates with nothing for us.
5. **The window shows only "E6 Code", centered**, 15 px and weight 600, following the system theme, with the title bar over the page as in the approved screens. The whole background drags the window. Reason: anything more is thrown away in M2. Alternative: the logo, or an empty window that does not prove the font.

Details:

6. **Rust paints the window before showing it.** Reason: without this, the first 200 ms are white or gray. Cost: about 10 lines, and the two `env` colors are written twice until M2-1 generates them from the tokens.
7. **`Apache-2.0 OR MIT` is accepted by its exact text** for npm. Reason: Tauri's packages use it, and any other text stays refused. Cost: the next "A or B" is again a line for you to approve; some Tauri plugins write it the other way round.
8. **`just dev` opens only the app.** `e6d` joins in M1-2, where it is born. `AGENTS.md` says so.
9. **React and Vite enter now, pinned.** React lint rules, component tests and `packages/ui` wait for the first components. Reason: one `<h1>` gives them nothing to check.
10. **The macOS menu stays as Tauri makes it, in English.** Its translation joins the M2-2 line of the backlog. Cost: until then, a person with macOS in Portuguese sees an English menu. Nothing is distributed before that.
11. **No permanent test of the permissions now.** The proof is a probe that runs once in the built app and that `security` reviews. The permanent test joins the M0-5 line of the backlog, because M0-5 is what makes the real app testable.
12. **The backlog gets a line in M12: the app we distribute carries the licenses of what is inside it.** Reason: the font and the crates require it, and no story says so today.
