# BD-003: add a local repository, with first run

Version 2: a folder chooser that doesn't open. Spec: [Core flows](../SPEC.md#core-flows-release-1) 1 and
[Platform](../SPEC.md#platform). Design: [direction A](../design/DIRECTION.md) §2 (Repository), §3 (dock items,
repository colours), §4 (screen 5; "Phase 2 build"), §5.2 (repository colours), §6 (Glass card, Dock, Dock · repository
item, Dock · Add card, Button, Keycap, Repository glyph), §8 (accessibility) and §9 (copy). Feature: first run and
adding a local repository.

## Goal

A new user opens E6 Code, adds a folder that is already on their Mac, and sees it in the dock with its own colour and
letter. The app remembers it. Where this description and the design disagree, this description wins; tell the Manager.

Removing a repository, and missing folders, are BD-006, built after this slice.

## What the user sees

- **First run.** Whenever the app holds no repository, the window shows screen 5 as design §4 draws it, with its words:
  the Loop, the title and line, and one card for a local folder with a drop zone, **Choose folder…**, its ⌘O keycap and
  the note about folders that aren't git repositories. In the dock, above the foot: the "Repositories" label and the
  highlighted "Add a repository" card. There is no cloning and no choice of a team.
- **Ways to add.** Each of these adds a folder:
  - **Choose folder…**, and "Add a repository" in the dock, open the macOS folder chooser. It takes one folder.
    Cancelling changes nothing. If macOS doesn't open the chooser, the app keeps running, nothing is added, and a
    message says that the folder chooser didn't open, with an action that opens it again.
  - ⌘O does the same, from anywhere in the app. It is a menu item in the File menu.
  - Dropping a folder from Finder on first run's drop zone. Drops are taken only on first run. Dropping several folders
    adds nothing, and a message asks for one.
- **What happens to the folder** (design §4, screen 5, "States"):

  | The folder | What the user sees | What changes |
  |---|---|---|
  | Is the top folder of a git repository | A dock item at once, with a short progress line while it is added | The repository is added and opens |
  | Is inside a git repository, below its top folder (for the home folder, a disk's top folder and linked worktrees, see below) | An offer to add the repository's top folder | Nothing until the user accepts. Then the top folder is added |
  | Is a linked worktree whose main repository has a top folder other than the home folder or a disk's top | An offer to add the main repository's top folder | Nothing until the user accepts. Then that folder is added |
  | Is a linked worktree whose main repository is bare or gone, or has its top at the home folder or a disk's top | A refusal, with the reason | Nothing |
  | Is a bare repository | A refusal, with the reason | Nothing |
  | Is not a git repository, or is inside one only as described below | An offer to **Initialize git**, with the reason: worktrees, checkpoints and diffs need git | Nothing until the user chooses it. Then git is set up in the folder and the repository is added |
  | Is the home folder or a disk's top folder, and not a git repository | A message that says why it isn't added. **Initialize git** is not offered | Nothing |
  | Is already added | A message that it is already in E6 Code, with **Open it** | Nothing. "Open it" opens that repository |
  | Can't be read | A message that macOS denied access, with **Choose another folder** | Nothing |
  | Is really a file (dropped) | "Drop a folder, not a file" | Nothing |

- **A repository at the home folder or a disk's top folder** doesn't count for the folders below it. A folder there
  that is in no other repository is handled as one that isn't a git repository: **Initialize git** is offered, and
  adding the home folder or the disk's top folder isn't. E6 Code never offers to add either one. Choosing that top folder
  itself still follows the table.
- **A folder below a linked worktree's top** is handled as that linked worktree: the table's two linked worktree rows
  apply, so the main repository's top folder is offered, or the folder is refused.
- **Already added** covers the same folder reached through a symbolic link, or spelled in other letter case on a disk
  that ignores case. If the top folder that an offer would add is already there, the "already in E6 Code" message shows
  instead.
- **No git on the Mac.** A message says that git isn't installed and how to get it. Nothing is added.
- **Where messages show.** On first run, as design §4 shows them. With repositories present, the same offers and
  messages show as a dialog over the window.
- **Leaving an offer.** The user can leave an offer without choosing it. The folder is unchanged and nothing is added.
- **If adding fails** (setting up git fails, for example), the dock item goes, and a message says what happened and what
  to do (design §9). Nothing is added.
- **If the new repository can't be saved** (newer data, a file the app can't open, a full disk), a message like the
  design's for a removal that can't be saved (§4) says that it couldn't be added, and it isn't added.
- **If git was set up but the repository can't be saved,** after "Initialize git", git's data stays in the folder: E6
  Code never deletes anything there. The message says that git was set up but the repository wasn't added. Adding the
  folder again then adds it as a git repository.
- **After adding**, first run goes and the new repository is the open one. The content column is empty in this slice;
  BD-004 fills it. The card in the dock becomes a plain "Add a repository" row under the items.
- **After a restart,** the repository that was open at quit is open. If that can't be told, the first one is.
- **The dock list.** One item per repository, in the order they were added, a new one last. An item shows the repository
  glyph (§6) and its name. The open one sits on a glass card; the others sit on the window background. BD-004 gives the
  open card its colour and places, and BD-007 gives every item its branch line.
- **Using the list.** A click anywhere on an item opens that repository. The list is one Tab stop and ↑ and ↓ move in it
  (design §8); Return opens (design §3, "Keyboard").
- **Long names and long lists.** A name that doesn't fit is shortened, and its full text is in the tooltip and the
  VoiceOver label. When the items don't fit the window's height, the list scrolls; the window controls and the dock's
  foot stay where they are.
- **Narrow windows.** Below 1120 px, an item is its glyph alone, with the name as its tooltip and VoiceOver label.
  "Add a repository" is an icon with the same label.

### Name, letter and colour

- A repository is shown under its folder's name, with a white letter on a tile of its colour.
- The tile carries the first letter of the name (design §8). The implementer proposes its case, and what the tile
  shows for a name that begins with another character or holds no letter.
- Two folders with the same name show the same name; the tooltip of each adds the folder's path.
- A repository gets one of the 8 repository colours (design §5.2) when it is added: the first in the §5.2 order that no
  repository uses. With all 8 in use, it gets the least used one, the first in order among those. The colour is saved
  with it and never changes, whatever happens to other repositories. The user can't pick or change it. More than 8
  repositories are allowed.

## What the app guarantees

- **The folder is the user's.** The one change E6 Code makes to a folder in this slice is setting up git, after the user
  chooses "Initialize git". That makes an empty repository with no commit, adds no file of its own beside git's data,
  takes the branch name from the user's git settings, and never changes, moves or deletes a file that was there. Git is
  never set up in the home folder or in a disk's top folder, or inside an existing repository; for this, a repository
  whose top is one of those two doesn't count. Adding a git repository and opening it write nothing into the folder or
  its git data.
- **Nothing from the folder runs.** Adding or showing a repository runs no program that the folder or its git settings
  name, such as a hook, a filter or a helper.
- **Local only.** None of this makes a network request or changes anything on GitHub.
- **Remembered.** The repositories, their order, their colours and which one is open are kept between runs, under
  BD-001's guarantees: saves are all or nothing, unreadable data is set aside, and newer data is left alone. No secrets
  are stored.
- **Nothing is dropped.** The app never removes a repository on its own, also when its folder is gone. The item stays
  as it is; how it looks is BD-006.
- **Unreadable data.** If the stored data can't be read, the app starts with defaults, which means first run. The
  folders themselves are untouched.
- **The window stays usable** while a folder is being added.

## Changes to earlier slices

- **BD-000 and BD-001:** the app now reads the folders the user adds, and writes into one only through "Initialize git".
- **BD-001:** the repository list is new stored data, so it needs the next data version, with the upgrade and the copy
  that BD-001 requires. The window's saved size and place survive the upgrade.
- **BD-002:** the dock above the foot and the content column are no longer empty. BD-002 leaves dock items and the open
  space to BD-004; this slice adds the minimum item described above. The File menu gains the item for ⌘O. A folder
  dropped on the drop zone is added; any other drop still never replaces the window's content. If this slice is the
  first to draw an icon, it adds Phosphor, regular weight, with its licence notice.

## Built at the same time as BD-005

- **Who owns what.** This slice owns the dock above the foot, the content column's first run and the ⌘O menu item.
  BD-005 owns the two chips in the dock's foot, Settings and ⌘,.
- **Shared pieces.** Both slices add stored data, and may both be first to draw icons and shared components (cards,
  buttons, keycaps). Whichever merges second takes the data version after the first one's, upgrades both older versions,
  and reuses the icon dependency, its notice and the components instead of adding a second set.
- **Meeting points.** The slice that merges second makes these true and tests them:
  - Settings' shortcut list shows ⌘O in its App group.
  - Settings opened from first run goes back to first run, and the dock still shows the "Add a repository" card.
  - With a repository open, Settings' back button carries its name and returns to it.
  - With Settings open, adding a repository (⌘O or "Add a repository") or opening one (a click on its dock item) closes
    Settings and shows that repository.
  - With Settings open and no repository, Settings stays while the folder chooser from ⌘O or "Add a repository" is open,
    and cancelling leaves it there. Once a folder is chosen, Settings closes, and the offers and messages show as on
    first run. When the chooser doesn't open, Settings closes in the same way and its message shows.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried.

1. (test) With no repository stored, first run shows the one folder card, and the dock shows the "Add a repository"
   card. There is no jump field, pinned list, status badge, New task, dispatch bar, cloning or team choice anywhere.
2. (test) Adding a git repository adds one dock item with its name, letter and colour, opens it, replaces first run with
   an empty content column, and leaves the "Add a repository" row under the items.
3. (test) For a folder that isn't a git repository, the offer shows its reason. Before the choice, and after leaving the
   offer, the folder is byte for byte unchanged and nothing is added. After "Initialize git", the folder is a git
   repository with no commit, on the branch name the git settings give, with no new file beside git's data, every file
   that was there byte for byte unchanged, and the repository is added.
4. (test) Adding an added folder again, also through a symbolic link or in other letter case on a disk that ignores
   case, shows the "already in E6 Code" message. "Open it" opens it. There is still one item, with the same colour.
5. (test) A folder the app can't read gives the access message; a dropped file gives the file message; a failure while
   setting up git leaves no item and shows what happened and what to do. Nothing is added in any of the three.
6. (test) A folder below a repository's top offers the top folder, and a linked worktree offers the main repository's
   top folder; accepting adds that folder, and leaving the offer adds nothing. A bare repository is refused with the
   reason, and so is a linked worktree whose main repository is bare or gone, or has its top at the home folder or a
   disk's top. A folder below a linked worktree's top gets the same offer or refusal as that worktree. A home folder or
   a disk's top folder that isn't a git repository gets no "Initialize git". Nothing is written in any of these. With
   the home folder or a disk's top folder itself a git repository, a folder below it that is in no other repository is
   offered "Initialize git", and adding that top folder isn't offered.
7. (test) With no git to be found, adding gives the message that says so and how to get it. Dropping several folders
   asks for one. When the new repository can't be saved, the message shows. Nothing is added in any of the three, also
   after a restart. When the save fails after "Initialize git" has set up git, git's data stays, the message says that
   git was set up but the repository wasn't added, and adding the folder again, once saving works, adds it as a git
   repository.
8. (test) With repositories present, the offers and messages show as a dialog over the window, and a folder dropped on
   the window adds nothing.
9. (test) Each tile shows the letter that decision 0004 gives for its name, including a name that doesn't begin with a
   letter and a name with no letter. With two folders of the same name, each tooltip adds its path.
10. (test) Repositories added one after another get colours by the rule above, including the ninth. Each keeps its
    colour after a restart.
11. (test) After a restart the same repositories show, in the same order, with the one open at quit open. Data from
    before this slice is upgraded, a copy of it is kept, and the window's size and place are unchanged. A repository
    whose folder is gone at start is still listed, in place, with its colour.
12. (test) Adding and opening a git repository leaves the folder and its git data byte for byte unchanged. With a
    repository whose hooks and git settings name a program that would leave a mark, no mark appears after it is added
    and opened.
13. (test) ⌘O is a File menu item and opens the folder chooser. The dock list is one Tab stop; arrows move and Return
    opens. In a narrow window each glyph's VoiceOver label is the repository's name.
14. (live) Choose folder…, "Add a repository", ⌘O and a drop from Finder each add a folder. The pull request has
    screenshots of first run and of a dock with several repositories at 1440 × 900 in dark and light, below 1120 px, and
    at the minimum size, with nothing overlapping or cut off.
15. (live) A folder that macOS refuses to the app gives the access message.
16. (live) No network request leaves the app while a folder is added or git is set up.
17. (test) If BD-005 is already merged: data written by BD-005's build is upgraded, with the theme choice and the
    window's size and place kept, and the meeting points above hold.
18. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
19. `docs/provenance/BD-003.md` exists, with the implementer's part filled in.
20. (test) When macOS doesn't open the folder chooser, the app keeps running, nothing is added, and the message shows,
    also with Settings open. Its action opens the chooser again.
21. (test, or live) The chooser is made to fail in the real call that opens it, and the app keeps running and shows the
    message. If no test can do this, the provenance note writes out the manual check step by step, and the pull request
    says how it was tried.

## Choices for the implementer to propose

Propose these in `docs/decisions/0004-repositories.md`, with a short reason each. The maintainer approves them in review.

- How the app tells what kind of folder it was given, whether git is installed, and how it sets git up.
- How the repository list is stored, and how older data is upgraded.
- How the app recognises a folder it already holds.
- The tile's letter: its case, and what it is for a name that doesn't begin with a letter or has none.
- How first run and the dock list lay out in narrow windows, at the minimum size, and when the list is long.
- The words of any message the design doesn't give.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- Cloning from GitHub, and "Who works for you?".
- Removing a repository, and showing a missing folder (BD-006).
- The open repository's places, colour tint and space header, and the shortcuts for places and for the previous and
  next repository (BD-004).
- The branch line (BD-007).
- Settings and the theme choice (BD-005).
- Status badges, the pinned lists, the jump field and ⌘K, New task and the dispatch bar.
- Changing a repository's colour or name, and reordering by dragging: phase 2 keeps the order added.
- Making a first commit.
