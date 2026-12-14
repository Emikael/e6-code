# 0004: Adding repositories

Status: approved by the maintainer on 2026-12-05, and the changes of the later rounds on 2026-12-07. Task ENG-414, for
[BD-003](../behaviour/BD-003-add-repository.md) version 1, released on `main` at `ce99a8e` with the design in
`docs/design/`. The ENG-423 amendment of 2026-12-14 (first run at the minimum size) waits for the maintainer's
approval.

This slice adds one crate and one npm package, both shipped: tauri-plugin-dialog, Tauri's own plugin, for the macOS
folder chooser, and @phosphor-icons/react, the icon set the design names. The rest uses the git already on the Mac,
React, plain CSS and Tauri.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How a folder's kind is told, how git is found, and how git is set up | **Finding git:** the first runnable `git` on the app's `PATH` without `/usr/bin`, then in `/opt/homebrew/bin` and `/usr/local/bin`, then in the `usr/bin` of the developer tools that `xcode-select --print-path` names. None: the "Git isn't installed" message. `/usr/bin/git` only offers to install the developer tools, which the last place covers. **Running git** (`src-tauri/src/git.rs`): no environment but `HOME`, the system `PATH`, `LC_ALL=C`, `GIT_OPTIONAL_LOCKS=0` and `GIT_TERMINAL_PROMPT=0`, with `--no-pager`, `core.fsmonitor=false` and `core.hooksPath=/dev/null`. **Kind** (`src-tauri/src/folder.rs`): the app checks that the path is a folder it can read and takes its real path. `git rev-parse` gives the git data, the shared git data, bare or not, and inside the git data or a work tree. `git worktree list` gives a linked worktree's main repository, or, when it lists the git data itself, the git data's `core.worktree` does. A folder is offered only when it reads as a repository whose top folder is that folder itself. `git rev-parse --show-toplevel` gives the top folder. `GIT_CEILING_DIRECTORIES` holds the home folder and the disks' top folders, so a repository there doesn't count for the folders below. **Setting up:** the kind is told again, then `git init --quiet` runs in the folder, and the result must read as a repository whose top is that folder. Git takes the branch name from the user's settings. | — (the git on the Mac) | Shipped | Git is the authority on what a repository is, linked worktrees and `.git` files included. A cleared environment and those three settings leave a repository's settings nothing to run, and asking git writes nothing. | The `git2` crate: libgit2 is GPL-2.0 with a linking exception, and its rules for finding a repository can differ from the installed git's. gitoxide (`gix`, MIT OR Apache-2.0): a large dependency for three questions. Reading `.git` files by hand: they are git's to interpret. |
| How the list is stored, and how older data is upgraded | A new file, `repositories.json`, in the app's data folder, through BD-001's store: `{"dataVersion": 2, "data": {"repositories": [{"path", "colour"}], "open": <path>}}`. Repositories are kept in the order they were added, each with its real path and its colour's name from `palette.json`. The data version becomes 2. The store now takes an upgrade step for each older version of a file. `window.json` from version 1 stays as it is: the old file is first copied to `set-aside/window-version-1-<n>.json`, then saved again under version 2. With no list file, the list is empty, which is first run. An `open` that names no repository counts as unknown, and the first one opens. | — | Shipped | One file for each kind of data, as BD-001 set up: saving the list never rewrites the window's place. The colour is saved with its repository, so it never changes. A path is all the app needs to find the folder, and it names the folder in the tooltip. | Putting the list in `window.json`: one save would carry two kinds of data. The open repository by its index: BD-006's removals would shift it. A security-scoped bookmark per folder: the app isn't sandboxed. |
| How a folder the app holds is recognised | Each folder is held as its real path, with symbolic links followed. A folder is already held when its real path is a held one or, while both exist, it is the same file on the same disk: the same device and file number (`dev` and `ino`). The check runs when a folder is chosen or dropped, and again when it is added, so a folder added meanwhile isn't added twice. | — | Shipped | On a disk that ignores case, the real path keeps the case it was typed in (tried on the test disk), so comparing paths misses it. The file number is the disk's own answer. | Comparing paths in lower case: wrong on a disk that minds case. Asking macOS for the stored case: native code for what the file number already tells. |
| The tile's letter | The name's first letter, with the marks that belong to it, in composed form, in upper case when upper case is still one letter ("ß" stays "ß"). A name with no letter shows its first digit, and a name with neither shows "#". So `.dotfiles` shows "D", `2048` shows "2" and `__` shows "#" (`src/letter.ts`). | — | Shipped | An upper-case letter reads as an initial at 30 px. The first letter, not the first character, keeps dots and dashes off the tiles. A digit still tells such names apart. | The first character as it is: "." or "_" on many tiles. One symbol for every name without a letter: `2048` and `404` would look alike. |
| First run and the dock in narrow windows, at the minimum size, and with a long list | **Narrow (below 1120 px):** the "Repositories" label goes, each item is its glyph alone, centred, with the name as its tooltip and VoiceOver label, and "Add a repository" is Phosphor's plus icon with the same label. **Long list:** the list scrolls between the dock's top strip and the Add row, and the Add row and the foot stay where they are. **Minimum size (600 × 400):** first run's column is 560 px wide, or the content column less 48 px when that is narrower. A window at most 600 px tall gets a compact hero (amended 2026-12-14, ENG-423, by the maintainer's rule in `docs/design/DIRECTION.md`:50): the Loop at 48 px beside the title, with the card at full size, so first run doesn't scroll at 600 × 400. First run scrolls only when it is taller than the window, with an offer or message under the card or at a larger text size. | — | Shipped; amended in ENG-423 | BD-003's rules for narrow windows, on BD-002's switch. Scrolling keeps the window controls, the Add row and the foot in place. The compact hero keeps the card at full size and the Loop at twice its size in the dock's foot. | Shrinking first run as a whole to fit 400 px: the Loop and the card would be too small to read. Scrolling first run at the minimum size, the rule before ENG-423: the maintainer replaced it (`DIRECTION.md`:50). Scrolling the Add row with the list: adding would then need ⌘O or a scroll. |
| The words of messages the design doesn't give | In `src/prompt.tsx` (`wordsOf`), with the busy item's lines in `src/dock-list.tsx`: "Adding…" and "Setting up git…". The design's words are used as given: the reason for Initialize git, "… is already in E6 Code" with Open it, the denied access with Choose another folder, and "Drop a folder, not a file". A list that can't be saved uses the form of the removal alert: "… couldn't be added. Try again." Each other message has a title that says what happened and a line that says what to do. An example is "Git isn't installed" with "E6 Code needs git to add a repository. To install it, run xcode-select --install in Terminal, then add the folder again." Git's own message shows as it came, under the title. | — | Shipped | Design §9: errors say what happened, then what to do, with no blame. | Git's message alone: it names git's terms, not what the user does next. |
| The folder chooser | The core opens it with tauri-plugin-dialog's `pick_folder`, which shows macOS's `NSOpenPanel` through rfd. The page has no permission for the dialog plugin. | tauri-plugin-dialog 2.9.0 (Apache-2.0 OR MIT), with rfd 0.18.0 (MIT), tauri-plugin-fs 2.8.0 (Apache-2.0 OR MIT), objc2-uniform-type-identifiers 0.3.2 (Zlib OR Apache-2.0 OR MIT) and, to build, tauri-plugin 2.8.0 (Apache-2.0 OR MIT) | Shipped | Tauri's own plugin for the system chooser, widely used and documented. Opening it from the core lets ⌘O, Choose folder… and the dock card share one path. | `NSOpenPanel` called directly through objc2-app-kit: more native code, run on the main thread by hand. A file field in the page: WebKit gives the page no folder path. |
| Icons and their notice | @phosphor-icons/react, regular weight: `PlusIcon` and `FolderOpenIcon`, each imported from its own entry. The MIT notice is in `src-tauri/THIRD-PARTY-NOTICES.txt`, which the bundle ships as a resource, and a test checks it against the package's licence. | @phosphor-icons/react 2.1.10 (MIT) | Shipped | The design names Phosphor at regular weight and asks for its notice. | Drawing the two icons by hand: the design asks for the package. A notice in `assets/`: that folder holds only the design's art, checked against its checksums. |

## Smaller choices

For review, the rest that BD-003 and the design leave open:

- **The menu item:** "Add Repository…" with ⌘O, first in the File menu, then a separator and Close Window.
- **The busy item:** the glyph with the name's letter on the hover fill, in secondary ink, with no repository colour:
  the colour is given only once the repository is added.
- **How the page hears changes:** the core sends the whole view on its `repositories` event, each time with a revision
  one higher. The page listens first, then asks once, and draws only a view newer than the last.
- **Drops:** on macOS, Tauri's drop event gives the place in the page's own pixels, from the web view's top left, at
  any screen scale, though its type calls the place physical. The page compares it with the drop zone as it comes and,
  for a drop inside the zone, asks the core to add it, naming no folder. The core keeps what macOS last said was
  dropped on the main window and adds that, once, so a script in the page can't name a folder the user never dropped.
  A drop outside the zone stays kept until the next drop, so the page could still ask for it once. The core takes a
  drop only on first run. Tried live on `2cc95e5` (criterion 14): a drop from Finder inside the zone added the folder
  on a 1× screen and on a 2× Retina screen, and one outside the zone on the 1× screen added nothing. A drop outside the
  zone on the 2× screen wasn't tried live; the page's tests cover it at 1× and 2×. On `c1071d0`, which divided the
  place by the screen's scale, a drop inside the zone on the 2× screen added nothing.
- **Offers and messages:** on first run, under the folder card. With repositories, a dialog in the middle of the window,
  with no dimming; the dock and the content can't be reached meanwhile. Focus goes to the last button, which is the
  primary one, each time the core shows one, the same message again included, and back where it was afterwards. The
  core gives each one it shows a new number, `promptSerial` in the view, and keeps it while the prompt stays; the page
  moves focus only when the number changes. So focus moved to "Choose folder…" stays there while the folder chooser
  opens and closes. A click on the words gives the offer or message focus, so Esc still leaves.
- **After the first add:** when first run goes with focus in it, focus moves to the open dock item. When the add
  started from the dock's Add card, focus stays on the Add row that takes its place.
- **Drag strips:** the dock's top strip and the window's top strip sit outside the dock and the content, so they still
  move the window while a dialog keeps those out of reach. The dock's strip is the dock's width: 264 px, or 82 px when
  narrow.
- **Git's time limit:** each git command, and `xcode-select --print-path` when git is looked for, is stopped after 30
  seconds, so adding always ends. The user gets the message for a folder that couldn't be added, or for git that
  couldn't be set up, with "git gave no answer in 30 seconds, so E6 Code stopped it". The app deletes nothing in the
  user's folder, so a `git init` stopped part way can leave a partial `.git` there.
- **When the page can't get the repositories:** if the core's first answer fails or can't be read, the content says
  "E6 Code couldn't show your repositories" and "Quit E6 Code and open it again.", and VoiceOver reads it out. A view
  that comes later still shows.
- **Git data kept apart from its folder:** git lists such git data itself as the main worktree: a submodule's, in the
  outer repository's `.git/modules`, and git data set up with `--separate-git-dir`. A submodule's git data names its
  folder in `core.worktree`. The app reads it from the git data's `config`, and first from its `config.worktree` when
  `extensions.worktreeConfig` is on, as git does: `git sparse-checkout set` in a submodule turns that on and moves the
  setting there. That folder is offered for the submodule's linked worktrees and for a folder in its git data, and
  accepting adds it. Git data set up apart records no folder, so, as BD-003's row for a linked worktree
  whose main repository is bare or gone has it, its linked worktrees are refused with "It's a linked worktree of a
  repository whose git data is kept apart from its folder, and git doesn't record where that folder is.", and a folder
  in the git data with "It's inside git's own data, and E6 Code can't find the folder that data belongs to." The
  second is also the reason when a submodule's folder is left empty, as `git submodule deinit` leaves it. When that
  folder is gone, git can't read the git data, and the message for a folder that couldn't be added shows git's words. A
  linked worktree whose submodule's folder is gone or empty is refused as one whose main repository is gone. The folder
  that git lists or `core.worktree` names counts only when the repository there works with this same git data. One
  that leads to another repository is refused the same way, as git data without its folder, or for a linked worktree,
  as one whose main repository is gone.
- **First run's glow:** an Iris glow behind the Loop replaces the shell's glow while first run shows. It goes under
  Reduce Transparency. First run's scroll view reaches under the dock and across the content column's right margin to
  the window's edges, with the hero kept in the column, so the glow is cut only where the window ends, as the shell's
  is, at every size down to 600 × 400. The dock and the drag strips lie over it, and its scroll bar, when one shows,
  is at the window's right edge.
- **Buttons:** a plain button has the hover fill and the subtle border. The primary one is Iris, with a shadow
  `0 4px 14px` in Iris at 33% (`--e6-button-primary-shadow`).
- **The open item:** its glass card's edge is drawn as a layer over it, so its content stays where §6's padding puts
  it when it opens. Under Reduce Transparency the card is solid, with no shadow, and its whole edge is the glass
  border, as the folder card's is: the top edge's highlight would otherwise be the surface colour. Its shadow shows
  whole while every item fits in the dock: the list is a scroll view, which cuts off what lies outside it, only while
  its items don't fit, and the page checks that each time the list or its room changes. A list that scrolls cuts the
  shadow at the edge of its 4 px of room.
- **Focus:** a 2 px ring in `iris-text`, 2 px out. The list keeps 4 px of room so the ring isn't cut.
- **Two folders with one name:** the tooltip is the name, then the path on a second line.

## Added during the build

- **The tests' type check:** `tsconfig.node.json` resolves modules as Node does and can't follow the relative paths in
  Phosphor's and Tauri's type files. Each icon is therefore imported from its own entry, and the drop callback's event
  is typed. A test config that resolves modules as Vite does would fix the cause; it isn't part of this slice.
- **BD-002's tests:** the key check in `src-tauri/tests/menu.rs` now allows a focused control's own key handler and
  still fails on a key listener on the window or the document (BD-002: plain keys inside a focused control aren't
  shortcuts). Such handlers are allowed only where `FOCUSED_KEY_SITES` names them, one in `src/dock-list.tsx` and one
  in `src/prompt.tsx`, so a new one is a change to that list. The check reads the code as text. The page's shell
  tests run with one repository open.
- **The main window's permissions** gain `core:event:allow-listen` and `core:event:allow-unlisten`, for the core's
  events and the drops.
- **The page's commands in a test:** the app and a test in `src-tauri/src/lib.rs` share `commands()`, which registers
  the page's commands, and `manage_dock()`, which keeps the dock. The test builds the app on Tauri's mock runtime and
  sends each command by its name with the arguments the page sends. A command that isn't registered, a dock that isn't
  kept, or an argument named differently on the two sides fails it. The app also hands its window's events to
  `main_window_event()` and its menu's to `menu_event()`, and tests there send them a folder dropped on the main window
  and "Add Repository…" chosen: a drop the dock doesn't keep, or a menu item it doesn't hear of, fails them. If the app
  stopped using one of these functions, `cargo clippy -D warnings` would fail on it as unused. No test reaches the rest:
  `MainWindow` in `src-tauri/src/dock.rs`, which opens macOS's folder chooser and sends the page each view, and the
  rest of setup, such as building the menu, the plugins and the window. They need macOS's own window and panel, so
  criteria 14 to 16 try them live.
- **What tests the git guards:** a hook that the user's git settings name doesn't run when git is set up, and git gets
  `core.hooksPath=/dev/null` and nothing from the app's environment. `core.fsmonitor=false` is tested only by the
  arguments git gets: no git command the app runs reads the index, so a test can't see a monitor start. The test for a
  folder a disk is mounted at uses `/dev`, where macOS mounts its devices, not a mount made for the test.
- **A folder chooser macOS doesn't open (added 2026-12-09, ENG-422, BD-003 version 2):**
  - **The words:** title "The folder chooser didn't open", the line "macOS didn't open it, so nothing was added.", and
    the buttons Cancel and Try again. Try again sends `choose_another_folder`, which closes the message and opens the
    chooser. The prompt is `chooserDidntOpen`, with no fields.
  - **A third outcome:** the chooser answers `Choice::Folder`, `Choice::Cancelled` or `Choice::DidntOpen`. "Didn't open"
    clears the chooser and shows the message; Cancel still changes nothing.
  - **Where it failed:** `+[NSOpenPanel openPanel]` returned nil. objc2-app-kit declares that method as never nil, so
    the call panics (`NSOpenPanel.rs:127`). rfd makes that call while building the panel, synchronously, inside the
    dialog plugin's task for the main thread. That task runs at once when the caller is already on the main thread,
    and otherwise later from the app's loop, where tao catches the panic, stops the app and lets the panic go on: exit
    code 101.
  - **The guard:** `MainWindow::choose_folder` posts its own task to the main thread and, in it, asks the plugin for
    the chooser inside `catch_unwind`. On the main thread the plugin runs its task at once, so the panic comes back
    through that frame. The answer waits in a shared slot that the plugin's callback and the guard each take from, so a
    panic can't answer "Cancel" first. Any panic while the chooser is built counts as "didn't open", and its words go
    to the log. A chooser that opens answers as before. Neither caller's thread was traced: ⌘O comes from the menu's
    event, and the page's commands are plain (blocking) Tauri commands. The post is what keeps the guard from
    depending on the caller's thread.
  - **What was tried, against the test that makes `openPanel` return nil (`src-tauri/tests/chooser.rs`):**
    - Catching around the plugin call without posting: ⌘O on the main thread passed. Try again from another thread,
      with the app's loop running, failed: the panic left the loop.
    - Asking for a panel first, then asking rfd: both checks passed while `openPanel` was always nil. Both failed when
      only every second ask was nil, because the check used the good answer and rfd got none.
    - Building the panel ourselves with objc2: the nullable ask (as in the check above) works. Running the panel
      ourselves would repeat rfd's panel setup, sheet and completion code. It needs the `NSOpenPanel` and
      `NSSavePanel` features of objc2-app-kit but no new crate. It wasn't built.
    - The posted catch: both checks passed. The test runs on Tauri's mock runtime, whose loop runs posted tasks like
      wry's: at once on the main thread, otherwise in its loop on the main thread. The test has no window, so rfd
      takes its fallback without a window and builds the panel right there; the app has a window, so rfd builds it
      through `run_on_main`, which runs at once on the main thread. That branch, and the step through wry and tao,
      come from their source, not a run; the provenance note has a manual check for them.
  - **Limits:** the guard needs panics to unwind. Neither `Cargo.toml` (the workspace's, where profiles count, nor
    `src-tauri`'s) sets `panic = "abort"`, there is no `.cargo/config.toml`, and nothing in `src-tauri/src` sets a
    panic hook. A profile that set abort would make the guard useless, and the tests wouldn't show it, as Cargo builds
    tests to unwind. A failure that isn't a Rust panic isn't caught: in the sandbox the tests run in, asking
    AppKit for a real panel ended the test process with exit code 69, with no panic.
  - **Dependencies:** none added. The nil panel exists only in the test.

## Sources

- The design: [DIRECTION.md](../design/DIRECTION.md) §2, §3, §4 (screen 5), §5.2, §5.3, §6, §8, §9 and §10.
- Git's behaviour, tried with the git on this Mac (2.56.1) in temporary folders.
- How tauri-plugin-dialog, rfd, tauri-plugin-fs, Tauri 2.13.0, muda 0.22.1, objc2-app-kit 0.3.2, `@tauri-apps/api`
  2.13.0 and @phosphor-icons/react 2.1.10 behave: their published source in the caches. The files and lines are in the
  [provenance note](../provenance/BD-003.md).
- The versions and licences: `cargo metadata`, run offline on the crate cache, and `pnpm view`.
