# BD-005: settings, Appearance and Keyboard shortcuts

Version 1. Spec: [Platform](../SPEC.md#platform). Design: [direction A](../design/DIRECTION.md) §3 (dock, keyboard,
narrow windows), §4 (screen 7; "Phase 2 build"), §5 (colour and the look), §6 (Dock · footer, Popover, Keycap, Settings
· section list, Settings · theme tile, Settings · shortcut row), §7 (motion) and §8 (accessibility). Feature: settings,
the theme choice and the list of keyboard shortcuts.

## Goal

The user chooses whether E6 Code is light, dark or follows macOS, and the app remembers it. The user can see which
keyboard shortcuts work. Where this description and the design disagree, this description wins; tell the Manager.

This slice builds on BD-002 and works with no repository in the app.

## What the user sees

### Opening and closing

- **Open** with ⌘, (its menu item is in the E6 Code menu), or with the settings chip (a gear) in the dock's foot.
  Settings shows in the window, in the content column; the dock stays. The settings chip looks selected while Settings is
  open (§6). Pressing ⌘, again keeps it open.
- **Close** with Esc or the back button at the top. The window shows what it showed before, and focus returns to where
  Settings was opened from.
- **Esc** is a plain close key while Settings is open, as for closing a sheet. It isn't a menu item. An open menu or
  dialog takes Esc first, and Settings stays.
- **The back button** shows a back arrow and the name of the open repository. With no repository, the word is "Back".

### The page

- Screen 7 as drawn: the heading, a list of two sections on the left, **Appearance** and **Keyboard shortcuts**, and one
  scrolling page on the right that holds both. Choosing a section brings it into view and marks it. No other section
  appears.

### Appearance

- **Theme** has three tiles: **System**, **Light** and **Dark** (§6). System is selected until the user chooses.
- The line under the tiles says what System follows now, in the design's words ("Follows macOS. Now dark."), and
  changes when macOS changes.
- A choice applies to the window at once.
- **The theme chip** in the dock's foot shows a moon while the window is dark and a sun while it is light. It opens a
  small solid menu with the same three choices, the current one marked. Choosing one applies it. Esc, or a click
  elsewhere, closes the menu and changes nothing. The chip and the tiles always agree.
- **Narrow windows.** Below 1120 px, both chips stay in the dock's foot, stacked under the Loop, with tooltips.

### Keyboard shortcuts

- The list is grouped, with the groups **App** and **Repositories** (screen 7). Each row has a name and its keys as
  keycaps. The heading's line about the menu bar stays true with the Esc row below: it says, for example, that shortcuts
  with a menu item are also in the menu bar. The exact words are a choice for the implementer.
- The list is built from the app's own menu. It shows E6 Code's menu shortcuts in this build, which means those its
  slices add: the standard macOS ones (such as ⌘Q and ⌘C) aren't listed. Each is listed once, and never one that doesn't
  work in the build. A later slice that adds a shortcut to the menu doesn't have to write it into the list a second time.
- **One row isn't from the menu:** Esc, to close Settings, in the App group.
- Rows use the names that screen 7 draws. Menu items keep the usual Mac titles ("Settings…", for example).
- A group with no shortcut in the build isn't shown.
- In this slice the list has opening and closing Settings. Others appear as their slices add them: BD-003 adds ⌘O to
  App, and BD-004 adds the Repositories shortcuts.

## What the app guarantees

- **The choice is kept** between runs, under BD-001's guarantees. It is the only new data this slice stores. If the saved
  choice can't be read, the app uses System, and BD-001 keeps the unreadable data. If a choice can't be saved (newer
  data, a file the app can't open, a full disk), it applies for this run, with no message.
- **System follows macOS** while the app runs. With Light or Dark chosen, a change in macOS doesn't change the window.
- **The app follows the theme shown:** the colour roles, glass, glows and the Loop art for light or dark (BD-002), not
  the macOS appearance, when the two differ. The app's menus and alerts, the About window and the folder chooser, which
  macOS draws, follow the chosen theme too. The menu bar strip itself follows macOS.
- **No flash of the other theme.** At start and during a resize, the window never shows the theme that isn't chosen,
  also when the choice differs from macOS. BD-002's no-flash guarantee applies to the chosen theme.
- **Motion.** A theme change crossfades in 200 ms, as in BD-002. With Reduce Motion on, it is instant. This slice adds no
  other motion.
- **Reduce Transparency** keeps working as in BD-002, in both themes.
- **Keyboard and VoiceOver.** Everything here can be done without a pointer. The three tiles behave as one group of
  radio buttons. A tile reads as design §8 says ("System, follows macOS, now dark, selected"). Both chips are reachable
  by Tab, have spoken names, and the theme chip's name tells the current choice. Targets are at least 24 × 24 px.
- **Nothing sent.** This slice makes no network request.

## Changes to earlier slices

- **BD-002, theme:** the window follows the user's theme choice. With System, the default, it behaves as before.
- **BD-002, dock foot:** it gains the theme chip and the settings chip. In a narrow window it shows the Loop and the two
  chips, not the Loop alone, so BD-002's criterion 4 and its test change to match.
- **BD-002, shortcuts:** the menus gain the Settings item (⌘,), and it counts in the rule that every shortcut is a menu
  item. Esc closing Settings is the one exception to that rule. BD-002's test of key combinations stays as it is, since
  Esc has no ⌘, ⌃ or ⌥.
- **BD-002, icons:** if this slice is the first to draw an icon, it adds Phosphor, regular weight, with its licence
  notice.
- **BD-001:** the theme choice is new stored data, so it needs the next data version, with the upgrade and the copy that
  BD-001 requires. The window's saved size and place survive the upgrade.

## Built at the same time as BD-003

- **Who owns what.** This slice owns the two chips in the dock's foot, Settings and ⌘,. BD-003 owns the dock above the
  foot, the content column's first run and the ⌘O menu item.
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
    first run.
- **Removing.** BD-006, built after BD-003, adds removing. Removing the open repository while Settings is open keeps
  Settings open and updates the back button: it carries the name of the repository that opens next, or "Back" with none
  left. Whichever of BD-006 and this slice merges second makes this true and tests it.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried.

1. (test) Settings opens from its shortcut (⌘,), its menu item and the settings chip, and the chip looks selected while
   it is open. Esc and the back button each close it, show what was there before, and return focus to where it was
   opened from. With the theme chip's menu open over Settings, Esc closes only the menu.
2. (test) With no repository, the back button shows the back arrow and "Back".
3. (test) With nothing stored, System is selected. The line under the tiles names the current macOS appearance and
   changes with it.
4. (test) With macOS dark, choosing Light makes the window light at once, and a later change in macOS leaves it. Choosing
   System follows macOS again. The same holds from the theme chip's menu, and the chip shows the moon or the sun for the
   theme shown. Closing the menu with Esc changes nothing.
5. (test) The choice survives a quit and a new start. Data from before this slice is upgraded, a copy of it is kept, and
   the window's size and place are unchanged.
6. (test) With unreadable stored data, the app starts with System, and the data is set aside with its bytes unchanged.
7. (test) When a choice can't be saved, it applies for this run and no message shows.
8. (test) A chosen theme change crossfades in 200 ms, and is instant with Reduce Motion on.
9. (test) The shortcut list holds each of E6 Code's menu shortcuts once, with the keys the menu has, plus the Esc row,
   and nothing else: no standard macOS shortcut. Rows that screen 7 draws carry its names. A test that adds a shortcut to
   the menu sees it in the list. A group with no shortcut isn't shown.
10. (test) BD-002's test of key combinations still passes, with ⌘, among the menu items. No menu item has Esc.
11. (test) Settings holds the two sections and no other.
12. (test) The theme tiles can be reached and chosen from the keyboard, and the tiles and both chips have the spoken
    names described above.
13. (test) Below 1120 px, the dock's foot shows the Loop with both chips stacked under it, each with a tooltip.
14. (live) The pull request has screenshots of Settings at 1440 × 900 in dark and in light, below 1120 px, and at the
    minimum size, with nothing overlapping or cut off.
15. (live) With Light chosen and macOS dark, and the other way round, a start and a resize show no flash of the other
    theme.
16. (live) With the chosen theme different from macOS, the app's menus and alerts, the About window and the folder
    chooser, as far as this build has them, follow the chosen theme; the menu bar strip follows macOS. If the check finds
    one of them that macOS won't theme, the pull request names it and `docs/decisions/0005-settings.md` records it as a
    known limit for the maintainer. That alone doesn't fail the slice.
17. (live) VoiceOver reads the tiles and chips as above.
18. (test) If BD-003 is already merged: data written by BD-003's build is upgraded, with the repositories and the
    window's size and place kept, and the meeting points above hold.
19. (test) If BD-006 is already merged: removing the open repository while Settings is open keeps Settings open and
    updates the back button as described above.
20. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
21. `docs/provenance/BD-005.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0005-settings.md`, with a short reason each. The maintainer approves them in review.

- How the theme choice is stored and applied before the window first draws.
- How the shortcut list is built from the menu, and how it gets each row's name and group.
- The words of the heading's line about the menu bar.
- How a theme tile draws its small preview while every colour still comes from BD-002's shared set.
- How Settings lays out below 1120 px and at the minimum size.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- The release 1 sections of Settings: parallel limit, alerts, review agent, updates, GitHub app and coding tools.
- Changing shortcuts, searching settings, text zoom, the jump field and ⌘K.
- Anything about repositories beyond what "Built at the same time as BD-003" describes.
