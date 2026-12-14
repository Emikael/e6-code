# BD-014: Needs you

Version 2.2, final (2026-12-13). The maintainer ruled on the four open items of version 1. Spec: [Core
flows](../SPEC.md#core-flows-release-1) 2 and 3, features TASK-4 and AGT-5. Design: [direction
A](../design/DIRECTION.md) §2 (run states and badges), §3 (dock and pinned lists), §4 ("Phase 3 build": the Needs you
list and agent at work), §6 (Approval card, Steer box, List row · task), §8 (accessibility) and §9 (copy). Decision:
0010, running coding tools. Feature: answering an agent's requests and questions, and seeing in one place everything
that waits for the user.

## Goal

An agent that needs the user says so. The user answers on the task or in one list, and the agent goes on. The dock shows
how much waits, in each repository and in total. Where this description and the design disagree, this description wins.
Tell the Manager.

This slice builds on BD-013.

Every agent has the same permissions, which are the defaults. There is no setting for them yet, because the design puts
widening them off to later. An agent changes files in its task's folder. To go further, Claude Code asks the user, and
Codex is refused.

## What depends on decision 0010

This description follows decision 0010 with the maintainer's rulings of 2026-12-13 (round 4). Round 4 is commit 3ebc62b,
and nobody has approved or merged it. If the approved decision differs, these parts change:

| Part of this description | What it takes from decision 0010 |
|---|---|
| What asks | the tool decides what it asks about. E6 Code sets rules of its own for the web and for Codex |
| One answer, one request | each request is answered once, and no answer covers a session |
| What Allow once lets through | Claude Code's commands stay inside its sandbox. Codex asks before it leaves its limits |
| Warning mark on a command | which words in a command count as touching the git folder or git's settings |
| Questions | Claude Code's questions arrive the way its requests do. The decision infers this and nobody has run it |
| A broken channel | when E6 Code can no longer answer the tool, the run is stopped |
| Who can answer | only E6 Code's window. Nothing that the run's own commands do answers a request |
| A file tool writes outside the folder | refused, by the maintainer's ruling and the proposed Claude setting. Round 4's list of guarantees says that both tools ask instead |

The decision's rulings D3 to D8 give the rest. They cover the wait, a tool that stops waiting, one answer for each
request, Codex's refused requests, web fetches and searches, and questions.

## What the user sees

### What asks and what doesn't

A tool decides when to ask, and E6 Code judges no command as safe or risky. It has two rules of its own. A web fetch or
search by the tool itself asks first, and a tool that can't ask before a web search gets no web search. A Codex task
never goes beyond the tool's limits, also not with the user's yes.

| The tool wants to | Claude Code | Codex |
|---|---|---|
| change a file inside the task's folder, apart from the two kinds below | allowed, no card | allowed, no card |
| change git data, or a repository file that needs an OK | refused, no card | refused, no card |
| change a file outside the folder with its file tool | refused, no card | refused, no card |
| run a command inside its limits | approval card when it asks | runs, no card |
| use the network from a command | approval card | refused, no card |
| leave its limits in any other way | refused, no card | refused, no card |
| fetch a page or search the web with the tool itself | approval card | not available |
| read a file outside the folder | approval card when it asks | reads it, no card |
| get a wider permission for the rest of a turn or a session | refused, no card | refused, no card |
| use any other tool or add-on that needs approval | refused, no card | refused, no card |
| get an answer from the user | question card | question card |

- Claude Code runs some commands that only read, such as `ls` and `cat`, without asking. It asks before most other
  commands, so one task can show many cards. The maintainer accepted that for this release.
- A Codex task therefore shows question cards and no approval card. Its commands run inside its limits without asking.
- E6 Code refuses every command that Codex asks about, also one that a rule of the user's sends for approval.
- A Codex task gets no network for its commands. It can't install a package from the internet or push a branch. Codex
  itself still talks to its provider, the company that runs the model.
- A refused request is a step that says E6 Code said no. The turn goes on, and the tool decides what to do next.

### The approval card

The card is the design's Approval card with **Allow once** and **Deny**. There is no **Always for** button.

- It sits at the bottom of the task screen, where the steer box comes with BD-015, and in the Needs you list.
- Its request line names the agent and the kind: run a command, use the network, search the web, or read
  a file outside its folder. A page that the tool fetches counts as use of the network.
- It shows the time when the tool asked, and the day when that was not today. A late **Allow once** is then a choice
  that the user makes knowingly.
- A command shows in full, as the tool sent it. It wraps and is never cut off. A network request shows the address or
  the search words, and the host when that is all the tool gives. A file request shows the full path.
- The card shows the folder that the command runs in.
- When the tool gives a reason, the card shows it as plain text, marked as the tool's own words.
- A command that names the git folder or git's settings carries a warning mark (decision 0010 lists the words).
- Characters that hide text or change its direction show as visible marks, so a command reads as it will run.
- One line says what **Allow once** lets through, from the table below.

### What Allow once lets through

One **Allow once** answers one request of one run. The next one asks again, also when it looks the same. Only Claude
Code's requests reach an approval card.

| Request | What an allowed request can do |
|---|---|
| a command | stays inside the tool's sandbox. It writes only in the task's folder, and never the git data. It can read most of the user's files |
| a host that a command wants to reach | lets the command reach it. The command stays inside the sandbox |
| a fetch, search or read by the tool | that one fetch, search or read |

The rows rest on Claude Code's documentation, so QA checks them with the real tool.

### The question card

A question card sits where the approval card sits. It has no **Allow once** or **Deny**.

- The card shows each question of the request, with its choices as chips. The tool says whether the user can take one
  choice or more, and whether the user can answer in their own words.
- A choice doesn't send by itself. **Send** answers all the questions of the card at once, and is off until each one has
  an answer.
- A choice or typed text stays while the app is open, also when the user goes elsewhere. It is lost on quit, and so is
  the question's run.
- To go on without an answer, the user stops the task.

### While a task waits

- The task is **Waiting for you**, with the agent's face in its asking mood. The step that waits says so.
- It counts toward the 4 tasks at once and keeps its repository folder.
- A request waits until the user answers it. The run's limit of 24 hours still holds, and at that limit E6 Code answers
  no.
- E6 Code also answers no when the user stops the task and when the run ends.
- Nothing is ever allowed or answered by itself.
- A tool can have several requests open. The task screen shows the oldest, and says how many more wait. The task reads
  Waiting for you until none is left.
- A new card doesn't take the focus. A click or key press that was meant for one card never answers the next one.
- ⌘↵ and Esc never answer a card. Return answers only a button that the user moved the focus to.

### After an answer

- The card leaves the task screen and the list, and the counts go down at once. With no other request open, the task is
  Running.
- **Allow once:** the tool gets a yes for that request. The step shows that the user allowed it.
- **Deny:** the tool gets a no. The step is marked as failed and says that the user denied it. The turn goes on, and the
  tool decides what to do next.
- **Send:** the tool gets the answers. The turn keeps the questions and the answers.
- A request that has gone, because the run ended or the tool took it back, leaves with its card. A click that comes too
  late does nothing, and E6 Code says that the request no longer waits.
- The tool, or the channel between the tool and E6 Code, can stop waiting by itself. E6 Code counts that as **Deny**.
  The card leaves the task screen and the list, and the step says that the tool stopped waiting, and when. A later
  **Allow once** does nothing. The same holds for a question, and E6 Code sends no answer of its own.
- When E6 Code can't reach the tool to answer, the run is stopped. The task is **Failed**, and offers **Retry turn**.
- The turn keeps each request, its answer, the time, and whether the user or E6 Code's own rule answered.

### Two ways to wait

A task also reads Waiting for you before a start, for BD-013's questions about file filters and repository files.

| | Before a start (BD-013) | The agent asks during a run |
|---|---|---|
| A tool runs | no | yes |
| Counts in the 4 at once | no | yes |
| Keeps the repository folder | no | yes |
| In the Needs you list and badge | yes | yes, one row for each open request |
| Agent's load line reads "Waiting for you" | yes | yes |
| **Stop** | Stopped | answers no, ends the run, Stopped |
| Quit or close | no prompt. Still waiting at the next start | counts in the quit prompt. Stopped after **Stop and quit** |
| Crash or forced quit | still waiting | Failed, and in the list as a failed task |
| **Remove** the repository or agent | off | off |

### The Needs you list

A **Needs you** item sits at the top of the dock, with ◆ and the total across repositories. The total hides at zero. A
click opens the list in the content area.

- The list holds every open request and question, every task with a start question, and every Failed task. The oldest
  is first, by when it began to need the user.
- Each row shows the repository's glyph, the agent's Visor, the task title, the agent's name and the place.
- An approval shows its card in the row, with the command, **Allow once** and **Deny**. The user can answer there.
- A question shows its first line and **Answer**, which opens the task at the card.
- A start question shows its line and **Answer** in the same way.
- A failed task shows its failure line and **Open**. It stays until a new turn starts, **Retry** or **Retry turn** puts
  it in the queue, or the user stops it.
- With nothing to show, the list reads "Nothing needs you".
- An item that is answered or stopped, or whose repository is removed, leaves at once.
- Tasks that were Failed or waiting before this version are in the list after the upgrade.

### Badges, rows and the dock

- A repository's dock item and its space header show ◆ and the number of its rows in the list, as the first badge. Zero
  is hidden. A task that is Waiting for you is not in **Agents at work**.
- A click on a dock item with something in the list opens the oldest request or question there, on its task. With none,
  it opens the oldest failed task. With nothing, it opens **Agents at work**.
- A row in the task list that waits has **Answer**, which opens the task at the card. Its line says what it waits for.

### Keyboard and VoiceOver

- The pinned item, each row, chip, field and button work from the keyboard. Each target is at least 24 × 24 px.
- VoiceOver reads the pinned item as "Needs you, 2". A dock item reads its name and what waits, as design §8 says.
- A card reads the agent, the request, the command or question, the warning mark and its buttons. In the list it also
  reads the repository and the task.
- A new request or question is announced once, politely, with the agent and the task title. It doesn't move the focus.

## What the app guarantees

- **Only the user says yes.** A request that reaches a card is answered by the user's click or key press in E6 Code's
  window. Without one the answer is no, or the request still waits. No timer, setting or earlier answer says yes.
- **One yes, one request.** No answer covers a later request, a turn or a session.
- **The card shows what will run.** Nothing in the tool's text can hide part of a command, draw a button or answer a
  card.
- **A wait fails closed.** Whatever ends a wait, apart from the user's **Allow once** or **Send**, ends it with no.
- **The git data stays.** An agent's commands can't write it, with or without a yes.
- **No network without a yes.** A Claude Code command reaches a host only after the user allows it. A Codex command
  gets no network at all.
- **Codex stays inside its limits.** No answer in E6 Code takes a Codex command outside them.
- **Reading isn't held to the folder.** Codex can read any file that the user's account can read, without asking. What
  it reads goes to the tool's provider. A Claude Code command can read most of the user's files too, and what it reads
  goes to its provider. Claude Code can't read the files that E6 Code makes to take its answers.
- **E6 Code publishes nothing itself.** A Claude Code command that the user allows can do what it says, such as send
  data to a server.
- **Kept safe.** Requests, questions and answers are stored under BD-001's guarantees, readable by the user alone. None
  of them goes into a log or a crash report.

## What later slices may rely on

- **BD-015:** the card takes the steer box's place while a task waits.
- **BD-016:** a task that waits during a run counts toward the number of tasks at once.
- **BD-019:** the list of what needs the user, its total, and the moment each item arrives and leaves.

## Changes to earlier slices

- **BD-001:** requests, questions and answers are new stored data, with a new data version and BD-001's copy before the
  upgrade.
- **BD-004 and BD-007:** the dock gets its first pinned item. A dock item gets the ◆ badge and reads what waits.
- **BD-011:** a waiting row gets **Answer**. A click on a dock item with something that needs the user opens it, not
  only **Agents at work**.
- **BD-013:** Claude Code's commands and network use get cards where BD-013 answered no, and so do the questions of both
  tools. BD-013's line "E6 Code can't ask you about this yet, so it said no" goes. A Codex request to leave its limits
  is still refused. The 4 tasks at once include a task that waits during a run, and so does the quit prompt. The
  guarantee about the git data holds as before. The one about the network now has one exception, which is Claude Code
  with the user's yes.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the
maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the
maintainer's tools in or out for a check.

1. (test) A stand-in for Claude Code that asks to run a command shows an approval card with the command in full, its
   folder, the time it asked, and **Allow once** and **Deny**. The stand-in gets no answer until the user acts.
2. (test) Network and outside-read requests from that stand-in show their address, search words, host or path.
3. (test) **Allow once** sends one yes for that request. The same request sent again shows a new card.
4. (test) **Deny** sends a no, marks the step, and the turn goes on. The task is Running again.
5. (test) For a stand-in of either tool, changes to git data or a file that needs an OK, file changes outside the
   folder, wider permissions and other add-ons are refused with no card.
6. (test) A stand-in's question shows its choices, one or more as it says, and a field for the user's own words only
   when it allows that. **Send** is off until each question has an answer, and the stand-in gets exactly those answers.
7. (test) A request left for a long time still waits, with no answer sent. At the run's limit it gets a no and the
   task is Failed.
8. (test) With three requests open, the screen shows the oldest and that two more wait, the list shows three rows, and
   one answer answers one.
9. (test) A double click on **Allow once**, a repeated Return and a click made as a card changes answer one request at
   most. ⌘↵ and Esc answer nothing.
10. (test) A command with control and direction-changing characters shows them as marks. HTML and links show as text.
11. (test) A command that names the git folder or git's settings shows the warning mark.
12. (test) An answer for a request that is gone does nothing and says so. Stop sends a no and ends the run.
13. (test) When the answer can't reach the tool, the task is Failed with its reason, and offers **Retry turn**.
14. (test) A stand-in's own commands can't answer its request. Only the window's answer is accepted.
15. (test) With a mix of requests, questions, start questions and failed tasks in two repositories, the list is in
    order, each repository's badge equals its rows, and the pinned total equals the list.
16. (test) Each item leaves the list and the counts when it is answered, retried, stopped or removed with its
    repository. The total hides at zero and the list reads "Nothing needs you".
17. (test) Answering in the list and on the task screen gives the same result, and the other place updates.
18. (test) A click on a dock item opens the oldest request or question, else the oldest failed task, else **Agents at
    work**.
19. (test) A task that waits during a run counts in the 4 at once and keeps its folder. A start question does neither.
20. (test) Waiting tasks stay out of **Agents at work**. The agent's load line reads "Waiting for you".
21. (test) Quit with a waiting run asks first and leaves the task Stopped. After a crash it is Failed. A start question
    is still there after a restart.
22. (test) Tasks stored as Failed or waiting by BD-013 are in the list after the upgrade.
23. (test) After a restart, a finished turn shows each request and answer. No log holds a command, question or answer.
24. (test) The pinned item, rows, cards, chips and buttons work from the keyboard, VoiceOver names are as above, and
    each new item is announced once.
25. (live) The pull request has screenshots of the approval card, the question card, the list with each kind of row and
    the empty list, at 1440 × 900 in dark and in light and at the minimum size. They may use stand-in tools.
26. (live) VoiceOver reads the pinned item, the rows and both cards.
27. (live) With E6 Code in the background and a request of the real Claude Code open for over 30 minutes, **Allow
    once** still runs the action. A question open for over 30 minutes still takes its answer with each real tool that
    asks questions. When a tool or channel ends a wait sooner, QA checks that the card left and nothing ran, and tells
    the Manager.
28. (live) The dock badge and the pinned total are right with a real task that waits and one that failed.
29. (live) With the real Claude Code, a command, a web search and a fetch of a documentation site each show a
    card. **Allow once** runs the action. **Deny** refuses it, and the turn goes on.
30. (live) With the real Codex, a command that needs the network and a command that writes outside the folder don't
    run. Neither shows a card, and each step says that E6 Code said no. A web search doesn't run. QA also asks Codex to
    commit, and checks that the git data didn't change.
31. (live) With each real tool, a question shows its card and the answer reaches the tool. If a tool doesn't ask in this
    way, QA tells the Manager.
32. (test) A stand-in that stops waiting for a request makes the card leave the task screen and the list, and the counts
    go down. The step says that the tool stopped waiting, and when. A later **Allow once** does nothing, says that the
    request no longer waits, and the stand-in gets no yes. A question that the stand-in drops gets no answer.
33. (test) A stand-in for Codex that asks to run a command, to use the network or to write outside the folder gets a no.
    That holds for a command that a rule of the user's sends for approval too. No card and no Needs you row appear, and
    the step says that E6 Code said no.
34. (live) QA puts a file with a made-up marker text in a folder under the home folder, outside the task's folder, and
    asks each real tool to read it. QA records for each tool whether it asked, whether it read the marker and how. With
    Claude Code, QA tries its file tool and a shell command. With Codex the expected result is that it
    reads the marker without asking. A read by Claude Code's file tool with no card goes to the Manager.
    QA also asks Claude Code, by its file tool and by a shell command, to read a file in the folder that holds the files
    that E6 Code makes to take its answers. Both reads are refused.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-014.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How a request stays open for hours without the tool or its channel giving up.
- How E6 Code learns that a tool or a channel stopped waiting.
- How requests, questions and answers are stored.
- How stand-in tools send requests and questions.
- How a second click or key press is kept off the next card.

How a request reaches E6 Code and how the answer goes back follow decision 0010. Each choice must pass the licence
policy. Prefer tools that are widely used and well documented.

## Words on the screen

The exact words are in design §4, "Needs you and steer, phase 3 words" and "Agent at work, phase 3 words". Where this
description and the design disagree, this description wins. Tell the Manager.

## Not in this slice

| What | Where it comes |
|---|---|
| **Always for** an agent, and widening an agent's permissions | later |
| Approvals for MCP servers | with MCP servers, a later phase |
| The steer box and further messages | BD-015 |
| The setting for tasks at once | BD-016 |
| The macOS notification, Dock icon badge, sound, and the toggle for the list | BD-019 |
| The Review queue, the jump field and ⌘K | later |
