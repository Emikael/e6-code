# BD-008: third-party notices

Version 1. Rules: [clean-room rules](../clean-room-rules.md), "Dependency licences", which says to ship the notices of
every allowed licence. Design: none; this slice changes no screen. Feature: the licence notices of what the app ships.

## Goal

The app carries the licence notices of everything it ships, in one file that is generated from the resolved
dependencies and never written by hand. A check fails whenever that file and what ships disagree. Where this
description and the clean-room rules disagree, the rules win; tell the Manager.

## What ships

- **Rust crates:** every crate compiled and linked into the app, for the macOS build that `pnpm bundle` makes. A crate
  that only runs while the app is built, such as a build-script dependency or a procedural macro and what only it uses,
  isn't linked and doesn't count. A crate used both ways counts.
- **The Rust standard library,** which is compiled into the app.
- **npm packages:** every production package, that is the ones `dependencies` brings in, with their own dependencies.
- **The page's build tool,** when it writes code of its own into the built page.
- **CC-BY-4.0 data packages:** every npm package under CC-BY-4.0, dev-only ones too, because the licence policy puts
  their attribution in the notices.
- E6 Code's own crates and packages don't count.

## What the notices file holds

- **Place.** `src-tauri/THIRD-PARTY-NOTICES.txt`, in the app bundle's resources, as now. It stays the only notices file
  the app ships.
- **One entry per shipped package and version,** with its name, its version, its licence as its manifest declares it,
  where its source can be found, and its licence text. Where its source can be found is the repository its manifest
  names, else its page on its registry. For an MPL-2.0 package, that is where its source code can be obtained, as
  that licence asks.
- **The package's own text.** Every licence file the package ships (LICENSE, LICENCE, COPYING, UNLICENSE and the like,
  in any case and with any suffix), byte for byte. For "A OR B", every licence file it ships, not one picked. When the
  package ships a NOTICE file, its text too.
- **No licence file.** Some shipped crates carry no licence file. Their entry holds the standard text of the licence E6
  Code takes them under (for "A OR B", one allowed side, which the entry names), from a copy that the lockfiles or the
  Rust toolchain pin, never fetched from the web or typed by hand, and carrying no other package's copyright line. It
  names the authors the manifest lists as the holders, or says it lists none, and says the package carries no licence
  file.
- **The Rust standard library's entry** holds the licence and copyright files the pinned toolchain ships.
- **Identical texts** may be printed once, with every package that uses them named above the text.
- **The same file every time.** The entries are in a fixed order. The same lockfiles and toolchain give the same file,
  byte for byte, on any Mac and offline.
- **The first line** says that E6 Code includes the third-party software below and that each part keeps its own
  licence.

## What the app guarantees

- **Generated.** One command writes the file from the resolved dependencies, offline. Nobody edits it by hand.
- **Checked.** `pnpm check`, and so CI, fails when the committed file differs from what that command would write: a
  shipped package with no entry, an entry for a package that no longer ships, a version that changed, or a hand edit.
  The message names the package and the command that fixes it.
- **The built app carries the same file.** The bundle check fails when the notices file inside the built app differs
  from the repository's, byte for byte.
- **Offline.** Neither the command nor the checks make a network request.
- **Allow or deny stays where it is.** The licence check still decides which licences are allowed. This slice adds the
  notices beside it and changes no licence rule.

## Changes to earlier slices

- **BD-003 and BD-005:** the notices file stays where BD-003 put it and BD-005 kept it, but is generated, not written
  by hand. Their tests keep passing: Phosphor's own licence text is in it, it ships in the bundle's resources, and it
  is the only copy.
- **BD-000:** `pnpm check` gains the notices check, and the bundle check gains the comparison of the built app's file.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it (live). For a live criterion, the pull request
says how it was tried.

1. (test) The notices file has exactly one entry for each shipped Rust crate and npm package, at the version that
   ships, one for each CC-BY-4.0 npm package, and none for anything else: no build-only crate, no other dev-only
   package, and none of E6 Code's own.
2. (test) Each entry holds every licence file and NOTICE file its package ships, byte for byte, and where its source
   can be found. An MPL-2.0 entry names where its source code can be obtained.
3. (test) A shipped crate with no licence file has the standard text of the licence E6 Code takes it under, names the
   side it took for "A OR B", carries no other package's copyright line, lists the authors from its manifest or says
   there are none, and says the crate carries no licence file.
4. (test) The Rust standard library has an entry with the licence and copyright files of the pinned toolchain.
5. (test) The command gives the same bytes when run twice and from a fresh clone, with no network.
6. (test) The check fails, naming the package and the fixing command, when a shipped dependency is added, removed or
   changes version without the file being written again, and when the file is edited by hand. It passes on the branch.
7. (test) The bundle check fails when the built app's notices file differs from the repository's, and passes on the
   app that `pnpm bundle` builds.
8. (test) The earlier notices tests pass unchanged: Phosphor's own licence text is in the file, the file ships in the
   bundle's resources, and it is the only copy.
9. (live) The pull request gives the counts: shipped crates, npm packages, entries with no licence file of their own,
   and MPL-2.0 entries, and lists the packages with no licence file.
10. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
11. `docs/provenance/BD-008.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0009-third-party-notices.md`, with a short reason each. The maintainer approves them in
review.

- How the shipped crates and packages are listed, and how build-only crates are told apart.
- Where the standard licence texts come from for packages with none of their own.
- How the entries are laid out, ordered and grouped.
- How the command and the checks join `pnpm check` and the bundle check.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- A way to read the notices inside the app, such as an About or Acknowledgements screen.
- Builds other than the one `pnpm bundle` makes, such as Intel Macs or other platforms.
- Fonts, images and other assets from third parties: the app ships none today. A slice that adds one adds its notice.
- What macOS itself provides, such as WebKit and the system frameworks, which the app uses but doesn't ship.
- Any change to the licence policy.
