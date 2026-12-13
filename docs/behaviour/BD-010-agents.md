# BD-010: agents and "Who works for you?"

Version 2.1, final (2026-12-13). The maintainer ruled on its two questions (see the end). Version 2.1 follows the
design's updates to 5b and to its looks. Spec:
[Core flows](../SPEC.md#core-flows-release-1) 7, feature AGT-1 (the agent roster). Design:
[direction A](../design/DIRECTION.md) §2 (Agent), §4 (screens 5 and 5b, and "Phase 3 build": Settings › Agents, the
coding tools' words and the states), §5.1 (art and Visor looks), §6 (Option card, Tool chip, Avatar, Settings · section
list) and §8 (accessibility). Feature: the first agents, their faces and the roster.

## Goal

A new user picks who works for them, a developer team or one agent. Each agent has a name, a role, a coding tool and a
face that stays its own. The user can change the roster later in Settings. Where this description and the design
disagree, this description wins. Tell the Manager.

This slice builds on BD-003, BD-005 and BD-009.

## Agents

- An agent belongs to the user, not to a repository. Every agent works in every repository.
- It has a name, a role, a coding tool (Claude Code or Codex) and a look. The role may be empty.
- It uses the default model of its coding tool. The user can't choose a model.
- Memory, skills, MCP servers, permissions and the agent page come later.

## What the user sees

### When "Who works for you?" shows

- After the user adds their first repository, screen 5b shows in place of the repository's space.
- It also shows at each start until the user has made a choice. That happens when E6 Code quit on 5b, or when the
  repositories come from an earlier build. The page names the repository that opens.
- Once the user has made a choice, 5b never shows again, also after every agent is removed.
- With no repository, first run shows, not 5b.

### While the choice waits

5b takes the content column and the dock stays (maintainer's ruling 2).

- ⌘O, **Add a repository**, a click on a repository in the dock, ⌃⌘↑ and ⌃⌘↓ work as usual. 5b stays and names the
  repository that is open.
- ⌘1 to ⌘5 are off, and a click on a place in the dock does nothing.
- Settings opens over 5b, and closing Settings goes back to 5b.
- An agent added in Settings counts as the choice. Closing Settings then shows the repository's space.

### The page

The page has the repository's glyph, a chip with its name, the title **Who works for you?** and the line "Start with a
team or with one agent. You can add, change or remove agents at any time." The glyph and the name are always those of
the repository that is open. The chip says what just happened or what opens next:

| When 5b shows | The chip reads | Look of the chip |
|---|---|---|
| Right after a repository is added, the first one or another while 5b waits | "factory-app is added" | ok, with a check icon |
| At a later start, and after the user switches repository | "factory-app opens after you choose" | neutral, no icon |

A switch is a click on a repository in the dock, ⌃⌘↑, ⌃⌘↓, or **Open it** when ⌘O picks a repository that is already
added.

It offers two options. The team is chosen at first.

| Option | Line | Agents |
|---|---|---|
| **Start with a developer team**, tagged Ready-made | "Five agents, one role each. Rename, remove or change any of them later in Settings." | the five below |
| **Start with one agent** | "One agent takes every task. Add others when you need them." | Builder, "Builds, fixes and reviews" |

The team is:

| Name | Role | Coding tool | Look |
|---|---|---|---|
| Builder | Builds features | Codex | 1 |
| Reviewer | Reviews pull requests | Claude Code | 2 |
| Fixer | Fixes bugs | Codex | 3 |
| Ops | Dependencies and CI | Claude Code | 4 |
| Scout | Explores and plans | Claude Code | 5 |

The single agent is Builder, with Codex and look 1. Each agent on the page shows its face, name, role and coding tool
before it exists.

The action button reads **Start with this team** or **Start with Builder**, with the Return key beside it.

### Which tool each agent gets

A coding tool **can be given** to an agent when it is found and E6 Code can run it. That includes a tool that is signed
out, and a tool whose sign-in can't be told. Gemini, Grok and OpenCode can never be given.

| Claude Code and Codex | What the new agents get |
|---|---|
| Both can be given, and both or neither is signed out | The tools in the team table. One agent gets Codex |
| Both can be given, and only one is signed out | Every agent gets the other one (maintainer's ruling 1) |
| Only one can be given | Every agent gets it |
| Neither can be given | No agent can be created |

- When neither can be given, the two options and the action button are off. The page shows "Install a coding tool" with
  links to the pages of Claude Code and Codex, the same pages that **Get** opens in BD-009.
- Until both tools have had their first answer, the action button is off and their chips read "checking…". "Install a
  coding tool" doesn't show yet.
- The page follows later answers from BD-009's checks. Tools, chips and options change with them until the user
  starts.

### Coding tools on this Mac

- The page lists all five tools under **Coding tools on this Mac**, in the order of BD-009.
- Each chip reads as the design's coding tools' words for 5b (§4). Examples are "Codex" with a check icon,
  "Codex · sign in", "Codex · can't run", "Gemini · can't run yet" and "Codex · not found".
- A "sign in" chip opens the tool's own sign-in, as **Sign in** does in Settings.

### Starting

- **Start** creates the agents and records that the choice is made. Both happen, or neither.
- The repository's space then opens on Overview.
- If saving fails, the alert "The agents couldn't be created. Try again." shows with OK. 5b stays and no agent exists.
- The agents are created once, also after a double click or with Return held down.

### Keyboard and VoiceOver on the page

- The two options are one group of radio buttons. The arrow keys move between them.
- Return starts from anywhere on the page. With the focus on another button or a link, Return presses that one. With
  the focus in the dock, Return acts on the dock.
- Return is the page's default key, like the default button of a dialog. It isn't a menu item and isn't in the
  shortcut list in Settings.
- VoiceOver reads each option's title, and each of its agents with name, role and coding tool. A face beside a name is
  decorative.

### Small windows

The page follows the design's rules for small windows (screen 5b). It scrolls, and nothing on it shrinks. In a narrow
window the two options stack, with the team first. The action button stays in view at the bottom. An option that gets
focus scrolls clear of it.

### Looks

An agent's look is its head, accessory, resting face and head colour. Design §5.1, "Visor looks", is the rule for the
eight looks and for picking one. Build it as written there.

- E6 Code picks the look when it creates the agent, and saves it. Nothing is random and nothing comes from the name.
- The team and the single Builder have the fixed looks in the tables above. Every other new agent gets the look that
  the picking steps give.
- A rename, a change of coding tool and a restart keep the look. Removing an agent frees its look for the next new one.
- On 5b, each member shows its look's resting face, as the drawing does.

### The face

- E6 Code draws the face from the art in `design/art/visor/`, with the part colours and placement of design §5.1.
- This slice shows the resting face only, on 5b and in Settings. Neither moves.
- This slice also builds the other four moods and the small variant for 16 to 24 px, so that later slices have one face
  to use. Tests cover them. Nothing in the app shows them yet.
- A name drawn in its agent's colour follows the name rule in `design/art/visor/colours.json`.

### Settings, Agents

Settings gains a section, **Agents**, between Appearance and Coding tools.

- It has one row per agent, in the order they were created. A row shows the face at rest, the name, the role and the
  coding tool, with **Rename**, a menu of coding tools and **Remove…**. **Add an agent** ends the list.
- With no agent, the section reads "No agents yet", with **Add an agent**.
- A row names its tool in the words of 5b's chips, for example "Codex · sign in" or "Codex · not found". The rows
  follow later answers.

#### Rename

- **Rename** makes the name editable in place. Return or **Save** saves. Esc cancels and leaves Settings open.
- E6 Code drops spaces at both ends of a name. **Save** is off when the name is empty, or when another agent has it,
  ignoring case. A used name reads "An agent named Fixer exists".

#### Coding tool

- The menu lists Claude Code and Codex when they can be given. A signed out one says "sign in". It never lists Gemini,
  Grok or OpenCode.
- The menu always shows the agent's own tool as the current one, also when that tool can't be given. The user can then
  choose one that can.
- When neither can be given, the menu is off.
- A choice is saved at once.

#### Remove

- **Remove…** asks in a native alert, "Remove Fixer?", with the text "Its tasks stay, with its name and look. It can't
  be given new work." The buttons are **Remove** and **Cancel**, and **Cancel** is the default.
- Esc cancels the alert and leaves Settings open.
- After **Remove**, the row goes. Focus moves to the next row, or to **Add an agent** after the last one.

#### Add an agent

- **Add an agent** adds a row in edit mode with a name, a role and the tool menu, and **Add** and **Cancel**. The row
  shows the look that the agent will get.
- The row starts filled with the first of Reviewer, Fixer, Ops and Scout that no agent is named after, ignoring case,
  with that member's role. When all four names are used, the name and role start empty.
- The menu starts on the tool that 5b would give that member now (maintainer's ruling 1). For an empty row, it starts
  on the tool that 5b would give Builder.
- Return or **Add** adds the agent. Esc or **Cancel** drops the row and leaves Settings open.
- **Add** is off for the same names as **Save**, with the same words.
- When neither tool can be given, **Add an agent** is off. The line "Install Claude Code or Codex first" opens
  Settings at Coding tools. Until both tools have had their first answer, **Add an agent** is off without that line.

#### Saving, keyboard and VoiceOver

- If a change can't be saved, the alert "The change couldn't be saved. Try again." shows with OK. The rows show what
  was saved.
- Everything works without a pointer. A button's spoken name has the agent's name ("Rename Fixer", "Remove Fixer"), and
  so does the tool menu's. Targets are at least 24 × 24 px.

## What the app guarantees

- **No tool runs.** Showing 5b and creating, renaming, adding and removing agents start no coding tool and send no
  prompt. BD-009's checks go on as before.
- **Local only.** None of this makes a network request of E6 Code's own.
- **What is stored.** For each agent, its name, role, coding tool, look and place in the order. Also whether the choice
  is made. No sign-in state, model name, key or token.
- **Under BD-001's guarantees.** Saves are all or nothing, unreadable data is set aside, and newer data is left alone.
- **The roster is the user's.** E6 Code never adds, renames or removes an agent by itself. A tool that goes away changes
  no agent.
- **Repositories are untouched.** Nothing on 5b or in Agents writes into a repository.

## Rules that start with tasks

No task exists until BD-011. That slice builds and tests these rules from design §4:

- **Remove…** is off while one of the agent's tasks is Queued, Setting up, Running, Waiting for you or Failed. It reads
  "Stop Fixer's tasks first".
- A removed agent's tasks stay, with its name and look, and are read-only.
- A change of coding tool applies from the agent's next task. A task keeps the tool it started with.
- The dispatch card of an agent is off, with **Set up**, when its tool is signed out, not found or can't run.
- With no agent, the dispatch form reads "No agent yet", with **Add an agent**.

## What later slices may rely on

- The agents in the order they were created, each with name, role, coding tool and look.
- For each agent, whether its tool can take a task now. A ready tool and a tool whose sign-in can't be told can. A tool
  that is signed out, not found or can't run can't. A tool that is still being checked has no answer yet.
- One face for any look, at each size in design §6, in each mood.
- A screen can open Settings at Agents, or at Agents with a new row in edit mode and focus in its name field.

It doesn't get these:

- **A model or other powers.** No model, memory, skills, MCP servers or permissions.
- **What a role does.** Whether a run tells the tool the agent's role is part of the decision on running coding tools,
  made before BD-013.

## Changes to earlier slices

- **BD-001:** the agents and the choice are new stored data, so they need the next data version, with the upgrade and
  the copy that BD-001 requires. BD-012 also adds stored data. Whichever merges second takes the data version after the
  first one's, upgrades every older version and keeps the data of the first one.
- **BD-003:** after the first repository is added, 5b shows instead of the space until the choice is made. BD-003's
  criterion 2 and its test change to match. First run itself still offers no team.
- **BD-004:** while 5b waits, no space shows and ⌘1 to ⌘5 are off (maintainer's ruling 2). After the choice, the
  repository opens on Overview.
- **BD-005 and BD-009:** Settings holds four sections, in this order: Appearance, Agents, Coding tools, Keyboard
  shortcuts. Criterion 11 of BD-005, criterion 15 of BD-009 and their tests change to match. Later slices add General
  before Agents, and Alerts after Coding tools.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and never run the user's tools. Only QA
runs the real tools, on a scratch repository. For the live criteria, QA may use the maintainer's signed-in Claude Code
and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the maintainer's tools in or out for a
check.

1. (test) After the first repository is added, 5b shows with the chip "factory-app is added" and its check icon, both
   options, the team chosen and the five tool chips. After the choice, adding another repository shows its space.
2. (test) With no choice made, 5b shows at each start, after a quit on 5b and with data from before this slice that
   holds repositories. At such a start the chip reads "factory-app opens after you choose", with no icon. With no
   repository, first run shows.
3. (test) The team creates five agents in order, with the names, roles, tools and looks of the team table. One agent
   creates Builder with the role "Builds, fixes and reviews" and look 1. Each opens the repository's space on Overview.
   5b doesn't show again, also after a restart and after every agent is removed.
4. (test) With only Claude Code to give, and with only Codex, every agent gets that tool. With neither, also when
   Gemini, Grok and OpenCode are found, the options and the action button are off, and "Install a coding tool" shows
   with both links. A tool that appears later turns them on without a restart.
5. (test) With both tools to give and one of them signed out, every new agent gets the other one (maintainer's ruling
   1). With both or neither signed out, the team table holds.
6. (test) Before both tools have a first answer, the action button is off, their chips read "checking…" and "Install a
   coding tool" doesn't show.
7. (test) Each chip in the tools row reads as the design's words for its state, and a "sign in" chip starts that tool's
   sign-in.
8. (test) When saving fails on **Start**, the alert shows, 5b stays and no agent exists, also after a restart. Two quick
   presses create the agents once.
9. (test) Return starts from the page and from an option. On another button or a link it presses that one, and in the
   dock it acts on the dock. The options are one radio group, changed by the arrow keys, and spoken with their agents'
   names, roles and tools.
10. (test) While 5b waits, adding a repository and opening one, also with ⌃⌘↑ and ⌃⌘↓, keep 5b with that repository's
    name. Adding one shows "is added" on the chip. A switch in the dock, with ⌃⌘↑ or ⌃⌘↓, or with **Open it** shows
    "opens after you choose". ⌘1 to ⌘5 are off and Settings closes back to 5b. After an agent is added in Settings, 5b
    doesn't show, also after a restart (maintainer's ruling 2).
11. (test) Settings holds the four sections in order, and the two earlier tests are changed to match. Agents shows one
    row per agent in creation order, or "No agents yet". The rows follow later answers and read "Codex · sign in",
    "Codex · can't run" and "Codex · not found".
12. (test) Return and **Save** save a new name without the spaces at its ends, and Esc cancels with Settings still open.
    **Save** is off for an empty name, a name of spaces and another agent's name in other case. An agent's own name in
    other case is saved.
13. (test) The tool menu lists only the tools that can be given, with "sign in" on a signed out one. The choice is kept
    after a restart, and the look stays.
14. (test) The **Remove…** alert has the title, text and default described above. **Cancel** and Esc change nothing.
    **Remove** takes the row away, also after a restart, and focus moves as described.
15. (test) After a start with one agent, **Add an agent** fills Reviewer, then Fixer, Ops and Scout as each is added,
    then nothing. It skips a name that an agent has in other case, and fills Reviewer again after Reviewer is removed.
    The menu starts on the tool described above. The row shows the look that the agent then gets. Esc drops the row.
    **Add** is off for an empty or used name, and an empty role is accepted.
16. (test) With neither tool to give, **Add an agent** is off and the line opens Settings at Coding tools.
17. (test) When a rename, tool change, removal or new agent can't be saved, the alert shows and the rows show what was
    saved.
18. (test) The team gets looks 1 to 5 and one agent gets look 1. An agent added after the team gets look 6. After
    Reviewer is removed from the team, the next agent gets look 2. After Builder is removed from the team, the next gets
    look 1. The second agent after a start with one agent gets look 2.
19. (test) Starting with the team and adding 11 agents gives agents 9 to 16 the pairs in design §5.1. After tile in
    hue-250, shield in hue-130 and shield in hue-50 are removed, the next agent gets look 1. 64 agents have 64 different
    pairs of head and colour.
20. (test) The resting face shows the look's head, accessory, face and colour. Each of the other four moods replaces the
    face, and at 16 to 24 px the small variant shows.
21. (test) Every button and menu in Agents works from the keyboard and has the spoken name described above. A screen can
    open Settings at Agents, and at a new row with focus in its name field.
22. (test) Stand-ins that record their runs see only what BD-009 asks of them, also through every action above. Stored
    data holds no sign-in state, model, key or token. Each repository folder stays byte for byte unchanged.
23. (test) Data from before this slice is upgraded and a copy is kept. Repositories, theme and window stay. If BD-012 is
    already merged, its data stays too.
24. (live) The pull request has screenshots of 5b and of Agents at 1440 × 900 in dark and in light, below 1120 px and at
    the minimum size, with nothing overlapping or cut off. The faces match the looks in §5.1.
25. (live) At 600 × 400 in dark and in light, the action button of 5b and its key are in view without scrolling. Both
    options and the tools row can be reached by scrolling and by Tab, and nothing scrolls sideways.
26. (live) VoiceOver reads 5b and Agents as described above.
27. (live) With Claude Code and Codex signed in, 5b shows both with a check. Creating the team adds no conversation to
    either tool's history.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-010.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in a decision record in `docs/decisions/`, under the next free number, with a short reason each. The
maintainer approves them in review.

- How the agents are stored, and how older data is upgraded.
- How the face is drawn from the art files.
- A limit on the length of a name and a role, and how long text is shortened.
- Which tool chips the agents on 5b show when neither tool can be given.
- Where the focus goes after the choice.
- What happens to an open edit when the user clicks elsewhere or leaves Settings.
- How Agents lays out in narrow windows.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- The agent page, and anything that a click on a face opens.
- Changing a role or a look, choosing a model and picking a preset colour.
- Changing the order of agents.
- Tasks, dispatch and running a tool (BD-011 and BD-013).
- Memory, skills, MCP servers and permissions.
- Running Gemini, Grok or OpenCode.

## The maintainer's rulings

Both were ruled on 2026-12-13.

1. **One of Claude Code and Codex is signed out.** Every new agent gets the tool that isn't signed out, and the user can
   change it in Settings. This differs from the team table in the design, which gives agents the signed out tool too.
2. **While 5b waits for a choice.** 5b keeps the content column. The dock, ⌘O, ⌃⌘↑, ⌃⌘↓ and Settings work, and an
   agent added in Settings counts as the choice.
