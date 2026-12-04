# 0002: Local data choices

Status: proposed, awaiting the maintainer's approval. Task ENG-411, for [BD-001](../behaviour/BD-001-local-data.md)
version 1. Choice 3, one copy per identifier, waits for a ruling: see "One copy per identifier: open" below.

BD-001 asks for tools that are widely used and well documented. This slice adds one library, serde, the common Rust
library for reading and writing data. The rest uses Rust's standard library and Tauri.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How data is stored | One JSON file for each kind of data, in Tauri's app data folder, `~/Library/Application Support/<identifier>`. This slice stores one file, `window.json`. Each file holds the data version that wrote it, then the data: `{"dataVersion": 1, "data": {...}}`. The window's place is in logical points: the top-left corner of its frame, and the size of its content. serde and serde_json read and write the files. | MIT OR Apache-2.0 (serde 1.0, serde_json 1.0) | Shipped | serde is the standard way to read and write data in Rust, and serde_json was already a test dependency. A person can read JSON. The app reads the version before anything else, so it knows newer data before it tries to read it. One file for each kind keeps an unreadable file from taking other data with it. Tauri names the folder after the identifier, so development and release data stay apart. | tauri-plugin-window-state 2.5 and tauri-plugin-store 2.5 (both Apache-2.0 OR MIT). Each keeps its own file format, so the rules for unreadable data, newer data and all-or-nothing saves would rest on their code, not on tests of ours. The window-state docs don't describe them. SQLite through rusqlite 0.43 (MIT). Its saves are all or nothing by design, but it adds a C library and a schema for one small record. |
| How a save is all or nothing, and the proof | The save writes the new bytes to `.<name>.saving` beside the stored file, syncs that file to the disk, renames it over the stored file, then syncs the folder. Saves through one store take turns. The next save writes over a `.saving` file that a stopped save left; reading never looks at it. **Proof:** the test `a_save_stopped_at_any_step_leaves_the_data_from_before_or_after_it` in `src-tauri/src/store/tests.rs`. It runs its own test program again as a child process, which saves and waits at one of four named steps: part of the bytes written, all written, synced, renamed. The test kills the child with SIGKILL and reads the file. It does this at each step, with and without data stored before (8 cases), and expects the data from before or after the save, nothing set aside, and a next save that works. | — (Rust standard library) | The save is shipped; the test is dev-only | macOS's `rename` guarantees that the stored file always exists, even if the system crashes during the rename. Rust's `File::sync_all` calls `fcntl(F_FULLFSYNC)` on Apple systems, which also asks the drive to write out its buffers, so the new bytes are stored before the rename points at them. Named steps make each kill land at a known point; a kill at a random time rarely lands inside a save. | Writing the stored file in place: the red test showed a stop leaving half a file, which the next start set aside. A loop that kills a saving child at random times: it can't show that it hit each step. |
| One copy per identifier | Open: waits for the maintainer's ruling. See below. | — | — | — | — |
| Window sizes, and fitting a size to a screen | Default content size 800 × 600 points, minimum 600 × 400. `tauri.conf.json` sets `width`, `height`, `minWidth` and `minHeight`; `src-tauri/src/window_place.rs` has the same numbers, and a test checks that they match. The window starts hidden and gets its place before it shows. With no saved place, or one that overlaps no connected screen, it opens at the default size, centred on the main screen. Otherwise it stays on the screen it overlaps most. Its size is kept between the minimum and that screen's size, and it moves just enough to lie wholly on that screen. A screen here is its work area: the part the menu bar and the Dock leave free, in logical points, each screen converted with its own scale factor. On a screen smaller than the minimum, the minimum wins. | — | Shipped | 800 × 600 is the size the window already had (BD-000). 600 × 400 leaves room for a later sidebar beside the content and still fits small screens; the design slice can change either number in one place each. macOS places windows in logical points, so screens with different scale factors compare correctly. A hidden start means the window never shows at the default place first. | Fitting in physical pixels: two screens with different scale factors would overlap wrongly. Fitting to the main screen only: a window saved on a second screen that is still connected would jump to the main one. |
| How a development run starts with no stored data | `pnpm dev:fresh` runs the development app with `E6_CODE_FRESH_START=1`. A run with the development identifier and that variable set to `1` moves the stored file, bytes unchanged, to `set-aside/window-fresh-start-<n>.json`, and opens with the defaults. A release build ignores the variable. Newer data, and a file the app can't read, stay where they are, and that run saves nothing over them. | — | The command is dev-only; the check ships | One command, and nothing is deleted: a developer can put the old file back. The identifier check keeps a release build's data safe even if the variable is set. | Deleting the data folder by hand: the data is lost, with no copy. A config that points the data folders at a new temporary folder (`app.appDirectoriesOverride`): the run's own saves are lost after it, and it needs another config file. |

### One copy per identifier: open

- The common choice is tauri-plugin-single-instance 2.5.5 (Apache-2.0 OR MIT), from the Tauri project. Registered as
  the first plugin, it makes a second copy pass its arguments to the running copy and quit before it opens a window.
  The running copy's callback can then bring its window to the front.
- Its docs don't say how it finds the running copy on macOS. Its published source does: a Unix socket at
  `/tmp/<identifier, with dots and dashes as underscores>_si.sock`. That is `/tmp/com_e6code_desktop_si.sock` for
  release builds and `/tmp/com_e6code_desktop_dev_si.sock` for development runs. Both are outside the app's own
  folders, which BD-001 ("Its own folders only") and acceptance criterion 8 require.
- The Manager was asked in writing on 2026-12-03 which way to go:
  - **(a)** Use the plugin, and name the socket in `/tmp` here as an exception for the maintainer to approve. The
    socket holds no data. The plugin removes it at the quit, and a new start replaces one that a crash left.
  - **(b)** Build the same check inside the app's data folder. No exception is needed, but there is more of our own
    code to test, and a Unix socket's path is limited to 104 bytes on macOS (`sun_path` in `sys/un.h`), which a long
    user name could pass.
- Either way, a second copy must quit before it reads or writes any data, so the check runs before the window and the
  stored data are touched. Choice 2 relies on this: saves take turns within one copy of the app, and two copies running
  at once could both write the same `.saving` file. Whether the first window comes to the front is checked by hand
  (acceptance criterion 7).

## What follows from these

- **Dependencies:** serde 1.0.229 with its `derive` feature is new and shipped. serde_json 1.0.154 moves from a test
  dependency to a shipped one. Both are MIT OR Apache-2.0 and pass the licence check.
- **Window config:** `visible: false`, `minWidth: 600` and `minHeight: 400`. `center: true` stays, so the window opens
  centred at the default size if the app can't read the screens.
- **When the place is saved:** when the main window is asked to close, and when the app exits, and only if the place
  changed since the start or the last save. Moves and resizes are only noted in memory until then. A minimized or
  full-screen window keeps the place it had before. A crash loses the moves since the last save; the stored data
  stays readable.
- **Where data goes:** development runs use `~/Library/Application Support/com.e6code.desktop.dev/`: `window.json`,
  `.window.json.saving` during a save, and `set-aside/`. Release builds use the same names under `com.e6code.desktop`.
  WebKit keeps its own folders, named after the identifier (see [decision 0001](0001-foundation.md)). The full list of
  folders written comes from a live run, for acceptance criterion 8.
- **Unreadable data:** a file that isn't JSON, has no whole-number `dataVersion`, or is version 1 but doesn't match
  the format. It is moved, bytes unchanged, to `set-aside/window-unreadable-<n>.json`, under the first number no earlier
  copy has. A hard link makes the copy and refuses a name that exists, so no copy is ever written over; then the
  original name is removed. If that fails, the file stays where it is, and the run saves nothing over it. A file that
  can't be opened at all, for example for lack of permission, is also left where it is.
- **Newer data:** the app reads `dataVersion` first and on its own, so data from a newer version is left alone
  whatever else it holds. The run uses the defaults and saves nothing.
- **Upgrades:** this slice ships data version 1, so nothing upgrades yet. Proposed for later: the slice that raises the
  version keeps its copy of the old data in `set-aside/` too.
- **Not tested here:** a power cut during a save, which rests on the two syncs above; and the live checks for
  acceptance criteria 1, 7, 8 and 9, which need the built app on a Mac and are described in the pull request.
- **Errors at the start** (no screen found, no data folder) go to standard error, and the window still shows. The
  app's log is a later slice.
- **`pnpm dev:fresh` and restarts:** `tauri dev` restarts the app after a Rust change, with the same environment, so
  each restart is expected to be a new fresh start that sets another copy aside. Not observed yet.

## Added during the build

None yet. Points found after the approval go here.

## Sources

- Tauri configuration reference (`identifier`, window `visible`, `minWidth`, `minHeight`, `center`,
  `app.appDirectoriesOverride`): https://v2.tauri.app/reference/config/
- Tauri `PathResolver::app_data_dir`: https://docs.rs/tauri/2.13.0/tauri/path/struct.PathResolver.html
- Tauri `Monitor` (work area, scale factor): https://docs.rs/tauri/2.13.0/tauri/window/struct.Monitor.html
- Tauri `RunEvent` and `WindowEvent`: https://docs.rs/tauri/2.13.0/tauri/enum.RunEvent.html and
  https://docs.rs/tauri/2.13.0/tauri/enum.WindowEvent.html
- Single instance plugin: https://v2.tauri.app/plugin/single-instance/ and
  https://docs.rs/tauri-plugin-single-instance/2.5.5/; its macOS socket path from the published crate 2.5.5
  (`src/platform_impl/macos.rs`)
- Window state plugin: https://v2.tauri.app/plugin/window-state/
- Rust `File::sync_all`, `rename` and `hard_link`: https://doc.rust-lang.org/std/fs/struct.File.html,
  https://doc.rust-lang.org/std/fs/fn.rename.html and https://doc.rust-lang.org/std/fs/fn.hard_link.html
- `sync_all` on Apple systems: https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/unix.rs
- macOS manual pages `rename(2)` and `fcntl(2)` (`F_FULLFSYNC`), and `sys/un.h` in the macOS SDK (`sun_path`)
- crates.io metadata for serde, serde_json, tauri-plugin-single-instance, tauri-plugin-window-state,
  tauri-plugin-store and rusqlite: https://crates.io/
