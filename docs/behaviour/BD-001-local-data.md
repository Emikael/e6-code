# BD-001: local data

Version 2: two limits written out (the one-copy check failing; a file the app can't open). Spec:
[Platform](../SPEC.md#platform). Feature: local data and privacy, first part.

## Goal

The app remembers things between runs, on this Mac only, and never loses or damages what it stored. The first thing
it remembers is the window's size and place. Later slices store repositories, settings and agents the same way, under
the same guarantees.

## What the user sees

- After a quit and a new start, the window opens at the size and place it had when the app quit.
- If that place is on no connected screen (a display was unplugged), the window opens centred on the main screen at
  the default size.
- The window has a minimum size. A saved size that is smaller than that, or larger than the screen it opens on, is
  fitted to that screen.
- Nothing else on screen changes.

## What the app guarantees

- **Its own folders only.** Stored data lives in the app's own data folder for its identifier, in the standard macOS
  location. Release and development builds keep separate data. The app writes nothing in the user's home folder, in
  repositories, or in another application's folders.
- **Local only.** No data leaves the Mac. There is no account, sync or telemetry. Saving and loading make no network
  requests.
- **No half-written data.** A save either completes or leaves the previous data in place. A crash, a forced quit or a
  power loss during a save never leaves data the app can't read.
- **One copy at a time.** If the app starts while a copy with the same identifier runs, the running window comes to
  the front and the new copy quits without writing anything. If the app can't check for a running copy, it starts
  anyway (decided by the maintainer, 2026-12-04). Two copies could then both save the window's place; the last save
  wins, and nothing is damaged.
- **Unreadable data is kept.** If stored data can't be read, the app sets it aside in its own data folder, starts with
  defaults, and never deletes or overwrites the set-aside copy. A file the app can't open stays where it is, and the
  app saves nothing over it.
- **Newer data is left alone.** Stored data records the data version that wrote it. Data from a newer data version
  than the app knows is left byte for byte unchanged; the app runs with defaults and saves nothing over it.
- **Upgrades keep a copy.** This slice ships the first data version. From the next one on, a slice that changes the
  stored data upgrades older data at start and keeps a copy of the data as it was before the upgrade.
- **No secrets.** This slice stores no passwords, tokens or sign-ins.

## Developer commands

The README says where development runs keep their data, and how to start a development run with no stored data
without touching a release build's data.

## Acceptance criteria

1. In a development run, resize and move the window, quit, and start again: the window has the same size and place.
2. A test gives a saved place that lies on no current screen: the window opens centred on the main screen at the
   default size.
3. The window can't be resized below its minimum size. A test gives a saved size below the minimum, and one larger
   than the screen: both open fitted to the screen and at least at the minimum.
4. A test replaces the stored data with unreadable bytes: the app starts with defaults, the unreadable data is set
   aside with its bytes unchanged, and a second start neither deletes nor overwrites it.
5. A test stores data marked with a newer data version: the app starts with defaults, and after a resize and a quit
   the stored data is byte for byte unchanged.
6. A test stops a save part way: reading afterwards gives either the data from before the save or the data from after
   it. The pull request says how the save was stopped.
7. Starting the built app a second time while it runs brings the first window to the front, and the second copy quits
   without opening a window. The pull request says how this was tried.
8. The pull request lists every folder the app wrote to during a development run and a release build run, and how
   that was observed. Each is inside the app's own folders for its identifier. A window size saved by a development
   run doesn't change a release build's window, and the other way round.
9. No network request leaves the app at start or on save. The pull request says how this was checked.
10. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
11. `docs/provenance/BD-001.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0002-local-data.md`, with a short reason each. The maintainer approves them in review.

- How data is stored: the format, any storage library, and where inside the app's own folders.
- How a save is made all or nothing, and how a test proves it.
- How the app keeps to one copy per identifier.
- The minimum and default window sizes, and how a size is fitted to a screen.
- How a development run starts with no stored data.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

Repositories, settings, agents and tasks (their slices store them); passwords, tokens and the system keychain; a
visible place that shows where data is, and ways to reset or export it; telling the user that data was set aside; full
screen and more than one window; the app's log; backups beyond the copies named here; the design system and colours.
