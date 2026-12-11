# 0009: Third-party notices

Status: approved by the maintainer on 2026-12-11, with open questions 1 to 4 as built and question 5 added in round 2:
pnpm stops instead of installing. BSL-1.0 added in round 2. Task ENG-420, for
[BD-008](../behaviour/BD-008-third-party-notices.md) version 1, on `main` at `a2f36a8`.

This slice adds one dev-only npm package, spdx-license-list, for the standard licence texts. Nothing new ships.
`pnpm notices` (`scripts/notices.ts`) writes `src-tauri/THIRD-PARTY-NOTICES.txt`; `pnpm check:notices` checks it.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the shipped list is made, and how build-only crates are told apart | **Crates:** `cargo tree --frozen -p e6-code --target aarch64-apple-darwin --features tauri/custom-protocol -e normal,no-proc-macro`, the build `pnpm bundle` makes (`tauri build` runs `cargo build` with that feature, seen in its verbose log). Normal edges leave out build scripts' and tests' dependencies; `no-proc-macro` leaves out procedural macros and what only they use. A crate reached both ways is listed. `cargo metadata --frozen --filter-platform aarch64-apple-darwin` gives each crate's licence, repository, authors and folder; E6 Code's own crates are left out. **npm:** `pnpm licenses list --prod`, plus from `--dev` every CC-BY-4.0 package and rolldown, the page's build tool (below). **The second listing:** the linker's. A release build with `-- --print link-args` names 133 crates' libraries, besides the standard library's 19. The tree lists 135: the same 133 and two that cargo builds but rustc never loads, miniz_oxide 0.8.9 (png 0.18.1 declares it and names it only in a comment) and adler2 2.0.1 (miniz_oxide 0.9.1 declares it, but with its `simd` feature, which is on, uses simd-adler32). | — (cargo and pnpm) | Dev-only | cargo's own resolver, per target and with the features that are on, offline. It runs in seconds, so `pnpm check` can run it. | `cargo metadata`'s resolve graph: it ignores which features are on for which use, and gives 190 crates plus 53 build-only, among them selectors, objc2-core-graphics and objc2-io-surface, which aren't linked. The linker's list: needs a release build for every check. cargo-about or cargo-deny's list: a new tool, not in the caches. |
| Where the standard texts come from | A crate with no licence file gets the text of `licenses/<id>.json` (`licenseText`) from spdx-license-list 6.12.0, as it is, with its placeholders. **The side:** a single licence as it is; for an "A OR B" of plain licences, MIT when it is offered; anything else stops the command, naming the crate. **The holders:** the authors the manifest lists, else "its manifest lists no authors". **Experiment:** the pinned toolchain's `share/doc/rust/licenses/` has 12 texts but no BSD-3-Clause, MPL-2.0 or Zlib, so it covers 11 of today's 12 such crates (not alloc-stdlib) and 13 of the 15 the task message names (not alloc-stdlib, nor selectors, under MPL-2.0). spdx-license-list has all five licences those crates declare, read offline from `node_modules`; its only copyright lines are placeholders such as `<year> <copyright holders>`. | spdx-license-list 6.12.0 (CC0-1.0) | Dev-only | It covers every case offline, the lockfile pins it, and it carries no package's copyright line. | The toolchain's texts: no BSD-3-Clause. Another crate's licence file: it carries that crate's copyright line. Typing or fetching the text: BD-008 forbids both. |
| Layout, order and grouping | The first line, then a line saying that parts with the same licence text are named together. Then sections, each after a rule of 80 `=`: the first line of each package that ships the same set of files (same names, same bytes), as `name version, Rust crate`, `Rust toolchain` or `npm package`, with its indented `Licence:` and `Source:` lines (and, for MPL-2.0 or no licence file, the lines BD-008 asks for); a blank line; then each file as `--- name ---` and its bytes, with a line end added when the file has none. Files are sorted by name. Sections follow their first package: crates, the toolchain, npm packages, each by name and version in code-unit order. | — | Shipped (the file) | One copy of each identical set, as BD-008 allows: 82 sections for 143 entries, 2.37 MB, against 2.78 MB with one section each. Byte for byte, the same on any machine and locale. | One section per package: 0.4 MB more. Grouping each file on its own: a package's texts would be scattered across the file. Sorting by locale: differs between Macs. |
| A `pnpm` script with `node_modules` out of date | `verifyDepsBeforeRun: error` in `pnpm-workspace.yaml`. Before `pnpm run` or `pnpm exec`, when `node_modules` doesn't match `package.json` and the lockfile, pnpm 12.25.1 stops with `ERR_PNPM_VERIFY_DEPS_BEFORE_RUN` and "Run "pnpm install""; up to date, the script runs as before. pnpm passes `pnpm_config_verify_deps_before_run=false` to what it runs, so the `pnpm check:*` scripts inside `pnpm check` don't check again. **Experiment,** every proxy at a closed port: with the default, `install`, and `package.json` changed by hand, pnpm tried the registry, warned when it failed, and ran the script anyway. pnpm 12.25.1 ignores the setting in `.npmrc` and in `package.json`'s `pnpm` field: `pnpm config get` gives `undefined`, and pnpm tries to install, as with the default. | — (pnpm) | Dev-only | BD-008's "Offline": neither the command nor the checks make a network request. pnpm 12 reads only auth, registry, TLS, proxy and local-address settings from `.npmrc`. | The default, `install`: reaches the registry. `warn` or `false`: run the script on packages that don't match the lockfile. |
| The standard library's licences with no text in the toolchain | The entry goes without the texts of BSL-1.0, LGPL-2.1-or-later, MPL-2.0, Unlicense and Zlib, which the pinned toolchain doesn't ship (`STD_WITHOUT_TEXT` in `scripts/notices.ts`). Any other licence its `License:` lines name with no text in `licenses/` stops the command, naming the licence and this decision. "A/B" in a `License:` line reads as A OR B, as in "MIT/Apache-2.0" and "Unlicense/MIT". | — | Shipped (the file) | The maintainer's "as is" (question 3). A toolchain that names a new licence stops the command, so the list changes only by a decision. | Leaving out every missing text without a word, as round 1 did: a new licence would pass unseen. |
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
  BSD-2-Clause, LLVM-exception, MIT and Unicode-3.0. The others are in the list above. Both come with the `rustc`
  component, which the `minimal` profile installs, so CI's toolchain has them.
- **An npm package with no licence file** stops the command; only crates have a rule for that. None does today.

## The maintainer's answers, 2026-12-11

1. **miniz_oxide 0.8.9 and adler2 2.0.1,** listed by cargo but not by the linker: keep their entries.
2. **Vite:** rolldown's entry only; no entry for Vite or for the native binding.
3. **The standard library's texts:** as is. BSL-1.0, which the question missed, appears only in "Apache-2.0 OR
   BSL-1.0", beside a text the toolchain ships; round 2 lists it with the others.
4. **The target:** Apple-silicon macOS only.
5. **Added in round 2:** a `pnpm` script with `node_modules` out of date stops with an error instead of installing.

## Sources

- [BD-008](../behaviour/BD-008-third-party-notices.md) and the [clean-room rules](../clean-room-rules.md).
- cargo's and pnpm's output, offline, and the toolchain's `lib/rustlib/manifest-rustc`.
- pnpm's [settings page](https://pnpm.io/settings) and its
  [`verifyDepsBeforeRun`](https://pnpm.io/settings/build#verifydepsbeforerun) entry.
- The files read in the caches, listed in the [provenance note](../provenance/BD-008.md).
