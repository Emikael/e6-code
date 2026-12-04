# BD-006: remove a repository, and missing folders

Version 1. Spec: [Core flows](../SPEC.md#core-flows-release-1) 1 and [Platform](../SPEC.md#platform). Design:
[direction A](../design/DIRECTION.md) §3 (dock items, repository colours, narrow windows), §4 ("Phase 2 build", with
"Remove a repository"), §6 (Dock, Dock · repository item, Repository glyph), §8 (accessibility) and §9 (copy). Feature:
removing a repository, and showing one whose folder is gone.

## Goal

The user can take a repository out of E6 Code, and nothing happens to its folder. A repository whose folder is gone says
so, and the app never drops it on its own. Where this description and the design disagree, this description wins; tell
the Manager.

This slice builds on BD-003 and is built after it. It doesn't wait for BD-004 or BD-007; see "Built beside BD-004" and
"Built beside BD-007".

## What the user sees

### Missing folders

- A repository whose folder has been moved or deleted stays in the dock. Its item shows "Folder not found" under the
  name, with an icon. It is never shown by colour alone (design §8), and VoiceOver reads it.
- A folder that is still there but that macOS now refuses to the app says that macOS denied access, instead of "Folder
  not found".
- In a narrow window, "Folder not found", or the access message, is in the glyph's tooltip and VoiceOver label.
- The app checks the folders at start, when the window gets focus, and when an item or its menu is opened.
- The app never removes such a repository on its own. If the folder is back at its place, the repository is shown as
  before, with the same colour and position.

### Removing a repository

Build it as design §4, "Remove a repository", says, with its words:

- **Two ways in:** a right-click on a dock item, and, for the open repository, a **Repository** menu in the menu bar.
  Both hold **Show in Finder** and **Remove from E6 Code…**. Neither has a shortcut. With no repository open, the
  Repository menu's items are off.
- **Confirm:** a native macOS alert with the design's title and text, and Remove and Cancel. Cancel is the default;
  Return and Esc cancel.
- **After Remove:** the item goes, and its colour is free for the next repository added. If it was the open one, the
  next item in the dock opens, or the one above if it was last, and focus moves to it. If it was not the open one, the
  open one stays as it is, with focus on it. If it was the only one, first run shows. VoiceOver announces the removal.
  It stays removed after a restart.
- **Adding it again** later is a new add: it gets its colour as any new repository does.
- **Show in Finder** opens a Finder window with the folder selected. For a missing folder it is off and says "Folder not
  found". For a folder that is there but that macOS refuses to the app, it is on and selects the folder. Remove still
  works.
- **If removing can't be saved,** the design's alert says so, and the item stays.

## What the app guarantees

- **The folder is the user's.** Checking a folder, showing it in Finder and removing a repository write nothing into the
  folder or its git data, and never delete or move anything on the disk.
- **Nothing from the folder runs.** Checking, showing or removing a repository runs no program that the folder or its
  git settings name, such as a hook, a filter or a helper.
- **Local only.** None of this makes a network request or changes anything on GitHub.
- **Remembered.** A removal is kept between runs, under BD-001's guarantees: saves are all or nothing, unreadable data is
  set aside, and newer data is left alone.

## Changes to earlier slices

- **BD-002:** the menu bar gains the Repository menu. If BD-004 added that menu first, these items join it.
- **BD-003:** dock items gain the missing state and the right-click menu. Repositories can be removed, which frees their
  colour, and removing the only one brings first run back.
- **BD-005:** removing the open repository while Settings is open keeps Settings open and updates its back button: it
  carries the name of the repository that opens next, or "Back" with none left. Whichever of BD-005 and this slice
  merges second makes this true and tests it.

## Built beside BD-004

Neither this slice nor BD-004 (the repository dock and places) waits for the other.

- **Meeting points.** The slice that merges second makes these true and tests them:
  - The menu bar has one Repository menu, holding the items of both slices.
  - The right-click menu of a dock item works on the open card too.
  - Removing the open repository shows the space of the one that opens next, on Overview. Removing the only one shows
    first run.
  - When the open repository's folder is missing, the header shows the folder path, and every place says that the folder
    isn't found.

## Built beside BD-007

Neither this slice nor BD-007 (the branch line and the remote) waits for the other.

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

1. (test) With a repository's folder moved or deleted, its item shows "Folder not found" under the name with an icon,
   "Show in Finder" is off and says "Folder not found", and Remove works. With the folder put back, the item is as
   before, with the same colour and position.
2. (test) A folder that exists but that the app is refused says that macOS denied access, not "Folder not found".
3. (test) The missing state is brought up to date at start, when the window gets focus, and when the item or its menu is
   opened. No repository is removed without the user's confirmation.
4. (test) Below 1120 px, a missing repository's glyph has "Folder not found" in its tooltip and VoiceOver label, and a
   refused one has the access message there.
5. (test) Both entry points open the confirmation. Cancel, Return and Esc change nothing.
6. (test) After Remove, the item stays gone after a restart, the folder and its git data are byte for byte unchanged,
   and the colour is free for the next repository added. A repository whose hooks and git settings name a program that
   would leave a mark leaves no mark when it is removed.
7. (test) Removing the open repository opens the next item, or the one above for the last item, and moves focus there.
   Removing another one leaves the open one as it is, with focus on it. Removing the only one shows first run.
8. (test) With no repository open, the Repository menu's items are off.
9. (test) When the removal can't be saved, the alert shows and the item stays, also after a restart.
10. (live) "Show in Finder" selects the folder in Finder, also a folder that exists but that the app is refused, where it
    is on. The confirmation is a native alert, and VoiceOver announces the removal.
11. (test) If BD-005 is already merged: removing the open repository while Settings is open keeps Settings open and
    updates the back button as described above.
12. (test) If BD-004 is already merged: the meeting points in "Built beside BD-004" hold.
13. (test) If BD-007 is already merged: the meeting points in "Built beside BD-007" hold.
14. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
15. `docs/provenance/BD-006.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0006-remove-repository.md`, with a short reason each. The maintainer approves them in
review.

- How the app tells that a folder is missing or refused.
- How a missing item looks, in the full and the narrow dock, within what is described above.
- The words of any message the design doesn't give.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- Pointing a missing repository at its new place.
- Removing a repository while an agent works in it, and what happens to worktrees and branches.
- Changing a repository's colour or name, and reordering by dragging.
