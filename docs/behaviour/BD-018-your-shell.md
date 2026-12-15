# BD-018: your shell

Version 1.2, final (2026-12-13): the maintainer's picks, Security's follow-up conditions and the Designer's words for
pasting are in. Spec: [Core flows](../SPEC.md#core-flows-release-1) 3, feature RUN-4. Design:
[direction A](../design/DIRECTION.md) §2 (screen 2), §4 ("Phase 3 build" and its states), §6 (Your shell), §8
(accessibility) and the drawing `2-agent-at-work`. Feature: the user's own shell in the task's folder.

## Goal

The user runs their own commands in a task's folder without leaving E6 Code, while the agent works or after it. The
shell is the user's, with the user's own rights. The agent never runs anything in it. Where this description and the
design disagree, this description wins. Tell the Manager. The exact words on the screen are in design §4, mostly under
"Your shell, phase 3 words".

This slice builds on BD-012 (the folder), BD-013 (the task's screen) and BD-009 (the login shell and the cleaned folder
list). It starts a program with the user's rights from the window, as BD-012's setup script does. So it merges after
ENG-444 (command permissions) and ENG-445 (child programs get normal signal settings).

## Words used here

- **Your shell.** The command line program that the card runs, which is the user's login shell. The word "shell" never
  means the app's frame here.
- **Card.** The part of the task's screen with the heading "Your shell".
- **Go into the card.** To put the keyboard in the shell, with a click or with Return.
- **Program.** Anything that the shell starts.
- **Terminal.** With a capital T, the macOS app. With a small t, the part of the card that shows output and takes keys.

## Decided rulings

| | Ruling | Source |
|---|---|---|
| G1 | Only the user runs commands in the shell. The agent's commands show as steps, never here | RUN-4 and design §2 (maintainer, 2026-12-02) |
| G2 | The shell runs as the user, outside any sandbox. It is clearly not an agent run | Security's threat model, R-CONF-7 |
| G3 | It starts in the task's folder or worktree, and the card has **Open in Terminal** | design §2 and §4 |
| G4 | An ended shell reads "Shell ended", with **Restart**. A missing folder reads "Folder not found" | design §4 |
| G5 | The shell starts the first time you go into the card | maintainer, 2026-12-13, card bd018-open-items |
| G6 | **Open in Terminal** opens the macOS Terminal app | maintainer, 2026-12-13, card bd018-open-items |
| G7 | Quitting asks first while a program runs in a shell | maintainer, 2026-12-13, card bd018-open-items |
| G8 | A shell keeps going until you quit | maintainer, 2026-12-13, card bd018-open-items |
| G9 | E6 Code keeps the last 10,000 lines of each shell's output | maintainer, 2026-12-13, card bd018-open-items |
| G10 | An address in the output can't be clicked. You copy it | maintainer, 2026-12-13, card bd018-open-items |
| G11 | ⌘. does nothing inside the shell | maintainer, 2026-12-13, card bd018-open-items |
| G12 | **Remove from E6 Code…** is off while a program runs in one of the repository's shells | maintainer, 2026-12-13, card bd018-open-items |

## What the user sees

### The card

- The task's screen gains the card below **Changed files**, as design §2 and §6 draw it. The header has the terminal
  icon, "Your shell", the folder's path and **Open in Terminal**. The shell is below, on the sunken background.
- The path shows the home folder as `~`, and is shortened in the middle when it doesn't fit. Hovering shows the whole
  path.
- The card has no agent face, no agent colour and no step marks.
- In a short or narrow window the card moves as design §4, "Height", says.
- At 600 × 400, nothing in the header is cut off, and the shell area is at least 8 lines tall (a proposal).

### Which folder

| Task | Folder |
|---|---|
| works in a worktree | the worktree |
| works in the repository folder | the repository folder |
| its worktree isn't made yet | none, and the card isn't on the screen |

The card is there in every state of a task once its folder exists.

### Starting

- No shell starts when a task's screen opens. It starts the first time the user goes into the card. Until then the card
  says how to start it. A paste or a drop never starts it.
- The shell is the user's login shell, chosen as in BD-009, and starts as a new Terminal window starts it. So the user's
  start-up files run.
- It gets the basic variables, the cleaned folder list and the setting that tells programs what the terminal can show.
  Nothing else comes from E6 Code, and nothing comes from an agent run. The start-up files then add their own.
- E6 Code types nothing into it. The folder is where it starts, never text in a command.

### While it runs

- What the user types or pastes goes to the shell. ⌃C interrupts a program and ⌃D ends input, as in Terminal. Colours,
  full-screen programs such as editors, and pagers work.
- The user selects with the mouse. ⌘C copies and ⌘V pastes.
- The cursor is steady, and a program can't change its colour. Bold text is a heavier weight, not a brighter colour.
- The shell knows the card's size, and follows when the window changes.
- Each task has at most one shell. It keeps running, with its output, until E6 Code quits, also while the user is on
  another screen or task.
- A task that stops, finishes or fails leaves its shell running.
- When the task goes back (BD-017), the files in the folder change under the shell. The shell keeps running.
- The user and the agent can change the same files at the same time. **Changed files** follows BD-013, so it shows the
  user's changes too. A change made between turns shows there from the next turn.

### Pasting and dropping

Pasted text can hold line ends and control characters, which a shell can run before the user reads them.

- Dropping text or a file on the card counts as a paste. A drag over a running shell shows the focus ring, and a drop
  puts the keyboard in the shell first (a proposal). On a card with no running shell, a paste or a drop does nothing,
  and a drag shows no ring.
- E6 Code first removes every escape character (U+001B) from the text, and no other character. It then checks the text
  exactly as it will send it. So one plain line whose only unusual characters are escapes goes in with no question.
- A paste asks first when the text holds a line end or a control character other than tab. That includes DEL (U+007F)
  and the control characters from U+0080 to U+009F.
- A paste asks first when the text holds any character that can't be seen or that changes the direction of the text,
  also with no line end. These are the characters of Unicode general category Cf, such as zero-width characters, the
  soft hyphen, direction marks and controls, and tag characters. U+2028 and U+2029 count as line ends. Combining marks
  (category Mn) don't count, so accented text asks nothing. The implementer can add blank letters such as the Hangul
  fillers U+3164 and U+115F.
- One plain line, tabs included, asks nothing.
- When the shell asked for bracketed paste, which tells a shell that text was pasted and not typed, the text goes to it
  that way.

### The paste question

- The question is a card inside the terminal, as design §4 draws it. It rises from the bottom edge, and the output above
  it stays in view.
- Its title is "Paste 2 lines into your shell?", with "1 line" in place of "2 lines" for one. A last line with no line
  end counts. With no line end, the title is "Paste this text into your shell?"
- Under the title, each of these lines shows when it applies:
  - "Each ⏎ is a line end, which can run the line before it."
  - "Marks like ⌃C are control keys, which can act as if you pressed them."
  - "E6 Code took out escape characters, which can control your terminal."
  - "This text has hidden characters, shown as their codes."
- It shows the text as it will be sent, with each line end, control key and hidden character made visible.
- Its buttons are **Paste** and **Cancel**. The focus starts on **Cancel**, so Return and Esc cancel. **Paste** takes a
  click, or Tab and then Return or Space.
- While the question shows, the keys go to it, and ⌘V and drops do nothing. After either button, the keyboard is back in
  the shell.
- When the shell ends while the question shows, the question closes and nothing is sent. The same happens when you leave
  the task's screen (a proposal).
- The question is never taller than the terminal. Its title and buttons always show.

### What a dropped file sends

- A dropped file sends its path as one word, which runs nothing (a proposal). The path is the full one, starting with
  `/`, so a command can't read it as an option.
- The path is written by the quoting rules of the shell that runs. Each file of a drop with several files is a word of
  its own.
- For a shell whose quoting rules E6 Code doesn't know, a name that holds a quote or a backslash asks first.
- A name that holds a line end asks first, and the question shows the line end.

### A paste that is too large

- A paste of more than 64 KiB gets no question and sends nothing. A line takes the question's place: "That's too much
  to paste at once, so nothing went to your shell. Paste it in smaller parts." It goes at the next key, the next paste,
  or when the keyboard leaves the shell.
- The card refuses such a paste before it shows any question. The part of E6 Code that runs the shell also counts the
  bytes of each input request, as sent after the escapes are removed. It refuses a larger request whole and never cuts
  one short.

### Scrolling

- Scrolling over the terminal moves its output. At the top or the end of the output it moves the page, and over the
  card's header it always does.
- Going into the shell scrolls the page until the card's header and the cursor's line are in view, clear of the message
  field.

### What a program can't do through the card

Text from a program is shown in the card and does nothing else. This holds for files that an agent wrote, when the user
prints them.

- It can't write or read the clipboard. Only ⌘C and ⌘V use it.
- It can't open a link, a file or an app. An address shows as text, which the user can copy. It can't be clicked.
- It can't change the window's title, the task's title or any other name on the screen.
- It can't make a sound or send a notification.
- It can't make E6 Code save a file.
- It can't make the terminal type anything into the shell, except the standard answers about the terminal itself, such
  as the cursor's position. No answer holds text that a program printed.

### When it ends

| What happens | What the card shows or does |
|---|---|
| the shell ends, for example after `exit` | "Shell ended" and **Restart** |
| the shell can't start | the same, and a line with the reason |
| the folder is gone | "Folder not found". **Open in Terminal** and **Restart** are off, and no shell starts |
| **Remove from E6 Code…** for the repository | off while a program runs in one of its shells, with its reason. Otherwise the shells end |
| E6 Code quits | every shell ends |

- **Restart** starts a new shell in the task's folder. The earlier output stays above it. Only **Restart** starts an
  ended shell again, so a click or Return elsewhere on the card starts nothing.
- The reason on **Remove from E6 Code…** reads "Stop the programs in factory-app's shells first". When tasks hold it
  off too, it reads "Stop factory-app's tasks and the programs in its shells first".
- A shell that already runs when its folder goes stays until it ends, as in Terminal. Then the card reads
  "Folder not found".
- When a shell ends, the programs that it started end too, as when the user closes a Terminal window. A program that the
  user set to go on, for example with `nohup`, goes on.
- When a program still runs in a shell, quitting or closing the window asks first. When tasks run too, it is one
  question and not two. The question never names the program. It says that the shell's output in E6 Code is lost. A
  shell that only waits for a command doesn't ask.
- After a new start, no shell runs and each card starts empty.

### Open in Terminal

- It opens a new window of the macOS Terminal app, with its shell in the task's folder. E6 Code runs
  nothing else there and passes nothing of its own to it.
- macOS asks for no new permission for it.
- It works before the card's shell starts and after it ends.

### Keyboard and VoiceOver

- The card is one stop in the Tab order. Return on it goes into the card. When the shell has ended, **Restart** is the
  next stop, and Return on the card starts nothing.
- Inside, Tab, Esc and every ⌃ key go to the shell, apart from the two that leave it. ⌃Tab goes to the next control and
  ⌃⇧Tab to the one before (a proposal). The card says so to the eye and to VoiceOver.
- The app's ⌘ shortcuts work inside, apart from ⌘. which does nothing there. Someone who presses it to interrupt a
  program doesn't stop the agent by mistake. **Stop**, clicked on the screen or in the menu, still works.
- With BD-014 in the app, a request or a question from an agent that arrives doesn't take the keyboard from the shell.
  Nothing typed in the shell answers it.
- VoiceOver reads "Your shell", the whole path and the shell's state. Inside, it can read the output
  line by line and the line that is being typed.
- Output that arrives while the keyboard is outside the shell isn't spoken. The end of the shell is spoken, politely and
  once.
- The paste question reads as a dialog: its title and lines, then **Cancel**. Its marks read as words, such as "line
  end" and "control C". The line for a paste that is too large is announced politely, once.

## What the app guarantees

- **Only you type.** Only what the user types, pastes or drops on the card that has the keyboard reaches the shell,
  apart from the standard answers above. No text from an agent, a tool, a task, a repository file, an event or a web
  page is sent to it, and none of these starts it. The keyboard never moves into the shell by itself.
- **What that rests on.** E6 Code can't tell a key that the user pressed from script that runs in the same window. So no
  text from an agent, a repository, a tool or the web ever runs as script in a window that can send shell input. The
  pinned content rules of the release, no remote content and plain-text events (R-IPC-1, R-IPC-2 and R-EVT-2 of
  Security's threat model) hold that.
- **The right shell.** Each shell that E6 Code starts has an identity that E6 Code issues. Input goes to that shell of
  that task only while it runs. An identity of an ended or restarted shell, of another task or that was never issued
  does nothing.
- **Only the card's window.** Only E6 Code's own page, in the window that holds the card, can start, type into, size or
  end a shell. No remote page and no other window can.
- **The terminal stays with the shell.** No other program that E6 Code starts, such as an agent run, a setup script or
  git, gets the shell's terminal open.
- **The window asks for little.** For the shell it can ask to start a task's shell, send it input, give it the card's
  size and end it. It never names the program, the folder or the variables. These requests are on the permission list of
  ENG-444.
- **Your rights.** A command that the user runs here runs with the user's rights, outside every limit that holds an
  agent. That includes code that an agent wrote. What the user's start-up files and tools do in a folder, they do here
  too. E6 Code's yes for file filters (BD-012) covers only E6 Code's own git commands.
- **Not an agent run.** A shell has no turn, step or checkpoint of its own, and doesn't count for BD-013's rule of one
  coding tool at a time. It takes no place under the parallel limit,
  doesn't make the repository folder busy, and raises no badge, **Needs you** item or alert.
- **Agents aren't told.** Nothing typed or printed in the shell enters the task's history, and E6 Code gives none of it
  to an agent.
- **Output stays private.** It can hold secrets. E6 Code keeps the last 10,000 lines of each shell, only
  in memory and only while the app runs. None of it goes into a file of E6 Code's, a log, a crash report or an error
  message, or over the network. The shell writes its own history file as it does in Terminal.
- **Signals.** The shell and its programs start with normal signal settings (ENG-445).
- **Nothing left over.** When E6 Code closes for any reason, its shells end as closed Terminal windows do.
- **The window stays usable** while a program prints without pause.
- **Targets** are at least 24 × 24 px.

## What later slices may rely on

- **BD-019:** a shell never causes an alert.

## Changes to earlier slices

- **BD-002 and BD-013:** quitting and closing the window also ask when a program runs in a shell.
- **BD-006 and BD-011:** **Remove from E6 Code…** is also off while a program runs in a shell of the repository's tasks.
  Removing a repository ends its other shells.
- **BD-013:** the task's screen gains the card. While the keyboard is in a shell, ⌘. does nothing.
- **Keys of the whole app:** the shell is the one place that keeps Tab and Esc. Inside it they go to the shell, ⌃Tab and
  ⌃⇧Tab leave it (a proposal), and ⌘. does nothing. Design §3 and §8 already say so.
- **BD-001:** no new stored data.

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use a stand-in shell, a stand-in home folder, stand-in tools
and temporary repositories. They never run the user's start-up files.

1. (test) A task with a folder has the card with its path, in each of its states. A worktree task has no card before its
   worktree is made.
2. (test) The shell of a worktree task starts in the worktree, and that of a repository folder task in the repository
   folder. A repository folder whose name holds a space, a quote and `$(touch mark)` is the start folder as it is, and
   no `mark` file appears.
3. (test) Opening a task starts no shell. A click in the card starts one, and so does Return on the card.
4. (test) A stand-in shell reports its variables. They are the basic variables, the terminal setting and the cleaned
   folder list. A variable planted in E6 Code's environment isn't there, and neither is one that a run gets.
5. (test) A stand-in shell reports its input. It gets nothing until the user types or pastes, then exactly that, as the
   paste rules change it. It gets nothing while a stand-in agent prints commands. With BD-014 in the app, it gets
   nothing while the agent asks a question either, and the slice that merges later adds that test.
6. (test) The permission list holds the shell's requests. None of them takes a program, a folder or
   variables. It also lists the one window that holds them. When the shell has a window or web view
   of its own, only that one is listed.
7. (test) ⌃C ends a stand-in program and the shell stays. The program reports that every signal has its default setting.
8. (test) A stand-in program sends the codes that write and read the clipboard, open a link, set the title, ring the
   bell, send a notification and save a file. The clipboard, the names and the files stay as they were, and nothing
   opens or sounds.
9. (test) A stand-in program asks the terminal to report a title and other text that it set before. The shell gets no
   such text. It does get the cursor's position when a program asks for it.
10. (test) The shell learns the card's size, and the new size after the window changes.
11. (test) **Stop**, Finished and Failed leave a shell running. With BD-017 in the app, **Go back** does too, and the
    slice that merges later adds that test.
12. (test) A shell and its output are still there after the user opens another task and comes back.
13. (test) With as many tasks running as the limit allows, a shell starts. A shell in the repository folder doesn't make
    a queued task wait.
14. (test) After `exit`, and when the shell can't start, the card reads "Shell ended" with **Restart**. **Restart**
    starts a new shell in the task's folder, with the earlier output above it. A click elsewhere on the card starts
    nothing.
15. (test) With the folder gone, the card reads "Folder not found", **Open in Terminal** and **Restart** are off, and no
    shell starts. A shell that already runs stays until it ends.
16. (test) Quitting or closing the window while a stand-in program runs in a shell asks first. **Cancel** keeps it. The
    other button ends the shell and the program, and quits. A shell that waits for a command doesn't ask, and with a
    running task there is one question.
17. (test) **Remove from E6 Code…** is off while a stand-in program runs in a shell of one of that repository's tasks.
    With its shells only waiting for a command, it works, and
    they end. The reason reads as above, with and without running tasks.
18. (test) After the app's process is killed, the stand-in shell is gone.
19. (test) After a stand-in shell prints a marked line, the mark is in no file that E6 Code wrote and in no log. After a
    new start, the card is empty.
20. (test) After a program prints 20,000 lines, the last 10,000 can be scrolled to.
21. (test) While a stand-in program prints without pause, the window stays usable and **Stop** ends the task's run.
22. (test) ⌘C copies the selected text and ⌘V pastes. Inside the shell, Tab reaches the program, ⌃Tab and ⌃⇧Tab leave,
    and ⌘. stops nothing. With BD-014 in the app, a request from an agent that arrives leaves the keyboard in the shell,
    and keys typed there answer nothing. The slice that merges later adds that test.
23. (test) The user types a marked line in the shell, and a program prints another. Neither is in the task's history,
    and neither is in anything that the stand-in agent gets, in this turn or a later one.
24. (test) While a stand-in program runs in the shell of a finished task, the task stays Finished and no badge appears.
    With BD-014 in the app, **Needs you** gets no item, and the slice that merges later adds that test.
25. (live) With E6 Code opened from Finder, a tool that the user's Terminal has is found in the card's shell.
26. (live) **Open in Terminal** opens a Terminal window in the task's folder, also with the folder name of criterion 2,
    and macOS asks for no permission.
27. (live) The pull request has screenshots of the card at 1440 × 900 in dark and in light, with all 16 terminal
    colours, and at 600 × 400.
28. (live) VoiceOver reads the card and its lines as above, and the way out of the shell.
29. (test) With a stand-in shell, input under the identity of an ended shell, of a restarted one, of another task's and
    under a made-up one reaches no shell.
30. (test) A stand-in agent's text with line ends and control codes, shown in the task, never reaches the shell.
31. (test) A paste and a drop on a card with no running shell start nothing and send nothing, and a drag shows no ring.
32. (test) With bracketed paste asked for, a paste of one line with the text `a`, the code that ends a bracketed paste
    and `b` gives the stand-in shell no escape character. It asks nothing, and `a[201~b` arrives as bracketed paste. An
    escape together with a line end asks, shows the text without the escape and shows the line about escapes.
33. (test) A paste of two lines asks first and shows the line end. **Cancel** is the default and sends nothing. A paste
    of one line with a zero-width character, a direction control, DEL or U+009B also asks and marks it. U+2028 counts as
    a line end. One plain line, also with a tab or with combining accents, asks nothing.
34. (test) Dropped text and a dropped file follow criteria 32 and 33. A two-line text dropped on a card that doesn't
    have the keyboard still asks, and **Cancel** sends nothing. A dropped file whose name holds a space, a quote, a
    backslash and `$(touch mark)` arrives as one word that starts with `/`, and no `mark` file appears after Return (a
    proposal). Two dropped files arrive as two words. A name with a line end asks and shows it. With a stand-in shell
    whose quoting rules E6 Code doesn't know, a name with a quote or a backslash asks.
35. (test) A paste of more than 64 KiB shows no question, sends nothing and shows the line.
36. (test) A stand-in agent, a setup script and a git command list their open files. The shell's terminal isn't among
    them.
37. (live) QA checks whether a command of an agent, inside its limits, can open the shell's terminal and read from it,
    push input into it, change its modes or write to it. If it can only write, the decision record says so. If it can do
    more, the agent's limits are changed so that it can't, and QA runs the check again. The check also covers writing
    codes that ask the terminal for an answer. The answers are the standard ones, with no text that a program printed.
38. (test) Scrolling over the terminal passes to the page at the ends of the output, and going into the shell brings the
    card's header and the cursor's line into view.
39. (live) The cursor doesn't blink and keeps its colour when a program asks to change it. Bold text shows heavier, not
    brighter.
40. (test) The card, its hints, its rows, the paste question and the line for a paste that is too large read as design
    §4, "Your shell, phase 3 words", gives them. The quit question and the **Remove** line read as design §4 gives them
    under "Phase 3 build" and the repository's menu.
41. (test) An input request larger than 64 KiB that doesn't come through the card's paste check reaches no shell, not
    even in part.
42. (test) While the question shows, keys go to it, and ⌘V and drops do nothing. When the shell ends, or when the user
    leaves the task's screen (a proposal), it closes and nothing is sent. In the terminal at 600 × 400, its title and
    buttons show.

As the clean-room rules require, each new test is committed failing before the code that makes it pass, and
`docs/provenance/BD-018.md` exists with the implementer's part filled in.

## Choices for the implementer to propose

Record these in `docs/decisions/` under the next free number, with a short reason each. The maintainer approves them in
review.

- What draws the shell's output and reads its control codes.
- How input and output travel between the window and the shell. The permission to send input is given to a whole window,
  not to a part of a page. So the choice is between two. The shell gets a window or web view of its own, which shows no
  agent, repository, tool or web text, and only that one holds the shell's requests on the permission list (Security
  prefers this one). Or the shell stays in the task's window. Then the record names R-IPC-1, R-IPC-2 and R-EVT-2 as the
  boundary, with the tests that prove each. It also says that every later kind of text shown in that window, such as
  pull request text in a later phase, follows the same plain-text rule. A change that adds remote content or rich text
  to that window reopens the choice for Security. Security reviews the record.
- How a shell and its programs are found and ended.
- How **Open in Terminal** opens the folder.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

| What | Where it comes |
|---|---|
| Several shells for one task, tabs or split views | later |
| A shell outside a task, for example on the **Code** place | later |
| Choosing the shell, the terminal app or the text size | later |
| Searching the shell's output, or keeping it between runs | later |
| Opening an address or a file from the output | later |
