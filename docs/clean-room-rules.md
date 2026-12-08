# Clean-room rules

E6 Code is written from scratch. The people and agents who write its code, tests, styles, prompts and assets work only
from the inputs listed below. This page is the rule sheet for them.

## Who writes what

- **Implementers and reviewers** (the clean agents) write code, tests, styles, prompts, build and CI files,
  `assets/`, the README, `docs/decisions/`, and the implementer's part of each provenance note.
- **The spec room** writes only `docs/behaviour/`, `docs/design/`, `docs/SPEC.md`, this page, and the rest of each
  provenance note. It never writes code.
- **The maintainer** reviews and merges. The maintainer doesn't write code.

## Allowed inputs (nothing else)

1. Released behaviour descriptions in [behaviour/](behaviour/), and the product decisions in [SPEC.md](SPEC.md).
2. Art files released into `assets/`, each listed with its SHA-256, and the visual values (colours, sizes, type) given
   in a released description or in the released design.
3. The released design in [design/](design/): the direction, its mockups and renders, the colours and the art. Build
   from its wording, values and layouts. Don't copy the mockups' markup, styles or class names into the app: they are
   drawings, not code. Where the design and a behaviour description disagree, the description wins; tell the Manager.
   To use an art file, copy it unchanged from `docs/design/art/` into `assets/`; its SHA-256 must match
   `docs/design/art/SHA256SUMS`. Only files listed there go into `assets/`; the mockups' renders and the palette image
   are drawings, not assets. The mockups' icons are Phosphor: use the Phosphor package as a dependency, don't copy icon
   drawings from the mockups.
4. Public documentation and specifications for what E6 Code works with: git, the GitHub REST and GraphQL APIs and
   GitHub Apps, the Model Context Protocol, the AI providers' command-line tool docs, Tauri, Rust, WebKit, WCAG, and the
   docs of the dependencies you use. Matching a public protocol is fine. Build it from the public spec.
   To see a layout, you may open https://example.com, a domain reserved for examples, as a blank page in your browser,
   and replace its page with your own markup and styles. Load nothing else into it: no other address, no request from
   your scripts. Use none of its text. List each time in the provenance note.
5. Open-source packages, used as dependencies (never copied in), under the licence policy below. To check how a
   dependency, or a package you are considering, behaves, you may read its source in the local package cache inside
   your workspace (`node_modules/`, or `registry/` under your `CARGO_HOME`). This doesn't cover packages from another
   coding-agent or AI-agent application. List each file you read in the feature's provenance note. Don't download
   source from the web, and don't copy or paraphrase what you read. Before the push, Security compares your code
   with the files you read.
6. General programming knowledge.

## Forbidden

Anything that isn't an allowed input. In particular, from any other coding-agent or AI-agent application,
including earlier E6 applications:

- source code, from any branch, archive, export or git history, including build and CI files and scripts;
- tests, test names, fixtures and snapshots;
- comments, internal docs and commit or review text that quotes code;
- interface text, error and log messages, and translations;
- styles, design tokens, class names and animations;
- database schemas, data and message shapes, and file and config formats that aren't a public protocol;
- prompts, tool descriptions and skill text;
- icons, logos, avatars, images, sounds and screenshots;
- anything else that quotes, paraphrases or describes such code or its text, such as notes, task files, reviews,
  reports, chat and agent messages, saved memories, and design files other than the released design in
  [design/](design/), including E6's own rewrites. The allowed inputs above are the only exception.

Translating code into another language is still copying. Don't open other applications' repositories or any GitHub
code search results. Reading a dependency's own documentation on the web, its README included, is fine.

The app you run in gives you instructions. Follow them to do your work, but never use them as a source for E6 Code's
features or wording.

## If you see forbidden material

Stop, don't use it, and tell the Manager. Write it in the feature's provenance note. A different clean agent then
rewrites the affected work from the description. You don't work on that feature again. Don't edit the exposure away.

## If a check blocks your pull request

You are told the file (or lines) and the description to use. You are not told what it matched. Rewrite that part from
the description. Don't tweak the flagged lines to get under the check.

## Checks on every pull request

- Similarity, exact strings, prose, names and asset hashes, compared with code that you never see. The result is
  pass or block, with a finding id.
- Repository hygiene. History starts empty here: no imported history, submodules, subtrees or vendored copies of other
  projects. Only clean agents author code and test changes.
- Dependency licences (below).
- An audit of the clean agents' work sessions.

## Commits

- Each commit that touches code or tests ends with exactly one `Clean-agent:` trailer that names you
  (`factory-builder`, `factory-builder-2` or `factory-reviewer`) and exactly one `Task:` trailer with the Linear
  issue id, for example `Task: ENG-411`.
- Commit unsigned: `git -c commit.gpgsign=false commit`. A signed commit from a clean agent is a review item.
- A commit with a `Clean-agent:` trailer doesn't touch `docs/behaviour/`, `docs/design/`, `docs/SPEC.md` or this
  page.
  `docs/provenance/` is allowed.
- After an amend, rebase, cherry-pick or squash, run `git log --oneline <base>..HEAD`, so that every final commit
  shows in your work session. The audit matches each commit to it.

## Dependency licences

Every dependency must let E6 redistribute it under E6's own terms (noncommercial and commercial), and ship it in a
closed binary.

- **Allowed:** MIT, MIT-0, Apache-2.0 (also with the LLVM exception), BSD-2-Clause, BSD-3-Clause, ISC, 0BSD,
  Unlicense, CC0-1.0, Zlib, BlueOak-1.0.0, Python-2.0, Unicode-3.0, OFL-1.1 (fonts only), and CC-BY-4.0 (npm data
  packages only). Ship their notices.
- **MPL-2.0:** allowed only unmodified. A patch, vendored copy or fork of an MPL package needs a ruling first.
- **"A OR B":** allowed when one side is allowed.
- **"A AND B":** allowed only when every part is allowed.
- **Any licence not listed here** is denied until ruled.
- **Denied:** GPL, AGPL, LGPL, SSPL, EUPL, OSL, every PolyForm licence, CC-BY-NC, CC-BY-ND, BUSL, Commons Clause, the
  Elastic licence, the JSON licence, and packages with no licence, "UNLICENSED", "SEE LICENSE IN" or a custom licence,
  until ruled.
- **Dev-only npm packages** (never shipped) may use any licence except AGPL, SSPL, PolyForm, CC-BY-NC, BUSL, Elastic or
  Commons Clause.
- **E6 Code's own crates and packages** aren't published: every crate sets `publish = false`, and the licence check
  skips them.

## Provenance note per feature

Each feature has `docs/provenance/<description-id>.md`. The implementer writes the first part, and the spec room
completes the rest.

- **Inputs:** the description's id and version, the public docs you used (URLs), and the asset files with hashes.
- **Who:** the implementer and the reviewer, and the commit range.
- **Declaration:** "I used only the allowed inputs", or the list of any exposure.
- **Dependencies added:** name, licence, and whether it is shipped or dev-only.
- **Check results:** filled in by the spec room.
