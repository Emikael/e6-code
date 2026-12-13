# 0011: Coding tools on this Mac

Status: proposed, for the maintainer's review. Task ENG-432, part A, for
[BD-009](../behaviour/BD-009-coding-tools.md) version 3.2, on `main` at `239a7bf`.

Part A builds the look in the Rust core: finding the five tools, judging who else can change them, and asking Claude
Code and Codex their version and sign-in. It adds no dependency and changes no screen. Part B adds the Settings section,
**Get** and **Sign in**, and proposes the two choices that are theirs (below). The code is in
`src-tauri/src/coding_tools/`.

## Choices

| Choice | Proposal | Reason | Rejected alternative |
|---|---|---|---|
| How a tool's program is found, and how the folder list is read from the shell | **The shell:** the login shell that the user's account names, when `/etc/shells` lists it on a whole line, else `/bin/zsh`. It is judged as a program is, isn't started when it fails, and is started at the real path that was judged. It starts as `-i -l -c` with a one-line script that prints `$PATH` between two marks of 32 random hex digits (`arc4random_buf`), in E6 Code's empty folder, with no input, the basic variables and `PATH=/usr/bin:/bin:/usr/sbin:/sbin` (only its folders that no other user can change). Only the text between the first two marks is taken, and only when it is not empty and holds no line end or NUL. After 5 seconds the shell and its group are ended and the fallback folders are searched. **The list:** entries that are empty, aren't full paths, can't be followed, or lie inside a skipped folder are dropped: by path, before or after links are followed, or because the entry or a folder above it has the device and file number of a skipped folder (macOS shows the data volume at `/System/Volumes/Data` too, without a link). So are a folder whose real path holds `:`, which a tool's `PATH` would split in two, and a second copy of a folder. **The program:** in list order, the first folder that holds one of the tool's names, as a file that `access(2)` says the user can run, after links are followed (`realpath(3)`). Gemini's names are `agy`, then `gemini`. | A new Terminal window starts an interactive login shell, so this list is the one it has, and the first copy in it is the one that window starts. Marks that start-up files can't guess keep their printed text out of the answer. | Reading the user's start-up files: E6 Code would have to understand each shell's language. `path_helper` alone: misses the folders that start-up files add, such as npm's. A non-interactive shell: skips `.zshrc`, where installers add folders. |
| Which folders are searched when the shell gives no answer | `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin`, fixed in `login_shell::FALLBACK`. | Claude Code's and Antigravity's pages name `~/.local/bin`. The others aren't named on the pages but are where the installers that the pages name put programs: Homebrew on Apple silicon and on Intel, and MacPorts. | Folders of npm or of a version manager: they differ from Mac to Mac and are set up by start-up files, which the shell already read. |
| How E6 Code tells that another user can change a file or a folder | The program, after links are followed, and every folder from `/` down to it are judged. One counts as changeable when another user owns it, everyone may write to it, its group may write to it and has another member, or an `allow` entry of its access list (`acl_get_file` and `acl_to_text`, on the path after links are followed) gives another user, or a group with another member, `write`, `append`, `delete`, `delete_child`, `writesecurity` or `chown`. An entry only for what is made inside a folder (`only_inherit`) doesn't count. Another user is any account but the user's own and root; macOS's own accounts count, as the Manager ruled. Group members are found by asking the membership check (`mbr_check_membership`) for every account that `getpwent` lists, listed again at each judgement. When the list can't be read (`getpwent` gives null with `errno` set), or leaves out the user's own account, or the check can't answer for an account, the answer is "can't tell". E6 Code starts the shell and each tool at the real path that the judgement right before the start gave, so a link can't be changed in between. An interpreter is started by the kernel or `env` at the path the script names; as BD-009 doesn't judge a link's own folder, that link is judged where it leads. Anything that can't be read or told counts as changeable, with the reason "can't tell". A sticky folder such as `/tmp` still counts, as everyone may add entries to it. | The rule is a pure function over the facts, so tests give made-up owners, modes and access lists without changing this Mac. The membership check counts a member whom the group's own list leaves out, such as an account whose primary group it is. | Asking `access(2)` as each account: needs root. Trusting the group's member list alone: misses primary-group members. |
| The interpreter of a script | A program whose first line (up to 512 bytes) starts with `#!` is a script. An interpreter named by a full path is judged. When it is `env`, only plain words are read: `-i`, `-`, `-u NAME`, a `NAME=value` setting of a valid name other than `PATH`, and `-S` text, which is split into more words only when it and the words after it hold no quote, backslash or `$`. The first other word is the program it starts: a name is looked up only in the cleaned folder list and judged; a full path is judged. Any other option (such as `-P` or `-C`), a `PATH=` setting, any other word holding `=`, or a relative path means the script can't start: an unknown option blocks, as it could name folders that E6 Code doesn't judge. The judgement goes one level deep: an interpreter that is itself a script is judged as a file only. | BD-009 asks for the interpreter named by full path and the one found through the list. Further levels are what the tool loads, which the description leaves out. | Following every level: a loop of scripts could hold up a look, for no case on the install pages. |
| How a tool is run, which variables it gets, and how it is ended | Through `crate::program::command`, with `env_clear`, then `HOME`, `USER`, `LOGNAME`, `TMPDIR`, `LANG` and `SHELL` from the user's account and macOS, and `PATH` set to the cleaned folder list. The folder is E6 Code's own empty one, input is empty, errors are dropped, and only the first 4096 bytes of the answer are read. The program starts in a new session (`setsid`), so it leads its own process group. E6 Code waits with `waitid(WNOWAIT)` every 20 ms until its limit, then ends the whole group with `SIGKILL`. Only an ending within the limit counts; a later one is "can't tell". `LANG` is the user's when it is a plain locale name, else `en_US.UTF-8`; `SHELL` is the shell above. | One limit for both questions keeps each tool within 10 seconds. A group ends every process the tool started, except one that leaves the group on purpose, as BD-009 allows. | A pseudo-terminal: tools would print colours and prompts. Ending only the one process: helpers would keep running. |
| How the Terminal window is opened for **Sign in** | Part B. | — | — |
| Where the version sits in a row, the layout, and the words of the reason and the line | Part B. | — | — |

## Smaller choices

- **Version:** the first word of the answer's first line that has 2 to 4 numeric parts of 1 to 9 digits, an optional
  `v` before it and an optional `-suffix` of up to 16 letters, digits or dots, at most 32 characters. `2.1.89 (Claude
  Code)` gives `2.1.89`. Nothing else of the answer is kept.
- **Sign-in check:** `claude auth status` and `codex login status`, with their answer not read. 0 is signed in, 1 is
  not, anything else, or no ending in time, is "can't tell".
- **Judging again:** the version question and the check each judge the program and the folders of the last list again
  right before they start, without asking the shell again. `Looks::before_start` does the same for a later start; part B's
  **Sign in** uses it.
- **Looks:** one at a time. A reason that comes during a look starts nothing, also **Check again**. Focus starts none
  within 10 seconds of the end of the last look. **Check again** sets every row to "Checking…"; other reasons keep the
  rows until each new result arrives. Claude Code and Codex are asked on threads of their own, so a slow one holds up
  no other row.
- **A script whose interpreter can't be found safely** is found, with no version and "can't tell", as BD-009 says.
- **Results** are kept in memory only.

## Open points

1. **Codex's version question.** Codex's public pages that BD-009 links don't document `--version`. E6 Code asks
   `codex --version` as it asks Claude Code. QA confirms it in criterion 17; if Codex answers otherwise, the row shows no
   version and this decision changes.
2. **Criterion 7, worktrees.** The look skips any folder it is given; worktrees come with BD-012, which tests that half.
3. **"Checking…" after half a second** (criterion 9) is how part B shows a row with no result; part A gives the rows.
