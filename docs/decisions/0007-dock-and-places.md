# 0007: The dock and places

Status: approved by the maintainer on 2026-12-09, as written, with all ten open questions as built. Task ENG-415, for
[BD-004](../behaviour/BD-004-dock-and-places.md) version 1, on `main` at `e9f15dd` with the design in `docs/design/`.
`main` at `7da2c2b`, with [BD-006](../behaviour/BD-006-remove-repository.md), is merged in; see "Beside BD-006".

This slice adds no crate and no npm package. It uses React, plain CSS, Tauri's menu, the Phosphor icons BD-003 added,
and the web view's view transitions, as the theme's crossfade does (0003).

The experiments below on the header, the second glow and the crossfade ran in Chrome, in the agent's browser, on the
app's own markup (rendered from `App` in vitest) with `src/styles.css`. The one on the dock's keys ran in vitest only.
Chrome isn't WKWebView, so the live criteria (13 to 15) still need the app. The pull request holds each experiment's
record.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the tint and the second glow come from the shared set | Each colour in `values.css` gains, per appearance, a card border (its fill at 33%, the glyph's shadow colour) and a card shadow in its fill: `0 20px 50px` at 20% in dark, `0 18px 40px` at 13% in light. `data-colour` on an element sets `--tile-*` to that colour's values, for the glyph, the open card and the second glow alike. The second glow is the Iris glow's disc, size, blur and opacity in `--tile-fill`. | — | Shipped | One switch per colour, and the colour scan keeps raw values in `values.css`. The card's shadow keeps the glass shadow's offset and blur, so only its colour changes. | `color-mix()` in `styles.css`: the colour scan rejects colours built outside `values.css`. |
| Where the second glow sits beside the Iris glow | Under the Iris glow, at the window's bottom right: `top: max(270px, 100% - 420px)`, so at the bottom while the window is at least 690 px high, and never higher than 360 px under the Iris glow's top. It isn't drawn while Settings shows, or under Reduce Transparency. | — | Shipped | Measured from 600 × 400 to 1440 × 900: it reaches no text outside a panel beyond the blur's faint edge on the placeholder at 600 px wide (6% of full strength). The overview render draws the colour glow in that corner; screen 7 draws Settings with no colour glow. | Left of Iris at the top: up to 98% under the placeholder and 92% under the name below 1120 px. Bottom left, beside the dock: 22% under "E6 Code" at 1120 px and wider, 86% under the placeholder at the minimum size. At the bottom with no floor: up under the placeholder and the tabs at the minimum size. |
| The header and tabs in narrow windows, and the minimum window size | The header wraps: the title takes a basis of 160 px, and when it and the 467 px tab row don't fit beside the glyph, the tabs move to a row of their own, at its start. That happens at 814 px of window width and below. The minimum size stays 600 × 400. | — | Shipped | At 600 × 400 nothing is cut off and no tab label wraps; the name gives way with "…" before the tabs do. | One row as on `main`: the tabs ran past the window at 600 px, and the name was cut to 45 px at 700. Tighter tab padding: still past the column at 600. Raising the minimum width to 815 px: the tabs fit, but a smaller window is lost. |
| The five place shortcuts in one row of the shortcut list | Settings' list stays built from the menu (`menu::shortcut_list`). Items in a row with the same name, group and modifiers share one row, with the first and last keys joined: ⌘ and 1–5. The five items carry screen 7's row name, "Go to a place: Overview, Pull requests, Code, Agents at work, Branches". | — | Shipped | Screen 7 draws three rows; the list can't drift from the menu, and BD-005's test counts the row as each item listed once. | A hand-written row in Settings: it could drift from the menu. |
| The placeholders' words | "Overview will be here in a later build.", and the same with each place's name. | — | Shipped | Says what will be there, with no promise of when; BD-004 leaves the words to the implementer. | "Coming soon": a promise. |
| The menu items' titles | In a Repository menu between Edit and Window: Go to Overview, Go to Pull Requests, Go to Code, Go to Agents at Work, Go to Branches (⌘1 to ⌘5), a separator, then Previous Repository (⌃⌘↑) and Next Repository (⌃⌘↓). | — | Shipped | Screen 7's names in the Mac's title case. | The bare place names: "Code" alone in a menu doesn't say it goes somewhere. |
| Where the dock's keys are handled | One key-down prop on the dock's tree, which finds the rows in the order they show. | — | Shipped | All three options passed the behaviour tests. One prop is the only one the key scan in `src-tauri/tests/menu.rs` allows without a new entry. | A prop on each row: two props, and the scan fails. A listener on the window: the scan rejects it, as BD-002 asks. |
| How a switch of space crossfades | While a switch runs, the page marks the root, the content column gets its own view-transition name, and the rest of the window shows the new space at once; the content crossfades over 200 ms (§7 allows 300). Instant with Reduce Motion on, or where the web view has no view transitions, as 0003's theme crossfade is. | — | Shipped | Paused at 100 ms, it is the only option where the dock and the glows stay crisp while the content fades, as "the glows don't move" asks. | The whole window crossfading: the open card showed at both rows and the two colours blended. The new space fading in alone: a fade-through, not a crossfade. |

## Smaller choices

- **The dock's widths:** 264 px, 82 px when narrow, and the 26 px right margin are custom properties on the shell
  (`--dock-width`, `--content-margin`), used by the dock, its drag strip, the content column and first run.
- **The dock's list** is a tree named "Repositories". Each repository's row is a tree item that reads its name, and the
  open one is selected. The open card's places are a group of tree items under its row, and the current one is
  selected. Rows have no expand or collapse, and ← and → do nothing in the tree.
- **A click on the open item** takes it back to Overview, as opening it again would.
- **The path** is split at its last "/": the folders before it give way with "…" first, and the folder's own name
  only when it alone doesn't fit, so a path is shortened in the middle. The tooltip is the whole path.
- **The tabs** are a segmented control: a glass holder, tabs 28 px high, every label at weight 600 so none shifts when
  chosen, the chosen one filled. The place below them can take focus, so the tab order is dock, tabs, place.
- **The places' icons** are Phosphor's regular Eye, GitPullRequest, Code, Lightning and GitBranch, chosen to match the
  overview render.
- **While a dialog shows**, the Repository items stay on and do nothing, as Settings… does (BD-005).
- **A switch of space** is a change of the open repository's folder between two views that both have one open. The
  first view, a change of place and the first repository opening from first run don't crossfade.
- **Focus as the Repository menu acts** (⌘1 to ⌘5, ⌃⌘↑, ⌃⌘↓): the tab row and the dock's tree each keep focus on their
  Tab stop. Focus on a tab moves to the selected tab. In the tree, ⌘1 to ⌘5 leave focus where it is, and the row
  that has it, a place or a repository's row the user moved to, stays the dock's Tab stop. As ⌃⌘↑ or ⌃⌘↓ opens
  another repository, focus on any row of the tree moves to the row of the repository that opens: the open
  repository's row, another repository's row the user moved to, or a place in the card that goes. The dock's Tab stop
  is then that row wherever focus is, even when the repository open before opens again. Focus on the place that
  shows, or outside the tab row and the tree, stays where it is.
- **Focus as Settings closes:** Settings takes the space's place, so the tab or the place it was opened from is drawn
  anew. Focus returns, once the space is drawn again, to the Tab stop of the group it was opened from: the selected
  tab, the place that shows, or the dock's Tab stop. When the Repository menu acts while Settings is open, focus goes
  where that leaves the Tab stop: Code's tab after ⌘3 from a tab, the row of the repository that opens after ⌃⌘↓ from
  a place in the dock. When Settings was opened with focus on the page itself (its body, or the shell after a click on
  a blank part), focus goes to the selected tab.
  When a dialog closes Settings, focus goes there once the dialog goes, unless what had focus as it showed is still in
  the page and isn't the page itself; with no repository left, it goes to the content's first control, first run's
  Choose folder… (ENG-425).
- **The focus ring as the menu moves focus (added 2026-12-11, ENG-428, for the maintainer to approve):** the menu's
  keys don't reach the page, so after a click WebKit's `:focus-visible` doesn't match where the two bullets above
  move focus. Each of those moves marks the element it focuses with `data-focus-ring`, and the one rule that draws
  the ring covers `:focus-visible` and a marked element that has focus. The page can't tell the menu's change of
  view from the core's, so a move the core's view makes the same way, as when a dropped folder opens, is marked too.
  The mark goes at the next pointer press or as focus moves on. Esc, the back button, the return after a dialog
  (ENG-425) and a removal's move (BD-006) aren't marked, and neither is the page itself, its body or the shell.

## Beside BD-006

BD-006 merged first, so this slice makes BD-004's meeting points with it hold (criterion 12):

- **One Repository menu,** between Edit and Window: the five places, a separator, Previous Repository and Next
  Repository, a separator, then BD-006's Show in Finder and Remove from E6 Code…. Each view the core shows sets both
  slices' items under one check of its revision (`dock::bar_actions_at`), so a view older than the last one set
  changes neither.
- **⌃⌘↑ and ⌃⌘↓** open the neighbour through `Dock::apply` at once, as a removal does, and then check its folder on
  another thread, off the dock's lock. Opening at once lets a second quick press go on from the first one's
  neighbour, and retires a click whose folder check was still running, so that click doesn't open after the key. A
  click still checks its folder first and opens after.
- **Places skip `Dock::apply`:** it retires earlier clicks only when the open folder changes, so a change of place,
  which changes no stored data, gains nothing from it and stays the window's `go_to` under the dock's lock.
- **The right-click** is caught on each item's list entry, which for the open item is the whole card: its row and its
  five places. Each asks the core for that item's menu.
- **A missing folder** keeps the header as it is: the glyph, the name, the path and the tabs. In every place the panel
  shows the dock item's icon and words, "Folder not found", instead of the placeholder, as plain text with no live
  region of its own. The words and icons are BD-006's (0006), in one module the dock and the space share.
- **A folder macOS refuses** shows "macOS denied access" in every place the same way. BD-004 names only a missing
  folder; the dock item says either, so the space follows it. Open question 10.
- **After a removal,** the space is keyed by the open folder, so the repository that opens next starts on Overview,
  whichever place the removed one showed. With none left, first run shows. Both held at the merge; tests pin them.

## Open questions for the maintainer

These are look or product choices that the experiments don't settle:

1. **Both glows on the right edge.** The app keeps the Iris glow at the top right (0003). The overview render draws it
   at the top middle, and the colour glow at the bottom right.
2. **The second glow's place and its 270 px floor,** and leaving it out while Settings shows.
3. **The Iris glow over the placeholder at the minimum size** (73% of full strength). It is BD-003's glow, unchanged.
4. **The Repository items under a dialog:** on and doing nothing, as now, or off.
5. **The tabs' weight:** 600 for every label, or only the chosen one.
6. **The tree with no ← and →:** VoiceOver users may expect them to close and open the card.
7. **A crossfade from first run to the first space:** none, as now, or one.
8. **The minimum size:** 600 × 400 as now, or raised to keep the header on one row.
9. **Where focus lands when the Repository menu closes Settings:** BD-004 doesn't say. Now it is the Tab stop of the
   group Settings was opened from, after the menu's change; the selected tab every time would be the other choice.
10. **A refused folder in the places:** BD-004's meeting point names only a missing folder. Now every place says
    "macOS denied access" too, as the dock item does; the placeholder would be the other choice.

## Sources

- The design: [DIRECTION.md](../design/DIRECTION.md) §3, §4 (screen 7), §5.2, §5.3, §6, §7 and §8, and the renders
  `0-overview-dark.png`, `6-overview-light.png` and `7-settings.png`, viewed and sampled by pixel as listed in the
  [provenance note](../provenance/BD-004.md).
- Where focus returns as Settings closes: [BD-005](../behaviour/BD-005-settings.md)'s "Close" and its criterion 1,
  and DIRECTION.md §8.
- How Tauri 2.13.0, tauri-runtime-wry 2.13.0 and muda 0.22.1 build and update the menu: their published source in the
  caches, by file and line in the provenance note.
- The meeting points: BD-004's "Built beside BD-006" and its criterion 12, BD-006's "Built beside BD-004", and
  decision [0006](0006-remove-repository.md) for the missing and refused words and icons.
- The experiments' records, in the pull request.
