# 0013: A worktree per task

Status: proposed. Task ENG-435, the first pull request of [BD-012](../behaviour/BD-012-worktree-per-task.md) version
2.1 (the worktree), on `main` at `a50aa10`. The second pull request, the setup script, gets its own record.

This slice adds no crate and no npm package. It runs the git already on the Mac, found and run as decision
[0004](0004-repositories.md) says. It uses libc, a direct dependency since [0002](0002-local-data.md), for process
groups, the user's id, the Mac's start time and the lock on the data folder. It turns on the `NSLocale` feature of
objc2-foundation, a direct dependency since [0003](0003-shell.md), to compare branch names as the Mac's disk does.

The experiments ran with git 2.56.1 (Homebrew) and git 2.54.0 (Apple's), on fixture repositories in a temporary folder
under a temporary home folder. The pull request sums up their results.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How git is used | Read-only commands check the request first: `rev-parse --show-toplevel`, `rev-parse --git-common-dir` for the repository's turn (below), `check-ref-format`, `rev-parse --verify`, `for-each-ref --format=%(refname) refs/heads/` and `worktree list --porcelain -z` for the names of the repository's branches, `rev-list --objects --no-walk --missing=print <base>`, `config --show-scope -z --get-regexp` for settings included under a condition, hooks and filters, `--exec-path` for the folder of git's own programs, and, when a filter runs a command, `ls-tree -r -z --name-only <base>` and `check-attr --stdin -z --source=<base> filter` for the filters that the base's files use. Then two commands change the repository: `update-ref --no-deref refs/heads/<name> <base commit> ""`, which makes the branch only when no branch has that name, and `worktree add --quiet <folder> <name>`, into the empty folder that E6 Code just made. Every git gets 0004's `core.hooksPath=/dev/null` and `core.fsmonitor=false`, and, through `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_n` and `GIT_CONFIG_VALUE_n`: `hook.<name>.enabled=false` for each hook that the settings name, each filter command as checked, `filter.<driver>.required=true` for each filter that the base's files use and that runs a command on checkout, `submodule.recurse=false`, `worktree.useRelativePaths=false`, `maintenance.auto=false` and `gc.auto=0`. | — (the git on the Mac) | Shipped | The empty old value makes `update-ref` refuse a name that another make or the user took meanwhile, so no branch is ever moved. `--no-deref` writes the branch itself: without it, git writes through a symbolic ref at the name to its target, which can be a tag, `MERGE_HEAD` or a replace ref. `worktree add` with a branch name checks that branch out and writes no upstream. `core.hooksPath` doesn't reach a hook that the settings name: `hook.<name>.enabled=false` does, in both gits. Git splits `-c` at the first `=`, so `-c filter.a=b.smudge=` set `filter.a` and the `a=b` filter still ran; the environment form has no such split. Without `useRelativePaths=false`, the user's setting could make git write `extensions.relativeWorktrees` into the repository's settings. `check-attr --source` reads each file's attributes from the commit, as the checkout does, not from files in a folder. It gets the file names on its input, written from a thread of their own, as its manual leaves it to the caller not to hang on a full input or output. | `worktree add -b <name> <folder> <base>`: into a folder that wasn't empty it failed and left the branch, and E6 Code couldn't tell its branch from one the user made meanwhile. File names as arguments of `check-attr`: a large base could pass the system's limit on a command's length. Reading the `.gitattributes` files in E6 Code: it would copy git's rules for patterns and for which file wins. A git library crate: the user's own filters must run as in the user's checkout, with the user's git. Copying files by hand: filters and line endings would differ. |
| How E6 Code knows that it made the worktrees folder | `E6CodeWorktrees` in the home folder, or `E6CodeWorktrees-dev` for development builds, made with mode `0700`, with an empty file `.e6code-worktrees` in it, made only if it isn't there, mode `0600`. Before each make, the folder counts as E6 Code's only when it is a folder and not a link, the user owns it, its mode is exactly `0700`, and the mark is a file. Otherwise the make is refused: "The worktrees folder in the home folder isn't one that E6 Code made". A home folder whose path holds a space is refused before that. | — | Shipped | Reading the folder without following links sees a link in its place. The mark tells E6 Code's folder from one that the user made with the same name. Checking the owner and mode on each make keeps "only the user can open it" true later too, not only when it was made. | Fixing a wrong mode: E6 Code would take over a folder that it can't tell is its own. Knowing the folder only from the app's data: a folder made again at that path by something else would pass. |
| How the folders in it are named | `<repository folder name>-<branch name>`. Each part keeps ASCII letters, digits, `.`, `_` and `-`; each run of other characters becomes one `-`; a leading `.` or `-` and a trailing `-` go; at most 40 characters; `repository` or `branch` when nothing is left. When a record or a folder has the name, `-2`, `-3` and so on, up to 1000. The folder is made, failing when it exists, under the lock that two makes share, before git runs. | — | Shipped | The name reads in Finder and Terminal, holds no space, never makes a sub-folder from a `/` and never a hidden folder from a leading `.`. Making the folder claims the name, so two makes can't pick one folder. | The branch name as it is: BD-012 forbids it. A random or hashed name: nobody could tell the folders apart. The task's id: BD-011 hasn't given tasks one yet. |
| How the git that fills the folder ends with everything it started | Git runs under a small `/bin/sh` watchdog that leads a new process group. The watchdog's input is a pipe whose other end only the app holds. When that end closes, because the app quit, crashed or was forced to quit, the watchdog ends its whole group. While the app runs, it ends the group itself: after git ends, on Stop and on quit, and then waits until the system says that no process of the group is left. The first process stays unreaped until then, so its number, which is the group's, can't go to another process. A program that leaves the group, by `setsid` for example, isn't ended with it (see Known limits). | — | Shipped | A filter can start programs of its own, and the group holds them. A forced quit runs no code of the app; the closed pipe still ends the group. Waiting until the group is gone keeps "Nothing left running" and lets cleanup start only after git stopped writing. | Ending only git's own process: a filter's programs would outlive it. A time limit for `worktree add`: filters may take long, and Stop and quitting already end it. |
| How a half-made worktree is found and removed | `worktrees.json`, in the app's data folder and saved as its other files are, records each worktree: task, repository, branch, folder, the base commit and `making` or `ready`, and the process group while git fills the folder, with when the Mac started: the time of the last boot entry in the Mac's login records (`BOOT_TIME` in utmpx), read once in each run. The record says `making` before git changes anything and `ready` only after git succeeded. A start for a task whose record says `making` waits up to 10 seconds for the recorded group to be gone. It doesn't wait when the Mac has started again since, or when the system refuses a signal 0 to the group (`EPERM`), as it does for another user's group: neither can be a git that this app started. When either start time isn't known, it waits. Then, in the repository's turn, it looks at the recorded folder first, without following a link. The creation identities and registration must match as described under Smaller choices. If ownership is uncertain, recovery keeps the record and fails. Only for a verified registered worktree does it run `worktree remove -f -f <folder>` with no hook and every filter command of the repository set to nothing. A folder that is still there is renamed into a private folder, `.e6code-trash` in the worktrees folder, and deleted there only when its device and inode are the ones checked; else it is renamed back and the cleanup fails. Then it runs `update-ref --no-deref -d refs/heads/<name> <base commit>`, unless a worktree of the repository has the branch checked out (see Smaller choices), or the branch isn't a plain file under `refs/heads` or only in `packed-refs`: a symbolic ref, or one under a link. Then it makes the worktree again. Another task that asks for that branch name in that repository is refused: "Another task's worktree has a branch with this name". | — | Shipped | Only a record written first tells a later run what an earlier one made. `-f -f` also removes a locked worktree, as git locks one while it fills it. In the experiments it ran no filter, file watcher or hook, also on a worktree full of changes. `update-ref -d` with the old value deletes the branch only while it is at its base, so a branch that holds work stays. A group's number ends with the boot, and a later boot can give it to another program: without the boot in the record, a start after a restart could wait for that program and fail. A link in the folder's place, a record changed by hand, a folder of another repository whose name differs only in case, or a folder swapped in after the check would make `worktree remove -f -f` or the delete remove a worktree that isn't the task's, with its work. A branch that the user checked out at its base is in use even with no commit of its own. | Guessing from folder names: a folder of the user's could match. Leaving half-made worktrees: the same branch name wouldn't work again (BD-012). The Mac's start time from `sysctl` (`kern.boottime`), which the review of this pull request named: in the experiments, where the tests run, the system refused it (`EPERM`), and the login records were readable. |
| How the makes in one repository take turns | The gits of this app that change a repository's worktrees run in the repository's turn, one at a time. A repository is known by the real path of its git common folder, from `rev-parse --git-common-dir`, which its worktrees share, so that a repository reached by two paths, or through one of its worktrees, has one turn. Each record keeps that path too, so a branch name that another task's worktree has is taken in the same repository whatever path the request gives, and the cleanup of an empty `worktrees` folder counts only that repository's records. A record saved before it had the path gets it before a make reads the records. A make takes the turn before it checks the request, and holds it through the check, the record, `update-ref` and `worktree add` and, when either fails or is stopped, through the cleanup. The cleanup of a half-made worktree at a later start takes it for `worktree remove -f -f`, the `worktree list --porcelain -z` after a remove that failed, and `update-ref -d`. A make that waits for the turn looks every 50 milliseconds whether it was stopped. A make that waits has made nothing yet: a Stop, or quitting, while it waits gives `Made::Stopped`, leaves the repository as it was and makes no folder for the worktree. The `worktree list --porcelain -z` that finds a repository's main folder, when the user adds a worktree's folder or a folder in git data (`folder.rs`), runs outside the turn: when it fails, adding that folder fails with git's message, and the user can try again. Makes in different repositories don't wait for each other. | — | Shipped | Git reads the data that a repository's worktrees share, in the `worktrees` folder of its git common folder, without a lock. In an experiment of 250 rounds in one repository with each git, six makes at once (`update-ref`, then `worktree add`) failed `worktree add` 33 of 1500 times with git 2.56.1 and 31 times with git 2.54.0, and `update-ref` never. Three makes beside three `worktree list --porcelain -z` failed `worktree add` 6 and 7 of 750 times, and `list` never. Three makes beside three `worktree remove -f -f` of worktrees made before the round failed `worktree add` 7 and 8 of 750 times, and `remove` 0 and 2 of 750 times. Each failure was git failing to read the `commondir` file of another worktree that was being made or removed. An earlier experiment, 25 rounds of two makes at once, hadn't shown it. Checking in the turn means that the check sees the repository as this make's gits find it, not as it was before a wait that can last as long as another make's filters: a hook or a filter added during the wait is seen. | Trying again on git's message: git doesn't promise that message, and the turn keeps the failure from happening. A lock file in the repository's git data: only E6 Code would read it, as with the turn, it would change the repository, and a forced quit would leave it behind. One turn for all repositories: makes in different repositories share no data. `worktree add --no-checkout` in the turn and the checkout after it, outside the turn: the checkout runs the filters, and outside the turn it would again run after a change that the check didn't see. |
| How the yes for a repository's filters is kept | A filter command that the repository's own settings give (scope `local` or `worktree` in git's answer) needs a yes for its exact text. The yes is stored with the repository in `repositories.json`, as `agreed: [{ driver, key, command }]`; a yes for a driver's command takes the place of the earlier one. The data version becomes 4, with BD-001's copy before the upgrade. Removing a repository forgets its yes in the same save. `Worktrees::check_filters` is the check that later slices run before each git command in a worktree. | — | Shipped | Kept with the repository, the yes goes when the repository goes, in one save. Pinning each command to the text checked means git runs only what the user agreed to, even when the settings change between the check and git's start. A yes lets a command start programs, and one that leaves the process group (`setsid`) isn't ended by Stop or quitting (see Known limits). | A file of its own: removing a repository would need two saves, and a failed second save would keep a yes. |

## Smaller choices

- **A filter's commands are pinned this way:** each command of each filter driver that git's settings name is set to
  the text that was checked. A `clean` or `smudge` that isn't set is set to nothing. A `process` is set only when the
  settings set it, as one set to nothing turns its driver's `clean` and `smudge` off. Each filter that a file of the
  base uses and that runs a command on checkout is also made required for the make (see Consequences). For cleaning
  up, all three commands are set to nothing, which runs no filter, and none is made required: `worktree remove` writes
  no file.
- **A filter from the user's own or the system's settings** runs without a question, as BD-012 asks. It runs with git's
  fixed search path from 0004, `/usr/bin:/bin:/usr/sbin:/sbin`, after the folder of git's own programs, which git puts
  first. See Consequences.
- **The programs of the filters that the base's files use are looked up** before anything changes, and before the
  question for the repository's own filters, so the user isn't asked to agree to a command that can't run. The
  repository's own filters are looked up too.
  - Which filters: `ls-tree` lists the base's files, and `check-attr --source=<base>` gives each file's `filter`
    attribute, from the commit's `.gitattributes` files, the repository's `info/attributes` and the user's attributes
    file, as the checkout reads them. A filter that no file uses isn't looked up. When no filter runs a command, git
    isn't asked.
  - Which commands: a driver's `process` when it is set, even to nothing, and else its `clean` and `smudge`. Git runs
    the `process` in their place, and in the experiments didn't fall back to a working `smudge` when the `process`
    program was missing. A command set to nothing runs nothing, and isn't looked up.
  - Which program: git runs a filter's command through the shell, so the program is the first word of the command as
    the shell reads it. Single quotes, double quotes without `$`, a backtick or `\` in them, a leading `~/` for the
    home folder, and `NAME=value` words and `exec` before the program are read as the shell reads them.
  - A name is looked for in the folder of git's own programs (`git --exec-path`), then in the fixed search path. A
    path must be a file that can run, from `/`.
  - A command that the check can't read as the shell does isn't looked up (see Consequences).

  A missing program refuses the make, with each such filter and its program (`Made::ProgramMissing`).
- **Files of the base that aren't on this Mac** are found by `rev-list --missing=print`, which marks each with `?`. With
  0008's `GIT_NO_LAZY_FETCH=1`, git fetches nothing to find them.
- **Submodules:** `submodule.recurse=false` keeps submodule folders empty. In the experiments they stayed empty in both
  gits with the user's `submodule.recurse=true`, also without the setting; it is there for a git that would fill them.
- **Git's own cleanup** after a failed `worktree add` removes the folder, but leaves an empty `worktrees` folder in the
  repository's git data. E6 Code removes that folder after its cleanup, only when it is empty and no other worktree of
  E6 Code's in that repository is recorded. Git's `worktree remove` does the same.
- **Destination:** before creating the worktrees folder, E6 Code refuses a source that is the real home folder
  or one of its ancestors. This keeps the task checkout outside the source even when the home path uses a link.
- **Ownership:** before creating the branch, E6 Code saves the device, inode and creation time of the source,
  Git common directory and new task folder. A name alone can refer to a replacement. Recovery reopens the source
  as a repository root and checks its identity and the common directory's path and identity even if the task
  folder is missing. Another checkout at the same commit does not establish ownership.
- **Registration:** Git must list the worktree at the recorded path before a forced remove. The original task
  directory must still have a regular `.git` file pointing to a real registration directly under the common
  directory's `worktrees`. The registration's `gitdir` must point back to that file, `commondir` must resolve to
  the saved common directory and `HEAD` must name the recorded branch. An unlisted folder is eligible for cleanup
  only if it is the original empty directory. An old record without identities authorizes no deletion. Recovery
  may discard that record only when the task folder, registration and branch are all absent.
- **Ready lookups:** both a repeated make and a task lookup check the original directories and registration
  files. A missing or unverifiable worktree gives `Made::Missing` or `present: false`. Neither lookup recreates
  it or changes a replacement. This also applies when an older record lacks creation identities.
- **Remove from E6 Code…** is off for a repository while a worktree is made in it: the dock counts the makes per
  repository, and the count drops when a make ends, also by a panic.
- **Quitting** stops each make, and returns once what it made is cleaned up.
- **Each program start holds one lock**, as macOS makes a pipe first and marks it close-on-exec in a second step. A
  program started in between would keep the watchdog's pipe open and keep the group alive after a forced quit.
- **Settings that the repository's own settings include under a condition** (`includeIf.<condition>.path`, scope `local`
  or `worktree`) refuse the make, whatever the condition, before anything changes: "This repository's git settings
  include more settings under a condition" (`Refusal::ConditionalSettings`, with each such setting). Git checks a
  condition such as `gitdir` or `onbranch` in the new worktree, where it can hold when it doesn't in the repository
  folder, and the hooks and filters that the included file adds there aren't checked. A kind of condition that git adds
  later is refused too. Considered: a yes, as for the repository's filters. Rejected: the yes would name a file whose
  settings can change after it, and what the file adds in the new worktree would still go unchecked.
- **Branch names are compared as the Mac's disk compares file names,** as git keeps a branch as a file under
  `refs/heads`. The names are the repository's branches from `for-each-ref`, which also gives the branches that only
  `packed-refs` holds, and the branch that each worktree has checked out from `worktree list --porcelain -z`, which
  also gives a branch with no commit yet. Part by part between the `/`, a new name is refused with "A branch with this
  name exists" when it equals a branch or `HEAD`, when it is above or below a branch (`feature` beside `feature/x`), or
  when its leading parts equal a branch's only as the disk compares them (`Team/a` beside `team/b`, whose folders
  would be one). Two parts are compared first after case folding and Unicode normalisation, with Foundation's
  `NSString` (`stringByFoldingWithOptions:locale:` with no locale, then `decomposedStringWithCanonicalMapping`), then
  by the disk itself: each part of the names is an empty file in a private folder, `e6code-names-<process>-<count>` in
  the repository's git common folder, and a new part that finds one of those files is the same. In the experiments the
  disk took U+0412 and U+1C80, and U+A64A and U+1C88, as one name, which folding tells apart. The test checks
  both directions of each of twelve reported pairs and a case pair. Each direction that the disk merges gets its
  own repository with one of the names packed. The folder is removed after the check.
  A name part that ends in `.lock` after folding is refused with "Git doesn't allow this branch
  name", as on this disk `main.LOCK` is the lock file git writes beside `main`. A name is also refused when
  `refs/heads/<name>`, or a folder above it, is on the disk as a link, a symbolic ref, a file where a folder belongs, or
  under a name whose bytes differ from the asked one's. On a disk that tells case apart, this refuses names that git
  would allow.
- **A branch name that another task's worktree has** in the same repository, made or being made, is taken when the
  whole names are the same after folding; parts aren't compared. **The cleanup keeps a branch that a worktree has
  checked out:** listed by `worktree list --porcelain -z`, compared after folding, also through a symbolic ref that a
  worktree has checked out, or named in `rebase-merge/head-name` or `rebase-apply/head-name` in the git folder of the
  main worktree or of another worktree, as git lists a worktree in the middle of a rebase as detached.
- **One run of the app holds the data folder:** `Worktrees` takes `flock` on the folder, exclusive and without waiting,
  and tries again every 50 milliseconds for up to 2 seconds. While another run holds it, the second doesn't open
  `worktrees.json`, so it sets no file aside, and each of its makes fails before anything changes: "Another copy of E6
  Code uses this data folder, so this one makes no worktree. Quit both copies, then open one again". `flock`, not the
  `fcntl` lock of `one_copy.rs`: `fcntl` locks belong to the process, so a second holder in the same process would get
  the lock too, and `flock` clashes per open file. The 2 seconds are for a program that another thread starts: between
  its fork and the start of its program it shares the open folder, and so the lock, of a holder that has just let go.
  The system lets the lock go when the run ends, however it ends. `flock` holds the open folder, not its path: after
  taking the lock, and before each make, cleanup and save, the open folder's device and inode are compared with the
  path's. When the folder was moved away and a new one made at its path, which another run may hold, the start opens
  the path again. A copy that detects the move refuses to start a make or remove a recorded worktree. A save
  that detects it writes no records and reports failure. The make returns a message for the user that includes
  "E6 Code's data folder was moved, so this copy saves nothing. Quit it, then open it again". A failure to save
  the process group alone goes to the log. If git already made the branch and worktree, they can remain on disk
  because the old copy can no longer tell whose work it would remove.
- **The worktree's git data lives inside the repository's git data:** git keeps it in the `worktrees` folder of the
  repository's shared git data, and the worktree's folder has a `.git` file that points there. Removing the repository
  folder also removes the worktree's git data. The worktree's files then stay, and git can no longer use them.

## Consequences

- **This narrows BD-012, "Filters that the user's own or the system's git settings define run as in the user's own
  checkout".** In the user's checkout, the user's own search path finds a filter such as `git-lfs filter-process`
  from Homebrew. Git's fixed search path doesn't. In the experiments, with both gits, git then made the worktree and
  left the file unfiltered when the filter wasn't required. With LFS, that file would be a pointer file. When the
  filter was required, git failed. E6 Code now refuses before git runs, and names the program, when it can tell the
  program. When it can't, a program that fails fails the make (next point). Either way, no worktree is made with
  unfiltered files, but for the known limits below.
- **Each filter that the base's files use and that runs a command on checkout is made required for the make,** through
  `filter.<driver>.required=true`. A `smudge` or `process` that fails then fails the make, which cleans up, whatever
  made it fail: a missing program that the check couldn't tell, or a program that fails later. In the user's checkout,
  a filter that isn't required and fails leaves the file unfiltered, and the checkout goes on. A driver named `set`,
  `unset` or `unspecified` counts as used when a file's `filter` reads that word, as `check-attr` gives the same words
  for an attribute that is set, unset or not given.
- **A command that the check can't read as the shell does isn't looked up,** and only the point above catches a
  missing program in it, but not before a `|`, `;`, `&`, `||` or line break when the program after it works (see
  Known limits). The check reads the command's words up to and including its program, and can't read one whose words
  there hold:
  - outside quotes, an ASCII character other than letters, digits and `-_./+,:@=`, such as `$`, a backtick, a
    backslash, a glob or a redirection;
  - an unclosed quote, or a `%` in quotes, which git fills in;
  - a path with a `/` that doesn't start with `/` or `~/`, a `~` before a user's name, or `~/` with no home folder;
  - `PATH=`, or another `NAME=value` word whose value can't be read;
  - `exec` with an option, or a word that is the shell's own, such as `if` or `cd`, as the program.

  After the program, the check reads no word. Only a `;`, `&`, `||` or line break anywhere there, even in quotes, or a
  `(` right after the program, makes the command unclear: another program could run. Arguments and redirections
  there, such as `%f` or `>/dev/null`, don't. After a single `|` the first program is still looked up: the shell
  starts it either way and gives only the last program's status. In the experiments, with both gits, a missing first
  program before `| cat`, made required, made the worktree with the file empty (exit status 0). The programs after the
  `|` aren't looked up.

  A command whose first program is found and that runs another, such as `sh -c '…'`, `env filter` or `git lfs
  smudge`, passes the check, as only its first program is looked up.
- **A driver with only a `clean` isn't made required.** Git, when making the worktree, fails a required driver that
  has nothing to run on checkout. In the experiments, with both gits, a driver with only a `clean`, made required,
  failed the make with `smudge filter <driver> failed` (exit status 128), and the make worked when it wasn't required.
  A `smudge` set to nothing gave the same two results.
- **A `process` that is set wins, even when it is set to nothing.** One set to nothing runs nothing, so its driver's
  `clean` and `smudge` aren't looked up, and the driver isn't made required. In the experiments, with both gits, an
  empty `process` beside a `smudge` ran neither, and the worktree was made with the file unfiltered. Made required, the
  driver failed the make (exit status 128).

## Open questions for the maintainer

1. **A filter whose program E6 Code can't find** refuses the worktree, and one that fails on checkout fails it (see
   Consequences). The other ways are to make the worktree and say which files weren't filtered, or to let the user add
   folders to the search path in E6 Code. Recommendation: refuse, as this pull request does, until filters run with
   BD-009's folders (see Not in this pull request). A worktree with unfiltered files looks right and isn't, and work
   committed from it could store those files unfiltered.

## Known limits

- **A `clean` that the check can't read, or whose first program runs a missing one, isn't caught.** Nothing in the
  make runs a `clean`; git runs it later, when it reads a changed file in the worktree.
- **A missing first program before a `;`, `&`, `||` or line break isn't caught when the command after it works.** The
  check doesn't look such a program up, and the pin sees only the command's exit status, which is the last command's.
  In the experiments, with both gits, a missing first program before `; cat`, `|| cat`, `& cat`, or a line break and
  `cat`, made required, made the worktree with the file unfiltered (exit status 0). Before `&& cat` or `>/dev/null`,
  and after `cat |`, it failed the make (exit status 128).
- **A first program before a `|` that fails isn't caught when the last program works,** unless the check finds it
  missing. The pin sees only the last program's status. That covers a missing first program that the check can't
  read, such as `$HOME/bin/filter | cat`, a missing program that a found one runs, such as `sh -c 'NO_SUCH' | cat`,
  and a found program that fails. The worktree is then made with what the last program wrote. These commands weren't
  tried; in the experiments, a missing first program before `| cat` gave an empty file (exit status 0).
- **A `process` filter that offers git only a `clean`** is made required. The tests don't show whether git then fails
  the make, as it does for a driver with only a `clean` setting.
- **A git whose `check-attr` has no `--source` option** fails each make in a repository with a filter that runs a
  command, with git's message. Both gits here have it.
- **The attributes are read twice,** by the check and by the make. A change in between to the repository's
  `info/attributes`, or to the user's attributes file or the setting that names it, can make the make run a filter
  that the check didn't look up or make required.
- **`attr.tree` in the settings** makes git read attributes from another tree. The check may then read other
  attributes than the make. Not tried.
- **The shell's own words** that the check can't read are bash's, as `/bin/sh` on this Mac is bash 3.2.57. The list
  also holds four words of later versions of bash. A `/bin/sh` that runs another shell may have other words.
- **Settings that the user's own or the system's settings include under a condition** aren't refused. Git checks the
  condition in the new worktree, and a hook or filter that the included file adds there isn't seen by the check, which
  runs in the repository folder, and isn't turned off or pinned.
- **A branch that the user makes at the same commit with the same name** after a forced quit and before the next start
  is deleted by that start's cleanup, when the earlier run had recorded the worktree and hadn't made its branch yet and
  no worktree has it checked out. It points at the base commit, so no commit is lost. The same holds for a name that
  differs from the recorded one only in case or Unicode normalisation, as the disk keeps one file for both.
- **A make killed before git wrote where the worktree is** can leave a locked entry in the repository's git data. The
  cleanup can't name it, and `git worktree prune` leaves a locked entry, as git's manual says.
- **A forced quit between the start of git and the save of its process group** leaves no group in the record, so the
  next start doesn't wait. The watchdog ends the group as soon as the app's end closes the pipe. A new run of the app
  takes longer to open than that, but nothing makes its cleanup wait for it.
- **An empty `worktrees` folder** in the repository's git data that the user had before is removed by a failed make's
  cleanup, as git's own `worktree remove` would.
- **A `git worktree add` or `worktree remove` that runs outside E6 Code, in the same repository at the same time,** can
  still fail a make with git's message, as in the experiment of the repository's turn: the turn holds only this app's
  gits. The make then cleans up.
- **A make waits while another make in the same repository fills its worktree,** as the turn holds through `worktree
  add`, which has no time limit because filters may take long. With a slow filter, the second make waits as long. A
  Stop or quitting ends the wait, and makes in other repositories don't wait.
- **A process group's number that the Mac gives to another of the user's programs in the same boot,** after a forced
  quit and before the next start, makes that start wait 10 seconds for it, then fail: "A program that git started for
  an earlier run of E6 Code is still running". The record stays, and a later start tries again.
- **When the Mac's login records hold no boot entry,** the start time isn't known, and a start waits for a recorded
  group as if it were of this boot, also after a restart.
- **A program that leaves the process group,** by `setsid` for example, isn't ended by Stop, quitting or a forced quit.
  A filter command that the user said yes to, or one from the user's own or the system's settings, can start one. The
  group holds every other program that git and its filters start.
- **A repository that keeps its refs in a reftable,** where `refs/heads` isn't a folder of files, refuses every new
  branch name with "A branch with this name exists". Not tried with a reftable repository.
- **A forced quit during the check of a branch name** leaves the private folder of name files,
  `e6code-names-<process>-<count>`, in the repository's git common folder. Git doesn't read it. A name part too long
  for the disk isn't written there, and is compared after folding only. A part that the disk would merge with a name
  that ends in `.lock`, other than by folding, isn't asked of the disk.
- **A folder set aside by the cleanup** stays in `.e6code-trash` in the worktrees folder, named by its device and
  inode, when its delete fails or the app is forced to quit during it. Only a later cleanup of a folder with the same
  device and inode deletes it; the user can delete it by hand.
- **The base's file list is read whole:** when a filter runs a command, `ls-tree -r -z --name-only <base>` gives every
  file of the base, within git's 30-second limit for a command that reads. In a very large repository that can run
  out of time, which fails the make.

## Not in this pull request

- **Criterion 28** (a coding tool's name inside a worktree): the slice that merges second, of this one and BD-009, adds
  it. BD-009's code isn't on `main`.
- **Filters with BD-009's folders:** once BD-009's folder list is on `main`, filter runs and the lookup of their
  programs use it. The slice that merges second, of this one and BD-009, adds it, as for criterion 28.
- **The second part of criterion 23:** the slice that first runs a git command in a worktree tests that the command,
  after the check, leaves no mark.
- **The setup script's half of criterion 16** (Remove off while a script runs) comes with the second pull request.

## Sources

- Git's manual, installed with git 2.56.1, and for `git-config` and `git-hook` also with git 2.54.0: `git-worktree`,
  `git-update-ref`, `git-rev-list`, `git-config`, `git-hook`, `githooks`, `gitattributes`, `git-submodule`,
  `gitsubmodules`, `git-check-attr` and `git-ls-tree`, as listed in the [provenance note](../provenance/BD-012.md).
  The installed `gitattributes` page also gives what git does when a filter's program is missing or fails, and
  `required`.
- Decisions [0002](0002-local-data.md) (stored data and its upgrades), [0004](0004-repositories.md) (finding and
  running git) and [0008](0008-branch-and-remote.md) (git's environment).
- libc 0.2.191, for `killpg`, `waitid`, `geteuid`, `flock`, and `setutxent`, `getutxent`, `endutxent` and `BOOT_TIME`
  for the Mac's start time; and objc2-foundation 0.3.2, for `NSString`'s `stringByFoldingWithOptions:locale:` and
  `decomposedStringWithCanonicalMapping`, with its `NSLocale` feature. The provenance note lists what was read of their
  source.
- The experiments, as the provenance note lists them.
