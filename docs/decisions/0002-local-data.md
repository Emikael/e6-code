# 0002: Local data choices

Status: approved by the maintainer on 2026-12-04: all five choices below, as proposed. Task ENG-411, for
[BD-001](../behaviour/BD-001-local-data.md) version 2, released on `main` at `e777e01`. Choice 3, one copy per
identifier, follows the Manager's ruling of 2026-12-03: the check stays inside the app's own data folder, with no
exception to acceptance criterion 8.

BD-001 asks for tools that are widely used and well documented. This slice adds two libraries to the app: serde, the
common Rust library for reading and writing data, and libc, Rust's bindings to the system's C functions, which the
build already had through Tauri. The rest uses Rust's standard library and Tauri.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How data is stored | One JSON file for each kind of data, in the app's data folder, `~/Library/Application Support/<identifier>`. That is the folder Tauri's `app_data_dir` names on macOS; the app builds the path itself from the home folder and the run's identifier (see "Which identifier a run uses" below), because the one-copy check (choice 3) runs before Tauri starts. This slice stores one file, `window.json`. Each file holds the data version that wrote it, then the data: `{"dataVersion": 1, "data": {...}}`. The window's place is in logical points: the top-left corner of its frame, and the size of its content. serde and serde_json read and write the files. | MIT OR Apache-2.0 (serde 1.0, serde_json 1.0) | Shipped | serde is the standard way to read and write data in Rust, and serde_json was already a test dependency. A person can read JSON. The app reads the version on its own, before the data, so it knows newer data whatever that data holds. One file for each kind keeps an unreadable file from taking other data with it. The folder is named after the identifier, so development and release data stay apart. Every debug build uses the development identifier, so even a debug program started on its own can't reach a release build's data. | tauri-plugin-window-state 2.5 and tauri-plugin-store 2.5 (both Apache-2.0 OR MIT). Each keeps its own file format, so the rules for unreadable data, newer data and all-or-nothing saves would rest on their code, not on tests of ours. The window-state docs don't describe them. SQLite through rusqlite 0.43 (MIT). Its saves are all or nothing by design, but it adds a C library and a schema for one small record. |
| How a save is all or nothing, and the proof | Each save writes the new bytes to a file of its own beside the stored file, `.<name>.<process id>-<n>.saving`, created only if no file has that name. It syncs that file to the disk, renames it over the stored file, then syncs the folder. A save that fails before the rename removes its file. Saves through one store take turns. Two saves at once, even from two copies of the app, write two files: the last rename wins, and the stored file always holds one whole save (BD-001 version 2). At the start, a store that can save removes the files of saves whose process has ended: `kill(2)` with signal 0, sent only to a positive id, finds no such process. A file of a process still running, and any other name, stay. Reading never looks at these files. **Proof:** the test `a_save_stopped_at_any_step_leaves_the_data_from_before_or_after_it` in `src-tauri/src/store/tests.rs`. It runs its own test program again as a child process, which saves and waits at one of four named steps: part of the bytes written, all written, synced, renamed. The test kills the child with SIGKILL and reads the file. It does this at each step, with and without data stored before (8 cases), and expects the data from before or after the save, nothing set aside, and a next save that works. In the same file, `two_saves_at_once_leave_one_of_them_whole` runs a second store's whole save while the first is part way through its own, and expects both to succeed and the file to hold one of them; `a_save_that_fails_leaves_no_file_behind` and `files_left_by_stopped_saves_are_removed_at_the_start` check the rest. | — (Rust standard library) | The save is shipped; the test is dev-only | macOS's `rename` guarantees that the stored file always exists, even if the system crashes during the rename. Rust's `File::sync_all` calls `fcntl(F_FULLFSYNC)` on Apple systems, which also asks the drive to write out its buffers, so the new bytes are stored before the rename points at them. Named steps make each kill land at a known point; a kill at a random time rarely lands inside a save. A name of its own for each save means two writers never share a file. | Writing the stored file in place: the red test showed a stop leaving half a file, which the next start set aside. One fixed `.<name>.saving` file for every save: two copies that run when the one-copy check fails would write into the same file, and the red test showed the first save failing. A loop that kills a saving child at random times: it can't show that it hit each step. |
| One copy per identifier | The running copy holds a write lock on `instance.lock`, an empty file in its data folder. A copy that can't take the lock asks the system which process holds it, sends that process SIGUSR1, and quits before it opens a window or reads any data. The running copy watches for SIGUSR1 and brings its window to the front each time one comes. `src-tauri/src/one_copy.rs`; details below. | libc 0.2.191 (MIT OR Apache-2.0), for the system calls | Shipped | All it writes is one empty file, in the app's own data folder. The system drops the lock when the process ends, however it ends, so a crash or a forced quit leaves nothing that blocks the next start. The data folder belongs to one user, so another user's copy never meets it. There is no socket, so no path-length limit. | tauri-plugin-single-instance 2.5.5: its socket is in `/tmp`, and its name depends only on the identifier, so every user on the Mac shares it. A Unix socket in the data folder, a named pipe, and a file that holds the process id: see below. |
| Window sizes, and fitting a size to a screen | Default content size 800 × 600 points, minimum 600 × 400. `tauri.conf.json` sets `width`, `height`, `minWidth` and `minHeight`; `src-tauri/src/window_place.rs` has the same numbers, and a test checks that they match. The window starts hidden and gets its place before it shows. With no saved place, or one that overlaps no connected screen, it opens at the default size, centred on the main screen. Otherwise it stays on the screen it overlaps most. Its size is kept between the minimum and that screen's size, and it moves just enough to lie wholly on that screen. A screen here is its work area: the part the menu bar and the Dock leave free, in logical points, each screen converted with its own scale factor. On a screen smaller than the minimum, the minimum wins. | — | Shipped | 800 × 600 is the size the window already had (BD-000). 600 × 400 leaves room for a later sidebar beside the content and still fits small screens; the design slice can change either number in one place each. macOS places windows in logical points, so screens with different scale factors compare correctly. A hidden start means the window never shows at the default place first. | Fitting in physical pixels: two screens with different scale factors would overlap wrongly. Fitting to the main screen only: a window saved on a second screen that is still connected would jump to the main one. |
| How a development run starts with no stored data | `pnpm dev:fresh` runs the development app with `E6_CODE_FRESH_START=1`. A run with the development identifier and that variable set to `1` moves the stored file, bytes unchanged, to `set-aside/window-fresh-start-<n>.json`, and opens with the defaults. A release build ignores the variable. Newer data, and a file the app can't read, stay where they are, and that run saves nothing over them. | — | The command is dev-only; the check ships | One command, and nothing is deleted: a developer can put the old file back. The identifier check keeps a release build's data safe even if the variable is set. | Deleting the data folder by hand: the data is lost, with no copy. A config that points the data folders at a new temporary folder (`app.appDirectoriesOverride`): the run's own saves are lost after it, and it needs another config file. |

### One copy per identifier

How it works, in `src-tauri/src/one_copy.rs`:

1. Before Tauri starts, the app builds its data folder's path (choice 1), makes the folder if it is missing, and opens
   `instance.lock` in it, creating it empty if needed. It never writes to that file.
2. It sets SIGUSR1 to be ignored, so the signal can't end it, and opens a kernel queue (`kqueue(2)`, `EVFILT_SIGNAL`)
   that records each SIGUSR1 sent to the process, even an ignored one.
3. It asks for a write lock on the whole file, without waiting (`fcntl(2)`, `F_SETLK`). If it gets it, it is the first
   copy. It opens its window, then answers each SIGUSR1 on a thread of its own: it shows the app if it is hidden (⌘H),
   brings the window back from the Dock, shows it and focuses it (`src-tauri/src/front.rs`). On macOS a request to
   focus a window does nothing while the window can't be seen, and it can't be seen while the app is hidden, so the
   app comes first. The test `the_window_comes_to_the_front_from_any_state` checks that order on a model of the app
   and its window; how a live window behaves is tried by hand. A request that came while the window was being set up
   waits in the queue and is answered then.
4. If another process holds the lock, the app asks the system which one (`F_GETLK`), sends it SIGUSR1 (`kill(2)`), and
   quits. It has written nothing: opening a file that exists, without truncating it, changes neither its size nor its
   times.
5. If the lock changes hands between the two looks, because the holder just quit, it looks again, up to 5 times.

Opening the app again from the Finder or the Dock while it runs starts no second process: macOS tells the running copy,
and it brings its window to the front too (`RunEvent::Reopen`).

Why these parts:

- **A record lock (`fcntl`), not `flock(2)`.** The system drops both when the process ends. Only a record lock tells
  another process which process holds it, and that is how the second copy finds the first. A lock taken with `flock(2)`
  on the same file still blocks the claim, but names no process (the system gives the id -1), so the app never signals
  it.
- **A signal, not a message.** The second copy must write nothing. A signal writes nothing and needs no path. The
  system lets a process signal only processes of the same user (`kill(2)`), and the data folder belongs to one user
  anyway.
- **The queue comes before the lock.** A copy that starts a moment after the first one can't end it, although
  SIGUSR1's default action ends a process, and its request isn't lost.

Rejected:

- **tauri-plugin-single-instance 2.5.5** (Apache-2.0 OR MIT), from the Tauri project. Its docs don't say how it finds
  the running copy on macOS. Its published source puts a Unix socket at
  `/tmp/<identifier, with dots and dashes as underscores>_si.sock`. That is outside the app's own folders (BD-001,
  acceptance criterion 8), and the name depends only on the identifier, so a second user's copy on the same Mac could
  reach the first user's socket.
- **A Unix socket in the data folder.** A socket's path is limited to 104 bytes on macOS (`sun_path` in `sys/un.h`),
  which a long user name could pass. The build sandbox also refuses to create one (`EPERM`), so it couldn't be tested
  here.
- **A named pipe in the data folder.** A write to a pipe changes its modified and changed times, so the second copy
  would change a file. Seen on this Mac.
- **A file that holds the running copy's process id.** A crash leaves the file behind, and the next start must guess
  whether that id still belongs to the app. Two copies that start together can both find no file and both write one.

What the user sees:

- **Usual case:** the running window comes to the front, and the new copy quits without opening a window.
- **The request can't be sent:** the lock names no process, the system refuses the signal, or the lock kept changing
  hands. The new copy still quits without writing, so the guarantee holds, but the user sees nothing happen. The
  reason goes to standard error; the app's log is a later slice.
- **A long path:** no limit applies. The test `a_copy_in_a_folder_with_a_long_path_is_reached` uses a lock file whose
  path is longer than 104 bytes.

**When the check itself fails**, the app writes the reason to standard error and starts anyway, without the check.
That happens with no home folder, a data folder that can't be made, or a system that refuses the lock call, for example
on a volume without record locks. Quitting instead would keep two copies apart, but the app couldn't start at all on
such a Mac, and the user wouldn't see why. The cost of starting anyway: two copies could then run at once and both
save the window's place. The last save wins, and nothing is damaged, as BD-001 version 2 asks: each save writes a file
of its own (choice 2). The app starts anyway: decided by the maintainer, 2026-12-04.

Limits, for review and for later slices:

- **One claim per process.** Closing any descriptor a process has for the lock file drops all its locks on that file
  (`fcntl(2)`). So nothing else in the app may open `instance.lock`, and the claim is made once.
- **Programs the app starts inherit the ignored SIGUSR1.** An ignored signal stays ignored across `execve(2)`. A later
  slice that starts agents or tools must set SIGUSR1 back to its default action in them.
- **A process id can be reused.** Suppose the running copy quits between the second copy's look and its signal, and
  the system gives the same id to a new process of the same user in that moment. That process gets SIGUSR1, which ends
  it unless it handles or ignores the signal. This is very unlikely, and no call closes the gap: `kill(2)` names a
  process only by its id.
- **Deleting `instance.lock` by hand while the app runs** lets the next copy make a new file, lock it, and run too.
- **SIGUSR1 sent by hand** (`kill -USR1`) brings the window to the front. Harmless.
- **`tauri dev` restarts:** if the old process hasn't ended when `tauri dev` starts the new one after a Rust change, the
  new one quits as a second copy. Not observed.

Choice 2 doesn't rely on this check: saves take turns within one copy of the app, and two copies running at once write
separate files. How acceptance criterion 7 was tried, and what wasn't, is in the pull request.

## What follows from these

- **Dependencies:** serde 1.0.229 with its `derive` feature is new and shipped. serde_json 1.0.154 moves from a test
  dependency to a shipped one. libc 0.2.191 is new as a direct dependency; the build already had it through Tauri, so
  the lockfile only adds it to the app's own list. All three are MIT OR Apache-2.0 and pass the licence check.
- **Window config:** `visible: false`, `minWidth: 600` and `minHeight: 400`. `center: true` stays, so the window opens
  centred at the default size if the app can't read the screens.
- **When the place is saved:** when the main window is asked to close, and when the app exits, unless the place is the
  one last read from the file or saved. So a run that started from stored data and didn't move the window writes
  nothing. A run writes even if the window didn't move when it started with no stored data, when it set its data aside,
  or when the stored place was moved to fit the screens. Moves and resizes are only noted in memory until then. A
  minimized or full-screen window keeps the place it had before. A crash loses the moves since the last save; the
  stored data stays readable.
- **Where data goes:** development runs use `~/Library/Application Support/com.e6code.desktop.dev/`: `instance.lock`,
  which stays empty, `window.json`, `.window.json.<process id>-<n>.saving` during a save, and `set-aside/`. A save that
  was stopped leaves its file until a later start removes it. Release builds use the same names under
  `com.e6code.desktop`. `instance.lock` stays after the quit; its lock doesn't.
  WebKit keeps its own folders, named after the identifier (see [decision 0001](0001-foundation.md)). The full list of
  folders written comes from a live run, for acceptance criterion 8.
- **Which identifier a run uses:** every debug build uses `com.e6code.desktop.dev`, whatever its config says, and a
  release build uses the one in its config, `com.e6code.desktop`. The app sets the identifier in Tauri's config once,
  at the start, before anything reads it (`session::run_identifier`), so the data folder, the one-copy check, the fresh
  start check and Tauri agree. `pnpm dev` already ran with the development identifier from its config; the rule also
  covers `target/debug/e6-code` started on its own, which used the release identifier before. Limits, not checked:
  - The debug program started on its own runs outside any app bundle, and the Info.plist built into it names no
    `CFBundleIdentifier`. The rule sets the app's own folder; which names macOS and WebKit give their own folders for
    that program was not checked.
  - A bundle made with `tauri build --debug` would keep the release identifier in its Info.plist, while its own data
    goes to the development folder. The repository's scripts make no such bundle.
- **Unreadable data:** a file that isn't one JSON object (cut short, for example), has a `dataVersion` value that
  can't be read or no `dataVersion` value that gives a version (both under newer data, below), has `dataVersion` 0, or
  is version 1 but doesn't match the format. It is moved, bytes unchanged, to
  `set-aside/window-unreadable-<n>.json`, under the first number no earlier copy has. A hard link makes the copy and
  refuses a name that exists, so no copy is ever written over; then the original name is removed. If that fails, the
  file stays where it is, and the run saves nothing over it. A file that can't be opened at all, for example for lack
  of permission, is also left where it is, and the run saves nothing over it, as BD-001 version 2 asks. Test:
  `a_file_that_cannot_be_read_is_left_alone_and_nothing_is_saved_over_it` in `src-tauri/tests/store.rs`.
- **Newer data:** a JSON object whose `dataVersion` gives a version above 1. The app reads only the top level of the
  file for it and skips the other values without reading them, so newer data is left alone, byte for byte, whatever its
  data holds: a number too large for any number type, or nesting deeper than a full read allows. The rest of the file
  must still be JSON: a newer file cut short is unreadable, and is set aside with its bytes unchanged. With newer data,
  the run uses the defaults, saves nothing, and removes no file a stopped save left. What a `dataVersion` value gives:
  - A whole number written without a fraction or an exponent, from 0 to 2^64 − 1, is that version.
  - A number that a 64-bit float holds as a whole number of 2^64 or more, however it is written
    (`18446744073709551616`, a whole number of 300 digits, `1e20`), counts as the largest version, so the file is left
    alone.
  - Any other number, such as `2.0`, `2e0`, `1.5` or `-2`, gives no version.
  - A value that isn't a number (`null`, text), or a number beyond a float's range (`1e400`, a whole number of 400
    digits), can't be read, and the whole file is unreadable, even when another `dataVersion` value is a version.
  - When `dataVersion` is given more than once, the largest version among the values counts, and a value that gives no
    version is passed over. With no version at all, the file is unreadable.

  Tests: `newer_data_is_left_alone_whatever_its_data_holds`, `a_version_given_twice_or_too_large_to_hold_is_left_alone`
  and `version_numbers_at_the_edges_set_the_file_aside_or_leave_it_alone` in `src-tauri/tests/store.rs`.
- **Upgrades:** this slice ships data version 1, so nothing upgrades yet. Proposed for later: the slice that raises the
  version keeps its copy of the old data in `set-aside/` too.
- **Not tested here:** a power cut during a save, which rests on the two syncs above.
- **Checked live:** acceptance criteria 1, 3, 7 (with the app's window as the first copy, in all 4 window states:
  covered by another app, minimized, hidden, and minimized then hidden), 8 and 9 were checked by the maintainer on the
  built app at `c90a948`, and passed: see
  [the maintainer's comment on the pull request](https://github.com/Emikael/e6-code/pull/7#issuecomment-7411196150).
  These checks are not automated tests.
- **Errors at the start** (no screen found, no data folder, no check for another copy) go to standard error, and the
  window still shows. The app's log is a later slice.
- **`pnpm dev:fresh` and restarts:** one `pnpm dev:fresh` run was observed live: it set the stored file aside, with the
  same SHA-256 as before, and opened at the defaults, and the next `pnpm dev` opened where the fresh run left the
  window. `tauri dev` restarts the app after a Rust change, with the same environment, so each restart is expected to
  be a new fresh start that sets another copy aside. A restart after a Rust change is not observed yet.

## Added during the build

None yet. Points found after the approval go here.

## Sources

- Tauri configuration reference (`identifier`, window `visible`, `minWidth`, `minHeight`, `center`,
  `app.appDirectoriesOverride`): https://v2.tauri.app/reference/config/
- Tauri `PathResolver::app_data_dir`: https://docs.rs/tauri/2.13.0/tauri/path/struct.PathResolver.html
- Tauri `Monitor` (work area, scale factor): https://docs.rs/tauri/2.13.0/tauri/window/struct.Monitor.html
- Tauri `RunEvent` and `WindowEvent`: https://docs.rs/tauri/2.13.0/tauri/enum.RunEvent.html and
  https://docs.rs/tauri/2.13.0/tauri/enum.WindowEvent.html
- Tauri `Context::config_mut`: its docs in the published crate 2.13.0 (`src/lib.rs`), read from the crate cache
- Tauri `AppHandle::show` on macOS: its docs in the published crate 2.13.0 (`src/app.rs`), and how tauri-runtime-wry
  2.13.0 and tao 0.38.0 carry it out and handle a focus request, from their published source in the crate cache. The
  files and lines are in the [provenance note](../provenance/BD-001.md).
- Single instance plugin: https://v2.tauri.app/plugin/single-instance/ and
  https://docs.rs/tauri-plugin-single-instance/2.5.5/; its macOS socket path from the published crate 2.5.5
  (`src/platform_impl/macos.rs`)
- Window state plugin: https://v2.tauri.app/plugin/window-state/
- Rust `File::sync_all`, `rename` and `hard_link`: https://doc.rust-lang.org/std/fs/struct.File.html,
  https://doc.rust-lang.org/std/fs/fn.rename.html and https://doc.rust-lang.org/std/fs/fn.hard_link.html
- `sync_all` on Apple systems: https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/fs/unix.rs
- Rust `std::env::home_dir`: https://doc.rust-lang.org/std/env/fn.home_dir.html
- libc 0.2.191 for Apple systems (`fcntl`, `flock`, `kqueue`, `kevent`, `kill`, `signal`): https://docs.rs/libc/0.2.191/
- macOS manual pages `rename(2)`, `fcntl(2)` (`F_FULLFSYNC`, `F_SETLK`, `F_GETLK`), `flock(2)`, `kqueue(2)`, `kill(2)`,
  `execve(2)`, `signal(3)` and `unix(4)`, and `sys/un.h` in the macOS SDK (`sun_path`)
- crates.io metadata for serde, serde_json, libc, tauri-plugin-single-instance, tauri-plugin-window-state,
  tauri-plugin-store and rusqlite: https://crates.io/
