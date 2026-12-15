# 0014: Agents and "Who works for you?"

Status: proposed, for the maintainer's review. Task ENG-433, part 1, for [BD-010](../behaviour/BD-010-agents.md)
version 2.1, as on `main` at `f390964`.

The task is built in two parts, as the Manager accepted. Part 1, this record, builds the agents in the Rust core,
page 5b and the Visor face, and adds no dependency. Part 2 adds Settings › Agents and amends this record with the
choices that are its own (see "Open points"). The code is in `src-tauri/src/agents/`, `src/agents.ts`,
`src/who-works.tsx`, `src/face.tsx` and `src/visor.ts`.

## Choices

| Choice | Proposal | Reason | Rejected alternative |
|---|---|---|---|
| How the agents are stored, and how older data is upgraded | `agents.json` in the app's data folder, through `store`, at data version 4: `chosen` and the list of agents (name, role, tool, look). **Start** writes both in one save. With no file, nothing is chosen. The other files move from version 3 to 4 unchanged, with the copy that `store` keeps. | One file makes a start save both or neither (criterion 8), with no second file to fall out of step. A start from before this slice has no file, so it shows 5b (criterion 2). | `chosen` in `settings.json` beside the theme: a failed second save would leave agents with no choice, or a choice with no agents. |
| How the face is drawn from the art files | The art in `assets/visor/`, copied unchanged, is read at build time as text (Vite's `?raw`) and put together in React as SVG elements: the accessory, the head, its highlight and shade, the visor and the face. Lagoon's part colours, read from the art itself, are swapped for the look's. The face and the moods, drawn for the circle's visor, are moved onto the look's own head. | No art is redrawn, so the face matches the art, and an art update is a copy. Reading lagoon from the art keeps one source of truth. | Hand-written SVG per look: 8 heads × 8 colours × 5 moods to keep in step with the art. An `<img>` per file: its colours can't change. |
| Colours of a look | Worked out in OKLCH from `colours.json`'s rules and brought into sRGB by lowering chroma until the colour fits, as §5.1 says. The parts lower it in steps of 0.002 until each channel, after the transfer curve, lies within −0.0005 and 1.0005; OKLab goes to sRGB through CSS Color 4's XYZ matrices. The shade keeps lightness 0.30 or more and chroma 0.14 or less. | It gives all 8 head hexes of §5.1, and every part of §5.1's part-colour table (on `main` at `59e001d`) exactly, which the tests check with no tolerance. CSS Color 4's gamut mapping gives `#00b9db` for hue-215 against §5.1's `#00b8d6`; the shorter OKLab matrices leave two parts 1/255 off. | CSS Color 4's gamut mapping, for the hue-215 miss. |
| A limit on the length of a name and a role, and how long text is shortened | Part 1 only shows the names and roles of the team table and of Builder. On 5b a role that doesn't fit ends in an ellipsis. The limits come with part 2, where names are typed. | Nothing in part 1 takes typed text. | Limits now, with no field that could reach them. |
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

## Open points

1. **The light name rule.** Only the dark name colours were matched to the drawing; the light ones follow
   `colours.json` and aren't checked against a drawing.
2. **Part 2's criteria.** 11 to 17, 21 and the Settings parts of 10 and 22 come with part 2, as do the Settings
   order of BD-005 and BD-009, criteria 24 and 26 for Agents, and three of BD-010's choices: the name and role limits,
   an open edit when the user clicks elsewhere or leaves Settings, and Agents in narrow windows.
3. **Layout checks.** 5b at 600 × 400 and 1440 × 900 (criteria 24 and 25) is for QA, with screenshots.

## Closed points

- **Install links.** BD-010 names two ("Install a coding tool" with Claude Code's and Codex's pages); DIRECTION's 5b
  states list the five tools' pages. Closed as built: BD-010's two, by the Manager's ruling.
- **Lagoon's accessory and shade.** The first colour rule gave `#006262` and `#004d4d` against the art's `#046262`
  and `#024d4d`. Closed: the released rule (§5.1's part-colour table, `main` at `59e001d`) gives the art's
  `#046262` and `#024d4d`, and the tests check every part with no tolerance.
