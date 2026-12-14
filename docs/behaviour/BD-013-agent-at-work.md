# BD-013: agent at work

Version 2.8, final (2026-12-13): the maintainer's pick on the order of waiting tasks, Security's follow-up conditions
and the Designer's words for a wait on the other tool are in. Spec:
[Core flows](../SPEC.md#core-flows-release-1) 2 and 3, feature RUN-1. Design: [direction A](../design/DIRECTION.md) §2
(run states), §4 (screen 2 and "Phase 3 build"), §6 (List row · step, List row · task), the drawings `2-agent-at-work`
and `8-task-list`, §8 (accessibility) and §9 (copy). Decision: 0010, running coding tools. Feature: running a task with
Claude Code or Codex, watching it and stopping it.

## Goal

A task that the user dispatched now runs. The user sees what the agent does as it happens, which files it changed, and
how it ended. The user can stop it at any time. Where this description and the design disagree, this description wins.
Tell the Manager.

The exact words on the screen are in design §4, "Agent at work, phase 3 words". This description names some of them.
The design uses Codex in its examples. A task with Claude Code names Claude Code in the same places.

This slice builds on BD-009, BD-010, BD-011 and BD-012, both of its pull requests. Work on it starts after ENG-444 and
ENG-445 have merged and the maintainer has approved decision 0010.

## What depends on decision 0010

Decision 0010 says how E6 Code starts, reads and stops the two tools. This description follows it with the maintainer's
rulings of 2026-12-13 (round 4). Round 4 is commit 3ebc62b, and nobody has approved or merged it. Its facts about the
tools come from their public documentation. Nobody has run the tools for it.

If the approved decision differs, these parts change:

| Part of this description | What it takes from decision 0010 |
|---|---|
| Finished and Failed | only the tool's own report of success counts as Finished |
| Stop and quit | 5 seconds to end, then the processes are killed. A detached process can outlive Stop |
| What a run can reach | the task's folder, no network for the agent's commands, no write to the git data |
| What a run leaves out | the user's settings, plugins, hooks, MCP servers, skills and memory |
| Repository files | which files need the user's OK, and the limit of 100,000 files |
| Failures | the oldest version accepted, and the limits of 8 MiB a line, 1 GiB of output and 24 hours |
| When the tool asks | which actions a tool asks about. The decision doesn't list the commands that Claude Code runs without asking |
| Keys and sign-in | a run gets no key or token, and the tool uses its own sign-in |
| The tool's text | errors show as plain text, with known kinds of keys and tokens masked |
| Events not understood | they are counted and shown on the turn, never dropped without a word |
| The tool's own record | the tool keeps each session in a folder under the home folder, and E6 Code never copies it |
| The user's skills | if Codex still loads them, E6 Code lists them to the user before a Codex run |

The maintainer ruled two points that round 4 adds:

- An agent changes files in its task's folder without asking, with both tools.
- The agent's role goes with the request when it isn't empty.

The maintainer ruled one more point on 2026-12-13 (card eng436-open-points-r5): in release 1, Claude Code and Codex
never run at the same time. "One coding tool at a time" gives it. The decision takes it in with a later round, which
nobody has approved.

The decision leaves questions that only a run of the real tools can answer. Criterion 37 covers them.

## What the user sees

### When a task starts

- Queued tasks start by themselves, in the order they were dispatched. Tasks that were Queued before this version
  start in the same way, with no new click.
- At most 4 tasks are Setting up or Running at once, across all repositories. A task that reads "Stopping…" still
  counts, until its processes end. BD-016 makes the number a setting.
- At most one task at a time works in a repository folder. A task that waits for its folder stays Queued, and a later
  task that can start doesn't wait behind it.
- Right before the start, E6 Code takes a new look at the task's tool, as BD-009 allows. A tool that reads "Ready" or
  "Found" starts. Any other answer fails the task.
- A task for a new worktree is first **Setting up**, with the steps "Make the worktree" and "Run the setup script" and
  their live output, as BD-012 gives them. A task in the repository folder goes straight to **Running**. It works on
  the branch that the folder is on when it starts.
- The tool gets the request as typed, and the agent's role when it isn't empty.
- The tool uses its default model. The agent uses the coding tool that the task stored.

### One coding tool at a time

A Claude Code run and a Codex run are never up at the same time in release 1. The maintainer decided this on 2026-12-13.
The reason is that a command of one tool could reach what E6 Code uses to answer the other tool's requests, and answer
them in the user's place.

- **Up.** A run is up while any process that it started is alive. That covers the tool, its commands and the setup
  script. It also covers a process that is left over after Stop, after the end of a run, after a quit or after a crash.
  When E6 Code can't tell whether such a process has ended, it counts the run as up.
- **Which processes are the run's.** A process counts when the run, or any of its processes, started it. It stays the
  run's after it detaches: when it starts a process session of its own with `setsid`, leaves the run's process group, or
  loses its parent. So watching the process group alone doesn't meet this.
- **How they are known.** E6 Code knows each process by its process number and its start time together, so a later
  program with the same number isn't taken for it. It writes the run's record before it starts the first process, and
  adds each process as it learns of it. A crash at any moment loses no process.
- **The second waits.** While a run of one tool is up, no task of the other tool starts, in any repository. It stays
  Queued, holds no place, and starts by itself when no run of the other tool is up. No setup step runs before that.
- **Every way to start.** The rule covers a first turn, **Retry turn**, a later turn that continues a session (BD-015),
  and a turn that a tool starts by itself. It also covers a tool that E6 Code starts to take turns out of a conversation
  (BD-017), for as long as that tool or a process that it started is alive.
- **Order.** A later task of the tool that can start goes ahead of a task that waits for the other tool, as with a busy
  folder. So the waiting task can wait long: a Codex task waits for as long as Claude Code tasks keep starting, and the
  other way round. The maintainer picked this on 2026-12-13.
- **The same tool.** Runs of one tool are up together, up to the limit.
- **No way around it.** No setting lifts the rule, and neither does a request from the app's screen or any text from an
  agent.
- **What it costs.** A run that waits for the user's answer is up, for up to the run's limit of 24 hours (BD-014). So a
  Codex run that waits on a card holds every Claude Code run for that long, and a Claude Code run holds every Codex run.

The header of the waiting task says why, in the words of design §4, "Agent at work, phase 3 words". The first case
that holds gives the line. The table shows the lines of a waiting Codex task. For a waiting Claude Code task, "Claude
Code" and "Codex" swap.

| Order | Case | The header |
|---|---|---|
| 1 | a Claude Code task is Setting up, Running or reads "Stopping…" | "Queued · Codex waits while a Claude Code task is running" |
| 2 | a Claude Code task's run waits for your answer | "Queued · Codex waits while a Claude Code task is waiting for you" |
| 3 | a Claude Code task left a program running | "Queued · Codex waits for a program that a Claude Code task left running" |

- A Claude Code task has one more case, after the first one and before the second. While Codex runs to take turns out of
  a Codex task's conversation (BD-017), its header reads "Queued · Claude Code waits while a Codex task is going back"
  (a proposal).
- The third case also holds when E6 Code can't tell whether the program has ended. Its tooltip and VoiceOver description
  read "Codex starts by itself when that program ends, or after you restart your Mac." (a proposal).
- A Queued row says why the task waits in place of the live step, in the header's words after "Queued ·". This holds for
  a wait on the other tool, on the folder and on the limit. A row that is short of room cuts the line with an ellipsis,
  and its tooltip gives it whole. VoiceOver reads it after the state.
- The header's line for the other tool comes before the line for a busy folder and the line for the limit, since neither
  a free folder nor a higher limit starts the task.
- A program that a task left running ends the wait when it ends. You can quit the program, or restart the Mac.
- A run from before the Mac's last start counts as ended. E6 Code tells this by the identity of the Mac's current start,
  which it stores with the run's record, never by clock times. So a clock that is set forward releases nothing.
- A tool that the user runs in a shell or in Terminal is not a run of E6 Code, and neither is BD-009's look for a tool.

### Questions before a start

Two things need the user's answer before the tool may start. The task is then **Waiting for you**, and its screen shows
a card with the question. The card sits in the turn, below the request and any setup steps. E6 Code asks, not the agent,
so the card shows the repository's glyph. This holds also for a task that started by itself. While it waits, nothing of
the task runs, and it holds no place and no repository folder. A worktree that was made stays.

For a new worktree, the filter question comes before the worktree is made. The question about repository files comes
after the worktree is made and the setup script has run, because it looks at the worktree's files.

- **File filters.** The repository's own git settings define a filter that has no yes. The card shows each command in
  full, with the words of the dispatch form's question (design §4). E6 Code checks this before it makes a worktree and
  before each git command that it runs for the task (BD-012).
- **Repository files.** The repository holds files that change how the tool behaves, such as instruction files or the
  tool's settings. Decision 0010 has the full list. The card lists each file with its path and **Show in Finder**.
  It says which files the tool reads: Codex reads the repository's instruction files and skills, and Claude Code, in
  this version, reads none of them.

**Allow** records the answer, and the card gives way to one line that says what was allowed. The task goes on from
where it waited. A worktree isn't made again. If no place is
free, its folder is busy or a run of the other tool is up, it is Queued again, ahead of tasks that were dispatched
later. **Deny** leaves the task
**Failed** with the reason. **Retry** asks again. **Stop** also works. When the answer can't be saved, an alert says so,
the card stays, and no tool starts.

- An OK for repository files is kept for the repository and for the files as they are. A new, changed or deleted file
  asks again, and the card marks which one. A worktree from another base can hold other versions, so it can ask again.
- E6 Code checks the files before every turn. During a run, the agent can't change them.

### The task screen

A click or Return on a task's row opens the task, as screen 2 draws it. **Agents at work** at the top goes back.

- **Header:** the agent's face at 96 px with its glow, the title, the agent's name and coding tool, the branch, "Own
  worktree" with its path or "Repository folder", the state, and **Stop**.
- While the task runs, the state also shows the live step and its time, for example "Running bun test · 18 s".
- A Queued task says why it waits: a run of the other tool is up, a task holds the repository folder, or 4 tasks are
  running. The folder reason names that task's agent.
  In the count of 4, a task that is Setting up or reads "Stopping…" counts as running.
- A task that waits before a start says whether it waits for file filters or for repository files.
- Below the header are the turns, then **Changed files**. There is no checkpoint track, shell or steer box yet.

### Steps and messages

- A turn starts with the request. Its steps follow, one line each, with a result mark and the time taken. The step
  that runs now is last. Every command that the agent runs is a step, and so are the two setup steps.
- A step opens to its full command and its output. A failed step is open.
- The agent's messages show in the turn, and appear as they arrive. The latest message stands below the steps.
- Earlier turns are collapsed to their name and number of steps, and open on a click. A task has more than one turn
  only after **Retry turn**.
- A tool that reports no steps shows its messages with "Working" and the elapsed time.
- When the tool sends something that E6 Code doesn't understand, the turn says how many updates E6 Code couldn't read.
- Each turn ends with a line that says where the tool keeps its own record of the session, with **Show in Finder**. For
  Claude Code it is the folder for the task's folder under `~/.claude/projects/`, as its public documentation says. For
  Codex it is `~/.codex/sessions/`. That one isn't from Codex's own documentation, so criterion 37 confirms it. When
  E6 Code doesn't find that folder, the line says "in your home folder" and has no **Show in Finder**.
- The screen follows the newest line while the user is at the bottom. Scrolling up stops that.

### Changed files

- The list shows the files in the task's folder that differ from how the folder was when the first turn started, after
  any setup script. Each has its path, the lines added and removed, and "new" or "deleted" where that applies.
- It counts changes that commands made, not only the ones that the tool reports. Files that git ignores are left out.
- It updates while a turn runs. When the turn ends, it stays as it was at that moment.
- For a repository folder task, changes that the user makes there during the run show too, and the screen says so.
- With no change, it reads "No files changed yet" while a turn runs, and "No files changed" after it. With no folder,
  it reads "Folder not found".
- If reading the list would run a filter that has no yes, the filter card shows in place of the list. **Allow** reads
  the list. **Deny** leaves a line that says that the list needs the user's yes, with **Ask again**. The task's state
  doesn't change, and a run goes on.
- A file can't be opened from the list yet.

### When the tool asks for something

A tool can ask before it goes further: to run a command, use the network, change a file, or to get an answer from the
user. E6 Code answers the tool at once, without asking the user.

| The tool asks to | This slice |
|---|---|
| change a file inside the task's folder, apart from the two kinds below | yes |
| change git data, or a repository file that needs an OK | no |
| run a command, use the network, or write outside the folder | no |
| use any other tool or add-on that needs approval | no |
| get an answer to a question | no answer |

- A step that E6 Code refused is marked as failed and reads "E6 Code said no" in place of its time. Opened, it shows
  what the tool asked for and one line on why. The turn goes on.
- Design §4 gives the lines on why. One is for what E6 Code refuses only because it can't ask the user yet, which is a
  command or a use of the network by Claude Code, and a question. That line reads "E6 Code can't ask you about this
  yet, so it said no". BD-014 removes it.
- Git data is the repository's git folder, and in a worktree also the file that points to it. Both can be inside the
  task's folder, and neither is ever changed.
- A file counts as inside the folder only by where it really is. A link that points outside is outside.
- Claude Code's documentation, as read on 2026-12-13 and not verified, says that it runs some commands that only read,
  such as `ls` and `cat`, without asking. It asks before most other commands, so until BD-014 those don't run.
- Codex runs commands without asking while they stay inside its limits, which are the task's folder and no network.

### How a task ends

| State | When | What the user can do |
|---|---|---|
| Finished | the tool reports that the turn succeeded | nothing more in this slice |
| Failed | the run can't start, or ends in any other way without the user's Stop | Retry turn, Stop |
| Stopped | the user stopped it | nothing more in this slice |

A tool that ends without a report of success is Failed, also when it ends without an error.

### When a task fails

The task screen says what happened and what to do, in plain words. A tool's own error text shows below it as plain
text. Known kinds of keys and tokens read "[key hidden]". **Retry** or **Retry turn** is the main button.

| What happened | What the screen offers |
|---|---|
| The tool is signed out, not found or can't run, or another account can change it | **Set up Codex**, **Retry** |
| The tool is older than the oldest version that E6 Code accepts | **Retry**. The text says to update it |
| The worktree can't be made, or the branch name is taken | **Retry** |
| The setup script failed | its output, **Retry**, **Start without it** |
| The user chose **Deny** on a question before the start | **Retry**, which asks again |
| The repository folder is missing or can't be read | **Retry** |
| The repository has too many files to check, or Codex can't take the folder's path | **Retry** |
| The tool's own protection for commands can't start | **Retry** |
| The turn failed: an error, a failed sign-in, or a run past a limit | the failed step open, **Retry turn** |
| E6 Code closed while the task ran | **Retry turn**, or **Retry** when the task was Setting up |

- **Set up Codex** opens Settings › Coding tools at Codex. In a Claude Code task, "Claude Code" stands where
  these read "Codex": the table's lines and buttons, the line of a later turn that can't start, and the step lines on
  updates it couldn't read, on a newer version and on the tool's own record. **Set up Claude Code** opens the same
  page at Claude Code. Only the case of the folder's path is Codex's alone.
- A tool newer than the newest version that E6 Code was checked with runs, and the turn says so at its top.
- **Retry turn** starts a new turn with the same request in the same folder, with a fresh session of the tool. Changes
  from the earlier turn stay. With no free place, with its folder busy or with a run of the other tool up, the task is
  Queued.
- **Retry** and **Start without it** for a worktree work as BD-012 says. After a failed setup they read "Retry the setup
  script" and "Start without the setup script".
- A task whose agent was removed offers none of them (BD-010). It says that the agent was removed, so the task can't run
  again.

### Stop

- **Stop** (⌘.) is in the header of a task that is Queued, Setting up, Running, Waiting for you or Failed. It asks for
  no confirmation.
- E6 Code tells the tool and everything it started to end. After 5 seconds it kills what is left. The task then reads
  **Stopped**, and VoiceOver announces "Stopped: " and the title.
- While the processes end, **Stop** is off and the state reads "Stopping…".
- Files that were written stay, and so do the worktree and its branch. A Stop while the worktree is made leaves no
  folder and no branch (BD-012).
- A process that detaches itself, or a job on a remote server, can go on after Stop. A detached process on this Mac
  keeps the run up, so the other tool waits.
- A task stopped before its first turn reads "This task stopped before Builder started." where the turn would be, and
  can't start again.

### Quit, restart and crash

- Quitting, or closing the window, while a task is Setting up or Running asks first: "1 task is running. Quit and stop
  it?" or "2 tasks are running. Quit and stop them?"
- The prompt says that the changes so far stay. With tasks Queued, it adds that they start the next time E6 Code opens.
- Its buttons are **Stop and quit** and **Cancel**. **Cancel** is the default, so Return and Esc choose it.
- **Stop and quit** stops those tasks as **Stop** does, waits for them to end, and then quits. After the next start they
  are Stopped.
- Queued tasks and tasks that wait for a yes before their start don't ask on quit. They are still there at the next
  start, and Queued tasks start as places are free.
- After a crash or a forced quit, a task that was Setting up or Running is Failed, and says that E6 Code closed while
  it ran. Before any task starts, E6 Code ends what is left of the earlier runs. It ends a process only when it can tell
  for sure that one of its runs started it. A process that it doesn't end, and can't tell to be gone, keeps that run
  up.
- A task keeps its agent, state, turns, steps, messages and changed files after a restart. Step output and setup
  output are not kept, and an opened step reads "The output isn't kept once E6 Code closes."

### The task list and badges

- A row shows the live step, or the agent's last message line once the turn has ended. A row opens the task. It has no
  **Stop** now.
- The **Agents at work** badge in the dock and header, and the count on the place, show the repository's tasks that are
  Setting up or Running. Zero is hidden.

### Keyboard and VoiceOver

- **Stop** (⌘.) is a menu item. It is on only while an open task can be stopped.
- Every button on the screen and on the cards works from the keyboard, and each target is at least 24 × 24 px.
- A step reads its text, result and time. A changed file reads its path, the lines added and removed, and its mark.
- Running steps don't announce. Waiting for you, Failed and Finished announce politely, once.

## What the app guarantees

- **One tool at a time.** A Claude Code run and a Codex run are never up at the same time. One part of E6 Code makes
  that check for every start, across all tasks and repositories. Two starts at the same moment can't both pass it.
- **Only two tools.** E6 Code starts Claude Code and Codex, only for a task that the user dispatched, apart from
  BD-009's looks. It never starts Gemini, Grok or OpenCode.
- **Nothing is approved for the user,** apart from file changes inside the task's folder. No answer covers a whole
  session, and no tool runs in a mode that skips its questions. A tool does some things without asking. It reads files,
  and it runs some commands. A web fetch or search by Claude Code asks first,
  and this slice answers no. Codex's web search is off.
- **The task's folder.** A run starts in the task's folder. The agent's commands get no network and can't write the
  repository's git data. So a commit made by the agent fails. A command that the tool runs without asking has no yes
  from anyone, and it can read most of the user's files. These limits are the tools' own and have gaps that decision
  0010 states.
- **Nothing is published.** E6 Code commits nothing, pushes nothing and opens no pull request. A task's changes stay
  as uncommitted files in its folder.
- **No keys handed over.** A run gets basic variables and the cleaned folder list, and no key or token from the user's
  shell. The tool uses its own sign-in. A tool that is signed in only through a variable fails to sign in.
- **The user's add-ons stay out,** as decision 0010 lists them. Rules that an organisation sets on the Mac still apply.
- **The tool's text is only text.** Messages, commands, output and errors show as plain text. Nothing in them is read
  as a web page, loads an image, opens a link or writes to the clipboard by itself.
- **Nothing left running.** After Stop, quit or the end of a run, every process in the run's process group has ended.
  A program that left the group is handled as in "One coding tool at a time".
- **Kept safe.** Tasks and their turns are stored under BD-001's guarantees, readable by the user alone. No sign-in
  state, key or token is stored by E6 Code. No request, message, command or output goes into a log or a crash report.
- **The tools keep their own record** of each session in the user's home folder. E6 Code never copies it into a
  repository, and the task screen says where it is.
- **Local only for E6 Code.** It makes no network request of its own. The tool talks to its provider as it does in
  Terminal.
- **The window stays usable** with several runs and with very large output.

## What later slices may rely on

- **BD-014:** every approval and question from a run reaches one place, where this slice answers no. The state Waiting
  for you and a card on the task screen. A task that waits before a start, and a task that **Deny** failed, both need
  the user, and BD-014 counts them.
- **BD-015:** turns, and a run that can take more messages. Finished and Stopped tasks with their folder.
- **BD-016:** the queue in dispatch order, and one number for the tasks that run at once.
- **BD-017:** turns with a start and an end.
- **BD-018:** the task's folder.
- **BD-019:** the moments when a task changes state.
- **Every later way to start a run** passes the check for one tool at a time.

## Changes to earlier slices

- **BD-002:** quitting and closing the window now ask first while a task runs.
- **BD-006:** removing a repository also forgets its OK for repository files.
- **BD-011:** tasks now run. A row opens the task, shows the live step and loses its **Stop**. A task that has no
  branch yet keeps its branch name until it starts or stops, also while it is Waiting for you or Failed.
- **BD-012:** this slice starts worktrees and setup scripts, and asks the filter question on the task.
- **BD-001:** turns, steps, messages, changed files and repository OKs are new stored data, with a new data version
  and BD-001's copy before the upgrade.
- **Design §2 and §4:** a task can wait for the user before the agent has asked anything, and it holds no place while it
  waits. It counts in Needs you from BD-014.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the
maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the
maintainer's tools in or out for a check.

The stand-in tools replay event streams as the tools' public documentation describes them. Unless a criterion says
otherwise, its tasks all use one tool.

1. (test) Six Queued worktree tasks give four that run and two that are Queued. Each end of a run starts the next one in
   dispatch order.
2. (test) Two repository folder tasks in one repository never work at the same time. A worktree task dispatched after
   them starts while the second one waits.
3. (test) Tasks stored as Queued by BD-011 start by themselves after the upgrade.
4. (test) A tool that is signed out, not found, unable to run or older than the oldest version accepted fails the task
   with its reason, and gets no request.
5. (test) A worktree task shows Setting up with both steps and then runs in the worktree. A folder task runs in the
   repository folder.
6. (test) A filter with no yes leaves the task Waiting for you with the commands in full, and runs no git command that
   would run it. Allow records the yes and the task starts. Deny fails it, and Retry asks again. A task that waits this
   way holds no place and no folder, so a Queued task starts.
7. (test) A repository with an instruction or settings file leaves the task Waiting for you, and no tool starts. After
   Allow, the next task in that repository asks nothing. A new, changed or deleted file asks again. A worktree task
   asks after its setup, and after Allow it starts without making the worktree again.
8. (test) With stand-in streams for both tools, the screen shows the request, each step with its result and time, the
   messages and the end state. A line or a character that arrives in two parts shows whole.
9. (test) A stream that ends without a report of success gives Failed, also with a successful exit. An unknown event
   is counted and shown. A line over 8 MiB fails the task.
10. (test) A tool that reports no steps shows its messages with "Working" and the elapsed time.
11. (test) Changed files lists a file that a command changed, a new file and a deleted file with their line counts,
    and no ignored file. Changes that a setup script made before the turn are not listed.
12. (test) Reading the changed files leaves the folder and its git data unchanged, and runs no hook, file watcher or
    unapproved filter of the repository. A filter that loses its yes during a run shows its card in place of the list,
    and the run goes on. **Deny** on that card leaves the line and **Ask again**.
13. (test) A stand-in that asks to change a file inside the folder gets a yes. One that asks to change git data, in a
    folder and in a worktree, or a file that needs an OK, gets a no. So does one that asks to run a command, use the
    network, write outside the folder or through a link that leads outside, or get an answer. Each no shows on its
    step.
14. (test) Stop ends a stand-in and the processes it started, also one that ignores the request to end, and the task is
    Stopped. Written files stay.
15. (test) Stop while Setting up and Stop on a Queued, a Waiting for you and a Failed task give Stopped. Such a task
    never starts.
16. (test) Retry turn starts a new turn in the same folder, and the earlier turn is still there, collapsed. A task of a
    removed agent offers no Retry.
17. (test) After a failed setup, Retry runs the script again and Start without it starts the turn.
18. (test) With a task running, quit and close ask with the words above, **Stop and quit** and **Cancel**. **Cancel**,
    Return and Esc keep the task running. **Stop and quit** ends it, and after the next start it is Stopped and Queued
    tasks start.
19. (test) After the app is ended without a quit, the task is Failed with its reason, and a stand-in that was left
    running is ended before any task starts. A process that no run started is left alone.
20. (test) After a restart, a finished task shows the same turns, steps, messages and changed files, and the stored
    data holds no step output.
21. (test) A stand-in that records its start sees the task's folder, the cleaned folder list and no key, token or
    other variable that was set for E6 Code.
22. (test) Text from the tool that holds HTML, a link, an image reference and terminal control codes shows as plain
    text, and nothing loads or opens. Known kinds of keys in a tool's error text are masked.
23. (test) After a full run, no log holds the request, a message, a command or output.
24. (test) The badge and count follow the tasks that are Setting up or Running, and hide at zero.
25. (test) The screen, the cards, Stop and ⌘. work from the keyboard, rows and steps have the spoken text above, and
    the announcements come once.
26. (live) With the real Claude Code, a task that changes a file in a scratch repository runs to Finished. The screen
    shows its steps, messages and the changed file, and a new terminal shows no commit.
27. (live) With the real Codex, a task that changes a file and runs a command in a scratch repository runs to
    Finished, with the same parts.
28. (live) With each real tool, Stop during a running turn leaves no process of the run behind.
29. (live) With each real tool, no macOS prompt appears that E6 Code caused, and the tool's sign-in still works.
30. (live) With E6 Code opened from Finder, a setup script that uses a tool of the user's Terminal, such as a package
    manager, finds it.
31. (live) The pull request has screenshots of the task screen at 1440 × 900 in dark and in light, below 1120 px and at
    the minimum size: Setting up, Running, Waiting for you, Failed and Finished. They may use stand-in tools.
32. (live) VoiceOver reads the header, steps, cards and changed files.
33. (test) A run past 1 GiB of output or 24 hours is stopped and Failed with its reason. A test can set lower limits.
34. (test) The window stays usable while four stand-ins send output without pause.
35. (test) A file that needs an OK is checked again before Retry turn, and a change asks again.
36. (test) Removing a repository forgets its OK for repository files, so adding it again asks again.
37. (live) Before this slice is released, QA runs the checks of decision 0010 that need the real tools: the planted
    files and settings in a scratch repository, the user's own add-ons staying out, and each open question of the
    decision. QA also records which commands the real Claude Code runs without asking, and what they can read. A failed
    check goes to the Manager. QA also checks that each tool keeps its record in the folder that this description names.
38. (test) A stand-in gets the request as typed, with the agent's role when it isn't empty and no role text when it is.
39. (test) Each header state, question card, refused step, failure, changed files state and the quit prompt reads as
    design §4, "Agent at work, phase 3 words", gives it, with the name of the task's tool. That includes the lines
    for a wait on the other tool. The lines that only BD-014 and BD-015 bring aren't part of this
    slice.
40. (test) Each turn ends with the line on the tool's record. A test uses a stand-in home folder. With the folder
    there, the line names it and **Show in
    Finder** opens it. Without it, the line says "in your home folder" and has no **Show in Finder**.
41. (test) When a yes can't be saved, an alert says so, the card stays and no tool starts.
42. (test) While a stand-in Claude Code run is up, a Codex task in the same repository and one in another repository
    stay Queued with a free place, and neither a setup script nor a stand-in of theirs starts. A Claude Code task
    starts. When the last Claude Code run ends, the Codex tasks start with no click. The same holds with the tools
    swapped.
43. (test) With Codex tasks waiting, a change to the limit starts none of them. Neither does a start asked for through
    the app's own screen.
44. (test) A stand-in forks twice, its middle process calls `setsid` and ends at once, and the last process goes on. It
    keeps the other tool waiting after Stop, and after a run that finishes. A setup script that starts a program with
    `nohup` and `&` and then returns does the same. Each waiting task starts when that program ends.
45. (test) After the app is ended without a quit, a task of the other tool waits while a process of the earlier run is
    alive, or while E6 Code can't tell. A record of a run from before the Mac's last start holds
    nothing back. A clock that is set forward releases no run that is up. A process that has an earlier process's number
    and another start time holds nothing back.
    Criterion 44's stand-in and its setup script are tested here too. The program that each one starts is left
    alive when the app ends without a quit. After the next start, that program keeps a task of the other tool waiting.
    The task starts when the program ends.
46. (test) **Retry turn** waits in the same way while the other tool is up. So does each later way to start a run, and
    the slice that adds the way adds that test.
47. (test) Two tasks of different tools, dispatched at the same moment with free places, give one run. The other task
    waits.
48. (test) Each header line in "One coding tool at a time" shows in its case, before the folder line and the limit line.
    When several cases hold, such as a task that waits for you and a program that another task left, the first in the
    order shows. A Queued row reads the header's words after "Queued ·", also for a wait on the folder or the limit, and
    its tooltip gives a cut line whole. The slice that merges later, of this one and BD-017, adds the going-back case.
49. (test) With E6 Code ended just after the first process of a stand-in run starts, the next start knows that process,
    and a task of the other tool waits while it is alive.
50. (live) A command can ask launchd, the macOS service starter, or another app to start a process. Such a process isn't
    a child of the run, so E6 Code may not see it. QA checks in a real run whether a command inside each tool's limits
    can do that. The decision record names this limit and what QA found.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-013.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How the changed files are found without a write to the repository and without running its programs.
- How turns, steps and messages are stored, and how much of each.
- How the app knows which processes each run started, also after they detach and after a crash. It passes criteria 44,
  45 and 49. If no way does, the implementer reports needs-decision to the Manager. The record says which way was chosen
  and that it passed.
- How the stand-in tools replay event streams.

How a tool is started, read, answered and stopped follows decision 0010. Each choice must pass the licence policy.
Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| Allow once and Deny, answering a question, the Needs you badge and list, **Answer** on a row | BD-014 |
| The steer box, further messages, Stop and send | BD-015 |
| The setting for tasks at once, and the dispatch footer's line | BD-016 |
| Checkpoints, Go back and the size of each turn | BD-017 |
| Your shell and Open in Terminal | BD-018 |
| Alerts and the macOS notification | BD-019 |
| Review changes, opening a changed file, commit, Open PR | a later phase |
| Choosing a model, and running Gemini, Grok or OpenCode | later |
| A Claude Code run and a Codex run at the same time | after release 1, with proof that decision 0010 records |
