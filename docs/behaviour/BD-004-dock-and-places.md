# BD-004: the repository dock and places

Version 1. Spec: [Core flows](../SPEC.md#core-flows-release-1) 1 and [Platform](../SPEC.md#platform). Design:
[direction A](../design/DIRECTION.md) §1 (concept and principles), §3 (regions, places, dock items, keyboard, narrow
windows), §4 (screen 7; "Phase 2 build"), §5.2 (repository colours), §5.3 (the look), §6 (Dock · repository item, Dock ·
open space, Space header, Tabs, Repository glyph), §7 (motion) and §8 (accessibility). Feature: the dock, a repository's
space and its places.

## Goal

The open repository becomes a space: its colour, its header and its five places. The user moves between repositories
and places with the pointer or the keyboard. Where this description and the design disagree, this description wins; tell
the Manager.

This slice builds on BD-003 and BD-005. It doesn't wait for BD-006; see "Built beside BD-006". The branch line and the
remote are BD-007, built after this slice.

## What the user sees

- **Dock items** stay as BD-003 lists them. A click anywhere on an item opens that repository's space.
- **Which place opens.** A repository opens on Overview each time, after a restart too. Places aren't remembered.
- **The open repository** is a glass card in the dock, tinted in its colour (§6, "Dock · open space"). It holds the
  repository's glyph and name and its five places: **Overview**, **Pull requests**, **Code**, **Agents at work** and
  **Branches**, in that order, with no counts. The current place is marked. The glyph never sits on a selected row.
- **The space header**, at the top of the content column: the repository's glyph, its name, the folder's path under the
  name, and tabs for the same five places. A path that doesn't fit is shortened in the middle.
- **Places and tabs mirror each other.** Choosing a place in the dock or a tab shows that place, and marks it in both.
- **Place content.** Each place shows a short placeholder saying that it comes in a later build. The words are the
  implementer's; they aren't reviewed copy. There is no dispatch bar.
- **Colour.** The open repository's colour tints a glow behind the content, beside the Iris glow, and the border and
  shadow of its dock card (design §5.2 and §5.3). Opening another repository changes both.
- **Motion.** When the user switches spaces, the content crossfades, within the design's limit (§7). With Reduce Motion
  it is instant. The open card doesn't morph from the dock item in this build, and the glows don't move.
- **The window stays one space.** One repository is open at a time. With no repository, first run shows, as in BD-003.

### Narrow windows

- Below 1120 px, the dock shows glyphs only, and the open space's places are in the header tabs alone. The open
  repository is still marked. Glyphs carry no corner badge in this build.
- Tab labels never wrap. Header, tabs and dock hold down to the minimum window size, which this slice may raise.

### Menus and shortcuts

- **⌘1 to ⌘5** go to the five places, in the order above.
- **⌃⌘↑** and **⌃⌘↓** open the previous and the next repository, in dock order. They stop at the ends of the list.
- Each is a menu item in the **Repository** menu in the menu bar. An item is off when it can't act: every one with no
  repository, "previous" while the first repository in the dock is open, "next" while the last is, and both with only one
  repository. An off item's shortcut does nothing.
- **Settings' list** shows them in its **Repositories** group, in three rows as design screen 7 draws them: one for ⌘1
  to ⌘5, one for the previous repository and one for the next.
- **While Settings is open,** the shortcut of an item that is on closes it and goes to the place or repository. That of
  an item that is off does nothing, and Settings stays.

### Keyboard in the dock

- The dock's list stays one Tab stop. ↑ and ↓ pass through the repository items and the open card's places, and Return
  opens. In a narrow window the list holds the repository items alone.
- The header tabs are one more Tab stop, with ← and →.

## What the app guarantees

- **Local only.** Nothing here makes a network request.
- **Nothing new stored.** This slice stores no new data.
- **Absent, not off.** What the phase 2 table leaves out doesn't appear: no status badges, New task, dispatch bar, jump
  field, pinned lists or Update.
- **Keyboard and VoiceOver.** Everything here can be done without a pointer. Focus goes dock, then space header, then
  content. A dock item reads its name; "nothing waits" (design §8) is left out until statuses exist. The current place
  and the open repository are announced as selected. Targets meet the sizes in §8.
- **Readable and calm.** Text outside panels uses only the primary and secondary text roles. With Reduce Transparency
  there is no glow and the glass is solid.

## Changes to earlier slices

- **BD-002:** the content column holds the space. A second glow, in the open repository's colour, joins the Iris glow.
  The menu bar has a Repository menu with this slice's items. This slice may raise the minimum window size; a saved
  smaller size is then fitted, as in BD-001.
- **BD-003:** its plain card and empty content column are replaced by the space. After a repository is added, its space
  opens. The dock list's ↑ and ↓ also pass through the open card's places.
- **BD-005:** the shortcut list gains the Repositories group. The five place shortcuts share one row, which counts as
  each listed once, so BD-005's criterion about the list and its test change to match.

## Built beside BD-006

Neither this slice nor BD-006 (removing a repository, and missing folders) waits for the other.

- **Meeting points.** The slice that merges second makes these true and tests them:
  - The menu bar has one Repository menu, holding the items of both slices.
  - The right-click menu of a dock item works on the open card too.
  - Removing the open repository shows the space of the one that opens next, on Overview. Removing the only one shows
    first run.
  - When the open repository's folder is missing, the header shows the folder path, and every place says that the folder
    isn't found.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried.

1. (test) With several repositories, one is open: its dock card holds its glyph, name and the five places in order, with
   no counts, and the header shows its glyph, name, path and five tabs.
2. (test) A click on another item opens its space; card, header, tabs and colour follow.
3. (test) Choosing a place in the dock or in the tabs shows its placeholder and marks that place in both.
4. (test) ⌘1 to ⌘5 each go to their place, and ⌃⌘↑ and ⌃⌘↓ open the previous and the next repository. Each is a
   Repository menu item. All are off with no repository; "previous" is off while the first repository is open, "next"
   while the last is, and both with only one. An off item's shortcut changes nothing. BD-002's test of key combinations
   still passes.
5. (test) The open card's tint and the second glow use the open repository's colour from BD-002's shared set. With
   Reduce Transparency on, no glow is drawn.
6. (test) At 1119 px the dock shows glyphs only and the places are in the header tabs; at 1120 px the card holds them.
   At the minimum size no tab label wraps and nothing is cut off.
7. (test) No status badge, count, New task, dispatch bar, jump field, pinned list or Update is shown anywhere.
8. (test) The dock list is one Tab stop, where ↑ and ↓ pass through items and places and Return opens, and the tabs are
   one more, with ← and →. Focus goes dock, header, content. A dock item is spoken by its name, without "nothing
   waits", and the current place and repository are announced as selected.
9. (test) A repository opens on Overview: after it was left on another place, after it is added, and after a restart.
10. (test) Settings lists the shortcuts under Repositories in the three rows. With Settings open, a shortcut whose menu
    item is on closes it and goes to its place or repository. One whose item is off does nothing, and Settings stays.
11. (test) Switching spaces crossfades within the design's limit, and is instant with Reduce Motion on.
12. (test) If BD-006 is already merged: the meeting points above hold.
13. (live) The pull request has screenshots of a space at 1440 × 900 in dark and in light, below 1120 px, and at the
    minimum size, with at least two repositories of different colours.
14. (live) VoiceOver reads the dock items, places and tabs as above.
15. (live) No network request leaves the app while spaces are opened.
16. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
17. `docs/provenance/BD-004.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in `docs/decisions/0007-dock-and-places.md`, with a short reason each. The maintainer approves them in
review.

- How the colour tint and the second glow are drawn from the shared set.
- How the header and tabs lay out in narrow windows, and the minimum window size.
- How the shortcut list shows the five place shortcuts in one row while still being built from the menu.
- The words of the placeholders.
- The titles of this slice's menu items: design screen 7's row names where it gives them, in the usual Mac title style.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- What the five places hold.
- The branch line and the remote (BD-007).
- Removing a repository and showing a missing folder (BD-006), beyond the meeting points.
- Status badges and the corner badge, Change colour, the jump field and ⌘K, pinned lists, New task and ⌘N, the dispatch
  bar and Update.
- Any git action.
- Reordering by dragging: phase 2 keeps the order added.
