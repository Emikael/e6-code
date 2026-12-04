# BD-007: the branch line and the remote

Version 1. Spec: [Core flows](../SPEC.md#core-flows-release-1) 1 and [Platform](../SPEC.md#platform). Design:
[direction A](../design/DIRECTION.md) §3 (dock items, narrow windows), §4 (screen 0; "Phase 2 build"), §6 (Dock ·
repository item, Dock · open space, Space header) and §8 (accessibility). Feature: each repository's branch and remote.

## Goal

The dock shows the branch each repository is on, and the space header shows its remote. The app only reads. Where this
description and the design disagree, this description wins; tell the Manager.

This slice builds on BD-004 and is built after it. It doesn't wait for BD-006; see "Built beside BD-006".

## What the user sees

- **The branch line.** Every dock item, the open one too, shows the repository's current branch under its name, in the
  monospace font and the secondary text role.
- **Narrow windows.** Below 1120 px, the branch is in the glyph's tooltip and VoiceOver label, with the name.
- **No branch to show:**
  - a detached checkout shows the short commit id;
  - a repository with no commit shows the branch's name;
  - when the git information can't be read, there is no branch line, and the header shows the folder's path.
- **Outside changes.** When the branch is changed outside E6 Code, in Terminal for example, the line follows without a
  restart: when the window gets focus, and within 5 seconds while it has focus.
- **Long branch names** are shortened, and the full name is in the tooltip and the VoiceOver label.
- **The header's second line** shows the remote when the repository has one, and the folder's path when it has none.
  With several remotes it is the one named origin, else the first. A GitHub remote shows as "owner/name", as design
  screen 0 draws it; any other shows its host and path.

## What the app guarantees

- **Reading only.** Reading a branch or a remote writes nothing into the folder or its git data, and runs no program
  that the folder or its git settings name.
- **Local only.** The branch and the remote are read from the folder. Nothing here makes a network request.
- **No secrets shown or kept.** A user name, password or token inside a remote's address is never shown, spoken,
  logged or stored.
- **Nothing new stored.** This slice stores no new data.
- **The window stays usable** while git information is read. A slow or failing repository doesn't hold up the others.
- **VoiceOver.** A dock item reads its name and its branch, as in design §8's "docs-site, on main". "Nothing waits" is
  left out until statuses exist.

## Changes to earlier slices

- **BD-003:** dock items gain the branch line.
- **BD-004:** the header's second line shows the remote when there is one, and a dock item reads its branch after its
  name.

## Built beside BD-006

Neither this slice nor BD-006 (removing a repository, and missing folders) waits for the other.

- **Meeting points.** The slice that merges second makes these true and tests them:
  - A repository whose folder is missing, or that macOS refuses to the app, shows BD-006's words, "Folder not found" or
    the access message, where the branch line would be.
  - In a narrow window, its glyph's tooltip and VoiceOver label carry those words instead of a branch, with the name.
  - Its header shows the folder path.
  - When the folder is back, the branch line returns at BD-006's next folder check or BD-007's next branch read,
    whichever comes first.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried.

1. (test) Each item shows its repository's current branch. After the branch is changed outside the app, the line shows
   the new one without a restart: when the window gets focus, and within 5 seconds while it has focus.
2. (test) A detached checkout shows the short commit id, and a repository with no commit shows the branch's name. When
   the git information can't be read, there is no branch line and the header shows the folder's path.
3. (test) A long branch name is shortened, with the full name in the tooltip and the VoiceOver label. Below 1120 px, the
   glyph's tooltip and VoiceOver label hold the name and the branch. No dock item says "nothing waits".
4. (test) A GitHub remote shows in the header as "owner/name", another one as host and path, and a repository with no
   remote shows its folder path. With several remotes the one named origin shows, else the first.
5. (test) With a remote address that holds a user name and a token, neither appears on screen, in a spoken label, in
   stored data or in anything the app writes.
6. (test) Reading branches and remotes leaves each folder and its git data byte for byte unchanged, and a repository
   whose hooks and git settings name a program that would leave a mark leaves no mark.
7. (test) While one repository's git information is slow to read or fails, the window stays usable and the other
   repositories show theirs.
8. (live) The pull request has screenshots of the dock and the space header, with branch lines and a remote, at
   1440 × 900 in dark and in light, below 1120 px, and at the minimum size.
9. (live) VoiceOver reads each dock item's name and branch.
10. (live) No network request leaves the app while branches change and remotes are read.
11. (test) If BD-006 is already merged: the meeting points above hold.
12. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
13. `docs/provenance/BD-007.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0008-branch-and-remote.md`, with a short reason each. The maintainer approves them in
review.

- How the branch and the remote are read, and how outside changes are noticed.
- How a GitHub remote is recognised, and how an address is reduced to what is shown.
- Where a long branch name is shortened.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- Switching, creating or deleting branches, and any other git action.
- Changed files, commits ahead or behind, status badges and pull requests.
- What the five places hold.
