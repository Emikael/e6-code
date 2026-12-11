# 0009: Third-party notices

Status: proposed, for the maintainer's approval. Task ENG-420, for [BD-008](../behaviour/BD-008-third-party-notices.md)
version 1, on `main` at `a2f36a8`.

This slice adds one dev-only npm package, spdx-license-list, for the standard licence texts. Nothing new ships.
`pnpm notices` (`scripts/notices.ts`) writes `src-tauri/THIRD-PARTY-NOTICES.txt`; `pnpm check:notices` checks it.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the shipped list is made, and how build-only crates are told apart | **Crates:** `cargo tree --frozen -p e6-code --target aarch64-apple-darwin --features tauri/custom-protocol -e normal,no-proc-macro`, the build `pnpm bundle` makes (`tauri build` runs `cargo build` with that feature, seen in its verbose log). Normal edges leave out build scripts' and tests' dependencies; `no-proc-macro` leaves out procedural macros and what only they use. A crate reached both ways is listed. `cargo metadata --frozen --filter-platform aarch64-apple-darwin` gives each crate's licence, repository, authors and folder; E6 Code's own crates are left out. **npm:** `pnpm licenses list --prod`, plus from `--dev` every CC-BY-4.0 package and rolldown, the page's build tool (below). **The second listing:** the linker's. A release build with `-- --print link-args` names 133 crates' libraries, besides the standard library's 19. The tree lists 135: the same 133 and two that cargo builds but rustc never loads, miniz_oxide 0.8.9 (png 0.18.1 declares it and names it only in a comment) and adler2 2.0.1 (miniz_oxide 0.9.1 declares it, but with its `simd` feature, which is on, uses simd-adler32). | — (cargo and pnpm) | Dev-only | cargo's own resolver, per target and with the features that are on, offline. It runs in seconds, so `pnpm check` can run it. | `cargo metadata`'s resolve graph: it ignores which features are on for which use, and gives 190 crates plus 53 build-only, among them selectors, objc2-core-graphics and objc2-io-surface, which aren't linked. The linker's list: needs a release build for every check. cargo-about or cargo-deny's list: a new tool, not in the caches. |
| Where the standard texts come from | A crate with no licence file gets the text of `licenses/<id>.json` (`licenseText`) from spdx-license-list 6.12.0, as it is, with its placeholders. **The side:** a single licence as it is; for an "A OR B" of plain licences, MIT when it is offered; anything else stops the command, naming the crate. **The holders:** the authors the manifest lists, else "its manifest lists no authors". **Experiment:** the pinned toolchain's `share/doc/rust/licenses/` has 12 texts but no BSD-3-Clause, MPL-2.0 or Zlib, so it covers 11 of today's 12 such crates (not alloc-stdlib) and 13 of the 15 the task message names (not alloc-stdlib, nor selectors, under MPL-2.0). spdx-license-list has all five licences those crates declare, read offline from `node_modules`; its only copyright lines are placeholders such as `<year> <copyright holders>`. | spdx-license-list 6.12.0 (CC0-1.0) | Dev-only | It covers every case offline, the lockfile pins it, and it carries no package's copyright line. | The toolchain's texts: no BSD-3-Clause. Another crate's licence file: it carries that crate's copyright line. Typing or fetching the text: BD-008 forbids both. |
| Layout, order and grouping | The first line, then a line saying that parts with the same licence text are named together. Then sections, each after a rule of 80 `=`: the first line of each package that ships the same set of files (same names, same bytes), as `name version, Rust crate`, `Rust toolchain` or `npm package`, with its indented `Licence:` and `Source:` lines (and, for MPL-2.0 or no licence file, the lines BD-008 asks for); a blank line; then each file as `--- name ---` and its bytes, with a line end added when the file has none. Files are sorted by name. Sections follow their first package: crates, the toolchain, npm packages, each by name and version in code-unit order. | — | Shipped (the file) | One copy of each identical set, as BD-008 allows: 82 sections for 143 entries, 2.37 MB, against 2.78 MB with one section each. Byte for byte, the same on any machine and locale. | One section per package: 0.4 MB more. Grouping each file on its own: a package's texts would be scattered across the file. Sorting by locale: differs between Macs. |
| How the command and the checks join `pnpm check` and the bundle check | `pnpm check` runs `pnpm check:notices` (`node scripts/notices.ts --check`) after the type check. It writes nothing; it fails with `ships, but has no entry: …`, `version changed: …`, `no longer ships, but has an entry: …`, or for a hand edit the entry it falls in, then "Run `pnpm notices` to write it again." `scripts/check-bundle.ts` also compares the app's `Contents/Resources/THIRD-PARTY-NOTICES.txt` with the repository's, byte for byte. cargo runs with `--frozen` and `CARGO_NET_OFFLINE`; pnpm reads `node_modules`. | — | Dev-only | CI already runs `pnpm check` and the bundle check, so a lockfile change without the notices fails there. | A Vitest test only: `pnpm check` wouldn't run it. Writing the file during the build: changes would never be reviewed. |

## Smaller choices

- **Licence files:** files at the top of the package's folder, not hidden, whose name contains `licence` or `license`
  or starts with `copying`, `unlicense`, `copyright` or `notice`, in any case. A package with only a copyright or
  NOTICE file counts as having no licence file. No crate or npm package ships a NOTICE file today.
- **Where the source can be found:** the manifest's repository as a link (`git+` dropped, `git://` read as
  `https://`, npm's `owner/repo` as GitHub), else the registry page of that version. An MPL-2.0 entry adds the
  crates.io (or npmjs.com) page of the version, whose download is the source. option-ext 0.2.0 is the only one today.
- **The page's build tool:** the built page starts with module helpers and a module-preload snippet that no source
  file holds. Their text is in `@rolldown/binding-darwin-arm64` 1.3.4, the native part of rolldown, which Vite builds
  with; the binding ships no licence file. The entry is rolldown 1.3.4's, with its `LICENSE` and
  `THIRD-PARTY-LICENSE`. A helper for private fields comes from the tslib copy inside `@tauri-apps/api`, a production
  package already listed.
- **The standard library:** `rustc --version` must match `rust-toolchain.toml`'s channel. The entry holds
  `COPYRIGHT-library.html` and the texts in `licenses/` of the licences its `License:` lines name: Apache-2.0,
  BSD-2-Clause, LLVM-exception, MIT and Unicode-3.0. Both come with the `rustc` component, which the `minimal` profile
  installs, so CI's toolchain has them.
- **An npm package with no licence file** stops the command; only crates have a rule for that. None does today.

## Open questions for the maintainer

1. **Two crates cargo lists but the linker doesn't:** miniz_oxide 0.8.9 and adler2 2.0.1 have entries. Keep them, on
   the safe side, or drop them by a rule?
2. **Vite:** the page's helpers are rolldown's. Does Vite, or the binding with no licence file, need an entry too?
3. **The standard library's texts:** its `License:` lines also name LGPL-2.1-or-later, MPL-2.0, Unlicense and Zlib,
   whose texts the toolchain doesn't ship. `COPYRIGHT-library.html` is 1.5 MB, two thirds of the file.
4. **The target** is fixed to Apple-silicon macOS, the build `pnpm bundle` makes on CI. Another build would need its
   own list (BD-008, "Not in this slice").

## Sources

- [BD-008](../behaviour/BD-008-third-party-notices.md) and the [clean-room rules](../clean-room-rules.md).
- cargo's and pnpm's output, offline, and the toolchain's `lib/rustlib/manifest-rustc`.
- The files read in the caches, listed in the [provenance note](../provenance/BD-008.md).
