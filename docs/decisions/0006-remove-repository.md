# 0006: Removing repositories, and missing folders

Status: approved by the maintainer on 2026-12-08, as written, with both open questions as proposed. Task ENG-418, for
[BD-006](../behaviour/BD-006-remove-repository.md) version 1, built on `main` at `e9f15dd`, after BD-003 and BD-005.

This slice adds no package. It names `objc2` 0.6.5 (MIT), already in the build through objc2-app-kit, as a direct
dependency, and turns on more features of objc2-app-kit 0.3.2 (Zlib OR Apache-2.0 OR MIT) and objc2-foundation 0.3.2
(MIT), both already direct dependencies, for the native alert, its key handling and Show in Finder. The rest uses the
standard library, React, plain CSS and Tauri.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the app tells that a folder is missing or refused | `presence` in `src-tauri/src/folder.rs`: look the path up (`metadata`, links followed); if it is a folder, open its list of names (`read_dir`) and close it at once. Found when both succeed; refused on a permission error; missing on any other error, or when something other than a folder is in its place. The check reads no file, writes nothing and runs no git. It runs on every folder at start and when the window gets focus, and on the item's own folder when an item or its menu is opened and before Show in Finder. The core sends a new view only when a folder's state changed. | — (standard library) | Shipped | Tried on a test folder (below): only opening the folder tells a folder locked by its own permissions from one that is there, and it costs about 14 µs a folder. Checking on focus brings the state up to date when the user comes back from Finder, with no watcher. | Looking the path up alone: says "found" for a folder locked by its own permissions. Watching the folders (FSEvents): a watcher for each folder, for a state the user sees only when the window is active. Asking git: runs a program for a question the file system answers. |
| How a missing item looks, in the full and the narrow dock | **Full dock:** the item keeps its glyph, colour, name and place. Under the name, a line in secondary ink at the meta size, with an icon: Phosphor's `FolderDashedIcon` and "Folder not found", or `FolderLockIcon` and the access message. The line is hidden from VoiceOver as text and joined to the item as its description (`aria-describedby`), so the item's name stays the repository's name. **Narrow dock (below 1120 px):** the glyph alone, as before; the tooltip is the name, a line break and the words, and the VoiceOver label is "name, words". | @phosphor-icons/react 2.1.10 (MIT), already shipped | Shipped | The item stays where the user left it, so the colour and place still find it, and it is the same item once the folder is back. Two icons tell "gone" from "locked" at a glance. | Greying the whole item: reads as disabled, but it can still be opened and removed. One icon for both states: "gone" and "locked" ask the user for different things. |
| The words of messages the design doesn't give | The access message: "macOS denied access". The alert after a failed save, the menus' items and the announcement follow the design (§4) as given. | — | Shipped | The design's words for the same state when adding a folder (§4, "says that macOS denied access"), which BD-003's dialog shows as "macOS denied access to …"; short enough for the line under a name. Open question 1. | BD-003's whole dialog text, with its line on System Settings: too long for the dock's line. "No access": doesn't say who refused. |
| The confirmation's keys | A native `NSAlert`, Warning style, built in `src-tauri/src/alert.rs`, with Cancel first and Remove marked destructive. Cancel is the window's default button, so Return presses it. While the alert runs, a local key monitor (`watch_esc`) presses Cancel on an Esc in the alert's window with none of ⌘ ⇧ ⌥ ⌃ held (`presses_cancel`); Caps Lock and fn don't count. | objc2-app-kit 0.3.2 (Zlib OR Apache-2.0 OR MIT), more features | Shipped | Tried in a test (`src-tauri/tests/native_alert.rs`): AppKit gives a button titled Cancel the Esc key and then gives Return to no button; making Cancel the default button moves Esc away from it. The monitor gives Esc back. The test sends key presses through `NSApplication` to the monitor itself. | `NSAlert` with Remove first: Return would remove. Tauri's dialog plugin: the app doesn't choose which button takes Return and Esc. |

## Smaller choices

- **The Repository menu** comes before Window in the menu bar, with "Show in Finder" and "Remove from E6 Code…", no
  keys, both off when no repository is open. While the open one's folder is missing, Show in Finder is off and says
  "Folder not found"; Remove stays on. For a refused folder Show in Finder stays on.
- **A dock item's menu** (right-click) is a native menu with the same two items, for that item, built when it opens.
  The page asks the core for it with `repository_menu` and stops the web view's own menu.
- **Remove is refused while the app is busy**: the folder chooser is open, a folder is being added, or a dialog shows.
  Nothing is removed then, and no confirmation shows.
- **Removing:** the list is saved without the repository first; only then does the view change. A dismissed
  confirmation counts as Cancel. When the save fails, the item stays and the alert "… couldn't be removed. Try
  again." shows, after the core has let go of the list.
- **Settings and a removal (BD-005's Removing rule):** each removal has a number in the view (`removed`). The page
  closes Settings when the open repository changes, except when that change came with a new removal number. The back
  button then names the repository that opens next, or says "Back".
- **Focus after a removal** goes to the item that is now open, or, with none left, to "Add a repository", also when
  Settings is open and stays open. Open question 2.
- **The announcement:** "factory-app removed from E6 Code", read by VoiceOver from a polite status region, once per
  removal, and not for one made before the page first drew.
- **The menu bar follows the view** without waiting: the core posts the change to the main thread, so the menu bar and
  the list's lock can't wait on each other. Setup sets the Repository items from the view it starts with, so after a
  relaunch with a repository open they are on before anything changes.
- **Folder checks run off the window's thread.** The check at launch, the check when the window gets focus, and the
  check before an item opens, before its menu is built and before Show in Finder, run on a thread of their own
  ("checking the folders"), so a slow disk can't hold up the window or the menu bar. Each still checks, then acts:
  an item opens, or its menu is built, only after its folder was checked. Opening an item or its menu, and Show in
  Finder, check that item's folder only, so a slow folder elsewhere doesn't hold them up; the others keep what was
  last found for them. The window first draws with every folder as found; the launch check then marks the missing
  ones. Each check has a number, and each folder keeps the number of the check that last answered for it; an answer
  older than that changes nothing, so an old answer can't undo a newer one.
- **Only the latest request applies.** Each click on an item and each right-click has a number. Once its folder is
  checked, a click opens its item only if no later click came and the open repository didn't change meanwhile (an add,
  the open one's removal, or "Open it"; removing another item retires nothing); a right-click opens its menu only if
  no later right-click came. Either finds its item again by its folder after the check, so a removal meanwhile can't
  make it act on the item that took its place; an item no longer listed does nothing. Keeping only the latest
  right-click is a choice: a menu the user asked for before another is no longer what they're looking at.
- **A dock item's menu acts on its own item.** Each menu's items carry the menu's number in their ids
  (`dock-remove-repository:7`). A choice acts only when its number is the last menu's, on the folder that menu was
  for; any other id, or one without a number, does nothing.
- **The menu bar takes the latest view.** Each change posts the Repository items with the view's revision; a post
  older than the last one set is skipped, so posts that reach the main thread out of order can't leave old items.
- **The dock item's menu is posted to the main thread.** The checking thread checks the folder and works out which
  items are on; then it posts the rest to the main thread (`run_on_main_thread`) and moves on: building the menu and
  opening it under the pointer. Not prototyped live: a menu can't show in the sandbox the work was done in. From
  Tauri 2.13's source: `MenuItem` and `popup_menu` called off the main thread send their work there and wait for it,
  and `popup_menu` returns only when the menu closes, so calling them from the checking thread would hold every later
  check while a menu is open. The mock runtime runs posted work at once and shows no menu, so the tests check the
  items' states through a stand-in window, and QA right-clicks an item live to see the menu open.

## The experiment

On a test folder, comparing a look-up alone with a look-up and an open, 2000 runs each:

| Case | Look-up | Look-up and open |
|---|---|---|
| Folder there | found | found |
| Deleted, moved, or a link to nothing | not found | not found |
| A file in its place | not a folder | not a folder |
| The folder's own permissions removed (`chmod 000`) | found | refused |
| The permissions of the folder above removed | refused | refused |

A look-up took about 1.5 µs, a look-up and open about 13.6 µs. A folder macOS's privacy settings refuse (for example
in Documents, before the user allows it) can't be set up in a test; QA tries it live (criterion 10).

## Open questions for the maintainer

1. **The access message's words.** "macOS denied access" is the implementer's. The same words show in the full dock's
   line, the narrow dock's tooltip and VoiceOver label.
2. **Focus with no repository left.** BD-006 says where focus goes when an item opens; with none left it says first run
   shows. Focus goes to the dock's "Add a repository", the first thing to do next.

## Known limits

- The alert's keys pressed for real, Show in Finder, the dock item's menu and the menu bar's items need a desktop
  session; they are QA's to try live (criterion 10 and the pull request's list).
- **Meeting points with BD-004 and BD-007** (criteria 12 and 13): neither slice is on `main`, so whichever merges after
  this one makes them true.
- A folder that comes back while the window is inactive shows as missing until the window gets focus or the item is
  used. At launch, a missing folder shows as found until the first check ends.
- **The checking threads aren't capped.** Each check starts its own thread. A folder that never answers (a share on a
  network that went away) holds its thread, and each later use of that item starts another. One shared thread would
  cap them, but then opening any item would wait behind that folder's check. So each use of an item whose folder
  doesn't answer adds a thread: each click, right-click, focus and Show in Finder. Five clicks 100 ms apart leave five
  threads, because each one has started its check before the next click retires it. A retired request skips the disk
  only when it was retired before its thread got there.

## Sources

- BD-006, and the design's wording in [DIRECTION.md](../design/DIRECTION.md) §4. The inputs are listed in the
  [provenance note](../provenance/BD-006.md).
- AppKit's `NSAlert`, `NSEvent` and `NSWorkspace`, through the objc2 crates; their published source in the workspace
  caches, for signatures only, and rfd 0.18.0's alert code, read before the alert was written. The files and lines
  are in the provenance note.
