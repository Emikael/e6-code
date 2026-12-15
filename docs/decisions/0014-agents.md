# 0014: Agents and "Who works for you?"

Status: proposed, for the maintainer's review. Task ENG-433, part 1, for [BD-010](../behaviour/BD-010-agents.md)
version 2.1, as on `main` at `f390964`.

Part 1 builds the agents in the Rust core, page 5b and the Visor face. It adds no dependency. Part 2 adds Settings ›
Agents and proposes the choices that are its own (see "Open points"). The code is in `src-tauri/src/agents/`,
`src/agents.ts`, `src/who-works.tsx`, `src/face.tsx` and `src/visor.ts`.

## Choices

| Choice | Proposal | Reason | Rejected alternative |
|---|---|---|---|
| How the agents are stored, and how older data is upgraded | `agents.json` in the app's data folder, through `store`, at data version 4: `chosen` and the list of agents (name, role, tool, look). **Start** writes both in one save. With no file, nothing is chosen. The other files move from version 3 to 4 unchanged, with the copy that `store` keeps. | One file makes a start save both or neither (criterion 8), with no second file to fall out of step. A start from before this slice has no file, so it shows 5b (criterion 2). | `chosen` in `settings.json` beside the theme: a failed second save would leave agents with no choice, or a choice with no agents. |
| How the face is drawn from the art files | The art in `assets/visor/`, copied unchanged, is read at build time as text (Vite's `?raw`) and put together in React as SVG elements: the accessory, the head, its highlight and shade, the visor and the face. Lagoon's part colours, read from the art itself, are swapped for the look's. The face and the moods, drawn for the circle's visor, are moved onto the look's own head. | No art is redrawn, so the face matches the art, and an art update is a copy. Reading lagoon from the art keeps one source of truth. | Hand-written SVG per look: 8 heads × 8 colours × 5 moods to keep in step with the art. An `<img>` per file: its colours can't change. |
| Colours of a look | Worked out in OKLCH from `colours.json`'s rules and brought into sRGB by lowering chroma until the colour fits, as §5.1 says. | It gives all 8 hexes of §5.1. CSS Color 4's gamut mapping gives `#00b9db` for hue-215 against §5.1's `#00b8d6`. | CSS Color 4's gamut mapping, for the hue-215 miss. |
| A limit on the length of a name and a role, and how long text is shortened | Part 1 only shows the names and roles of the team table and of Builder. On 5b a role that doesn't fit ends in an ellipsis. The limits come with part 2, where names are typed. | Nothing in part 1 takes typed text. | Limits now, with no field that could reach them. |
| Which tool chips the agents on 5b show when neither tool can be given | None: each agent shows its face, name and role. | An agent with no tool to give has no tool; a chip would name a tool it won't get. The tools row below says why. | The table's tools, dimmed: they read as the tools the agents will get. |
| Where the focus goes after the choice | The space's selected tab, Overview, which stands where the page was. | The space opens on Overview (criterion 3); its tab is the nearest control to where focus was. | The first control of the content column: that is the tab bar's first tab, which is the same tab today but not by rule. |

## Smaller choices

- **Looks:** picked by §5.1's rule in the core, from the looks the other agents have; nothing is random and nothing
  comes from the name. The colour is the least used one, first in order. The head is that colour's own row, else its
  partner row, else the least used head not yet taken in that colour. The team takes looks 1 to 5 and one agent takes
  look 1; 64 agents have 64 pairs (criteria 18 and 19). Looks are stored, so a removed agent's look is free again.
- **The offer:** the core works out which tool new agents get, from the coding tools' answers, by BD-010's table and
  the maintainer's ruling 1, and 5b only shows it. Before both tools have a first answer, the button is off and the
  chips read "checking…" (criterion 6).
- **A failed or refused answer to the agents request** counts as chosen, so 5b doesn't trap a user whose data can't
  be read. The places then show as before this slice.
- **The face's placement:** each head's visor centre and top come from §5.1 and move the face by a translation.
  Running's scan line keeps its clip on the head's own visor, and asking's badge dot moves with the top.
- **The small variant** shows from 16 to 24 px, as §6 says, with no mood. 5b's faces are 30 px.
- **Name colours** come from `colours.json`'s name rule: dark is the colour with L at least 0.72, light with L at most
  0.48. They are set as CSS variables per name, and the appearance picks one.
- **5b's layout:** one column of at most 860 px, centred, that scrolls up and down and never sideways. The options sit
  side by side when each can be 320 px wide, else stacked. The action button and its key stay pinned at the bottom on
  a glass row.
- **The key inside the primary button** uses `--e6-keycap-on-primary`, white at 18%, from §6's keycap row.
- **The repository chip:** "is added" with a check when the repository was just added in this run; "opens after you
  choose" when it opened at a start or by a switch (criteria 1, 2 and 10).

## Open points

1. **Install links.** BD-010 names two ("Install a coding tool" with Claude Code's and Codex's pages). DIRECTION's 5b
   states list the five tools' pages. Part 1 follows BD-010. The maintainer may want the design's five.
2. **Lagoon's accessory and shade.** The colour rule gives `#006262` and `#004d4d`; the art draws `#046262` and
   `#024d4d`, 4/255 and 2/255 apart in red. The tests allow 4/255. Either the art or the rule could move.
3. **The light name rule.** Only the dark name colours were matched to the drawing; the light ones follow
   `colours.json` and aren't checked against a drawing.
4. **Part 2's criteria.** 11 to 17, 21 and the Settings parts of 10 and 22 come with part 2, as do three of BD-010's
   choices: the name and role limits, an open edit when the user clicks elsewhere or leaves Settings, and Agents in
   narrow windows.
5. **Layout checks.** 5b at 600 × 400 and 1440 × 900 (criteria 24 and 25) is for QA, with screenshots.
