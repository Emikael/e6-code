# BD-011: dispatch and tasks

Version 2, final (2026-12-13). Spec: [Core flows](../SPEC.md#core-flows-release-1) 2, feature TASK-1 (the dispatch bar
and the task form). Design: [direction A](../design/DIRECTION.md) §2 (tasks and run states), §3 (dispatch bar,
keyboard), §4 (screen 4 and "Phase 3 build": the task list, the file filter question, the dispatch states), §6 (Dispatch
bar, Task form, Option card), the drawing `8-task-list`, §8 (accessibility) and §9 (copy). Feature: handing a task to an
agent, and the repository's task list.

## Goal

The user writes a task, picks an agent, says where it runs, and sees it in the repository's task list. Nothing runs
the task in this slice. BD-013 starts the coding tools. Where this description and the design disagree, this
description wins. Tell the Manager.

This slice builds on BD-004, BD-006, BD-009 and BD-010. It doesn't wait for BD-012. See "Connected with BD-012".

## Tasks

- A task is a written request for one agent in one repository. It runs in the **repository folder** or in a **new
  worktree** with its own branch. The user chooses that for every task.
- A dispatched task is **Queued**. It starts by itself once BD-013 lands, with no new click from the user. It stores the
  request, the agent, the coding tool that the agent has then, and where it runs. For a new worktree, it also stores the
  branch name, the base and the setup choice.
- A task keeps its coding tool. A later change of the agent's tool applies from the agent's next task.
- The task's title is the first line of the request.
- Tasks are kept between runs. This version has no way to edit or delete one.

## What the user sees

### The dispatch bar

- Every place of an open repository has the dispatch bar at the bottom, as design §3 and §6 draw it. It reads "Hand
  work to an agent in factory-app…", with one chip per agent and **Dispatch** (⌘↵). First run and 5b don't have it.
- Nothing in a place stays hidden behind the bar.
- The space header gains **New task** (⌘N). **New task** and ⌘N put focus in the bar.
- The bar's field and **What** show the same text, which is the task's request.
- Return or ⌘↵ in the bar, or a click on its **Dispatch**, opens the task form at **Where it runs**. With no text, the
  form opens with focus in **What**. The bar never adds a task itself.
- A chip opens the form with that agent chosen. A chip of an agent whose card is off opens the form with the choice
  unchanged and focus on that card's **Set up**. A removed agent has no chip and no card.

### The task form

The bar rises into a form over the dimmed space, as screen 4 draws it. The form opens over the place that is open. It
has, in this order: **What**, **Agent**, **Where it runs**, **Branch**, the setup script option, the Pushing line and
the footer. Attach, @ file mentions and **Change for this task** are left out.

#### What

- A field with several lines. Return adds a line.
- The dispatch button stays off while the field holds no text apart from spaces and line breaks.

#### Agent

- One card per agent, in the order they were created, with face, name and load:

| Load | When |
|---|---|
| "Waiting for you" | One of the agent's tasks is Waiting for you |
| "1 task running", "2 tasks running" | Otherwise, that many of its tasks are Setting up or Running |
| "Free" | Otherwise |

- The load counts the agent's tasks in every repository.
- A card is off, with **Set up**, when the agent's tool is signed out, not found or can't run. It says why in the words
  of 5b's tool chips, for example "Codex · sign in". **Set up** opens Settings at Coding tools, at that tool. Closing
  Settings returns to the form as it was.
- While a tool's first check runs, its agent's card reads "Codex · checking…". The card can be chosen, but the dispatch
  button stays off until the answer says that the tool can take a task.
- A card that is off can't be chosen. A new form starts on the first agent whose card is on. With every card off, no
  card is chosen and the dispatch button stays off.
- When the chosen agent's card goes off, the agent stays chosen and the dispatch button stays off. When the chosen
  agent is removed, the form chooses as a new form does.
- Below the cards, one line names the chosen agent's tool and "default model", for example "Builder uses Codex ·
  default model".
- With no agent, the field reads "No agent yet", with **Add an agent**, which opens Settings at Agents.

#### Where it runs

Neither option is selected in a new form.

- **A new worktree**, tagged **Recommended**, with a reason. When the chosen agent has a task in this repository that
  is Setting up, Running or Waiting for you, the reason reads "Builder already runs a task here. A worktree keeps the
  two apart, on its own branch." Otherwise, or with no agent chosen, it reads "A worktree keeps the task apart from
  the folder, on its own branch."
- **The repository folder**, with the folder's branch, path and uncommitted files, for example "Works on main in
  ~/Developer/factory-app, on top of 2 uncommitted files."

Rules for the folder option:

- Uncommitted files are the changed, staged and untracked files that git doesn't ignore. With none, the words about
  them are left out.
- With no branch checked out, the option shows the short commit id, as BD-007's branch line does.
- When a task that works in this folder is Setting up, Running or Waiting for you, the folder is **busy**. The option
  names that task and says **Start when it finishes**, with a button **Use a worktree**, which chooses the worktree.
- A folder that is missing, or that macOS refuses to the app, shows BD-006's words in the field, and the dispatch
  button stays off.

#### Branch

- For a new worktree, and before a choice, the row has the new branch's name, which the user can edit, and **from**
  with the base branch.
- The suggested name is `e6/` and a few words from the title, for example `e6/audit-log-csv`. It holds no spaces and
  is allowed by git. It changes with the request until the user edits it.
- A suggested name is never the name of a branch, or a name that a Queued task holds.
- A name that the user types and a Queued task holds keeps the dispatch button off. A line under the Branch row reads
  "A queued task will use this name", with a warning glyph. It shows as soon as the typed name matches, and
  VoiceOver reads it as the field's description.
- The base is a local branch of the repository. It starts on the folder's current branch. With no branch checked out,
  it is the folder's current commit, and the task keeps that commit.
- For the repository folder, the row shows the folder's branch and can't be changed.

#### The Pushing line and the footer

- The line reads "Nothing is pushed until you say so."
- The footer has **Dispatch and write another** and the main button. The main button reads "Choose where it runs" and
  is off until a choice is made. Then it reads "Dispatch ⌘↵".
- The drawing's line about when the task starts is left out. It comes with the slices that start tasks and limit how
  many run.

#### Dispatch

- **Dispatch** adds the task, closes the form and puts focus in the bar. The open place stays.
- **Dispatch and write another** adds the task and keeps the form open with the same agent. **What** is empty and has
  focus, and **Where it runs** is asked again.
- After either one, VoiceOver announces once, politely, the agent and the task's title, for example "Queued for
  Builder: Add a CSV download to the audit log page".
- Both are off whenever the main button is off.
- If the task can't be saved, an alert reads "The task couldn't be saved. Try again." with **OK**. The form stays as
  it was, and focus goes back to where it was.

#### Esc and the draft

- Esc closes the form and puts focus in the bar. The draft stays, with every choice in it.
- Each repository has its own draft. It stays until it is dispatched or E6 Code quits.
- ⌘1 to ⌘5 and ⌃⌘↑ and ⌃⌘↓ close the form, keep the draft and do their work.

#### Small windows

Build design §4, screen 4, "Small windows", with its checks. The heading and the footer stay in view, the fields
between them scroll, and below 760 px of form width the two columns stack.

### The task list

**Agents at work** holds the list of this repository's tasks, in place of its placeholder. The drawing `8-task-list`
in the design shows it. Where the drawing and this section differ, this section holds.

- One row per task. An agent with two tasks has two rows.
- A row has the agent's face in the state's mood, the title, the agent's name, the run state's glyph and word, and
  where it runs: the worktree's branch, or "Repository folder". A long title is cut with an ellipsis.
- Order: Waiting for you and Failed, then Setting up and Running, then Queued in the order they were dispatched, then
  Finished and Stopped, newest first.
- A Queued row has **Stop** at its right end, as design §4 says under "Stop on a Queued row". Its tooltip and spoken
  name have the full title, for example: Stop "Add a CSV download to the audit log page".
- **Stop** asks for no confirmation. It makes the task Stopped at once, and VoiceOver announces "Stopped: " and the
  title. A Stopped task can't start again. BD-013 gives a task its own screen with Stop, and removes the row's.
- A row opens nothing yet, and has no live step and no **Answer**. Those come with BD-013 and BD-014.
- With no task, the list reads "No tasks yet", and the dispatch bar is highlighted.

In this slice a task is only ever Queued or Stopped. The list draws all seven states of design §2, and
tests prove the others with stored tasks.

### Where a repository opens

A repository opens on **Agents at work**. Overview keeps its placeholder.

### Menus and keyboard

- **New task** (⌘N) and **Dispatch** (⌘↵) are menu items, so Settings lists their shortcuts.
- **New task** is off with no repository and while 5b waits. With Settings open, it closes Settings first.
- **Dispatch** is on while focus is in the bar or the form is open. In the bar it opens the form. In the form it adds
  the task. While the main button is off, it adds nothing.
- The form holds focus until it closes. **Where it runs** is one group of two options, moved with the arrow keys.
- The task list is one Tab stop, where ↑ and ↓ move. **Stop** can be reached without a pointer.
- VoiceOver reads a card with name and load, an off card with its reason, and a row with title, agent, state and
  place. Every target is at least 24 × 24 px.

## Connected with BD-012

BD-012 makes worktrees, in two pull requests. Neither it nor this slice waits for the other. Whichever merges second
connects the form and proves these.

With BD-012's first pull request:

- **Branch names.** A name that a branch has reads "A branch with this name exists". A name that git doesn't allow is
  refused too. The dispatch button stays off for both. A name that a branch has and a Queued task holds reads that
  the branch exists.
- **No worktree.** For a repository that can't have one, **A new worktree** is off and says why. Examples are a
  repository with no commit, and a home folder path with a space.
- **File filters.** A repository with a filter of its own that has no yes shows the question before dispatch, built as
  design §4, "File filters", says, with its words. The form can record a yes only after ENG-444 has merged. Until then,
  such a repository counts as one that can't have a worktree, and no question shows.
- **Data.** Both slices change stored data. Data from before both upgrades, and a copy of it is kept (BD-001).

With BD-012's second pull request:

- **Setup script.** The option shows only when the repository has a script, with the command, and is on. It is hidden
  for the repository folder.

Until then, the form has both places and the branch fields, without these checks and without the setup option. A task
dispatched in that time isn't checked again here. When it starts, BD-012 refuses a taken name, a name git doesn't
allow, or a filter with no yes, and BD-013 shows the reason.

## What the app guarantees

- **Nothing runs.** Dispatching starts no coding tool and sends no prompt. It makes no branch and no worktree.
- **The repository is only read.** Reading the branch, the branches and the uncommitted files writes nothing. It runs
  no program that the folder or its git settings name, such as a hook, a filter or a file watcher. A count that can't
  be read that way is left out.
- **Local only.** None of this makes a network request.
- **What is stored.** For each task, its repository, request, agent, coding tool, place, branch name, base, setup
  choice, run state and times. Drafts aren't stored. No sign-in state, key or token.
- **Kept safe.** Tasks are saved under BD-001's guarantees.

## What later slices may rely on

- Each task with everything under "Tasks", and the Queued tasks in the order they were dispatched.
- E6 Code keeps the whole request, as typed.
- The task list, to which a slice can add a live step, **Answer** and a row that opens the task.

Later slices keep these rules:

- Queued tasks start by themselves, in the order they were dispatched, once BD-013 lands.
- At most one task at a time works in a repository folder. A second one stays Queued. The slice that first starts
  tasks makes this true.
- A Queued task holds its branch name until it starts or stops.
- A Stopped task that never started stays Stopped.

## Changes to earlier slices

- **BD-001:** tasks are new stored data, so they need the next data version, with the upgrade and the copy.
- **BD-004:** the dispatch bar and **New task** now show, so criterion 7 and its test change to match. The bar is the
  last stop in the focus order. **Agents at work** holds the task list. A repository opens there, so criterion 9
  changes, and so does BD-006's meeting point that names Overview.
- **BD-005:** the shortcut list gains **New task** and **Dispatch**. Its criterion about the list and its test change
  to match.
- **BD-006:** **Remove from E6 Code…** is off while a task of the repository is Setting up, Running or Waiting for you.
  Otherwise it also removes the repository's tasks and draft, and the alert's text ends "Its tasks are removed from
  E6 Code." Their branches and worktrees stay.
- **BD-010:** this slice builds and tests the rules under "Rules that start with tasks". **Remove…** for an agent reads
  "Stop Fixer's tasks first" and stays off while one of its tasks is Queued, Setting up, Running, Waiting for you or
  Failed. After the first choice on 5b, the repository opens on **Agents at work**.
- **BD-009:** a screen can open Settings at Coding tools, at one tool.
- **BD-012:** "Connected with BD-012" holds its "Built beside BD-011", with one change. Until ENG-444 has merged, the
  form shows no file filter question.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the
maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the
maintainer's tools in or out for a check.

1. (test) Each of the five places has the dispatch bar, with the repository's name, one chip per agent and
   **Dispatch**. First run and 5b don't. A place's last content can be scrolled clear of the bar.
2. (test) **New task** and ⌘N put focus in the bar, and are off with no repository and while 5b waits. With Settings
   open, ⌘N closes it first.
3. (test) From the bar, Return, ⌘↵ and **Dispatch** each open the form at **Where it runs** with the typed text in
   **What**, and add no task. With no text, focus is in **What**. A chip opens the form with its agent chosen, or with
   focus on **Set up** when that card is off.
4. (test) Esc closes the form, and it opens again with the same text, agent, place and branch name. Each repository has
   its own draft. ⌘1 to ⌘5 and ⌃⌘↑ and ⌃⌘↓ keep it too. After a quit and a new start, it is gone.
5. (test) With stored tasks, each card reads "Free", "1 task running", "2 tasks running" or "Waiting for you" by the
   table, counting every repository. Queued, Failed, Stopped and Finished tasks don't count.
6. (test) The card of an agent whose tool is signed out, not found or can't run is off, says why and has **Set up**,
   which opens Settings at that tool. A tool that is ready or whose sign-in can't be told leaves the card on. During the
   first check the card reads "Codex · checking…" and the dispatch button is off. A new form starts on the first card
   that is on, and on none when all are off. A removed agent has no card and no chip.
7. (test) The line under the cards names the chosen agent's tool and "default model". There is no **Change for this
   task**, Attach or @ mention.
8. (test) With no agent, the form reads "No agent yet" with **Add an agent**, which opens Settings at Agents, and the
   dispatch button is off.
9. (test) A new form has neither place selected. **A new worktree** is tagged **Recommended**, with the words above
   for a busy agent, for a free agent and for no chosen agent.
10. (test) The folder option shows the branch or the short commit id, the path, and the right words for no, one and
    two uncommitted files.
11. (test) A repository whose hooks, filters and file watcher setting name a program that would leave a mark leaves no
    mark when the form is opened and a task is dispatched.
12. (test) With a stored task Running in the folder, the folder option names it, says **Start when it finishes** and
    has **Use a worktree**. A task in a worktree, or one that is Queued, Failed, Stopped or Finished, doesn't make the
    folder busy.
13. (test) The suggested branch name starts `e6/`, holds no space, follows the request until edited, and differs from
    the names that Queued tasks hold. A typed name that a Queued task holds keeps the dispatch button off and shows
    "A queued task will use this name".
14. (test) The base list holds the local branches and starts on the folder's current branch. With no branch checked
    out, the base is the current commit, and the task keeps it. With the repository folder chosen, the row shows the
    folder's branch and can't be changed.
15. (test) The main button reads "Choose where it runs" and is off until a choice. Then it reads "Dispatch ⌘↵", and is
    off with an empty request or with an agent that can't take a task. ⌘↵ adds no task while it is off.
16. (test) The Pushing line reads "Nothing is pushed until you say so.", and there is no line about starting.
17. (test) **Dispatch** adds one Queued task, closes the form, leaves the place open, empties the draft and announces
    "Queued for " with the agent and the title.
18. (test) **Dispatch and write another** adds the task and keeps the form, with the same agent, an empty **What** with
    focus, no place selected and a new suggested name. It announces the same words.
19. (test) Dispatching runs no coding tool, makes no branch or folder and writes nothing in the repository.
20. (test) When the task can't be saved, the alert reads "The task couldn't be saved. Try again.", the form and its
    focus stay as they were, and no row appears.
21. (test) After a restart, each task has the same request, agent, tool, place, branch, state and order. A change of
    the agent's tool doesn't change them. Upgrading from the version before keeps the data and a copy.
22. (test) **Agents at work** lists this repository's tasks only, one row each, with face, title, agent, state and
    place. A row opens nothing and has no **Answer**. With no task it reads "No tasks yet" and the bar is highlighted.
23. (test) Stored tasks in all seven states show the glyph, word and mood of design §2, in the order above.
24. (test) **Stop** on a Queued row makes the task Stopped without a confirmation, also after a restart. Its spoken
    name has the title, and VoiceOver announces "Stopped: " and the title. Rows in other states have no **Stop**.
25. (test) An agent's **Remove…** is off, with "Stop Fixer's tasks first", for a task in each of the five states, and
    on when all its tasks are Stopped or Finished. A removed agent's rows keep its name and look.
26. (test) A repository opens on **Agents at work**, after adding it, after switching and after a restart.
27. (test) Removing a repository also removes its tasks and draft, and the alert says so. Its folder, branches and
    worktrees are unchanged. **Remove from E6 Code…** is off while a stored task of it is Setting up, Running or
    Waiting for you.
28. (test) With the folder missing or refused, the form shows BD-006's words and the dispatch button is off.
29. (test) At 600 × 400, in dark and in light, the main button and the footer are in view, every field can be reached
    by scrolling and by Tab, and nothing scrolls sideways. At 1000 × 700 and 1440 × 900 the form has two columns.
30. (test) Focus stays in the open form and returns to the bar. The places are one group moved with arrows. The list
    is one Tab stop, **Stop** can be reached by keyboard, and every target is at least 24 × 24 px.
31. (test) Settings lists **New task** and **Dispatch** with their shortcuts.
32. (test) If BD-012's second pull request is already merged: the setup option shows only with a script, shows its
    command, is on, and is hidden for the repository folder. The task stores the choice.
33. (test) If BD-012's first pull request is already merged: a branch name that exists or that git doesn't allow keeps
    the dispatch button off, with the reason. A repository that can't have a worktree has **A new worktree** off, with
    the reason.
34. (test) If BD-012's first pull request is already merged: the file filter question shows and behaves as design §4
    says, and ⌘↵ never answers it. Before ENG-444 has merged, **A new worktree** is off for that repository and no
    question shows.
35. (test) If BD-012's first pull request is already merged: data from before both upgrades, and its copy is kept.
36. (live) With the keyboard alone, the user dispatches a task and stops it.
37. (live) VoiceOver reads the bar, the cards, the two places, the announcement after dispatch and the rows as above.
38. (live) The pull request has screenshots of the bar, the form and the list at 1440 × 900 in dark and in light, and
    of the form at 600 × 400.
39. (live) No network request leaves the app while tasks are written, dispatched and stopped.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-011.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in a decision record in `docs/decisions/`, under the next free number, with a short reason each. The
maintainer approves them in review.

- How the branch name is made from the title.
- How branches and uncommitted files are read so that nothing from the repository runs.
- How the chips fit in the bar with many agents or in a narrow window.
- How the keyboard reaches **Stop** in the list. The design proposes ⌘. on a selected Queued row.
- The words of the messages that the design doesn't give.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| Running a task, its screen, its live step, and Stop and ⌘. for a running task | BD-013 |
| Questions, approvals, **Answer**, the Needs you list and badge | BD-014 |
| Starting waiting tasks within the limit, the footer's line about starting, Settings at General | BD-016 |
| Making the worktree and running the setup script | BD-012 builds them, BD-013 starts them |
| The **Agents at work** badge and count in the dock and header | BD-013 |
| The quit prompt, and a file filter change after dispatch | BD-013 |
| Attach, @ mentions, **Change for this task** | a later phase |
| Editing or deleting a task | not planned in phase 3 |

## The maintainer's rulings

All three were given on 2026-12-13.

- A dispatched task is Queued, with **Stop** on its row. It starts by itself once BD-013 lands.
- A repository opens on **Agents at work**. This replaces BD-004's rule that it opens on Overview.
- Removing a repository removes its tasks, and the alert says so. Branches and worktrees stay. Removing is off while
  one of its tasks is Setting up, Running or Waiting for you.
