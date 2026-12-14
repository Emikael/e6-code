# BD-021: code browser

Version 1.6, final (2026-12-14): ENG-450, phase 4. The maintainer's picks, Security's conditions and the Designer's
words are in. Version 1.6 adds control characters to the characters that show as marks. Spec: [Core
flows](../SPEC.md#core-flows-release-1) 4, feature CODE-1. Design: [direction A](../design/DIRECTION.md) §2 (screen 3),
§3 (places, keyboard and narrow windows), §4 (screen 3 and "Phase 4 build"), §6 (Code block, List row · history), the
drawing `3-code`, §8 (accessibility) and §9 (copy). Feature: reading a repository's code and seeing what agents changed
in it.

## Goal

A user reads the repository's code in E6 Code and sees which files and lines agents changed. From a marked line they can
go to the task that wrote it. They can read a file's history and hand a file to an agent. Where this description and the
design disagree, this description wins. Tell the Manager.

This slice builds on BD-004 (places), BD-011 (the task form), BD-017 (checkpoints) and BD-020 (the review). It needs no
GitHub.

The layout and words of this place are in design §4, under screen 3 and "Phase 4 build".

## Words used here

- **The Code place.** The third place of a repository's space, ⌘3.
- **Shown branch.** The branch that the Code place shows.
- **Folder.** The repository folder, or a task's worktree.
- **A touched file.** A file that an agent's turn added, changed or deleted in the last 7 days. The 7 days count from
  the end of the turn.
- **An agent's line.** A line that an agent's turn added or changed in the last 7 days, and that still reads as the turn
  left it.
- **Saved copies.** The copies of a task's files that E6 Code keeps at the start and end of each turn (BD-017).
- **The Mac's text editor.** The app that the Mac uses by default for plain text.

## Decided rulings

| | Ruling | Where it is decided |
|---|---|---|
| G1 | The user browses the code, with the files and lines that agents touched marked in each agent's colour | FEATURES CODE-1 |
| G2 | The place has a tree, a read-only file view and a column about the file, with a branch picker and **Go to file** | design §4, screen 3 |
| G3 | The marks cover the last 7 days | design §4, screen 3 |
| G4 | Pull request names don't show until the GitHub slices land | phase 4 plan |
| G5 | This slice needs no GitHub, and a repository with no GitHub remote keeps working | phase 4 plan, approved by the maintainer on 2026-12-13 |
| G6 | Line marks show only in the folder where the agent worked | maintainer, 2026-12-13, card |
| G7 | **History** lists the commits of the shown branch | maintainer, 2026-12-13, card |
| G8 | **Open in editor** uses the Mac's text editor | maintainer, 2026-12-13, card. Security's threat model, section 6 |

## Before this slice is built

- BD-020 is merged, and so are BD-013 and BD-017.
- The "Phase 4 build" table is in design §4. It says which parts of screen 3 ship now.

## What the user sees

### The Code place

- **Code** in the dock or the header, or ⌘3, shows it in place of the placeholder that BD-004 put there.
- The header reads "Code", with the repository's name and "files the agents touched in the last 7 days are marked", as
  the drawing has it. It holds the agents' legend and **Go to file**.
- Below it are three columns: the tree on the left, the file in the centre and the column about the file on the right.
- Screen 3 names pull requests. This slice names the task or the branch there:

| Screen 3 shows | This slice shows |
|---|---|
| a pull request number in the header above marked lines | the task's title |
| a pull request number under "Agents in this file" | the task's title and its branch |
| a review note under "Agents in this file" | nothing |
| a pull request number in "History" | the commit's short id |

### Branches

- The branch picker above the tree lists the repository folder's branch first, with "Repository folder". Then come the
  branches of tasks, each with its agent's face and its task's title, and then the other local branches. Remote branches
  aren't listed.
- The place opens on the repository folder's branch. While E6 Code is open, it keeps the shown branch and the open file.
- When a folder has the branch checked out, E6 Code reads the files in that folder, so changes and new files with no
  commit show too. Files that git ignores and doesn't track are left out, and so is the git folder.
- Any other branch shows its last commit, as git stores it. That covers a task whose worktree is gone, and a branch in a
  worktree that the user made outside E6 Code.
- A repository folder with no branch checked out shows the short commit id, as BD-007's branch line does.
- Choosing a branch checks nothing out and changes no folder.

### The tree

- Folders come before files, each by name. Folders start closed, and the folders around the open file are open.
- The top of the tree gives the number of files on the shown branch.
- A touched file has a dot in the colour of each agent that touched it. A closed folder has the dots of the files in it.
  A dot's tooltip names the agent.
- A link shows as a link. E6 Code doesn't follow one that points outside the repository or the task's folder. The file
  view then reads "This link points outside the repository."
- A folder that is its own repository, such as a submodule, shows as one item that doesn't open.
- The tree follows changes on disk while it shows.

### The file

- Above the file are its path as a breadcrumb, its language and number of lines, **Copy path** and **Open in editor**.
- The file is read-only, with line numbers and syntax colours. A language that E6 Code doesn't know shows as plain text.
  The user can select and copy code, and the numbers aren't copied.
- A binary file or a large file shows a summary with its size and **Show anyway**, which shows its content as plain
  text.
- A file that a task on the shown branch deleted reads "Deleted on this branch". When the open file isn't
  on a newly chosen branch for another reason, the view reads "This file isn't on this branch."
- A character that can't be seen, or that changes the order in which text reads, shows as a visible mark with its
  Unicode number, as in "U+202E", and VoiceOver reads the number. These are the characters that BD-018 lists for a
  paste: category Cf, U+2028, U+2029 and control characters other than tab and line end, including DEL (U+007F) and
  U+0080 to U+009F. A line end here is a line feed that ends a line of a file, with or without a carriage return before
  it. A copy holds the character itself and never the text of its mark, so the copy is the code as it is. File names,
  branch names, the path and **History** rows show such characters the same way. Where a name or path would be cut, one
  that holds such a character wraps instead, so each mark shows (a proposal).
- **Copy path** copies the file's path from the repository's top folder. The button then reads "Copied" for 2 s, and
  VoiceOver says "Path copied".
- **Open in editor** hands the file to the Mac's text editor. The button's label has the app's name (a proposal), as in
  "Open in TextEdit". It reads "Open in editor" when E6 Code can't learn the name. This description calls it **Open in
  editor** either way.
  - E6 Code asks the Mac for its text editor, never for the app that the file's type opens with. So a script, or a file
    that would start a terminal, isn't launched because of its type.
  - It passes the full path of one ordinary file, not its folder. At the click it checks that the file is inside the
    repository or the task's folder. No shell takes part, and a file's name is never read as an option or a web
    address.
  - When the check at the click fails, nothing opens and E6 Code reads the file again. The view then shows what is there
    now, as in "This file isn't on this branch." or "This link points outside the repository." When the new reading has
    no such words, and when the editor can't be started, a line under the header above the file reads "The file couldn't
    be opened." (a proposal). That line goes when another file or branch shows, or at the next press of **Open in
    editor**. VoiceOver says what shows.
  - For a link to a file inside that folder, it passes that file. It is left out for a folder, such as an app, for a
    pipe, a socket or a device, for a link that points outside and for a branch with no folder.

### Agents' marks

- **Dots** follow the path, on every branch. They show that an agent's turn touched the file on some branch in the last
  7 days.
- **Line marks** are a bar in the agent's colour with a faint tint. They show only in the folder where the agent worked.
  That is the task's branch for a worktree task, and the repository folder for a repository folder task. A worktree that
  is on another branch than its task's has no line marks, on either branch. Its dots stay.
- So a file can have a dot while no line is marked, for example on the main branch before the task's work is merged.
  "Agents in this file" says where the change is.
- Above each run of an agent's lines, a header names the agent, the line range, the task and how long ago, in the words
  of the example under "Phase 4 build" in design §4. A long task title is cut with an ellipsis, and its tooltip gives it
  whole. The header offers **Show change**, which opens BD-020's review at that turn and that file.
- A line that the user or anything else changed after the turn loses its mark. When two turns wrote a line, it has the
  mark of the later one.
- A commit doesn't remove a mark. The line keeps it while it reads the same in that folder, for the rest of the 7 days.
- A running turn's changes get their marks and dots when the turn ends.
- After **Go back** (BD-017), the turns that left have no marks and no dots.
- A removed agent's marks stay, with its name and colour.
- When the task's folder is gone, its lines have no marks and **Show change** is left out. Its dots stay.

**What a mark doesn't prove.** A change that the user made while a turn ran can't be told apart from the agent's, so it
has the agent's mark. A change that a command of the agent made is marked too. A change between two turns isn't. A turn
from before BD-017, and a turn that E6 Code couldn't save, leaves no mark and no dot.

### The legend

- The header holds one chip for each agent that touched a file in the last 7 days. A shown chip has the agent's dot,
  filled in its colour, and its name.
- A click on a chip hides or shows that agent's dots and line marks, in the tree and in the file. All chips are shown
  at the start, and E6 Code keeps the choice while it is open.
- A hidden chip shows the dot as a ring in the agent's colour and the name in weaker text, so shape tells them apart
  and not only colour. A shown chip's tooltip reads "Hide Builder's marks", and a hidden chip's reads "Show Builder's
  marks". VoiceOver reads a chip as in "Builder, shown" or "Builder, hidden".
- When no agent touched a file, there is no legend.

### About the file

**Agents in this file** lists each agent and task that touched this path in the last 7 days. An entry has the agent's
face and name, the lines added and removed, the task's title, the branch, how long ago and **Show change**. With none,
it reads "No agent changed this file in the last 7 days."

**History** lists the commits of the shown branch that changed this file, newest first.

- Each row has the first line of the commit message, the author, how long ago and the short commit id.
- A click or Return on a row shows that commit's change to this file in the file's place, read-only, as the review shows
  a diff. The bar above it has "← <file name>", which returns to the file, and "Commit a1b2c3d".
- Changes that aren't committed aren't in **History**. A file with no commit reads "No commits yet".
- A long history shows the newest 50 with **Show more**.
- E6 Code doesn't follow a file across a rename. In a repository that has only part of its history on this Mac,
  **History** ends where that part ends.

**Hand this file to an agent** opens the task form of BD-011 over the Code place.

- **What** holds the file's path. When the repository's draft already has text, the path is added on a new line, and
  nothing else in the draft changes.
- The form's other choices work as in BD-011. Nothing is dispatched.
- A new worktree starts from the form's base branch, so it doesn't hold the changes that another task hasn't committed.

### Go to file

- ⌘P in the Code place, or **Go to file**, opens a field over it. Typing part of a path lists the matching files of the
  shown branch below it, with the matched part in bold.
- ↑ ↓ moves, ↵ opens the file and Esc closes the field. With no match it reads "No files match".

### States

| State | What shows |
|---|---|
| The repository has no files | "No files yet" |
| The repository's folder is missing | "Folder not found", as BD-006 does |
| No agent touched a file in the last 7 days | no legend, no dots, no marks |
| A binary or large file | its summary and **Show anyway** |
| A file that a task deleted | "Deleted on this branch" |
| A search with no result | "No files match" |

### Keyboard, narrow windows and VoiceOver

- In the tree, ↑ ↓ moves, → and ← open and close a folder, and ↵ opens a file. **Go to file** is a menu item.
- Every control works from the keyboard and is at least 24 × 24 px.
- VoiceOver reads a row of the tree with its name and the agents that touched it. It reads a marked line with its
  number, "changed by Builder", with the agent's name, and its text.
- Colour is never alone. The legend, the tooltips and the headers name the agents.
- Below 1280 px, the column about the file becomes a drawer. The header's controls stay in the header.
- When the header above the file is short of room, the path is cut first, or wraps if it holds a mark. Then the language
  and line count leave. Then **Copy path** and **Open in editor** show only their icons. Each keeps its whole label in
  its tooltip and as its VoiceOver name. The file name never shrinks.

## What the app guarantees

- **Reading changes nothing.** Browsing changes no file and no git data, so no branch, commit, staged change or stash.
- **No program of the repository runs,** so no git hook, file watcher, file filter, text conversion program or external
  diff program. The Code place shows no filter card.
- **Nothing leaves the Mac.** E6 Code makes no network request to browse. A file whose content git hasn't fetched says
  that it isn't on this Mac. This is about E6 Code, not the editor that it hands a file to.
- **Only the repository.** The Code place reads files of the repository and of its tasks' folders. A link never leads it
  outside them, and **Open in editor** passes only a file inside them.
- **Open in editor.** E6 Code never runs the file. It hands one file to the Mac's text editor. What the editor does with
  the file is the editor's. If the user made a terminal app their text editor, an executable script could run.
- **One limit of the check.** An agent at work in the folder could swap the file for a link between the check and the
  editor's read. The editor would then show another file. E6 Code still runs nothing and sends nothing.
- **A mark claims no more than the saved copies show.**
- **Text stays text.** Nothing in a file, a path or a commit message is read as markup, a link or a command.
- **No log holds file contents.**
- **The window stays usable** with very many files, very long lines and a long history.

## What later slices may rely on

- **BD-023:** when E6 Code commits, it can record which lines of the commit an agent wrote. Then those lines can be
  marked on other branches too.
- **BD-025:** pull request numbers join the header above marked lines, "Agents in this file" and **History**.

## Changes to earlier slices

- **BD-004:** the Code place replaces its placeholder.
- **BD-006:** removing a repository also removes its marks.
- **BD-011:** the task form can open with a path in **What**.
- **BD-017:** its saved copies also give the marks.
- **BD-020:** a file's header in the review gets **View file**, which opens the file in the Code place on the task's
  branch. It is left out for a deleted file, a missing folder and a worktree that is on another branch.
- **Design §4, screen 3:** task titles and commit ids stand where the drawing has pull request numbers, as "Phase 4
  build" says.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. They stand in for the text editor. Only QA runs the real tools, on a scratch repository. For the live
criteria, QA may use the maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on
2026-12-13. Nobody signs the maintainer's tools in or out for a check.

1. (test) **Code** and ⌘3 show the Code place on the repository folder's branch, in place of the placeholder.
2. (test) The picker lists the repository folder's branch, the tasks' branches with title and agent and the other local
   branches, and no remote branch. Choosing one changes no folder and no git data.
3. (test) A branch with a folder shows files that aren't committed and leaves out ignored files and the git folder. A
   branch with no folder shows its last commit.
4. (test) The tree has folders first, the file count, links and nested repositories as above, and it follows changes on
   disk.
5. (test) A stand-in turn of a worktree task that adds and changes lines puts a dot on the path on every branch. Line
   marks and headers show only on the task's branch. They come when the turn ends.
6. (test) A repository folder task's lines are marked in the repository folder, also after the user commits them.
7. (test) A line that was edited by hand after the turn has no mark, and neither does a line that was added between
   turns. A line that two turns wrote has the later one's mark. A worktree on another branch has no line marks.
8. (test) Turns older than 7 days, turns that left with **Go back** and turns with no saved copies give no mark and no
   dot. A removed agent's marks stay.
9. (test) The legend has one chip for each agent with a touched file, and a chip hides and shows its dots and marks. A
   hidden chip shows its dot as a ring, with the tooltip and spoken words above. With no touched file there is no
   legend.
10. (test) **Show change** opens the review at that turn and file. With the task's folder gone, it is left out and the
    lines have no marks.
11. (test) "Agents in this file" lists each agent and task with counts, title, branch and time. No pull request number
    and no review note shows anywhere in the place.
12. (test) **History** lists the shown branch's commits that changed the file, newest first. A row shows that commit's
    change to the file, under a bar that returns to it. A renamed file's history starts at the rename, and a repository
    with part of its history makes no network request.
13. (test) **Hand this file to an agent** opens the task form with the path in **What**. A draft with text keeps it and
    gets the path on a new line. Nothing is dispatched.
14. (test) **Open in editor** gives the stand-in editor one full path for each kind of ordinary file. That includes
    files of the types that a terminal runs when opened, an executable script and names that start with a hyphen or hold
    a colon. It asks for the text editor each time, never for the app of the file's type, and runs none. For a link to a
    file inside the folder it passes that file. It is left out for a folder, a pipe, a socket, a link that points
    outside and a branch with no folder. The button names the stand-in editor, and reads "Open in editor" when no name
    is found. In a narrow window it shows only its icon once the path is cut and the language and line count have left,
    and its tooltip and VoiceOver name keep the whole label. A file that is swapped for a link that points outside after
    it shows gives the editor nothing, and the view reads "This link points outside the repository." When the editor
    fails to start, "The file couldn't be opened." (a proposal) shows. It goes when another file or branch shows, or at
    the next press of the button. A unit test of the file-type check covers a device.
15. (test) **Copy path** copies the path from the repository's top folder, and the button reads "Copied" for 2 s.
16. (test) A binary file and a large file show their summary and **Show anyway**. A deleted file and a file that isn't
    on the chosen branch read as above.
17. (test) ⌘P finds a file by part of its path, ↵ opens it, Esc closes the field and a search with no result says so.
18. (test) A file with HTML, escape codes, characters that can't be seen and characters that reorder text shows as
    visible plain text. A character that can't be seen and one that reorders text each show as a mark with its Unicode
    number, which VoiceOver reads. A copy of their line puts the characters themselves on the clipboard, with no text of
    a mark and no line number.
    A tag character, a soft hyphen and an escape character, U+001B, show as marks too, and a tab and a CR LF line end
    show no mark. A carriage return with no line feed after it shows a mark. A file name and a branch name with a tag
    character or a soft hyphen show the mark, and so does a file name with an escape character. A path with a mark wraps
    and isn't cut when the header is short of room.
19. (test) Browsing every view leaves files and git data unchanged and makes no network request. A repository that sets
    a hook, a file watcher, a file filter, a text conversion program and an external diff program runs none. No log
    holds file contents.
20. (test) Nothing outside the repository and its tasks' folders is read or handed to the editor, also through a link.
21. (test) The window stays usable with very many files, a very large file and a long history.
22. (test) The place works from the keyboard, each target is at least 24 × 24 px, a tree row and a marked line have the
    spoken text above, and no state is told by colour alone.
23. (live) With each real tool, the lines that a task wrote are marked on its branch, and **Show change** opens that
    turn.
24. (live) **Open in editor** on an executable shell script opens it in the Mac's text editor, and the script doesn't
    run. The button names that editor. QA records in the pull request which editor opened it.
25. (live) The pull request has screenshots of the Code place at 1440 × 900 in dark and in light, below 1280 px, below
    1120 px and at the minimum size.
26. (live) VoiceOver reads the tree, a marked line and the column about the file.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-021.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How marks are worked out from the saved copies, and how they stay fast in a large repository.
- How a branch with no folder is read with no checkout.
- How the tree follows changes on disk with no program of the repository.
- How syntax colours are made, and for which languages.
- How large a file is before it shows its summary.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| Line marks on branches where the agent didn't work | with BD-023, when E6 Code commits |
| Pull request names | BD-025 |
| E6 review notes in "Agents in this file" | BD-026 |
| Editing a file | not planned |
| Search inside files | not planned |
| Showing images or formatted Markdown | not planned |
| Who wrote each line, for people's commits | not planned |
| ⌘K | left out of phase 4 (phase 4 plan, decision 6) |
