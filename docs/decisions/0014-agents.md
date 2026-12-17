# 0014: Agents and "Who works for you?"

Status: proposed, for the maintainer's review. Tasks ENG-433 (part 1) and ENG-459 (part 2), for
[BD-010](../behaviour/BD-010-agents.md) version 2.1, as on `main` at `f390964`.

The task is built in two parts, as the Manager accepted. Part 1 builds the agents in the Rust core, page 5b and the
Visor face. Part 2 adds Settings › Agents and amends this record with the choices that are its own. Neither part adds a
dependency. The code is in `src-tauri/src/agents/`, `src/agents.ts`, `src/who-works.tsx`, `src/face.tsx`,
`src/visor.ts`, `src/settings/Agents.tsx` and `src/settings/open-at.ts`.

## Choices

| Choice | Proposal | Reason | Rejected alternative |
|---|---|---|---|
| How the agents are stored, and how older data is upgraded | `agents.json` in the app's data folder, through `store`, at data version 4: `chosen` and the list of agents (name, role, tool, look). **Start** writes both in one save. With no file, nothing is chosen. The other files move from version 3 to 4 unchanged, with the copy that `store` keeps. | One file makes a start save both or neither (criterion 8), with no second file to fall out of step. A start from before this slice has no file, so it shows 5b (criterion 2). | `chosen` in `settings.json` beside the theme: a failed second save would leave agents with no choice, or a choice with no agents. |
| How the face is drawn from the art files | The art in `assets/visor/`, copied unchanged, is read at build time as text (Vite's `?raw`) and put together in React as SVG elements: the accessory, the head, its highlight and shade, the visor and the face. Lagoon's part colours, read from the art itself, are swapped for the look's. The face and the moods, drawn for the circle's visor, are moved onto the look's own head. | No art is redrawn, so the face matches the art, and an art update is a copy. Reading lagoon from the art keeps one source of truth. | Hand-written SVG per look: 8 heads × 8 colours × 5 moods to keep in step with the art. An `<img>` per file: its colours can't change. |
| Colours of a look | Worked out in OKLCH from `colours.json`'s rules and brought into sRGB by lowering chroma until the colour fits, as §5.1 says. The parts lower it in steps of 0.002 until each channel, after the transfer curve, lies within −0.0005 and 1.0005; OKLab goes to sRGB through CSS Color 4's XYZ matrices. The shade keeps lightness 0.30 or more and chroma 0.14 or less. | It gives all 8 head hexes of §5.1, and every part of §5.1's part-colour table (on `main` at `59e001d`) exactly, which the tests check with no tolerance. CSS Color 4's gamut mapping gives `#00b9db` for hue-215 against §5.1's `#00b8d6`; the shorter OKLab matrices leave two parts 1/255 off. | CSS Color 4's gamut mapping, for the hue-215 miss. |
| A limit on the length of a name and a role, and how long text is shortened | A name holds at most 40 characters and a role at most 80. The fields stop typing at the limit, and the core refuses a longer name or role too. On 5b a role that doesn't fit ends in an ellipsis. In Settings nothing is cut: a long name or role breaks onto more lines within its row. | 40 keeps a name short enough to read at a glance in 5b's chips and a row; 80 fits a short sentence, as the team's roles are. Neither number was measured against a layout. The core's check keeps the limit when a request doesn't come from the field. Settings is where the user reads and edits the whole name, so it shows all of it. | An error line once the text is too long: the user types on and then has to cut. An ellipsis in Settings: the name being renamed would be hidden. |
| What happens to an open edit when the user clicks elsewhere or leaves Settings | One edit is open at a time: a rename or the new agent's row. A click elsewhere in Settings keeps it open and unsaved. Opening another edit (**Rename** on another row, or **Add an agent**) drops the open one unsaved. Closing Settings drops it unsaved. Only Return, **Save** or **Add** saves. | A click elsewhere is often a scroll or a look at Coding tools, and a save on it would save half-typed text. Dropping on close matches Esc, which cancels. | Saving on focus loss: a stray click saves a half-typed name. Keeping an edit across Settings closing: the user would find an edit they no longer remember. |
| How Agents lays out in narrow windows | Each row is one line that wraps: the face, then the name over the role, which take the room left (at least 160 px), then **Rename**, the tool menu and **Remove…**. When the row is too narrow the buttons and menu move to a second line, at the left. Every button and the menu are at least 24 × 24 px. | Nothing is cut or hidden and no row scrolls sideways; the order of the controls stays the reading order. | Hiding **Rename** and **Remove…** behind a menu when narrow: one more step, and a control that changes with width. |
| Which tool chips the agents on 5b show when neither tool can be given | None: each agent shows its face, name and role. | An agent with no tool to give has no tool; a chip would name a tool it won't get. The tools row below says why. | The table's tools, dimmed: they read as the tools the agents will get. |
| How 5b hears Return | One key-down listener on the document, while 5b shows. It acts on Return with no modifier and no repeat, when nothing handled the key first, and when focus isn't in the dock, on a button or link, or in a text field. It is off while a dialog shows on the page, gone while Settings is open, and removed when 5b goes. The failed-start alert is a native alert, modal, whose only button is OK, on Return. The key scan in `src-tauri/tests/menu.rs` lets through this one listener, by its file and its two lines, each once, and no other. | BD-010 makes Return the page's default key from anywhere on 5b, the page itself included, and no focused element hears a key on the page's body. BD-002 asks only that ⌘, ⌃ and ⌥ combinations are menu items; plain Return isn't one. | A key-down prop on 5b's wrapper: Return on the page's body, after a click on empty space, would do nothing. A menu item for Return: BD-002's menus carry no plain keys. |
| Where the focus goes after the choice | The space's selected tab, Overview, which stands where the page was. A test checks it after **Start**. | The space opens on Overview (criterion 3); its tab is the nearest control to where focus was. | Leaving focus where it was: the page it was on is gone, so focus would fall to the document's body. |

## Smaller choices

- **Looks:** picked by §5.1's rule in the core, from the looks the other agents have; nothing is random and nothing
  comes from the name. The colour is the least used one, first in order. The head is that colour's own row, else its
  partner row, else the least used head not yet taken in that colour, or the least used head when all are. The team
  takes looks 1 to 5 and one agent takes look 1; 64 agents have 64 pairs (criteria 18 and 19). Looks are stored, so a
  removed agent's look is free again.
- **The offer:** the core works out which tool new agents get, from the coding tools' answers, by BD-010's table and
  the maintainer's ruling 1, and 5b only shows it. Before both tools have a first answer, the button is off and the
  chips read "checking…" (criterion 6).
- **A failed or refused answer to the agents request** counts as chosen, so 5b doesn't trap a user whose data can't
  be read. The places then show as before this slice.
- **The face's placement:** each head's visor centre and top come from §5.1 and move the face by a translation.
  Earmuffs move with the face, by the visor centre; antenna, ears and tuft move with the top. Running's scan line
  keeps its clip on the head's own visor, and asking's badge dot moves with the top.
- **The small variant** shows from 16 to 24 px, as §6 says, with no mood. 5b's faces are 30 px.
- **Name colours** come from `colours.json`'s name rule: dark is the colour with L at least 0.72, light with L at most
  0.48. They are set as CSS variables per name, and the appearance picks one.
- **5b's layout:** one column of at most 860 px, centred, that scrolls up and down and never sideways. The options sit
  side by side when each can be 320 px wide, else stacked. The action button and its key stay pinned at the bottom on
  a glass row.
- **Arrow keys on the options** move the choice only with no ⌘, ⌃ or ⌥ held, so those combinations stay the menu's.
- **The key inside the primary button** uses `--e6-keycap-on-primary`, white at 18%, from §6's keycap row.
- **An `agents.json` from a newer E6 Code,** after a downgrade, is left as it is, as BD-001 says for any newer file. The
  agents load as not chosen, so 5b shows, and each **Start** shows the failed-start alert, as the save won't write over
  the newer file.
- **A start request that fails on the way to the core** (the request itself, not a save) brings the button back with no
  alert. The core has then done nothing, and the user can press **Start** again; the failed-save alert stays for a save
  that failed.
- **Views are numbered.** The core numbers each agents view as it builds it, and the page drops a view numbered lower
  than the one it shows, so a tools answer that races a start can't bring back the view from before it.
- **"Get Claude Code" and "Get Codex"** on 5b are links that speak as BD-009's **Get** button does ("Get Codex, opens in
  your browser") and show its `arrow-square-out` icon after the words.
- **The repository chip:** "is added" with a check when the repository was just added in this run; "opens after you
  choose" when it opened at a start or by a switch (criteria 1, 2 and 10).

## Smaller choices in Settings › Agents (part 2)

- **Names** are compared ignoring case, and an agent's own name doesn't count as used, so "FIXER" renames Fixer.
  **Save** and **Add** are off for an empty name, a name of spaces or a used name; a used name also shows the line
  "An agent named Builder exists", which the field names as its description.
- **Hidden characters and full case:** the core refuses a name holding a character that draws nothing or turns the text
  around it: a control character, a direction mark (the Arabic letter mark included), embedding, override or isolate,
  the line or paragraph separator, a zero-width character, the word joiner or an invisible operator, a soft hyphen, the
  combining grapheme joiner, a Khmer inherent vowel, the Mongolian vowel separator or a free variation selector, a
  variation selector, an interlinear annotation mark, a musical format mark, a tag, a byte order mark or a Hangul
  filler. It compares names in lower case, then upper, then lower again, so ſ and s, ς and σ, and ß, ẞ and ss count as
  one. The page uses the same case comparison and shows the existing spelling. The core also excludes shorthand
  controls and reserved invisible characters. When it refuses an edit, the page explains that the name or tool
  needs checking and leaves the draft open for correction. Names that differ only in
  Unicode normalisation (é as one character, or e and a combining accent) count as two: comparing them needs
  normalisation tables the app doesn't carry, and is out of scope.
- **Remove…** removes the agent as it was when the question opened. Renamed, given another tool or removed while the
  question was open, it answers gone and nothing is removed.
- **The tool menu** is a native menu in the words of 5b's chips ("Codex · sign in"). It lists the tools that can be
  given and the agent's own tool, even when that one can't be given now, so the menu still shows the row's tool. When
  neither tool can be given, the menu is off; with one, it stays on and lists that one. A choice is saved at once.
- **Add an agent** is off with `aria-disabled`, so it stays in the keyboard order and is spoken as off. While the tools
  have no first answer, it is off with no line.
- **Focus after a change:** after **Save**, on the agent's **Rename**; after Esc or **Cancel**, on the **Rename** or
  **Add an agent** that opened the edit; after **Add**, on **Add an agent**; after a removal, on the **Rename** of the row
  that takes its place (its name field if editing), else on **Add an agent**. Focus waits for the view that shows the change, so it never
  falls to the page's body. A previous save cannot close a later draft or move focus away from it.
- **Escape** cancels the edit first, even from Remove. Native controls and input methods get priority.
- **A change that can't be saved** closes the edit, as the core's alert says what happened, and the rows show what was
  saved.
- **Until the agents are known, or when they can't be read,** the section shows no rows, no "No agents yet", and
  **Add an agent** is off.
- **Opening Settings at a place:** a screen asks with the detail `{ section: "agents" }` or `{ newAgent: true }`, beside
  BD-009's `{ tool }`. The first focuses the Agents heading; the second opens the new row with focus in its name.
  While tools are checking, the request waits for an eligible tool. Leaving Agents cancels it.

## Open points

1. **The light name rule.** Only the dark name colours were matched to the drawing; the light ones follow
   `colours.json` and aren't checked against a drawing.
2. **Live criteria for Agents.** Criteria 24 and 26 for Settings › Agents (screenshots, VoiceOver) are for QA.
3. **Layout checks.** 5b at 600 × 400 and 1440 × 900 (criteria 24 and 25) is for QA, with screenshots.

## Closed points

- **Install links.** BD-010 names two ("Install a coding tool" with Claude Code's and Codex's pages); DIRECTION's 5b
  states list the five tools' pages. Closed as built: BD-010's two, by the Manager's ruling.
- **Lagoon's accessory and shade.** The first colour rule gave `#006262` and `#004d4d` against the art's `#046262`
  and `#024d4d`. Closed: the released rule (§5.1's part-colour table, `main` at `59e001d`) gives the art's
  `#046262` and `#024d4d`, and the tests check every part with no tolerance.
