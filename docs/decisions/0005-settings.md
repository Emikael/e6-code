# 0005: Settings choices

Status: approved by the maintainer on 2026-12-05, and the changes of the later rounds on 2026-12-07. Task ENG-416, for
[BD-005](../behaviour/BD-005-settings.md) version 1, built on `main` at `4fd73e2`, in parallel with BD-003.

This slice adds one npm package, `@phosphor-icons/react` 2.1.10 (MIT), the icon set BD-005 names, regular weight,
imported one icon per file. Its licence ships with the app in `src-tauri/THIRD-PARTY-NOTICES.txt`, the notice BD-003
added for the same package. It turns on one more feature, `NSDistributedNotificationCenter`, of objc2-foundation 0.3.2
(MIT), already a direct dependency, to hear macOS's appearance change. The rest uses React, plain CSS, WebKit and Tauri.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the theme choice is stored and applied before the window first draws | A file of its own, `settings.json`, under BD-001's store, holding `system`, `light` or `dark`. It raises the data version to 3, after BD-003's 2: the window's place is upgraded from versions 1 and 2, the repository list, new in version 2, from 2, and a `settings.json` kept under 2 by an earlier build of this slice is upgraded too. The upgrade steps are BD-003's, with a copy kept in `set-aside` (`src-tauri/src/store.rs`). If the upgraded file can't be saved, the next start upgrades it again and finds the same copy already kept, so one copy is kept however often it starts. The core reads the choice and macOS's appearance (`AppleInterfaceStyle`) before the window is made (`src-tauri/src/theme.rs`). Before it shows the hidden window, it asks macOS to draw the app in the chosen theme (`set_theme`; none for System) and paints the window's background in the theme shown, from the shared set. Its plugin adds a script that runs before the page's scripts and marks the page's root with `data-theme-choice` and `data-macos-appearance`; the page sets `data-appearance` from them on its first run, so the first frame is right. The core follows the distributed notification `AppleInterfaceThemeChangedNotification`, marks the page again and sends it an `e6-theme` event. AppKit holds that notification back while the app is inactive, and the window's own theme change (`WindowEvent::ThemeChanged`) comes from the same notification, so it waits too; the core doesn't use it. With System chosen, the window draws in macOS's appearance, so the page takes a change of the web view's dark query as macOS's change and shows it at once (`src/theme/appearance.ts`); the core's next mark agrees with it. With Light or Dark chosen, the query follows the choice, and only the line "Now dark" waits until the app is next active. That the web view's query changes while the app is inactive is checked live by QA before the merge. The page saves a choice with the `choose_theme` command; a failed save is logged, and the choice holds for the run. | objc2-foundation 0.3.2 (MIT), one more feature | Shipped | Once the app draws in a chosen theme, the web view's dark query reports the chosen theme, not macOS's, so only the core can tell the page what macOS shows. A file of its own keeps the window place's file and its tests unchanged. Reading before the window exists is what makes "no flash" hold. | Keeping the choice in the page's `localStorage`: outside BD-001's guarantees, and the core couldn't read it before the first draw. Putting the choice into the window place's file: one file for two unrelated kinds of data. |
| How the shortcut list is built from the menu | Each item of the app's own in `src-tauri/src/menu.rs` is a `Command` with its menu title, its key, the name the list shows and its group (App or Repositories). `shortcut_list` walks the menu bar's description, `MENUS`, and lists each `Command` with a key once, in menu order, with the key as macOS shows it, one keycap per key. The standard macOS items are a different kind of entry, so they can't be listed. The page asks the core's `shortcuts` command and adds one row of its own, Esc ("Close settings", App). Groups with no row are hidden. A test adds a `Command` to a menu and sees it in the list. Each `Command` holds the key as shown ("⌘,") and as given to macOS ("CmdOrCtrl+,"); `src-tauri/tests/native_menu.rs` reads the installed menu bar back from AppKit and fails when the two disagree. | — | Shipped | One description makes both the menu bar and the list, so a later slice adds a shortcut once. | A list written by hand in the page: it would drift from the menu. Reading the installed menu bar back from AppKit: it holds the standard items too, and names, not the list's names. |
| The words of the heading's line about the menu bar | "Shortcuts with a menu item are also in the menu bar" | — | Shipped | True of every row, including Esc, which has no menu item. | "All shortcuts are in the menu bar": false for Esc. |
| How a theme tile draws its preview with every colour from the shared set | The shared set's light and dark blocks now match any element marked `data-appearance`, not only the page's root (`src/theme/values.css`). Each tile's preview is a few plain spans marked with its theme, so they take that theme's values whatever the window shows. System shows a light half and a dark half. | — (CSS) | Shipped | No colour outside the set and no copy of it; the colour scan still covers the styles. | An image of each theme: its colours would leave the set. A second copy of the values for previews: two places to change. |
| How Settings lays out below 1120 px and at the minimum size | From 1120 px: the section list (220 px) beside one scrolling page, at most 720 px wide. Below 1120 px: the section list becomes one row above the page, and the tiles (168 × 98) wrap, so at 600 × 400 the content's 492 px holds two tiles a row. The dock's foot stacks the Loop, then the two chips, in a column, each chip 24 px with a tooltip. | — (CSS) | Shipped | Nothing is cut off at the minimum, and the order of things stays the same for the keyboard. | Hiding the section list when narrow: one way in fewer. Scaling the tiles down: the previews would get too small to read. |

## The rest of Settings

- **The menu item (proposed).** "Settings… (⌘,)" goes in the E6 Code menu after About, between separators, as in most
  Mac apps. It sends the page an `e6-open-settings` event. No menu item has Esc; a test checks it. While a dialog shows,
  the menu item and ⌘, do nothing: the dialog is answered first, as with a modal dialog on the Mac (the Manager,
  2026-12-07).
- **Esc.** The shell's root carries an `onKeyDown` prop and is focusable (`tabIndex={-1}`, so focus doesn't fall to the
  page's body after a click on a blank part). It closes Settings only while Settings is open, on Esc with no ⌘, ⌃ or ⌥
  held, and only when no inner control has handled the key (`defaultPrevented`). It sits on the root, not on Settings,
  because the chips sit outside Settings and BD-005 says Esc works while Settings is open. It is still a focused
  element's prop, not a window or document listener. Two things keep one Esc to one layer: the theme menu stops Esc
  (`preventDefault` and `stopPropagation`), and Settings never shows under a dialog: it can't open under one, and it
  closes whenever one shows, the first view's included. BD-003's dialog calls `preventDefault` only (`leaveOnEscape` in
  `src/prompt.tsx`); the shell's `defaultPrevented` check stays as a guard.
- **Focus.** Settings takes focus when it opens; closing it with Esc or the back button returns focus to the control it
  was opened from. When a meeting point with BD-003 closes it, a dock item the user opened keeps focus, and a new view
  from the core returns focus to that control only if focus was in Settings.
- **The back button** carries the open repository's name and ends a long one in "…"; it stops growing at 240 px and
  doesn't shrink (`flex-shrink: 0`), so the heading beside it stays clear, a width of the implementer's choosing, since
  the design gives none.
- **The page's room.** A scroll view cuts off what lies outside it, so the page that holds the two cards is one only
  while their height is more than its room, as the dock's list is (0004's open item). Settings checks that when it
  opens and each time the page or a card changes size, and marks the page (`data-scrolls`). The cards fit while the
  last one ends inside the page's padding box: the 26 px bottom padding doesn't count toward fitting. Settings
  measures where the last card ends, with the page's scroll added back, not the page's scroll height: WebKit counts
  the bottom padding in that height only while the page is a scroll view, so a page shrunk, scrolled and grown back
  would stay one. The answer is the same whether the page scrolls now or not. While both fit, their glass shadows show
  whole. While the page scrolls, it cuts them at the edge of its 4 px of room, and the last card's
  below its 26 px of padding. A -4 px margin takes the room back, so the cards stay where they were, and 4 px is less
  than the 16 px gap to the section list, so the page never covers the list. Rejected: room for the whole shadow
  (40 px at the sides in light, 50 in dark), which would cover the section list.
- **The theme chip's menu** is solid, not glass, with the three choices as radio items; the arrow keys move between
  them, and Esc, a press outside, or focus moving to another control (Tab) closes it with no change. It is a menu, not
  a popover, so it keeps a menu's width (at least 160 px), not the about 256 px of §6's popovers.
- **The subtitle under the heading,** "E6 Code on this Mac", is the design's: it is on the render of screen 7
  (`docs/design/directions/a/7-settings.png`), the screen BD-005 names. BD-005's text doesn't give it. It was dropped
  for a while in review, until the audit showed the render was its source.

## Changes to BD-002's tests

- **The key scan** (`src-tauri/tests/menu.rs`) counted every key listener in the page, which is stricter than BD-002's
  rule (every shortcut is a menu item). BD-005 expected that test to stay as it is, but Esc needs a key handler. It is
  narrowed to a list of reviewed props: `onKeyDown={closeOnEscape}` in `src/App.tsx` and `onKeyDown={moveOrClose}` in
  `src/dock/ThemeChip.tsx`, each once. Any other key prop or listener fails until it is reviewed and added to the list.
  **Gaps:** the scan reads text, so a listener under another name passes it. A listed prop's handler can change without
  the scan noticing; page tests check each handler with ⌘, ⌃ and ⌥. Test files and `src/test-support/` aren't
  scanned.
- **The narrow dock's foot** (BD-002's criterion 4) shows the Loop and both chips, as BD-005 says.
- **The shared set's selectors** in `values.test.ts` follow the change to `[data-appearance]`, and so does the core's
  reader of `bg-base` (`src-tauri/src/appearance.rs`).
- **Tests that draw the shell** give it a theme, as the app does.

## Known limits

- **Criterion 16** (menus, alerts, the About window and the folder chooser follow the chosen theme; the menu bar strip
  follows macOS) was checked live on macOS 27.2.1 at `d5ce1a8`. With the chosen theme opposite to macOS's, the About
  window and the folder chooser follow the chosen theme. The four menus of the menu bar (E6 Code, File, Edit, Window)
  follow macOS, both ways round. The app sets its theme for the whole app, so the cause isn't proven. The maintainer
  accepted this as a known limit on 2026-12-07. ENG-426 read back from AppKit, in a test program with the app's menu
  bar, now five menus with Repository: with Dark set on the app, on the bar or on each menu before launch, and on the
  app, alone or with them, after launch, every menu of the bar reported the bar's appearance, which was light there.
  The same menu off the bar reported Dark. On 2026-12-13 QA tried two ways live, in a debug build with macOS in Dark
  and the app in Light: setting the app's appearance on each menu of the bar as it opens, and setting the chosen theme
  on each when the theme changes. With either, as with neither, none of the five menus followed the app's theme; with
  the theme that matches macOS chosen, they matched. Neither way ships, so no change ships. This build shows no alerts
  of macOS's own. The menu bar strip wasn't checked by
  eye.
- **A reload of the page** (the app has no menu item for one) runs the start's marks again, so until the next
  change the page shows the theme as it was at the start. The shell's transparency mark has the same limit.
- **Meeting points with BD-003** (criterion 18): this slice merged second, so it takes data version 3 and owns them,
  with tests in `src/meeting-points.test.tsx`. BD-005's Removing rule is left to BD-006.

## Sources

- BD-005, and the design's wording and tables in [DIRECTION.md](../design/DIRECTION.md) §3, §4, §6, §7 and §8. The
  inputs are listed in the [provenance note](../provenance/BD-005.md).
- Tauri 2.13.0, tao 0.38.0, muda 0.22.1, objc2-app-kit 0.3.2 and objc2-foundation 0.3.2 (how the app's theme, the
  menu bar's menus, the menu events and the distributed notification centre work), and `@phosphor-icons/react` 2.1.10
  (its licence, exports and one icon): their published source in the workspace caches. The files and lines are in
  the [provenance note](../provenance/BD-005.md).
