# BD-016: parallel limit and queue

Version 2.3, final (2026-12-13): the maintainer's pick on the order of waiting tasks and the Designer's words for a
wait on the other tool are in. Spec: [Core
flows](../SPEC.md#core-flows-release-1) 2, feature TASK-2. Design: [direction A](../design/DIRECTION.md) §2 (run
states), §4 ("Phase 3 build": "Dispatch, phase 3 words", "Settings › General", "Settings sections", "Parallel limit" and
"Agent at work, phase 3 words"), §6, §8 (accessibility) and §9 (copy). Feature: choosing how many tasks run at once.

## Goal

The user says how many tasks run at once. Further tasks wait in a queue and start by themselves. The dispatch form says
whether a new task starts now. Where this description and the design disagree, this description wins. Tell the Manager.

This slice builds on BD-013. BD-014 and BD-015 can merge before or after it.

## Words used here

- **Limit.** How many tasks may run at once. It counts across all repositories.
- **Place.** A task needs a place to run. There are as many places as the limit says.
- **Queue.** The Queued tasks, in the order they were dispatched.
- **Up.** BD-013 says when a run is up, under "One coding tool at a time".

## What the user sees

### The setting

- Settings gains a section, **General**, right after **Appearance**. The other sections keep their order, and
  **Keyboard shortcuts** stays last.
- The section has one control, "Tasks that run at once". It is a stepper from 1 to 10, with the line "More tasks wait
  in the queue." Its buttons read "Fewer tasks at once" and "More tasks at once".
- It reads 4 until the user changes it.
- A change applies at once. At 1 the button that lowers it is off, and at 10 the button that raises it.
- The value is kept between runs. A saved value that can't be read, or that isn't a whole number from 1 to 10, counts
  as 4, and BD-001 keeps the data.
- If a change can't be saved, it applies for this run and no message shows, as BD-005 does for the theme.

### Which tasks hold a place

| Task | Holds a place |
|---|---|
| Setting up or Running, also a next turn in the same run | yes |
| Waiting for you on the agent's request or question (BD-014) | yes |
| "Stopping…", until its processes have ended | yes |
| Waiting for you before a start, for file filters or repository files | no |
| Queued, Failed, Stopped or Finished | no |

A task keeps its place until its run ends.

### The queue

- When a place is free, the first task in the queue that can start takes it. No click is needed.
- A task that waits for its repository folder stays in the queue. A later task that can start doesn't wait behind it.
- A Claude Code run and a Codex run are never up at the same time (BD-013, "One coding tool at a time"). A task that
  waits for the other tool stays in the queue in the same way, and no limit starts it. A later task of the tool that can
  start goes ahead of it, so the waiting task can wait long (the maintainer's pick, 2026-12-13).
- A task that comes back to the queue keeps the position that the time of its dispatch gives it. It goes ahead of tasks
  that were dispatched later. This holds after **Allow** on a question before a start, after **Retry turn**, and after a
  message (BD-015).
- **Stop** takes a task out of the queue.
- After a restart, the queued tasks start in the same order, up to the limit.

### When the user changes the limit

- **Higher.** Queued tasks start at once, in the order of the queue, until no place is free or no task can start.
- **Lower than the number of places in use.** No task is stopped or paused. No queued task starts until the number of
  places in use is below the limit.

### Why a task waits

The header of a Queued task says why it waits, in the words of design §4, "Agent at work, phase 3 words". The numbers
follow while the screen is open.

| Why it waits | The header |
|---|---|
| the other coding tool is up | the line that BD-013 gives, under "One coding tool at a time" |
| no place is free | "Queued · 4 tasks are running, the most at once" |
| the same, with a limit of 1 | "Queued · 1 task is running, the most at once" |
| no place is free, and some of the tasks wait for the agent's answer | the design's lines for waiting tasks |
| its repository folder is busy | "Queued · Fixer's task is using the repository folder" |
| more places are in use than the limit allows | "Queued · 6 tasks are running, more than your limit of 2" |

- A task that is setting up counts as running in these lines, and so does a task that reads "Stopping…".
- A program that a task left running holds no place.
- When the task waits for the other tool, the header says so, also with a busy folder or with no free place.
- A Queued row says why the task waits in the header's words after "Queued ·", as BD-013 says.
- When no place is free and the folder is also busy, the header names the folder. A higher limit wouldn't start the
  task.
- When more places are in use than the limit allows and some of those tasks wait for the agent's answer, the header
  reads "Queued · 5 tasks are running and 1 is waiting for you, more than your limit of 2". With only waiting tasks
  it reads "Queued · 3 tasks are waiting for you, more than your limit of 2".
- Each number takes "task is" or "tasks are", and "is" or "are", by its count.

### The dispatch form's footer

BD-011 left out the line that says when the task starts. This slice adds it to the footer of the form, as design §4
gives it under "Dispatch, phase 3 words". The line says what happens if the task is dispatched now. The first case
that holds gives the line.

| Order | Case | The line |
|---|---|---|
| 1 | the other coding tool is up | the line for the cause, in the table below |
| 2 | the chosen folder is busy, also with a free place | "Waits in the queue for the repository folder" |
| 3 | a place is free | "Starts at once. Then 2 of your 4 parallel tasks run." |
| 4 | more places are in use than the limit | "Waits in the queue. Your limit is 2 tasks." ("1 task" for a limit of 1) |
| 5 | Queued tasks wait for a place | "Waits in the queue behind 2 tasks" ("behind 1 task") |
| 6 | none of the above | "Starts when one finishes" |

The first case has the header's causes, with "Waits in the queue" in place of "Codex waits". The first cause that
holds gives the line, in the order of the table. The table shows the lines for a Codex agent. For a Claude Code agent,
"Claude Code" and "Codex" swap, and it has the going-back line. The line follows the tool of the chosen agent.

| Cause | The line for the first case |
|---|---|
| a Claude Code task is Setting up, Running or reads "Stopping…" | "Waits in the queue while a Claude Code task is running" |
| a Codex task is going back, for a Claude Code agent | "Waits in the queue while a Codex task is going back" |
| a Claude Code task's run waits for your answer | "Waits in the queue while a Claude Code task is waiting for you" |
| a Claude Code task left a program running | "Waits in the queue for a program that a Claude Code task left running" |



- In the line for a free place, the second number is the limit. The first number is the places in use, plus one for
  this task. For the only one it reads "Then 1 of your 4 parallel tasks runs."
- When some of the counted tasks wait for the agent's answer, it reads "Then 3 of your 4 parallel tasks run or wait
  for you."
- With a limit of 1, the line for a free place reads "Starts at once. Your limit is 1 task."
- "Behind 2 tasks" counts only the Queued tasks whose header gives the limit. A task that waits for its repository
  folder or for the other tool doesn't count.
- Tasks that are Setting up or read "Stopping…" count as running.
- Before the user chooses where the task runs, the case of the busy folder doesn't apply.
- The line follows while the form is open: when a task ends or starts, when a program that a task left running ends, and
  when the user chooses the agent or where the task runs.
- A long line wraps and is never cut, and the buttons keep their size (a proposal).
- The line says whether the task gets a place. A question before the start, or a check that fails, can still hold it up.
- After **Dispatch and write another**, the line is right for the next task.

## What the app guarantees

- **The limit holds.** E6 Code gives no task a place while the places in use are at the limit or above it.
- **One tool at a time.** No change to the limit starts a task while the other coding tool is up (BD-013).
- **The setting stops nothing.** A change to the limit ends no run and pauses none.
- **First come, first served.** Of the tasks that can start, the one dispatched first starts first.
- **One setting.** Only the control in Settings changes the limit.
- **Keyboard and VoiceOver.** The stepper works from the keyboard, and each of its buttons is at least 24 × 24 px.
  VoiceOver reads "Tasks that run at once, 4", and the new number after a change. It reads each button by its name. The
  footer's line is read as part of the form. It isn't announced each time it changes.
- **Small windows.** **General** holds down to the minimum window size. At 600 by 400, the form's footer line and main
  button are in view without scrolling.

## What later slices may rely on

- One limit and one queue. A later way to start a run uses both.

## Changes to earlier slices

- **BD-001:** the limit is new stored data. It needs the next data version, with the upgrade and the copy that BD-001
  requires.
- **BD-005, BD-009, and BD-010:** Settings gains **General**. After BD-010 it holds **Appearance**, **General**,
  **Agents**, **Coding tools**, and **Keyboard shortcuts**, in this order. Their tests of the sections change.
- **BD-011:** the form's footer gains its line about when the task starts.
- **BD-013:** the number 4 becomes the limit. Its test of the header states (criterion 39) also allows the line for
  more places in use than the limit allows.
- **BD-014 and BD-015:** where they say 4 tasks, they mean the limit. The slice that merges later reads it from the
  setting.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Unless a criterion says otherwise, its tasks all use one tool.

1. (test) With no saved value the stepper reads 4. Six queued worktree tasks give four that run and two that are
   Queued.
2. (test) The stepper goes from 1 to 10. At each end, the button that would leave that range is off.
3. (test) With 2 as the limit and three tasks Queued behind two that run, a change to 4 starts two of them at once, in
   the order they were dispatched.
4. (test) With three tasks running and a change to 1, no run ends and no queued task starts. The first queued task
   starts only when all three have ended.
5. (test) Setting up, Running and "Stopping…" hold a place. A task that waits for a yes before its start holds none,
   and neither do Failed, Stopped and Finished tasks.
6. (test) With BD-014 in the app, a task that waits for the agent's answer holds a place. The footer then reads "run or
    wait for you", and the header reads as given for waiting tasks, also with more places in use than the limit
    allows. The slice that merges later adds these tests.
7. (test) After **Retry turn** with no free place, the task is Queued and starts before a task that was dispatched after
   it.
8. (test) A queued task whose folder is busy doesn't hold back a later worktree task.
9. (test) **Stop** on a queued task takes it out of the queue, and the next one starts in its turn.
10. (test) A Queued task's header reads as the table says for a limit of 1, for a limit of 4, for a busy folder with
    and without a free place, and with more places in use than the limit allows. With the other tool up, it reads as
    BD-013 gives it, also with a busy folder or with no free place.
11. (test) The footer reads as the table says for each of its six cases, in that order, with each tool's name. The first
    case reads each of its lines, and the first cause that holds wins. The slice that merges later, of this one and
    BD-017, adds the going-back line. The footer also reads as given for the only task, and for a limit of 1 with a free
    place and with more places in use than the limit. A Queued task that waits for its folder or for the other tool
    doesn't count in the line of the fifth case.
12. (test) With the form open, the footer's line changes when a task ends, when a task starts, when a program that a
    task left running ends, and when the user chooses another agent or another place to run.
13. (test) The limit survives a quit and a new start. After the start, queued tasks start in order, up to the limit.
14. (test) A saved value that can't be read, or is 0, 11 or not a number, gives 4, and the data is kept.
15. (test) When a change can't be saved, it applies for this run and no message shows.
16. (test) Data from before this slice is upgraded and a copy of it is kept. Tasks and their order are as before.
17. (test) Settings has **General** right after **Appearance**, **Keyboard shortcuts** last, and the other sections
    in their earlier order.
18. (test) The stepper changes from the keyboard, with the spoken name and value given above.
19. (live) The pull request has screenshots of **General** and of the footer with each of its lines at 1440 × 900 in
    dark and in light, and at the minimum size. They may use stand-in tools.
20. (live) At 600 × 400 the footer's line and the main button are in view without scrolling. A long line wraps and is
    never cut, and the buttons keep their size (a proposal).
21. (live) VoiceOver reads the stepper, its two buttons and the footer's line as above.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-016.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How the limit is stored.
- How E6 Code notices a free place and picks the next task, so that two tasks never take the same place.
- The control used for the stepper.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| A limit per repository or per agent | later |
| Changing the order of the queue, or a priority | later |
| Pausing a task or the queue | later |
| Alerts and **Settings › Alerts** | BD-019 |
