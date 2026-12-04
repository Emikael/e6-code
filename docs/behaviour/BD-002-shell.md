# BD-002: app shell and visual system

Version 1. Spec: [Platform](../SPEC.md#platform). Design: [direction A](../design/DIRECTION.md) §3 (window and
narrow windows), §5 (visual system), §6 (Window, Dock, Dock · footer), §7 (motion) and §8 (accessibility). Feature:
the window that every later screen lives in.

## Goal

The window looks and behaves like E6 Code's own Mac app: its frame, background, two columns and menus, in light and
dark, with the released colours and art. It holds no repositories yet; the next slices fill it. Where this description
and the design disagree, this description wins; tell the Manager.

## What the user sees

- **The frame.** The window has no visible title bar. Its content runs to the top edge, and the macOS window controls
  sit 20 px from the left and top edges, over the dock. The title "E6 Code" isn't drawn, but the Window menu, Mission
  Control and VoiceOver use it.
- **Moving the window.** Dragging the top 56 px of the dock, or the top 28 px of the rest of the window, moves the
  window. A double-click there does what macOS's setting for a double-click on a title bar says.
- **The background.** `bg-base` with a soft gradient, and one blurred Iris glow (90 px blur, 55% opacity in dark, 35%
  in light).
- **The dock.** A column on the left, 264 px wide, on the window background, not in a panel. Its foot holds the Loop
  (24 px) and the name "E6 Code". The Loop is the art's `loop-mark.svg` in light and `loop-mark-on-dark.svg` in dark.
  Above the foot the dock is empty in this slice.
- **The content.** A column that fills the rest of the window, with a 26 px right margin. It is empty in this slice;
  the next slice shows first run there.
- **Light and dark.** The window follows the macOS appearance, and changes while the app runs, with a 200 ms
  crossfade.
- **Narrow windows.** Below 1120 px of width, the dock takes a narrow width, and its foot shows the Loop alone, with
  "E6 Code" as its tooltip and VoiceOver label. From 1120 px up, the full dock shows.
- **The app icon.** Finder, the Dock and the About window show E6 Code's app icon from the art.
- **About.** E6 Code › About E6 Code shows the app icon, "E6 Code" and the app's version.

## Menus and shortcuts

- The menu bar has the standard macOS menus and items, with their standard keys:
  - E6 Code: About E6 Code; Hide E6 Code (⌘H); Hide Others (⌥⌘H); Show All; Quit E6 Code (⌘Q)
  - File: Close Window (⌘W)
  - Edit: Undo (⌘Z), Redo (⇧⌘Z), Cut (⌘X), Copy (⌘C), Paste (⌘V), Select All (⌘A)
  - Window: Minimize (⌘M), Zoom, Bring All to Front
- **Every shortcut is a menu item.** The app reacts to no key combination with ⌘, ⌃ or ⌥ unless it is a menu item's
  key equivalent. Plain keys inside a focused control (typing, arrows, Return, Esc, Space, Tab) aren't shortcuts.
- Later slices add their shortcuts as menu items in the same way. BD-005 lists them in Settings.

## What the app guarantees

- **One set of named values.** Every colour the app draws comes from one shared set: the colour roles of design §5.2,
  with the names given there and the `--e6-` prefix, in a dark and a light version. The same set holds the 8
  repository colours (fill and deep) and the glass values of §5.3. No colour value is written anywhere else in the app's
  code or styles. Art files are the only exception.
- **Sizes and type from the design.** Radii and type sizes come from §5.3, named after their use. Text uses the system
  fonts (`system-ui`, `ui-monospace`). No font file ships.
- **Readable on the glow.** Text outside a panel, such as the dock's foot, uses only the `text-primary` or
  `text-secondary` role.
- **Reduce Transparency.** When it is on, there are no glows, and every glass value is a solid surface colour.
- **Reduce Motion.** When it is on, the theme change is instant.
- **Still, except the crossfade.** The theme crossfade is the only motion in this slice. The Loop is still (the art
  has only its idle pose), and the glows don't move.
- **A Mac app, not a web page.** In a release build:
  - the content never scrolls or bounces as a whole, and pinch or ⌘-scroll doesn't zoom it;
  - interface text can't be selected, and the pointer over it is the arrow;
  - right-click shows no web page menu (such as Reload or Inspect Element);
  - images can't be dragged out of the window, and a file or link dropped on the window never replaces its content;
  - the page never reloads or navigates away; ⌘R and ⌘[ do nothing;
  - the web inspector doesn't open. Development builds may keep it.
- **No flash.** At start and while the window is resized, no white or empty area shows. The window's own background
  matches the current appearance before the content draws.
- **Reading order.** The dock comes before the content, so focus and VoiceOver reach the dock first. VoiceOver finds
  the dock as a navigation region and the content as the main region. In the full dock the Loop is decorative, so
  VoiceOver reads "E6 Code" once.
- **Nothing new stored or sent.** This slice stores no new data and makes no network request. BD-000's and BD-001's
  guarantees hold.

## Changes to earlier slices

- **BD-000:** the centred name and version, and the system colours, are replaced by this shell. The version shows in
  the About window. The window still follows the macOS appearance, and closing it still quits the app.
- **BD-001:** the default and minimum window sizes were the implementer's choice. They now have to fit this layout:
  with no saved place, the window opens at least 1120 px wide when the main screen allows it, and the layout holds at
  the minimum size. BD-004 may raise the minimum when its place tabs need room.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried.

1. (test) A test reads `docs/design/colour/palette.json` and checks that every colour role in both themes, and the fill
   and deep of each repository colour, have the same value in the app's shared set.
2. (test) A test fails if a colour value appears in the app's code or styles outside the shared set. Art files are
   exempt.
3. (test) Each art file in `assets/` has the SHA-256 listed for it in `docs/design/art/SHA256SUMS`. The built bundle's
   icon file is byte for byte the art's `tauri-icons/icon.icns`. The bundle holds no font file.
4. (test) At a width of 1119 px the dock is narrow, and its foot shows only the Loop, labelled "E6 Code". At 1120 px
   the full dock shows, and "E6 Code" is read once.
5. (test) With Reduce Transparency on, no glow is drawn and the glass values are solid. With Reduce Motion on, the
   theme change is instant. With both off, the crossfade lasts 200 ms.
6. (test) A test lists every key combination the app reacts to and checks that each is a menu item's key equivalent.
7. (test) The dock's foot uses only the `text-primary` or `text-secondary` role for its text.
8. (live) The pull request has screenshots of a development run at 1440 × 900 in dark and in light, one below 1120 px,
   and one at the minimum size. They show the controls 20 px from the left and top, the dock 264 px wide, the 26 px
   right margin, and nothing overlapping or cut off at the minimum.
9. (live) Dragging the top strip moves the window, and a double-click there follows the macOS setting. The Window menu
   and Mission Control show "E6 Code".
10. (live) Switching the macOS appearance while the app runs changes the window without a restart. No white or empty
    area shows at start or during a resize.
11. (live) In a release build: the About window shows the icon, the name and the version; Finder and the Dock show the
    app icon; and each item under "A Mac app, not a web page" holds.
12. (live) With no saved place, on a main screen at least 1120 px wide, the window opens at least 1120 px wide.
13. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
14. `docs/provenance/BD-002.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0003-shell.md`, with a short reason each. The maintainer approves them in review.

- How the shared set of values is defined, how it stays equal to the palette, and how styles use it.
- How styles are written. Build from the design's wording, values and layouts; don't copy the mockups' markup, styles
  or class names.
- The narrow dock's width, and how the layout switches at 1120 px.
- The default and minimum window sizes, under the rules in "Changes to earlier slices".
- How the frame, the controls' position and the drag strip are made, and how the menus are built so that each shortcut
  is a menu item.
- How the app reads Reduce Motion and Reduce Transparency at start, and whether it follows a change while it runs.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- Repositories, first run, and adding and removing a repository (BD-003).
- Dock items, the open space, places, the space header and the repository glows (BD-004).
- The theme choice, the theme and settings chips, Settings and its shortcut list (BD-005).
- Icons. The first slice that draws one adds Phosphor, regular weight, as a dependency, with its licence notice.
- Components such as buttons, chips, cards, tabs and badges. Each comes with the slice that first uses it.
- Motion beyond the theme crossfade: Loop poses and moving glows.
- The jump field and ⌘K, the pinned lists, Update, text zoom, syntax colours, the menu bar icon, the installer
  background, the Icon Composer icon, app signing, and full screen beyond what macOS does by default.
