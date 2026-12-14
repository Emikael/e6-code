# BD-017: checkpoints

Version 1.4, final (2026-12-13): Security's conditions for **Go back** while the other coding tool is up, the Manager's
decision to turn it off in the popover and the Designer's words for both are in. Spec: [Core
flows](../SPEC.md#core-flows-release-1) 3, feature RUN-3. Design: [direction A](../design/DIRECTION.md) §2 (screen 2),
§4 ("Phase 3 build" and its Checkpoints states), §6 (Checkpoint track, Popover), the drawing `2-agent-at-work` and §8
(accessibility). Decision: 0010, running coding tools. Feature: taking a task back to how it was after an earlier turn.

## Goal

The user can take a task back to an earlier turn. The files in the task's folder and the agent's conversation both
return to that point, and the later turns leave the task. Where this description and the design disagree, this
description wins. Tell the Manager.

The exact words on the screen are in design §4, "Checkpoints, phase 3 words".

This slice builds on BD-012 and BD-013. Turns that a message started come with BD-015. Of BD-015 and this slice, the one
that merges second covers them.

## Words used here

- **Checkpoint.** The saved contents of the task's folder at one moment. There is one at **Start**, when the first turn
  starts and after any setup script, and one at the end of each turn.
- **Go back.** Returning the task to a checkpoint.
- **Session.** The coding tool's own record of one conversation, as BD-013 and BD-015 use the word.
- **Conversation.** What the agent knows from the earlier turns of the task.

## Decided rulings

| | Ruling | Where it is decided |
|---|---|---|
| G1 | Going back restores the files and the agent's conversation. If a tool can't undo its conversation, the action explains why and changes nothing | maintainer, 2026-12-02 (RUN-3) |
| G2 | The checkpoint track and "Go back to after Turn N?" are built as drawn, and later turns leave the task | design §2 and §4 "Phase 3 build" |
| G3 | **Go back** is off while the agent runs | design §2 and §4 |
| G4 | When restoring the files fails, an alert shows and nothing changes | design §4 |
| G5 | **Go back** is off for a removed agent's task | design §4 |
| G6 | A Claude Code task goes back only to **Start**, or to a point whose later turns all started in a newer session. Decision 0010 gets a new round to find a way for the rest | maintainer, 2026-12-13, card bd017-open-items |
| G7 | A task in the repository folder has no **Go back** | maintainer, 2026-12-13, card bd017-open-items |
| G8 | Files that git ignores aren't saved in a checkpoint | maintainer, 2026-12-13, card bd017-open-items |
| G9 | A task whose worktree is on another branch has no **Go back** | maintainer, 2026-12-13, card bd017-open-items |
| G10 | The popover warns about changes that are lost. There is no Undo | maintainer, 2026-12-13, card bd017-open-items |
| G11 | **Start** can be selected. After going back to it, the task is Stopped and offers **Retry turn** | maintainer, 2026-12-13, card bd017-open-items |
| G12 | Checkpoints are kept in E6 Code's own folder, outside the repository | maintainer, 2026-12-13, card bd017-open-items |
| G13 | While the other coding tool is up, a **Go back** that would start a tool is off in the popover, with a reason. A tool that comes up at the click changes nothing either, and an alert says why | Manager, 2026-12-13 |

## What depends on decision 0010

Nobody has approved decision 0010. Its facts come from the tools' public documentation, and nobody has run the tools for
it. If the approved decision differs, these parts change.

| Part of this description | What it takes from decision 0010 |
|---|---|
| Checkpoints | E6 Code saves them itself. Claude Code's own file checkpoints miss changes that commands make, and Codex's undo leaves files as they are |
| Which tool can undo its conversation | Codex can. The decision found no documented way for Claude Code run without a terminal, as E6 Code runs it |
| The tool's own record | the tool keeps each session in a folder under the home folder, and E6 Code never copies it |

So a Claude Code task can go back only where no conversation has to be cut (see "When the tool can go back"). The
maintainer accepted that for now (G6).

## What the user sees

### The checkpoint track

- The task screen gains the track between the header and the turns, as screen 2 draws it.
- It shows **Start** with its time, then each turn with its number and name. The newest reads "now". A task whose first
  turn hasn't started has no track.
- Every ended turn has a checkpoint, also a Failed or a Stopped one. E6 Code saves it when the turn ends. After
  **Stop**, it saves it once the run's processes have ended.
- When E6 Code closed during a turn, it saves that turn's checkpoint at the next start. It does so after it has ended
  what is left of the earlier run, and before any task starts.
- A repository folder task has the track, checkpoints and turn sizes too. Only **Go back** is off there (G7).
- A checkpoint can be missing. A turn that ended before this version has none, and neither has one that E6 Code couldn't
  save. A task whose first turn started before this version has none at **Start**. Such a point can be selected, and
  **Go back** is off with the reason. The turn itself ends as usual.
- Each ended turn also shows its size, the lines added and removed between its start and its end. A change that the user
  made between two turns counts for neither. A turn from before this version shows no size.

### The popover

- Selecting a past checkpoint opens "Go back to after Turn N?". It reads "The worktree's files and Builder's
  conversation return to this point. Turns 2 and 3 leave the task.", with the agent's name and the turns that will
  leave. Its buttons are **Go back** and **Cancel**.
- **Cancel** is the default, so Return and Esc choose it.
- Files can change outside the turns, between two turns or after the last one. When such a change was made after the
  checkpoint, the popover also says that it is lost. A change made by hand during a turn can't be told apart from the
  agent's, so the popover can't name it.
- The failure block keeps the buttons of design §4 and gets no **Go back**. A Failed task goes back from the track.
- The newest point has no popover.
- **Go back** closes the popover at once. **Cancel**, Esc and a click outside return the focus to the point.

### When Go back is off

**Go back** works on a task that is Finished, Failed or Stopped. In these cases it is off, and the popover says why.
When several cases hold, the design's order picks the line. The drawing shows **Go back** on while the task runs. The
words win, and it is off then.

- The task is Queued, Setting up, Running, Waiting for you or stopping.
- The task's agent was removed (G5).
- The task's folder isn't found.
- The task is already going back.
- The task works in the repository folder (G7).
- The worktree is on another branch than the task's (G9).
- The tool can't go back to that point (G1).
- The checkpoint is missing.
- Going back would start Codex to cut its conversation, and a Claude Code run is up (BD-013, "One coding tool at a
  time"). "While a Claude Code run is up", below, gives its lines.

### While a Claude Code run is up

These lines are for a **Go back** that has to start Codex. The popover shows **Go back** off and gives the first line
that holds:

| Cause | The popover's line |
|---|---|
| a Claude Code task is Setting up, Running or reads "Stopping…" | "Going back needs Codex, which waits while a Claude Code task is running. You can go back once its turn ends, or after you stop it." |
| a Claude Code task's run waits for your answer | "Going back needs Codex, which waits while a Claude Code task is waiting for you. You can go back once you answer it and its turn ends, or after you stop it." |
| a Claude Code task left a program running, or E6 Code can't tell | "Going back needs Codex, which waits for a program that a Claude Code task left running. You can go back once that program ends, or after you restart your Mac." |

- The popover follows while it is open (a proposal). When no Claude Code run is up any more, the popover's text comes
  back and **Go back** turns on. When one starts, **Go back** goes off, and the focus moves to **Cancel** if it was on
  **Go back**. Neither change is announced.
- A popover for **Start** never shows this line, since going back to **Start** starts no tool.
- **When a run comes up at the click.** **Go back** changes nothing. The alert of a failed **Go back** shows. Below "The
  task couldn't go back to after Turn 1. Nothing changed." it gives the first line that holds:

| Cause | The alert's line |
|---|---|
| a Claude Code task is Setting up, Running or reads "Stopping…" | "Going back needs Codex, which can't start while a Claude Code task is running. Try again when it ends." |
| a Claude Code task's run waits for your answer | "Going back needs Codex, which can't start while a Claude Code task is waiting for you. Try again once you answer it and its turn ends, or after you stop it." |
| a Claude Code task left a program running, or E6 Code can't tell | "Going back needs Codex, which can't start until a program that a Claude Code task left running ends. Try again then, or after you restart your Mac." |

### When the tool can go back

A tool can go back to a point when E6 Code can give it exactly the conversation that it had there.

- This always holds for **Start**, because no conversation existed yet.
- It holds when every turn that would leave started in a later session, for example after **Retry turn** on the first
  turn.
- In every other case the tool has to cut its session. Codex can. Claude Code can't (G6).

### While a task goes back

- The state reads "Going back…", as "Stopping…" shows. The header reads "Going back to after Turn 1…" or "Going back to
  Start…". Rows read "Going back…" too.
- No turn can start. **Send**, **Retry turn** and their keys are off, and text in the message field stays.
- The **Needs you** and Dock counts don't change until the task is back.
- Nothing announces it.
- While Codex runs to cut a conversation, a waiting Claude Code task says that it waits for it (BD-013).

### After Go back

- The files in the task's folder are as they were at the checkpoint. Changed files get their old contents, deleted
  files return, and files made later are deleted. Files that git ignores stay as they are (G8).
- The later turns leave the task, with their messages, steps and sizes. The next turn takes the next number after the
  kept one.
- The task has the state that the kept turn ended with, and its buttons. A Failed one offers **Retry turn** again. The
  row in the task list and the **Needs you** list follow that state.
- **Changed files** is read again. It still counts from the start of the first turn.
- The next message (BD-015) reaches an agent that knows nothing of the turns that left. Text in the field stays.
- The task goes on with the session that the kept turn used.
- VoiceOver announces once that the task went back.

### After going back to Start

The task keeps its request, has no turns and has no session. It reads **Stopped** and offers **Retry turn**, which sends
the request and the agent's role to a new session. There is no message field until that turn starts (G11).

This isn't the task that was stopped before its first turn, which can't start again. So it never reads "This task
stopped before Builder started." It says that it went back to **Start**. The header reads "Stopped · went back to
Start". The track shows **Start** alone, as "now" (a proposal).

## What the app guarantees

- **All or nothing.** After **Go back**, the files, the turns and the conversation are all at the checkpoint, or all as
  they were. That holds when a step fails, and an alert then says so.
- **A quit or a crash during Go back.** Before any task starts again, E6 Code finishes it or undoes it.
- **Only the task's folder.** **Go back** changes and deletes files inside the task's folder only, also when a link
  points outside. It undoes no write outside the folder, no process that detached itself and nothing on the network.
- **Ignored files are safe.** A file that git ignored at the checkpoint, or ignores now, is never changed or deleted.
  This holds also when a later turn removed the ignore rule.
- **Git data is untouched.** Saving and going back change no branch, commit, staged change or stash. A commit that the
  user made stays. A git folder and a folder that is its own repository stay as they are.
- **Exact.** A restored file has the same bytes, the same executable mark and, for a link, the same target.
- **No program of the repository runs** while E6 Code saves or restores, so no git hook, file watcher or file filter.
- **One turn at a time.** E6 Code saves a turn's checkpoint before the next turn starts in that folder. While a task
  goes back, nothing else starts in its folder.
- **No request to the agent.** **Go back** sends no request and starts no turn. It takes no place under the limit of
  BD-016. If a tool must be started to cut its session, BD-013's start checks apply. When one doesn't pass, nothing
  changes.
- **One coding tool at a time.** A tool that E6 Code starts to cut a session is a run of that tool under BD-013's rule.
  Only Codex is started for this, so only a Codex task can be held back. A **Go back** that starts no tool isn't
  affected.
  - The check is made where every other start is checked. **Go back** has no check of its own.
  - The check and the start of the tool happen as one step, so no Claude Code run can start between them.
  - The check comes before any file is restored, any conversation is cut or anything is written.
  - While that Codex run, or any process that it started, is alive, no Claude Code run starts. BD-013's rules on which
    processes count apply to it.
- **Kept safe.** Checkpoints can hold copies of files that git doesn't track, so they can hold secrets. They stay on
  this Mac, readable by the user alone, and no log holds their contents. E6 Code never sends them over the network. They
  are kept until the repository is removed from E6 Code.
  - The promise that checkpoints stay on this Mac and are never sent over the network gets one named exception with
    **Review changes**, a later phase. The lines that the user writes a note on go to the agent when the user sends the
    note, also when only a checkpoint still holds them.
- **The tool's record stays.** E6 Code doesn't delete the tool's own record, which can still hold the turns that left.
- **The window stays usable** while a large folder is saved or restored.
- **Keyboard and VoiceOver.** Every point on the track and both buttons work from the keyboard. Each target is at least
  24 × 24 px. A point reads its turn, its name and whether it is now.

## What later slices may rely on

- **BD-018:** the files in the task's folder can change under the user's shell when the task goes back.
- **BD-019:** a task can change state with no run. That is no reason for an alert.
- **Review changes, a later phase:** a checkpoint at the start and the end of each turn.

## Changes to earlier slices

- **BD-001:** checkpoints are new stored data, with a new data version and BD-001's copy before the upgrade.
- **BD-006:** removing a repository also deletes its checkpoints.
- **BD-012:** its promise "Nothing of the user's is lost" gets one exception. **Go back** changes and deletes files in
  the worktree, after the user chose it. No branch or folder is deleted.
- **BD-012 and BD-013:** saving and going back run no file filter, so they need no yes for one and show no filter card.
- **BD-013:** turns can leave a task, and a task can return to an earlier state with no run. E6 Code can also start a
  tool to cut its session, with no request. A task that went back to **Start** is Stopped and offers **Retry turn**.
- **BD-014:** the **Needs you** count follows the state after **Go back**.
- **BD-015:** a session can be cut. A message in a turn that leaves goes with that turn. After **Go back** a task can
  use an earlier session again, and after **Start** it has none.
- **Design §4:** a Stopped task with no turns can offer **Retry turn**, when it went back to **Start**.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. One stand-in can cut its session and one can't. Only QA runs the real tools, on a scratch repository.
For the live criteria, QA may use the maintainer's signed-in Claude Code and Codex, as the maintainer allowed for
phase 3 on 2026-12-13. Nobody signs the maintainer's tools in or out for a check.

Criteria 14, 16, 25 and 26, the session part of 18 and the message field in 13 and 15 need a turn that a message
started or a field to type in (BD-015). The slice that merges second, of this one and BD-015, adds them.

1. (test) The track shows **Start** from the start of the first turn, then one point for each turn with its number and
   name, the newest as "now". A task whose first turn hasn't started has no track.
2. (test) A stand-in that changes, creates and deletes files, also through commands, gives a checkpoint at the end of
   the turn that holds them. Finished, Failed and Stopped turns each have one.
3. (test) Saving a checkpoint leaves the folder and the repository's git data exactly as before. Neither saving nor
   going back runs a hook, file watcher or filter of the repository.
4. (test) After the app is ended during a turn, that turn has a checkpoint at the next start, saved after the leftover
   run is ended and before any task starts. A repository folder task gets its checkpoints and turn sizes too.
5. (test) A turn from before the upgrade and a checkpoint that couldn't be saved leave **Go back** off with the reason.
   The turn ends as usual.
6. (test) Each ended turn shows the lines added and removed between its start and its end. A change made by hand between
   two turns counts for neither.
7. (test) A past point opens the popover with the design's words and the turns that will leave. It also says when a
   change made between turns or after the last one would be lost. The newest point opens none. Return and Esc cancel,
   and nothing changes. A Failed task's failure block has no **Go back**.
8. (test) **Go back** is off with its reason in each case under "When Go back is off". When several hold, the line is
   the one that the design's order picks.
9. (test) Going back after Turn 1 gives each changed file its old bytes, executable mark or link target, brings back
   deleted files and deletes files made later.
10. (test) Ignored files stay as they are, also when a later turn removed the ignore rule. A nested repository and every
    git folder stay.
11. (test) A link that points outside the folder is restored as a link, and nothing outside the folder changes.
12. (test) After **Go back**, the branch, the commits, the staged changes and the stash are as before, also with a
    commit that the user made after the checkpoint.
13. (test) After **Go back**, the later turns are gone, also after a restart. The task, its row and the **Needs you**
    list show the state of the kept turn. **Changed files** counts from the start of the first turn. Text in the message
    field stays.
14. (test) The next message reaches a stand-in session that holds the kept turns and none of the others.
15. (test) Going back to **Start** leaves the request, no turns, Stopped, **Retry turn** and no message field. It
    doesn't read that it stopped before the agent started. **Retry turn** gives a new session the request and the role.
16. (test) With a stand-in that can't cut its session, a point with later turns in the same session leaves **Go back**
    off with the reason, and nothing changes.
17. (test) With that stand-in, **Go back** works for **Start**, and for a point whose later turns all started in later
    sessions.
18. (test) A failure while the files are restored, a failure while the session is cut and a start check that doesn't
    pass each leave files, turns and session as before, with an alert.
19. (test) After the app is ended during **Go back**, the next start shows all as before or all at the checkpoint,
    before any task starts.
20. (test) **Go back** gives the stand-in no request and no turn, takes no place, and no turn starts in the folder while
    it runs. A waiting turn starts only after the checkpoint of the turn before it is saved.
21. (test) Only the user can read the stored checkpoints, no log holds their contents, and removing the repository
    deletes them.
22. (test) Data from the version before upgrades, and a copy is kept.
23. (test) The window stays usable while a folder with very many files is saved and restored.
24. (test) The track and the popover work from the keyboard, each point has the spoken text above, and going back is
    announced once.
25. (live) With the real Codex, a task with two turns in one session goes back after Turn 1. The files return, and the
    agent, when asked, knows nothing of Turn 2. The tool's sign-in still works.
26. (live) With the real Claude Code, a task with two turns in one session shows why it can't go back after Turn 1, and
    goes back to **Start**.
27. (live) The pull request has screenshots of the track and the popover, with **Go back** on and off, at 1440 × 900 in
    dark and in light, below 1120 px and at the minimum size.
28. (live) VoiceOver reads the track and the popover.
29. (test) While a task goes back, the state, the header and the row read "Going back…" as above. **Send** and
    **Retry turn** are off, the text stays, the counts don't change and nothing is announced.
30. (test) After going back to **Start**, the header reads "Stopped · went back to Start" and the track shows **Start**
    alone, as "now" (a proposal).
31. (test) A Codex **Go back** that has to start the tool, asked for while a stand-in Claude Code run is up, changes
    nothing and shows the alert. The worktree's files and the session files are the same before and after. Each of the
    three causes gives its line.
32. (test) The popover, the reasons, the failure alert and the going-back state read as design §4, "Checkpoints, phase 3
    words", gives them.
33. (test) With a stand-in Claude Code run up, the popover of a Codex task whose **Go back** has to start the tool shows
    **Go back** off with the reason for each cause. With the popover open, **Go back** turns off when such a run starts
    and on when the last one ends, and nothing is announced. The focus moves to **Cancel** if it was on **Go back**. A
    **Go back** that starts no tool, such as to **Start**, stays on.
34. (test) While the stand-in Codex that cuts a conversation, or a process that it started, is alive, no Claude Code run
    starts. A Claude Code run and such a **Go back** that start at the same moment give only one of the two.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-017.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How a checkpoint is saved and restored with no write to the repository and none of its programs.
- How checkpoints share unchanged files, and how much disk space they take in a large repository.
- How **Go back** stays all or nothing, also across a crash.

How a tool's session is cut follows decision 0010 and its next change. Each choice must pass the licence policy. Prefer
tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| Looking at or reviewing one turn's changes | a later phase (CODE-2) |
| Undo after **Go back** | not planned (G10) |
| Your shell and Open in Terminal | BD-018 |
| Alerts and the macOS notification | BD-019 |
| Deleting a task, a worktree or a branch | with Branches |
