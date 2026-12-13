# BD-012: a worktree per task

Version 2.1 (2026-12-13): the first pull request, the worktree, is final. The second, the setup script, isn't final. It
waits for ENG-444 and ENG-445. A repository's own git filters need a yes. This version also says what the yes covers,
checks it again before later git commands, and refuses a home folder path with a space. Spec:
[Core flows](../SPEC.md#core-flows-release-1) 2, feature TASK-3 (worktree per task, with the repository's setup script).
Design: [direction A](../design/DIRECTION.md) §2 (run states), §4 (screen 4 and "Phase 3 build": the setup script and
the Worktree states) and §8 (accessibility). Feature: giving a task its own folder.

## Goal

A task can run in its own worktree: a second working folder of the same git repository, on its own branch. Two tasks
then don't touch each other's files. E6 Code makes the worktree, runs the repository's setup script in it, and leaves
the repository folder as it was. Where this description and the design disagree, this description wins. Tell the
Manager.

## Two pull requests

| | First: the worktree | Second: the setup script |
|---|---|---|
| This text | final | not final |
| Builds | Making a worktree, its refusals, the filter consent, recovery and the missing folder | The dialog, the stored script, running it, output, Stop and removal |
| Builds on | BD-003, BD-006 | The first, and BD-009 (login shell and folder list) |
| Waits for | nothing | ENG-444 (command permissions) and ENG-445 (child programs get normal signal settings) |
| Criteria | 1 to 6, 14, 16, 17, 22 to 25, 28 to 30 | 7 to 13, 15, 16, 18 to 21, 26, 27, 29, 30 |

The window can record a yes for a file filter only after ENG-444 has merged (see "File filters").

Neither waits for BD-011. See "Built beside BD-011". The dispatch form is BD-011's, and the task's screen is BD-013's.
The first pull request adds no screen and no menu item. Tests prove it.

## First pull request: the worktree

### Making a worktree

- A caller gives the task, the repository, a new branch name and a base. The base is a local branch, or the repository
  folder's current commit when no branch is checked out. Until BD-011 adds tasks, tests name the task.
- E6 Code makes a new branch with that name at the base's commit, and a new folder for it that no other task has.
- Worktrees live in a folder of E6 Code's own in the home folder: **E6CodeWorktrees**, and **E6CodeWorktrees-dev** for
  development builds. Only the user can open it. Its full path never holds a space.
- E6 Code names every folder inside it. A branch name is never used as a folder name unchanged, and no name that E6 Code
  makes holds a space.
- The folder holds the committed files of that commit. Changes that aren't committed, untracked files and ignored files
  aren't there, for example local environment files and installed packages.
- Submodule folders stay empty, also when the user's git settings ask git to fill them.
- Nothing is fetched, and git asks no question.
- These are refused with the reason, and nothing changes:
  - a branch name that exists: "A branch with this name exists"
  - a name that git doesn't allow
  - a repository with no commit, for example after **Initialize git**: "no commit yet"
  - a repository folder or a base that is gone
  - files of the base that aren't on this Mac, as in a partial clone
  - a worktrees folder that E6 Code didn't make, or a link where it expects its own folder
  - a home folder whose path holds a space, because the worktrees folder's path would hold it too

### File filters

A file filter is a program that git runs on files while it writes them
([gitattributes](https://git-scm.com/docs/gitattributes)).

- Filters that the user's own or the system's git settings define run as in the user's own checkout.
- A filter that the repository's own git settings define needs the user's yes, once for that repository. Without it, no
  worktree is made.
- The caller gets the result "needs your yes", with each such filter's name and command. A caller that has the yes
  records it and tries again.
- The dispatch form asks the user. Until that form exists, such a repository gets no worktree.
- The window can record a yes only after ENG-444 has merged, because a yes lets a program from the repository run.
- The first pull request gives the window no way to record a yes. Tests record it directly.
- The yes covers the text of those commands. A new or changed text asks again. Removing the repository forgets the yes.
- The yes doesn't cover the files that a command runs. A command can name a file in the repository. That file can change
  with the base, and the yes still holds.
- E6 Code checks the repository's filters again before each git command that it runs in a worktree. With a command that
  has no yes, the git command doesn't run, and the caller gets "needs your yes" with each such filter's name and
  command. The worktree, its branch and its files stay as they are. After a yes, the caller can run the command again.
- The first pull request builds this check, so that a later slice can ask for it before a git command in a worktree.
- Cleaning up a half-made worktree runs no filter.

### Results and Stop

| Result | What is on disk | What the user can do |
|---|---|---|
| Ready | the worktree and its branch | the agent starts |
| Can't make the worktree | nothing new | Retry: makes it again |
| Needs your yes, before the worktree is made | nothing new | agree in the dispatch form, once it asks, and it is made |
| Needs your yes, in a worktree that exists | the worktree as it was | agree where BD-013 asks, then the command can run |
| Stopped while making | nothing new | none here |

- Stop ends git and what it started. Quitting E6 Code does the same.
- After a forced quit or a crash, a worktree can be half made. The next start for the same task first removes what E6
  Code made for it: a folder that no script or agent has run in, and a branch that still points at its base. So the same
  branch name works again. For another task, that name is taken.

### After the task

- The worktree and the branch stay. Deleting them comes with Branches, so they add up until then.
- A worktree folder that the user deletes by hand is reported as missing. E6 Code doesn't make it again on its own.
- Removing a repository from E6 Code leaves its worktrees and branches as they are.
- **Remove from E6 Code…** is off while a worktree is made in that repository.

## Second pull request: the setup script

This part isn't final. It waits for ENG-444 and ENG-445.

### Setting the script

- Each repository has at most one setup script: one or more lines of shell commands, typed by the user in E6 Code.
- The **Repository** menu and the right-click menu of a dock item gain **Setup script…** (BD-006).
- It opens a dialog with the repository's name, a text field for several lines, **Save** and **Cancel**.
- The dialog says that the script runs in each new worktree of this repository, before the agent starts, with the
  user's own rights. It says that the script is stored as plain text and should hold no tokens. It names the variable
  that holds the repository folder's path.
- ↵ adds a line, ⌘↵ saves, and Esc cancels.
- Saving an empty field removes the script. With no script, the dispatch form has no setup option (design §4).
- A run uses the script as saved. Nothing that asks for a run can give its own script text.

### Running it

- The script runs when the repository has one and the caller asks for it. It runs once, after the worktree is made, in
  the worktree's folder.
- It runs through the user's login shell, chosen as in BD-009, as a new Terminal window would. So it finds the tools and
  variables that the user's Terminal has.
- The shell starts with the basic variables, the cleaned folder list and the repository folder's full path. Nothing else
  comes from E6 Code. The user's start-up files then add their own. BD-009 takes only the folder list from the shell.
  A setup script gets more on purpose.
- E6 Code copies no files. The script can copy what git doesn't track from the repository folder.
- E6 Code runs the text as saved. Nothing is typed into it: a command that waits for an answer gets the end of input.
- Its output, normal and error, appears while it runs, in order.
- It succeeds when it ends with a success status. Anything else, also a script that can't start, fails.
- It has no time limit. The user can stop it.

### Results and Stop

A caller sees the two steps "Make the worktree" and "Run the setup script", and one result.

| Result | What is on disk | What the user can do |
|---|---|---|
| Ready | the worktree and its branch | the agent starts |
| Setup script failed | the worktree, its branch and whatever the script left | Retry: runs it again there. Start without it: Ready |
| Stopped during the script | the worktree and its branch | none here |

- Stop ends every process in the script's process group: the processes that the system counts as started together. A
  process that the script deliberately detaches can outlive Stop. Quitting E6 Code does the same as Stop.
- **Remove from E6 Code…** is also off while a script runs in that repository.
- Removing a repository also forgets its setup script.

## What the app guarantees

- **The repository folder is untouched** by making a worktree: no file, checked-out branch or staged change differs
  afterwards. The repository's git data gains the new branch and the record of the worktree. A setup script that the
  user wrote can change anything that the user can.
- **Nothing runs that the user didn't ask for.** E6 Code never takes a setup script from a file in a repository. Making
  a worktree runs no git hook ([githooks](https://git-scm.com/docs/githooks)) and no file watcher that git settings
  name. When E6 Code makes a worktree or runs git in one, a filter that the repository defines runs only with a yes for
  its command as it is then. The git program is never one from a repository.
- **Nothing of the user's is lost.** E6 Code never moves or resets a branch, and never deletes a branch or folder that
  could hold work.
- **Nothing left running.** When a script or a git command ends, is stopped, or E6 Code quits, every process in its
  process group has ended.
- **Output stays private.** It can hold secrets. E6 Code keeps the last 1 MB, only while the app runs, and says when
  earlier lines are gone. Neither the script nor its output goes into a log, a crash report or an error message, or over
  the network.
- **Scripts are stored for the user alone.** Other users of this Mac can't read them.
- **No network of its own.** Making a worktree makes no network request of E6 Code's own. A script or a filter may.
- **Tasks don't break each other.** Two worktrees can be made at the same time in one repository.
- **The window stays usable** while a worktree is made and a script runs.
- **Keyboard and VoiceOver.** The menu items and the dialog work without a pointer, and each control has a spoken name.

## What later slices may rely on

- **BD-011:** whether a repository can have a worktree now, and why not, including a filter that needs a yes. A way to
  record that yes, which the window uses only after ENG-444 has merged. Whether it has a setup script. Its local
  branches, for the base. Whether a new branch name is free and allowed.
- **BD-013:** a way to start, with the repository, the branch name, the base and whether to run the script. The two
  steps, their live output and the result. Retry, Start without it and Stop. The worktree's folder.
- **BD-013** also runs git in worktrees. It asks for the filter check before each such command, and it says what the
  task shows and how the user answers.
- **BD-018:** the worktree's folder, and whether it is still there.

BD-013 shows the output as plain text: a control code in it opens no link and writes nothing to the clipboard, and
nothing in it is read as a web page.

The slice that can first start a worktree task also checks this live: with E6 Code opened from Finder, a setup script
that uses a tool of the user's Terminal, such as a package manager, finds it.

No slice gets these from this one: starting an agent, a queue, a task list, or deleting a worktree or branch.

## Changes to earlier slices

- **BD-001:** its promise "The app writes nothing in the user's home folder, in repositories, or in another
  application's folders" ends for the first two. E6 Code now makes worktrees in its folder in the home folder, and
  writes a repository's git data. A setup script can write wherever the user can. Stored data gains the filter consents,
  the setup scripts and each worktree's repository, branch and folder. Each pull request that changes stored data gives
  it a new data version, with BD-001's copy before the upgrade.
- **BD-003:** adding and showing a repository still run nothing from the folder. A setup script can run programs from
  the repository, for example when it installs packages.
- **BD-006:** both menus gain **Setup script…**. Removing a repository also forgets its script and its filter consent.
- **BD-009:** a program inside a worktree never counts as a coding tool.

## Built beside BD-011

Neither slice waits for the other. The slice that merges second connects the dispatch form to this one and tests:

- The setup option shows only when the repository has a script, and is on. It is hidden for the repository folder.
- A name that exists reads "A branch with this name exists", and the primary button stays off.
- The form offers no new worktree for a repository that can't have one, and says why.
- A repository with a filter of its own shows the question before dispatch. The form records a yes only after ENG-444
  has merged. Until then, such a repository gets no worktree.
- Both slices change stored data. Data from before both upgrades, and a copy of it is kept (BD-001).

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use temporary repositories and stand-in scripts. The table
under "Two pull requests" says which pull request has which criteria.

1. (test) Making a worktree gives a new branch at the base's commit, in a new folder in E6 Code's worktrees folder and
   outside the repository, with the committed files and no untracked or ignored file.
2. (test) Afterwards the repository folder's files, checked-out branch, staged changes and unstaged changes are as
   before.
3. (test) A name that exists, a name that git doesn't allow, a repository with no commit, a missing folder, a missing
   base, missing files of the base, a home folder path with a space, a worktrees folder that E6 Code didn't make and a
   link in its place are each refused with their reason, and nothing changes.
4. (test) A failure or a Stop while the worktree is made leaves no new folder and no new branch. After a Stop or a quit,
   every process in the group that E6 Code started has ended.
5. (test) Two worktrees made at the same time in one repository both succeed.
6. (test) In a repository whose git hooks and file watcher would leave a mark, making a worktree leaves no mark.
7. (test) The script runs once, in the worktree's folder, only when the repository has one and the caller asks.
8. (test) A file in the repository that looks like a setup script is never run, and a request to run can't carry script
   text.
9. (test) Output, normal and error, arrives while the script runs, in order. With more than 1 MB, the last 1 MB is kept,
   and the output says that earlier lines are gone.
10. (test) A script that waits for input gets the end of input.
11. (test) A script that fails gives the failed result with its output. Retry runs it again in the same worktree. Start
    without it gives Ready.
12. (test) The script can tell where the repository folder is, also when the path holds spaces or quotes.
13. (test) After the script ends, after Stop and after quitting, every process in the script's process group has ended,
    also a normal background one. Stop keeps the worktree and its branch.
14. (test) After a forced quit while a worktree is made, a new start for the same task and branch name succeeds. A start
    for another task with that name is refused. The cleanup runs no filter.
15. (test) A setup script is kept between runs and forgotten when its repository is removed. Only the user can read the
    stored data. Data from the version before upgrades, and a copy is kept.
16. (test) **Remove from E6 Code…** is off while a worktree is made or a script runs in that repository.
17. (test) A worktree folder deleted by hand is reported as missing, and isn't made again.
18. (test) A script's text and output appear in no log and no error message.
19. (test) The menu items and the dialog work from the keyboard and have spoken names.
20. (live) The pull request has screenshots of the dialog at 1440 × 900 in dark and in light, and at the minimum size.
21. (live) VoiceOver reads the menu items and the dialog.
22. (test) With the user's git settings asking git to fill submodules, submodule folders stay empty and nothing is
    fetched.
23. (test) A filter that the repository defines and that would leave a mark leaves none without a yes, and the caller
    gets its name and command. With a yes the worktree is made. A changed command asks again. A filter from the user's
    own settings runs without a question. The test records the yes directly. In the first pull request, nothing that
    the window sends records one. After a filter command changes, the check on a worktree that exists gives "needs your
    yes" and runs nothing. The slice that first runs a git command in such a worktree adds a test that the command then
    leaves no mark.
24. (test) Only the user can open the worktrees folder. A branch name with slashes or a leading dot gives a folder
    inside it, named by E6 Code, with no space in any name that E6 Code made.
25. (test) Removing a repository leaves its worktrees and branches and forgets the filter consent. Data from the version
    before upgrades, and a copy is kept.
26. (test) The script gets the basic variables, the cleaned folder list and the repository folder's path, and no other
    variable of E6 Code's own. What the shell's start-up files add is there.
27. (test) The dialog says that the script is stored as plain text and should hold no tokens, and names the variable for
    the repository folder.
28. (test) A program with a coding tool's name inside a worktree is neither counted nor run. The slice that merges
    second, of this one and BD-009, adds this test.
29. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
30. `docs/provenance/BD-012.md` exists, with the implementer's part filled in for that pull request.

## Choices for the implementer to propose

Each pull request has its own decision record in `docs/decisions/`, under the next free number, with a short reason for
each choice. The maintainer approves them in review.

- **First:** how git is used, how E6 Code knows that it made the worktrees folder, and how the folders in it are named.
  The record also says that a worktree's git data lives inside the repository's git data.
- **Second:** how the script is run, how its process group is ended, how output is kept, and the name of the variable.
  The record also says that a deliberately detached process can outlive Stop.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- The dispatch form, tasks, the queue and the task's screen.
- Starting an agent, and what an agent may read or change.
- Deleting a worktree or a branch, and the list of branches (with Branches).
- Filling submodules.
- A setup script shared through the repository.
