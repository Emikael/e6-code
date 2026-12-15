# BD-009: coding tools on this Mac

Version 3.3, final (2026-12-14). Only Claude Code and Codex are ever started. E6 Code also judges the folder where it
finds a tool's name. Either Google program counts as Gemini, and a program with the same name counts. Version 3.3 blocks
a program reached through a link in a folder that another user can change, and names two limits of the judgement. Spec:
[Core flows](../SPEC.md#core-flows-release-1) 7, feature AGT-2 (coding tools signed in with the user's accounts).
Design: [direction A](../design/DIRECTION.md) §4 ("Phase 3 build": "Settings › Coding tools" and the Coding tools
states, and screen 5b), §6 (Tool chip, Settings · section list) and §8 (accessibility). Feature: which coding tools are
on this Mac.

## Goal

E6 Code knows which of five coding tools are on this Mac, and whether Claude Code and Codex are signed in. Settings
shows it, and later slices build on it. Finding the tools starts no agent. Where this description and the design
disagree, this description wins. Tell the Manager.

This slice builds on BD-005. It works with no repository in the app.

## The five tools

E6 Code finds all five. In phase 3 it runs only Claude Code and Codex. It never starts Gemini, Grok or OpenCode: it
finds them by their program files alone. Each fact comes from the tool's own public pages, read on 2026-12-12.

| Tool | **Get** opens | What E6 Code asks it | The tool's own sign-in |
|---|---|---|---|
| Claude Code | [Set up](https://code.claude.com/docs/en/setup) | Its version, and a status check that ends with 0 when signed in and 1 when not ([CLI reference](https://code.claude.com/docs/en/cli-reference)) | A sign-in command that opens the browser ([Authentication](https://code.claude.com/docs/en/authentication)) |
| Codex | [Codex CLI](https://learn.chatgpt.com/docs/codex/cli) | Its version, and a status check that ends with 0 when signed in. Its signed-out answer isn't documented ([Commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli)) | A sign-in command that opens the browser ([Authentication](https://learn.chatgpt.com/docs/auth)) |
| Gemini | [Antigravity CLI](https://antigravity.google/docs/getting-started/?tab=cli) | Nothing | Not offered in phase 3 |
| Grok | [Grok Build](https://docs.grok.com/build/overview) | Nothing | Not offered in phase 3 |
| OpenCode | [Docs](https://opencode.ai/docs/) | Nothing | Not offered in phase 3 |

Gemini is found when the Antigravity program or the [Gemini CLI](https://geminicli.com/docs/get-started/installation/)
program is there. **Get** opens the Antigravity page, because Google stopped serving some accounts in Gemini CLI
([Google's post](https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/)).

## What the user sees

### Finding a tool

- **Found** means that the tool's program is on this Mac and can be run, installed in any way its install page
  describes. E6 Code doesn't run the tool to decide this.
- A tool is found when E6 Code is opened from Finder or the Dock too, not only from a Terminal.
- To know where to look, E6 Code asks the user's login shell for its list of folders, and takes nothing else from it.
  If macOS doesn't list that shell as a login shell, E6 Code asks zsh.
- The shell starts in a folder of E6 Code's own, with nothing typed into it. Text that its start-up files print isn't
  taken as part of the answer.
- After 5 seconds E6 Code ends the shell and what it started. It then looks only in the folders that the install pages
  name. That list is part of E6 Code and never comes from a page's text or a repository.
- E6 Code skips entries that are empty or aren't full paths, and entries inside an added repository, a worktree or
  E6 Code's own folders.
- With two copies of a tool, the one that a new Terminal window would start counts.
- Each look settles one program for each tool: its full location after links are followed. The version, the sign-in
  check, **Sign in** and a later run all use that program.
- A different program with the same name counts as found. This slice accepts that.

### Programs that another user can change

- E6 Code doesn't run a program that another user of this Mac can change. It judges the program's file and every folder
  from `/` down to it. It judges them after links are followed. It also judges, from `/` down, the folder where it found
  the tool's name, because a link in that folder could be pointed somewhere else. A tool found in a folder that another
  user can change, or in a folder outside the cleaned folder list, is treated like a program that another user can
  change.
- A program can be a script that names the program that runs it, its interpreter. E6 Code judges the interpreter's file
  and its folders in the same way. That holds when the script names it by full path, and when E6 Code finds it through
  the folder list. When a script names its interpreter through a link, E6 Code judges the link's folder in the same way,
  from `/` down.
- Another user is any account except the user's own and the administrator account of macOS (root). The accounts that
  macOS makes for itself count as other users.
- A file or a folder counts as one that another user can change when one of these is true:
  - Another user owns it.
  - Every account may write to it.
  - Its group may write to it, and another user belongs to the group. Membership is what macOS answers when E6 Code
    asks about each account. It counts an account's main group and groups inside groups. The group's list of members
    isn't enough.
  - An entry in its access control list (extra permissions for named accounts or groups) lets anyone but the user write
    to it, add or delete what is in it, or change its permissions or its owner.
- When E6 Code can't tell, it counts. That holds for an access control list that it can't read, a group whose members it
  can't work out, and accounts from a directory service that it can't list.
- E6 Code reads all of this again each time it judges. A run that has started keeps its folder list.
- The **cleaned folder list** is the only folder list that E6 Code hands on. It has no skipped entry and no folder that
  another user can change, judged from `/` down. E6 Code still searches such a folder, so a tool there is found and
  reads "Found" with the reason.
- A script can find its interpreter through the folder list. When the cleaned folder list has no interpreter for it, the
  tool shows no version and its check can't start.
- E6 Code judges again right before each start: the version question, the check, **Sign in** and a later run. It judges
  the folders in its list again too, without asking the shell again. A program that fails then isn't started, and its
  row reads "Found" with the reason.

### Version and signed in

These are for Claude Code and Codex only.

- **Version** is what the tool answers when asked for its version. E6 Code keeps only a version number of a short, fixed
  shape and drops the rest. With no such answer, the tool is still found and shows no version.
- **Signed in** has three answers. E6 Code reads only how the check ended, never what it printed.
  - **signed in:** the check ended with 0.
  - **not signed in:** the check ended with 1. For Codex this isn't documented, so QA confirms it (criterion 26).
  - **can't tell:** the check didn't start, didn't finish or ended in any other way.
- E6 Code doesn't use keys or cloud provider settings that are set in a Terminal. A user who signs in only that way may
  read "Signed out".

### When the app looks

- At start without delaying the window, and when the user presses **Check again**.
- Also when the window gets focus and each time Settings opens. The design names only the first two. The other two show
  a change that the user made in a Terminal, without a button.
- One look runs at a time. A new reason to look during a look starts no second one.
- Focus starts no look within 10 seconds of the end of the last one.
- A row with no result yet reads "Checking…", when the answer takes more than half a second.
- In a look that the app starts itself, a row that has a result keeps it. After **Check again**, each row reads
  "Checking…" until its new answer arrives.
- Claude Code and Codex are each asked on their own. After 10 seconds E6 Code gives up on a tool and ends what it
  started. The tool stays found, with no version or with "can't tell".

### Settings, Coding tools

- Settings gains a section, **Coding tools**, between Appearance and Keyboard shortcuts. Choosing it in the section list
  brings it into view and marks it, like the other two.
- It has five rows, in the order of the table above, and one **Check again** button. All five rows always show.
- Each row has one status chip and at most one action:

  | Tool | State | Chip | Action |
  |---|---|---|---|
  | Claude Code, Codex | found and signed in | "Ready" | none |
  | Claude Code, Codex | found, not signed in | "Signed out" | **Sign in** |
  | Claude Code, Codex | found, can't tell | "Found" | none |
  | Claude Code, Codex | found, another user can change it | "Found", with that reason | none |
  | Gemini, Grok, OpenCode | found | "Found · can't run yet" | none |
  | any | not found | "Not found" | **Get** and the tool's name |

- A Claude Code or Codex row also shows the version, when known. A state always has words and an icon, never colour
  alone.
- A "Signed out" row also says, in a short line, that E6 Code doesn't use keys set in a Terminal.
- **Get** opens the tool's page from the table in the default browser. E6 Code installs nothing.
- The rows follow later looks while Settings stays open.
- The section holds down to the minimum window size, with nothing cut off.

### Sign in

- **Sign in** opens a Terminal window that runs the tool's own sign-in, started in the home folder. macOS asks for no
  new permission for it.
- The command is fixed for each tool and starts the program that the look settled. No text from a page, a repository or
  a tool's answer goes into it.
- The sign-in command gets the cleaned folder list, not the list that the Terminal window's shell has by then.
- A file that E6 Code makes to open the window is for the user alone, and its name can't be guessed. Apart from the
  cleaned folder list, it holds nothing from E6 Code's environment. E6 Code removes it at the next look, or when the app
  starts or quits.
- E6 Code doesn't watch the window or read from it. The next look shows the result.
- E6 Code never asks for, sees or keeps a password, key or token.

## What the app guarantees

- **No agent run.** A look starts only Claude Code and Codex, and only to ask their version and make the documented
  check. It sends no prompt and starts no conversation, sign-in, install or update. Nothing in this slice starts Gemini,
  Grok or OpenCode.
- **A clean start.** A tool starts in a folder of E6 Code's own, with nothing typed into it. It gets only the basic
  variables that a program needs and the cleaned folder list, and nothing else from E6 Code.
- **The tool's files are its own.** E6 Code never opens, copies or changes a tool's credential files, settings or
  Keychain items, and writes nothing where the tool keeps them. A tool may read and write its own files when asked.
- **Nothing kept from an answer.** E6 Code takes only the version number and how the check ended. An account name,
  email, plan, key or token in an answer isn't shown, spoken, logged or stored.
- **Only the folder list from the shell.** No key, token, proxy setting or other variable. The list isn't logged.
- **Nothing from a repository runs.** A look runs no program that lies in an added repository or a worktree, or that is
  found only relative to the current folder.
- **Limit of the judgement.** E6 Code judges what "Programs that another user can change" names. It doesn't judge what a
  tool itself loads or starts later. The rule for links covers the link where E6 Code finds a tool's name and the link
  that a script names as its interpreter. It doesn't cover a link further down a chain of links. Another user who can
  change the folder of such a link can point it at another program. E6 Code still judges that program before it starts
  it, and starts it with E6 Code's own words. A script can also name a renamed copy of `env`, the system program that
  finds another program by name, as its interpreter. The look then waits for that tool until the time limit, and the
  tool's signed-in answer is "can't tell".
- **Nothing left running.** When a look ends, every process in the process groups that E6 Code started has ended. A
  process that deliberately detaches itself can outlive the look.
- **Network.** A look makes no network request of E6 Code's own. A tool's check and the shell's start-up files may.
- **Nothing new stored.** Results are kept only while the app runs.
- **The window stays usable** during a look, and a slow or failing tool doesn't hold up the others.
- **Keyboard and VoiceOver.** Every button works without a pointer. A row reads the tool's name, its chip, its version
  when it has one, and its reason or line. A button's spoken name has the tool's name ("Sign in to Codex"). Targets are
  at least 24 × 24 px.

## What later slices may rely on

BD-010 (agents and screen 5b), BD-011 (dispatch) and BD-013 (running a tool) get this from the slice:

- For each of the five tools: whether it is found, and whether E6 Code can run it. If not, why: not in this phase, or
  another user can change the program.
- For Claude Code and Codex also: the version when known, and signed in, not signed in, can't tell or still checking.
- An agent may use a tool that reads "Found" because its sign-in can't be told (design §4). A run that then fails on
  sign-in is BD-013's to show. An agent may not use a tool that E6 Code can't run.
- The answers change while the app runs, and a screen that shows them follows.
- A later slice can ask for a new look and wait for it, for example before a run.
- **Get** and **Sign in** work from any screen, as they do in Settings.
- A screen can open Settings at one tool's row. Dispatch's "Set up" needs this.
- The program that a run starts is the one the answers are about.
- A run gets the cleaned folder list. It is judged right before it starts, as under "Programs that another user can
  change". A run that fails then doesn't start, and BD-013 shows the reason.

It doesn't get these:

- **A promise.** "Signed in" is what the tool said at the last look. A run can still fail to sign in.
- **Other meanings.** "Can't tell" isn't "not signed in", and "still checking" isn't "not found".
- **More facts.** No model list, plan, usage or account, and no way to run a tool. The decision on running coding tools,
  made before BD-013, covers running.

## Changes to earlier slices

- **BD-005:** Settings holds three sections, in this order: Appearance, Coding tools, Keyboard shortcuts. Its rule that
  no other section appears, its criterion 11 and that test change to match. Later slices add General before Coding
  tools, Alerts after it, and an Agents section (BD-010).

## Acceptance criteria

Each criterion says whether a test proves it (test) or someone checks it in the running app (live). For a live
criterion, the pull request says how it was tried. Tests use stand-in programs and never run the user's tools. Only QA
runs the real tools. For the live criteria, QA may use the maintainer's signed-in Claude Code and Codex, as the
maintainer allowed on 2026-12-13. Nobody signs the maintainer's tools in or out for a check.

The stand-in's signed-out answer for Codex is written from the public pages, and is unconfirmed until criterion 26. If
QA records another ending, criterion 3 changes. Tell the Manager.

1. (test) With none, some and all of the five tools installed, the section shows five rows in order, each with the chip
   and action from the table above.
2. (test) A Claude Code or Codex whose version question fails or never answers is still found, with no version. An
   answer that isn't a version number shows no version.
3. (test) For Claude Code and Codex, a check that ends with 0 gives "Ready", and with 1 gives "Signed out". A check that
   can't start, ends any other way or reaches the time limit gives "Found".
4. (test) A found Gemini, Grok or OpenCode reads "Found · can't run yet", has no button and no version, and is never
   started. The Antigravity program alone makes Gemini found, and so does the Gemini CLI program alone.
5. (test) Stand-ins that record their runs see only the version question and the documented check for Claude Code and
   Codex, with no input, from a folder outside every repository, and without E6 Code's own variables. The stand-ins for
   the other three record no run.
6. (test) With stand-in credential and settings files made unreadable, the rows are the same, and the files are
   unchanged.
7. (test) A program with a tool's name inside an added repository is neither counted nor run. The same holds for a
   worktree. The slice that merges second, of this one and BD-012, tests that.
8. (test) When a tool's answer holds an email address and a key, neither appears on screen, in a spoken label, in a log,
   in an error message or in stored data.
9. (test) With one tool slow, the others show their results. The slow row reads "Checking…" after half a second. After
   10 seconds it has given up, and every process in the group that the app started has ended.
10. (test) The app looks at start, and the window shows before that look ends. A tool that is installed, removed, signed
    in or signed out shows so after a later focus, after Settings opens or after **Check again**, without a restart.
11. (test) A row keeps its result during a look that the app starts itself, and reads "Checking…" after **Check again**.
    No two looks run at once.
12. (test) **Get** opens the tool's page from the table and does nothing else. For Gemini that is the Antigravity page.
13. (test) **Sign in** runs the tool's own sign-in with the settled program, also when its location holds spaces or
    quotes. The file made for it is for the user alone and is gone after the next look. E6 Code asks for no password,
    key or token. The sign-in gets the cleaned folder list, also when the Terminal window's shell has a folder that
    others can change in its own list.
14. (test) Settings can be opened at one tool's row, which is then in view and has keyboard focus.
15. (test) Settings holds the three sections in order, and BD-005's test is changed to match.
16. (test) The rows and buttons work from the keyboard and have the spoken names described above.
17. (live) Each tool that is installed as its page describes is found when E6 Code is opened from Finder. The version of
    Claude Code and Codex is that of the copy that a new Terminal window starts.
18. (live) With Claude Code and Codex signed in, both rows read "Ready", and no macOS prompt appears during a look.
19. (live) A look adds no conversation to any tool's history, and E6 Code sends no network request of its own for it.
20. (live) The pull request has screenshots of the section at 1440 × 900 in dark and in light, below 1120 px, and at the
    minimum size, with a ready row, a signed out row, a not found row and a "can't run yet" row. The screenshots may use
    stand-in tools.
21. (live) VoiceOver reads the rows as above.
22. (test) With a shell whose start-up files print text, are slow or never end, the look still finishes. After 5 seconds
    the shell is ended. Skipped entries are never searched, and no other variable reaches a tool or a log.
23. (test) A program that another user can change reads "Found" with that reason, is never run, and later slices get
    that E6 Code can't run it. The same holds for a program in a safe folder under a folder that others can change. A
    program or interpreter reached through a link in a folder that others can change reads "Found" with that reason and
    is never run. A link to a file that others can change, or to a place under a folder that they can change, is never
    run. A folder that others can change holds a planted interpreter early in the list. A script that finds its
    interpreter through the list never runs the planted one, and no tool gets that folder in its list. A script that
    names, by full path, an interpreter that others can change reads "Found" with the reason. A program that becomes
    changeable after a look isn't started by the next **Sign in**. A group's right to write counts when another user
    belongs to the group, and doesn't count otherwise. In each of these cases the program reads "Found" with the reason
    and doesn't start: a second account belongs to the group only as its main group. An access control list entry lets
    another user write to a folder that others otherwise can't write to. Every account may write to a folder. Another
    user owns a file. macOS can't answer who belongs to the group. A script finds, through the list, an interpreter file
    in a safe folder, and a group with another user may write to the file. A test may stand in for what macOS answers
    about accounts.
24. (test) A "Signed out" row says that keys set in a Terminal aren't used.
25. (live) With a stand-in tool that reads signed out, **Sign in** opens a Terminal window that runs it, and macOS asks
    for no permission.
26. (live) On a scratch setup with no account, QA records how Codex's status check ends when signed out, and the row
    reads "Signed out". The record is in the pull request and holds no account details.
27. Each new test was committed failing, before the code that makes it pass, as the clean-room rules require.
28. `docs/provenance/BD-009.md` exists, with the implementer's part filled in.

## Choices for the implementer to propose

Propose these in a decision record in `docs/decisions/`, under the next free number, with a short reason for each. The
maintainer approves them in review.

- How a tool's program is found, and how the folder list is read from the shell.
- How E6 Code tells that another user can change a file or a folder.
- How a tool is run, which basic variables it gets, and how it is ended.
- How the Terminal window is opened for **Sign in**.
- Where the version sits in a row, how the section lays out, and the words of the reason and the line.

Each choice must pass the licence policy. Prefer tools that are widely used and well documented.

## Not in this slice

- Screen 5b, agents and the roster (BD-010).
- Running a tool, choosing a model (BD-013 and later).
- Starting Gemini, Grok or OpenCode, or checking their sign-in.
- Installing, updating or signing out a tool.
- Usage, quota and account details.
- Choosing a tool's program by hand.
