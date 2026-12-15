# BD-020: review changes

Version 1.7, final (2026-12-14): ENG-449, phase 4. The maintainer's picks, Security's conditions and the Designer's
words are in. Version 1.7 adds control characters to the hidden characters. Spec: [Core
flows](../SPEC.md#core-flows-release-1) 4, feature CODE-2. Design: [direction A](../design/DIRECTION.md) §2 (screen 2),
§3 (keyboard and narrow windows), §4 (screen 1, screen 2, "Phase 3 build" and "Phase 4 build"), §6 (List row · file,
Code block, Inline note), the drawings `1-pr-review` and `2-agent-at-work`, §8 (accessibility) and §9 (copy). Feature:
reading what a task changed and telling the agent what to fix.

## Goal

A user wants to know what an agent changed before they use it. They open the task's changes, read the diff of one turn
or of the whole task, mark the files that they have read and write notes on lines. One click sends the notes to the
agent, which works on them in a new turn. Where this description and the design disagree, this description wins. Tell
the Manager.

This slice builds on BD-013 (turns and **Changed files**), BD-015 (messages) and BD-017 (checkpoints). It needs no
GitHub.

The design has no drawing of a task's changes. Its layout and words are under "Phase 4 build" in design §4.

## Words used here

- **The review.** The screen that this slice adds. It shows what a task changed.
- **Diff.** The lines that were added and removed between two states of a file.
- **Whole task.** Every change since the task's first turn started, as **Changed files** counts it.
- **One turn.** The changes between the start and the end of one turn.
- **Note.** Text that the user writes about one line, or several lines, of a diff. A note isn't stored in the
  repository.
- **Message** is what BD-015 calls a message, which is text that the user sends to the agent.

## Decided rulings

| | Ruling | Where it is decided |
|---|---|---|
| G1 | The user sees the diff of one turn or of the whole task | FEATURES CODE-2 and SPEC flow 4 |
| G2 | A task's changes use the layout of the pull request review, without its pull request parts | design §4, phase 4 plan |
| G3 | For a task, the review sends the user's notes to the agent | design §4, the flows table |
| G4 | Agents never change git data by default | design §2 |
| G5 | This slice needs no GitHub | phase 4 plan, approved by the maintainer on 2026-12-13 |
| G6 | Notes and viewed marks stay after E6 Code quits | maintainer, 2026-12-13, card. Security's threat model, section 6 |
| G7 | **Whole task** shows the files as the last turn ended | maintainer, 2026-12-13, card |
| G8 | A sent note carries the lines of code that it covers, also from a saved copy. It is the one named exception to BD-017's rule | maintainer, 2026-12-13, card. Security's threat model, section 6 |

## Before this slice is built

- BD-013, BD-015 and BD-017 are merged.
- The "Phase 4 build" table is in design §4. It says which parts of screen 1 ship now.

## What the user sees

### Opening the review

- The task screen's header and the **Changed files** card offer **Review changes**, as screen 2 draws it. ⌘⇧R does the
  same in an open task.
- It shows on a task that has at least one turn. Before the first turn, and after a **Go back** to **Start**, it is left
  out.
- A click or Return on a file in **Changed files** opens the review at that file, on **Whole task**.
- A turn that has ended offers **Review turn**, a small button after the turn's size. It opens the review at that turn.
- The review opens in the task's place, under **Agents at work**. A back link that reads "← <task title>" returns to the
  task, where the user left it. A long title is cut with an ellipsis, and its tooltip gives it whole. Esc does the same
  when no note field, menu or question is open.
- Opening the review changes nothing in the task, its state or its run.

### In place of the pull request parts

The review uses the three columns of screen 1: files, diff and a right column. Parts that have no meaning for a task are
left out, never shown as off.

| Screen 1 has | A task's review has |
|---|---|
| a back link to the pull request list | the back link to the task |
| the pull request's title, number and state | the task's title, with the glyph and word of its run state |
| who wants to merge which branch | the agent's face, then "Builder · e6/add-audit-log · Own worktree" or "Builder · main · Repository folder" |
| **Request changes**, **Approve** and **Merge** | **Send notes to Builder**, the primary button, with the agent's name |
| the review summary by E6, Checks and "Ready to merge?" | **Your notes**, with every note that hasn't reached the agent |
| review notes by E6, with **Apply fix**, **Reply** and **Resolve** | nothing. Only the user's notes show |
| no choice of turn | the turn menu |

### What the diff covers

The turn menu is a menu button in the header. It reads **Whole task** or the chosen turn. It lists **Whole task** with
its file count and size, then each turn, newest first, as in "Turn 3 · <name> · +40 −2". A running turn also has "·
now". The review opens on **Whole task**, unless the user came from a turn.

**Whole task.**

- The files and their counts are those of **Changed files**. They count from the start of the first turn, follow a
  running turn, and after a turn show the files as that turn ended.
- Files can change after the last turn ended, for example in the user's editor or shell. A line then says "Files changed
  after the last turn. This shows them as it ended."
- When E6 Code has no saved copy of the files as the last turn ended, it shows them as they are now. The line then
  always shows, and reads "The last turn's end wasn't saved. This shows the files as they are now."
- For a repository folder task, changes that the user made since the first turn show too. The review says so with the
  line that **Changed files** shows.

**One turn.**

- The diff runs from the files as the turn started to the files as it ended. Its counts add up to the turn's size.
- A change that the user made between two turns is in no turn. So the turns don't always add up to the whole task.
- A change that the user made while a turn ran can't be told apart from the agent's, so it shows in that turn.
- A turn that is running shows its changes so far, and follows them.
- A turn with no saved start or end can't be chosen. Its entry is off and reads "Changes not saved". Its tooltip gives
  the reason in the words of **Go back**. "This turn ended before E6 Code kept checkpoints." is for a turn from before
  BD-017. "E6 Code couldn't save a checkpoint here." is for a turn that E6 Code couldn't save.
- After **Go back** (BD-017), the turns that left are gone from the menu. A review that showed one shows **Whole task**.

### Empty, loading and failed states

| Case | What shows |
|---|---|
| **Whole task** has no change | "No files changed yet" while a turn runs, and "No files changed" after it |
| a turn changed nothing | "No files changed" |
| **With notes**, and no file has a note | "No notes yet" |
| **Your notes** has no note | "No notes yet" |
| the changes are loading | placeholder rows |
| E6 Code can't read the changes | "The changes couldn't be read." with **Try again**, which reads them again |

### The files

- The left column lists the changed files in the order of **Changed files**. Each row has its name, the number of its
  notes and the lines added and removed, as design §6, "List row · file", draws it. Its tooltip gives the whole path.
  The number of notes has the neutral tint, because the notes are the user's.
- "new" and "deleted" show as in **Changed files**. A renamed file shows as one deleted file and one new file.
- **All** and **With notes** switch between every file and the files that have a note.
- A lockfile, which a package manager writes by itself, is folded. Its row and counts show, and a click opens its diff.
- A click or Return on a row scrolls the diff to that file. The row of the file in view is marked.

### The diff

- The files show one below the other in the order of the list. Each has a header with its path, its counts and, on
  **Whole task**, **Viewed**. The header stays at the top while its file scrolls.
- Each change shows with some unchanged lines around it, under a line that says where in the file it is. Each line has
  its old and new numbers, a sign and a tint for added or removed, and syntax colours.
- **Unified** shows old and new lines in one column. **Split** shows them side by side. E6 Code keeps the choice.
- Some files have no line diff. Each still has its header:

| The file | Below its header |
|---|---|
| isn't text | "Binary file" and its size before and after |
| has a very large diff | the number of changed lines and **Show anyway** |
| changed only whether it can run | a line that says so |
| is a link | the path that the link points to, before and after |

- With many files, each loads as the user reaches it.
- The diff is text. HTML and Markdown show as source, and nothing in a file is a link or runs.
- A hidden character is one that can't be seen, or that changes the order in which text reads. These are the characters
  that BD-018 lists for a paste: category Cf, U+2028, U+2029 and control characters other than tab and line end,
  including DEL (U+007F) and U+0080 to U+009F. A line end here is a line feed that ends a line of a file, with or
  without a carriage return before it. Each hidden character shows as a visible mark with its Unicode number, as in
  "U+202E". It shows so in the diff, and wherever a note's code or path shows: **Your notes**, the question before a
  send, the sent message in the task and a note shown as plain text. VoiceOver reads the number. Code can then not look
  different from what it does. A path that holds a hidden character is never cut in the middle. It wraps, so each mark
  shows (a proposal).
- The user can select and copy code, in the diff and in **Your notes**. Line numbers and signs aren't copied. A copy
  holds a hidden character itself and never the text of its mark, such as "U+202E", so the copy is the code as it is. A
  send carries the character itself too. A paste into **Your shell** follows BD-018's rules for such a character.

### Viewed files

- On **Whole task**, each file has a **Viewed** checkbox, in the list and in its header. V checks it.
- A viewed file folds to its header. A click on the header, or ↵ on it, opens it again, and it stays viewed. The bottom
  of the list shows how many are viewed, as in "Viewed 2 of 7".
- A mark holds for the file as it was when the user checked it. When the file changes, the mark goes.
- A turn has no checkboxes and no count.

### Notes

- C on a line, or the **+** at its number, opens the field "Note for Builder" below the line. Shift-click on a second
  number, or ⇧↑ and ⇧↓, makes one note for several lines of one file. Removed lines can have notes too.
- In the field, ↵ adds the note, ⇧↵ starts a new line and Esc cancels. While the user composes text with an input
  method, such as for Japanese, ↵ only finishes that text.
- An added note shows below its line, marked as the user's draft, as screen 1 draws it. It has **Edit** and **Delete**.
- Notes can be written on **Whole task** and on a turn. A note belongs to its file and lines. It shows wherever those
  lines show with the same code.
- A note keeps only the lines that it covers, never the rest of the file.
- **Your notes** shows the number of notes, then each note with its file, its lines, the first line of its text and the
  code that it was written on. That is exactly the code that a send carries. Long code shows its first lines, with a
  control that shows all of it. A click on a note scrolls to its lines, and changes the menu's choice when it has to.
  When a line of the code that doesn't show holds a hidden character, a line above the control that shows all of it
  reads "Hidden characters below" (a proposal). It goes when the code is open. The same line shows wherever else a
  note's code folds.
- **When the code changes.** A later turn, the user or **Go back** can change the lines of a note. The note then stays
  in **Your notes** with the code that it was written on, shown as plain text and marked "This code has changed". The
  user can send it or delete it.

### Sending the notes

- A draft is a note that is in no message. **Send notes to Builder** and ⌘↵ send every draft. With no draft, the button
  is off and its tooltip reads "Add a note to a line first."
- ⌘↵ in a note's field adds that note first, then sends.
- At the top of **Your notes**, the field "Message (optional)" takes one message for the whole send.
- The agent gets one message. It holds that text and, for each note, the file's path, the line numbers, the code of
  those lines, whether they were removed and the note's text. Only the lines that the note covers go, with none around
  them. Notes come in the order of the files.
- Sending asks first when a note's code is over a size limit, when a noted line holds a known kind of key or token, of
  the sort that BD-013 masks, or when a noted line or the note's path holds a hidden character. The question comes when
  the user sends, also with ⌘↵ and also when the message will wait.
  - One question covers every such note. It is a popover under **Send notes to Builder**, titled "Send this code to
    Builder as it is?". A row for each such note gives its file, its lines and why: "looks like a key or token", "holds
    hidden characters" or "long code". Several reasons go in that order, joined by commas. They wrap and are never cut.
    A line below the rows names the task's agent and coding tool, as in "Builder gets every character, and Claude Code
    keeps a copy, as with any message." The exact words are in design §4, under "Phase 4 build", as proposals.
  - It opens with the focus on **Cancel**. **Cancel**, Return while the focus is there, Esc and a click outside send
    nothing. The drafts stay, also a note that ⌘↵ just added, and "Message (optional)" keeps its text. The focus returns
    to **Send notes to Builder**.
  - **Send** takes a click, or Tab and then Return or Space. It sends every draft with its code as it is. A key or token
    isn't masked, and a hidden character goes as the character, not as its mark. While the question shows, ⌘↵ does
    nothing.
  - When sending turns off while the question shows, as in the table below, **Send** goes off, with the table's reason
    where it has one. When the agent is removed, the question closes.
  - **Send again** and **Retry turn** don't ask, because the user already agreed to that message. Notes that **Take
    back**, **Stop**, a failed turn or **Deny** made drafts again ask again at the next send.
- In the task, the send shows as the user's message, with its number of notes, for example "2 notes". It opens to each
  note.
- While a send waits, the top of **Your notes** shows it as the task does: its number of notes, its label, such as "Sent
  after this step", and **Take back**. Its notes stay in **Your notes** and on their lines, with no **Edit** or
  **Delete**.
- Once the message reaches the agent, its notes leave **Your notes** and the diff. The review stays open and follows the
  task.
- The message follows BD-015's rules for every message, by the state of the task:

| The task | Sending the notes |
|---|---|
| Running | the message waits with "Sent after this step" and **Take back** |
| Waiting for you, for the agent's request or question | off. "Builder is waiting for you. Answer on the task first." |
| Queued, or waiting for a yes before a later turn | the message waits, as BD-015 says |
| Finished, or Failed or Stopped after a turn | the message starts a new turn |
| Stopping, or going back to an earlier turn | off |
| Its folder is gone | off. "Folder not found" |
| Its agent was removed | no button and no new notes. "Builder was removed, so notes can't be sent." Notes written before show as plain text |

- A note never answers a request or a question.
- When the task screen says that the agent won't remember the earlier turns (BD-015), the review says it too.
- **A message that doesn't arrive.** **Take back**, **Stop**, a failed turn or a **Deny** makes its notes drafts again,
  and its typed text goes back to "Message (optional)", before any text typed since. They don't go to the steer box. A
  message that BD-015 marks as not sent is the exception. It stays in the task with its notes and **Send again**, and
  its notes don't come back to the review. BD-015's rules after a crash, and for **Send again** and **Retry turn**,
  apply to it as to any message.

### While the task changes

- The header's state is live, and ⌘. stops the task from the review.
- New changes don't move the line that the user is reading. An open note field stays open, with its text.
- While the agent waits for the user, the header reads **Waiting for you** and offers **Open task**. The review itself
  shows no card. The user answers on the task screen.

### A missing folder and file filters

- With the task's folder gone, the review reads "Folder not found" and shows no diff. **Your notes** stays.
- A view that reads the files in the task's folder follows BD-013's rule on file filters. That covers **Whole task** and
  a turn that is running. When reading would run a filter that has no yes, the filter card shows in place of the files
  and the diff. **Deny** leaves the line that BD-013 gives, with **Ask again**.
- A turn that has ended is read from its saved copies only, so it needs no yes.

### Keyboard, narrow windows and VoiceOver

| Key | Does |
|---|---|
| ⌘⇧R | opens the review from an open task |
| ↑ ↓ | moves the line focus |
| J K | next and previous change |
| N P | next and previous file |
| V | checks **Viewed** |
| C | new note on the focused line |
| ⌘↵ | sends the notes |
| Esc | closes the open field, menu or question, or goes back to the task |
| ↵ | on a file's header, opens a folded file |

- The single letters work only while no text field has the focus.
- **Review changes** and **Send notes to Builder** are menu items, so Settings lists their shortcuts.
- Every control works from the keyboard and is at least 24 × 24 px.
- VoiceOver reads a line's numbers, "added" or "removed", and its text. A file's row reads its path, counts, number of
  notes and whether it is viewed. A note reads its lines, its text and whether it is a draft or waits to be sent. The
  turn menu reads "Changes, Whole task, menu". The send button reads "Send 2 notes to Builder". A send is announced
  once, as "2 notes sent to Builder" or "2 notes wait until after this step".
  When a line of a note's code that doesn't show holds a hidden character, VoiceOver reads the control that shows all
  of the code as "Show all 40 lines, hidden characters below".
- Below 1280 px, the right column becomes a drawer, with "Message (optional)" in it. The header's buttons stay in the
  header.

## What the app guarantees

- **Reading changes nothing.** The review changes no file in the task's folder and no git data, so no branch, commit,
  staged change or stash. Notes and marks are never written into the repository or a worktree.
- **No program of the repository runs** to read a diff, so no git hook, file watcher, text conversion program or
  external diff program. A file filter runs only with the user's yes, as BD-012 says.
- **Nothing leaves the Mac,** apart from the message that the user sends to the agent. E6 Code makes no network request
  to read a diff, also in a repository that keeps only part of its files on this Mac.
- **Sent only by the user.** A note reaches the agent only after the user sends it. It goes again only when the user
  asks, with **Send again** or **Retry turn**. A note is never lost. It is a draft, or it is part of a message.
- **What you see is what goes.** A send carries the code that **Your notes** shows for its notes. Only the lines that a
  note covers go, with none around them. Nothing else from the saved copies goes. A hidden character shows there as a
  mark and goes as the character.
- **Asks before a risky send.** A note whose code is over a size limit, that covers a line with a known kind of key or
  token, or whose noted lines or path hold a hidden character, doesn't go until the user says yes.
- **One task only.** A message with notes goes only to the session of its own task. It never goes to another task,
  agent or coding tool.
- **Text stays text.** Nothing in a file, a path or a note is read as markup, a link or a command.
- **Private.** Notes and saved copies can hold secrets. E6 Code keeps notes, their code and viewed marks only in its
  data folder, in files and folders that only the user can open. A sent message is also in the coding tool's own
  record, as every message is.
- **Logs.** No log, crash report or event holds a note's text or its code, and no log holds file contents. Logs
  hold ids and counts.
- **Deletion.** Notes and marks are deleted with their task, and when the repository is removed from
  E6 Code.
- **The window stays usable** with very many files and very long lines.

## What later slices may rely on

- **BD-021:** the diff of one file, and opening the review at a turn and a file.
- **BD-023:** the review is where the user looks before they open a pull request. Its header has room for that button.
- **BD-025:** the list of files, the diff, notes and viewed marks, to which the pull request parts are added. On a
  task's pull request, a row of **Your notes** carries lines of code only for a note that the user wrote on lines. A row
  for an E6 review note or a failing check carries no code, also when it is about certain lines. So G8's exception stays
  as it is.

## Changes to earlier slices

- **BD-001:** notes and viewed marks are new stored data, with a new data version and BD-001's copy before the upgrade.
- **BD-006:** removing a repository also deletes its notes and marks.
- **BD-010:** a removed agent's task can be reviewed, with no new notes.
- **BD-013:** a file in **Changed files** opens, and the card gets **Review changes**. The line "A file can't be opened
  from the list yet" no longer holds. ⌘. also stops a task from its review.
- **BD-015:** a message can carry notes. A message with notes that returns goes back to the review, not to the field.
- **BD-017:** a turn's diff reads the saved copies of its start and end. Its promise that saved copies are never sent
  over the network gets one exception. The lines that the user writes a note on go to the agent when the user sends the
  note, also when only a saved copy still holds them. BD-017 has the same exception since version 1.4.
- **Design §4, "Phase 3 build":** **Review changes**, ⌘⇧R and opening a changed file are no longer left out.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in tools and temporary repositories, and never run
the user's tools. Only QA runs the real tools, on a scratch repository. For the live criteria, QA may use the
maintainer's signed-in Claude Code and Codex, as the maintainer allowed for phase 3 on 2026-12-13. Nobody signs the
maintainer's tools in or out for a check.

1. (test) **Review changes** shows in the header and on **Changed files** of a task with a turn, and ⌘⇧R opens the
   review. It is left out before the first turn and after going back to **Start**.
2. (test) A file in **Changed files** opens the review on **Whole task** at that file. **Review turn** on an ended turn
   opens it at that turn.
3. (test) The back link and Esc return to the task where the user left it. Opening and leaving the review changes
   nothing in the task, its state or its run.
4. (test) The review has no **Request changes**, **Approve**, **Merge**, checks, "Ready to merge?" or review by E6, also
   not as off.
5. (test) **Whole task** shows the same files, counts and marks as **Changed files**, for a worktree task and for a
   repository folder task. The repository folder task shows the line about the user's own changes.
6. (test) A stand-in turn that changes, adds, deletes and renames files gives a turn diff whose counts add up to the
   turn's size. A change made by hand between two turns is in neither turn and is in **Whole task**.
7. (test) A change made after the last turn leaves **Whole task** as the turn ended, with the line that says so. With no
   saved copy of that end, **Whole task** shows the files as they are now, with its line above.
8. (test) While a turn runs, its diff and **Whole task** follow the stand-in's changes, and the line in view stays in
   place.
9. (test) A turn with no saved start or end can't be chosen and reads "Changes not saved", with its reason in the
   tooltip. Other turns still can.
10. (test) After **Go back**, the turns that left are gone from the menu, and a review that showed one shows **Whole
    task**.
11. (test) **Whole task** with no change, a turn that changed nothing, **With notes** with no note and **Your notes**
    with no note each show their line above. Loading shows placeholder rows. A failed read shows "The changes couldn't
    be read.", and **Try again** reads them again.
12. (test) A binary file, a very large diff, a change of only whether a file can run, a link and a lockfile each show as
    above. **Show anyway** shows the large diff.
13. (test) A file with HTML, Markdown, terminal escape codes, characters that can't be seen and characters that reorder
    text shows as visible plain text, and none of it acts. A character that can't be seen and one that reorders text, on
    a line with a note, each show as a mark with its Unicode number, in the diff and in **Your notes**, and VoiceOver
    reads the number. A copy of the line, from each place, puts the characters themselves on the clipboard, with no text
    of a mark, line number or sign. A send gives the stand-in the characters themselves.
    A tag character and a soft hyphen show as marks too. So does the escape character, U+001B, that starts each escape
    code. The characters after it show as text. The marks also show in the question before a send, in the sent message
    in the task, in a note shown as plain text and in a note's path, which wraps and isn't cut. A folded note with a
    hidden character below the fold reads "Hidden characters below", and an open one doesn't. A tab and a CR LF line end
    show no mark, and a note on a line with them sends without the question. A carriage return with no line feed after
    it shows a mark.
14. (test) **Unified** and **Split** show the same lines, and the choice is kept after a restart.
15. (test) Checking **Viewed** folds the file and raises the count. A click or ↵ on its header opens it again, and it
    stays viewed. When the file changes, the mark goes and the count drops. A turn has no checkboxes.
16. (test) A note on one line, on several lines and on a removed line can be added, edited and deleted. ↵ adds, ⇧↵
    starts a line, Esc cancels, and ↵ that finishes composed text adds nothing.
17. (test) Notes and marks are still there after a restart.
18. (test) A note whose code changed stays in **Your notes** with its old code as plain text and "This code has
    changed", and can be sent.
19. (test) Sending gives the stand-in one message with each note's path, line numbers, code and text in the order of the
    files, and the text of "Message (optional)". The task shows it, and it opens to each note. Each note's code is only
    the lines that it covers, the same code that **Your notes** shows. Once the message reaches the stand-in, its notes
    leave **Your notes** and the diff. With no draft, the button is off with its tooltip.
20. (test) A note whose code is over the size limit, a note on a line that holds a key or token, and a note whose noted
    line or path holds a hidden character each make the send ask first, also with ⌘↵ and while a turn runs. The question
    has its title, a row with the file, lines and reasons of each such note, in the order above, and the line below the
    rows. It opens with the focus on **Cancel**. **Cancel**, Return while the focus is there, Esc and a click outside
    send nothing and keep the drafts, the note that ⌘↵ just added and "Message (optional)". Esc doesn't leave the
    review, and ⌘↵ does nothing while the question shows. **Send** gives the stand-in the code as it is, with a key
    unmasked and each hidden character as the character.
21. (test) After **Take back**, the next send asks again, and **Send again** and **Retry turn** don't ask. When the task
    starts to wait for an answer while the question shows, **Send** goes off with its reason and nothing is sent. When
    the agent is removed, the question closes.
22. (test) With two tasks, one for each stand-in tool, a send of one task's notes reaches only that
    task's session.
23. (test) Sending while a turn runs waits. The top of **Your notes** shows the number of notes, "Sent after this step"
    and **Take back**, and the notes stay there and on their lines until the message reaches the stand-in. On a
    Finished, Failed or Stopped task it starts a new turn. On a Queued task it waits.
24. (test) Sending is off, with its reason, while the task waits for an answer, is stopping or going back, or has no
    folder. No send answers a request or a question.
25. (test) **Take back**, **Stop**, a failed turn and **Deny** make the notes drafts again, put the typed text back in
    "Message (optional)" and put nothing in the steer box. A message that is marked as not sent keeps its notes in the
    task, with **Send again**. No note is lost, also when the app is ended during a send, and none is sent again unless
    the user asks.
26. (test) A removed agent's task shows its diffs and the line that says the agent was removed, with no way to write or
    send a note.
27. (test) With a filter that has no yes, **Whole task** and a running turn show the filter card in place of the files
    and the diff, and nothing runs. **Allow** reads them. An ended turn needs no yes.
28. (test) Reading every kind of diff leaves the folder and git data unchanged and makes no network request. A
    repository that sets a hook, a file watcher, a text conversion program and an external diff program runs none.
29. (test) Only the user can open the stored notes and marks, none is written into the repository or a worktree, and a
    note stores no line that it doesn't cover. No log, crash report or event holds note text or code, and no log holds
    file contents. Removing the repository deletes the notes and marks. Deleting the task deletes its notes and marks.
30. (test) Data from the version before upgrades, and a copy is kept.
31. (test) The keys in the table work, and single letters type text in a field. Every control works from the keyboard,
    each target is at least 24 × 24 px, and a line, a row and a note have the spoken text above.
32. (test) The window stays usable with a task that changed very many files and a file with a very long line.
33. (live) With each real tool, a note on a line of a finished task starts a turn that changes that code, and the agent
    remembers the earlier turns.
34. (live) The pull request has screenshots of the review at 1440 × 900 in dark and in light, **Unified** and **Split**,
    below 1280 px, below 1120 px and at the minimum size.
35. (live) VoiceOver reads the review, and a note can be written and sent with it.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-020.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- How a diff is read with no write to the repository and none of its programs.
- How large a diff is before it shows **Show anyway**.
- Which file names count as lockfiles.
- How large a note's code is before a send asks first.
- How many unchanged lines show around a change.
- How a note finds its lines again. It may show on lines only when they hold the same code.
- How syntax colours are made, and for which languages.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| **View file** | BD-021 |
| Commit, push and **Open PR** | BD-023 |
| **Approve**, **Request changes**, **Merge**, checks and pull request comments | BD-025 |
| Review by E6 and its notes | BD-026 |
| Sent notes shown at their lines, replies and resolving | with the pull request review |
| Editing or restoring a file in the review | not planned. **Go back** (BD-017) restores a whole turn |
| Comparing two turns that the user picks | not planned |
