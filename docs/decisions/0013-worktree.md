# 0013: A worktree per task

Status: proposed. Task ENG-435, the first pull request of [BD-012](../behaviour/BD-012-worktree-per-task.md) version
2.1 (the worktree), on `main` at `a50aa10`. The second pull request, the setup script, gets its own record.

This slice adds no crate and no npm package. It runs the git already on the Mac, found and run as decision
[0004](0004-repositories.md) says. It uses libc, a direct dependency since [0002](0002-local-data.md), for process
groups and the user's id.

The experiments ran with git 2.56.1 (Homebrew) and git 2.54.0 (Apple's), on fixture repositories in a temporary folder
under a temporary home folder. The pull request sums up their results.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How git is used | Read-only commands check the request first: `rev-parse --show-toplevel`, `check-ref-format`, `rev-parse --verify`, `show-ref --verify`, `rev-list --objects --no-walk --missing=print <base>`, `config --show-scope -z --get-regexp` for hooks and filters, and `--exec-path` for the folder of git's own programs. Then two commands change the repository: `update-ref refs/heads/<name> <base commit> ""`, which makes the branch only when no branch has that name, and `worktree add --quiet <folder> <name>`, into the empty folder that E6 Code just made. Every git gets 0004's `core.hooksPath=/dev/null` and `core.fsmonitor=false`, and, through `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_n` and `GIT_CONFIG_VALUE_n`: `hook.<name>.enabled=false` for each hook that the settings name, each filter command as checked, `submodule.recurse=false`, `worktree.useRelativePaths=false`, `maintenance.auto=false` and `gc.auto=0`. | — (the git on the Mac) | Shipped | The empty old value makes `update-ref` refuse a name that another make or the user took meanwhile, so no branch is ever moved. `worktree add` with a branch name checks that branch out and writes no upstream. `core.hooksPath` doesn't reach a hook that the settings name: `hook.<name>.enabled=false` does, in both gits. Git splits `-c` at the first `=`, so `-c filter.a=b.smudge=` set `filter.a` and the `a=b` filter still ran; the environment form has no such split. Without `useRelativePaths=false`, the user's setting could make git write `extensions.relativeWorktrees` into the repository's settings. | `worktree add -b <name> <folder> <base>`: into a folder that wasn't empty it failed and left the branch, and E6 Code couldn't tell its branch from one the user made meanwhile. A git library crate: the user's own filters must run as in the user's checkout, with the user's git. Copying files by hand: filters and line endings would differ. |
| How E6 Code knows that it made the worktrees folder | `E6CodeWorktrees` in the home folder, or `E6CodeWorktrees-dev` for development builds, made with mode `0700`, with an empty file `.e6code-worktrees` in it, made only if it isn't there, mode `0600`. Before each make, the folder counts as E6 Code's only when it is a folder and not a link, the user owns it, its mode is exactly `0700`, and the mark is a file. Otherwise the make is refused: "The worktrees folder in the home folder isn't one that E6 Code made". A home folder whose path holds a space is refused before that. | — | Shipped | Reading the folder without following links sees a link in its place. The mark tells E6 Code's folder from one that the user made with the same name. Checking the owner and mode on each make keeps "only the user can open it" true later too, not only when it was made. | Fixing a wrong mode: E6 Code would take over a folder that it can't tell is its own. Knowing the folder only from the app's data: a folder made again at that path by something else would pass. |
| How the folders in it are named | `<repository folder name>-<branch name>`. Each part keeps ASCII letters, digits, `.`, `_` and `-`; each run of other characters becomes one `-`; a leading `.` or `-` and a trailing `-` go; at most 40 characters; `repository` or `branch` when nothing is left. When a record or a folder has the name, `-2`, `-3` and so on, up to 1000. The folder is made, failing when it exists, under the lock that two makes share, before git runs. | — | Shipped | The name reads in Finder and Terminal, holds no space, never makes a sub-folder from a `/` and never a hidden folder from a leading `.`. Making the folder claims the name, so two makes can't pick one folder. | The branch name as it is: BD-012 forbids it. A random or hashed name: nobody could tell the folders apart. The task's id: BD-011 hasn't given tasks one yet. |
| How the git that fills the folder ends with everything it started | Git runs under a small `/bin/sh` watchdog that leads a new process group. The watchdog's input is a pipe whose other end only the app holds. When that end closes, because the app quit, crashed or was forced to quit, the watchdog ends its whole group. While the app runs, it ends the group itself: after git ends, on Stop and on quit, and then waits until the system says that no process of the group is left. The first process stays unreaped until then, so its number, which is the group's, can't go to another process. | — | Shipped | A filter can start programs of its own, and the group holds them. A forced quit runs no code of the app; the closed pipe still ends the group. Waiting until the group is gone keeps "Nothing left running" and lets cleanup start only after git stopped writing. | Ending only git's own process: a filter's programs would outlive it. A time limit for `worktree add`: filters may take long, and Stop and quitting already end it. |
| How a half-made worktree is found and removed | `worktrees.json`, in the app's data folder and saved as its other files are, records each worktree: task, repository, branch, folder, the base commit and `making` or `ready`, and the process group while git fills the folder. The record says `making` before git changes anything and `ready` only after git succeeded. A start for a task whose record says `making` waits up to 10 seconds for the recorded group to be gone, then runs `worktree remove -f -f <folder>` with no hook and every filter command of the repository set to nothing, removes the folder if it is still there, and runs `update-ref -d refs/heads/<name> <base commit>`. Then it makes the worktree again. Another task that asks for that branch name in that repository is refused: "Another task's worktree has a branch with this name". | — | Shipped | Only a record written first tells a later run what an earlier one made. `-f -f` also removes a locked worktree, as git locks one while it fills it. In the experiments it ran no filter, file watcher or hook, also on a worktree full of changes. `update-ref -d` with the old value deletes the branch only while it is at its base, so a branch that holds work stays. | Guessing from folder names: a folder of the user's could match. Leaving half-made worktrees: the same branch name wouldn't work again (BD-012). |
| How the yes for a repository's filters is kept | A filter command that the repository's own settings give (scope `local` or `worktree` in git's answer) needs a yes for its exact text. The yes is stored with the repository in `repositories.json`, as `agreed: [{ driver, key, command }]`; a yes for a driver's command takes the place of the earlier one. The data version becomes 4, with BD-001's copy before the upgrade. Removing a repository forgets its yes in the same save. `Worktrees::check_filters` is the check that later slices run before each git command in a worktree. | — | Shipped | Kept with the repository, the yes goes when the repository goes, in one save. Pinning each command to the text checked means git runs only what the user agreed to, even when the settings change between the check and git's start. | A file of its own: removing a repository would need two saves, and a failed second save would keep a yes. |

## Smaller choices

- **A filter's commands are pinned this way:** each command of each filter driver that git's settings name is set to
  the text that was checked. A `clean` or `smudge` that isn't set is set to nothing. A `process` is set only when it
  has a text: an empty `process` made git fail with "smudge filter x failed" for a filter marked `required`, in both
  gits. For cleaning up, all three are set to nothing, which runs no filter: `worktree remove` writes no file.
- **A filter from the user's own or the system's settings** runs without a question, as BD-012 asks. It runs with git's
  fixed search path from 0004, `/usr/bin:/bin:/usr/sbin:/sbin`, after the folder of git's own programs, which git puts
  first. See Consequences.
- **Each filter's program is looked up** before anything changes, and before the question for the repository's own
  filters, so the user isn't asked to agree to a command that can't run. This covers every filter that git's settings
  define, the repository's own included. Git runs a filter's command through the shell, so the program is the first
  word of the command as the shell reads it:
  - A name is looked for in the folder of git's own programs (`git --exec-path`), then in the fixed search path.
  - A path must be a file that can run, from `/`.
  - A word that the shell would change, through a variable, quotes, `~` or `X=1` for example, can't be told, and counts
    as missing.
  - When a driver has a `process`, only it is looked up. Git runs it in place of `clean` and `smudge`, and in the
    experiments didn't fall back to a working `smudge` when the `process` program was missing.
  - A command set to nothing runs nothing, and isn't looked up.

  A missing program refuses the make, with each such filter and its program (`Made::ProgramMissing`).
- **Files of the base that aren't on this Mac** are found by `rev-list --missing=print`, which marks each with `?`. With
  0008's `GIT_NO_LAZY_FETCH=1`, git fetches nothing to find them.
- **Submodules:** `submodule.recurse=false` keeps submodule folders empty. In the experiments they stayed empty in both
  gits with the user's `submodule.recurse=true`, also without the setting; it is there for a git that would fill them.
- **Git's own cleanup** after a failed `worktree add` removes the folder, but leaves an empty `worktrees` folder in the
  repository's git data. E6 Code removes that folder after its cleanup, only when it is empty and no other worktree of
  E6 Code's in that repository is recorded. Git's `worktree remove` does the same.
- **A worktree that is there** is returned as it is, and never made again. A folder deleted by hand is reported as
  missing (`Made::Missing`).
- **Remove from E6 Code…** is off for a repository while a worktree is made in it: the dock counts the makes per
  repository, and the count drops when a make ends, also by a panic.
- **Quitting** stops each make, and returns once what it made is cleaned up.
- **Each program start holds one lock**, as macOS makes a pipe first and marks it close-on-exec in a second step. A
  program started in between would keep the watchdog's pipe open and keep the group alive after a forced quit.
- **The worktree's git data lives inside the repository's git data:** git keeps it in the `worktrees` folder of the
  repository's shared git data, and the worktree's folder has a `.git` file that points there. Removing the repository
  folder also removes the worktree's git data. The worktree's files then stay, and git can no longer use them.

## Consequences

- **This narrows BD-012, "Filters that the user's own or the system's git settings define run as in the user's own
  checkout".** In the user's checkout, the user's own search path finds a filter such as `git-lfs filter-process`
  from Homebrew. Git's fixed search path doesn't. In the experiments, with both gits, git then made the worktree and
  left the file unfiltered when the filter wasn't required. With LFS, that file would be a pointer file. When the
  filter was required, git failed. E6 Code now refuses before git runs, and names the program: no worktree is made
  with unfiltered files.
- **Some commands that work in the user's checkout are refused,** because the first word can't be told without
  running the shell: a quoted path, `~/bin/filter`, `X=1 filter` or `exec filter`.

## Open questions for the maintainer

1. **A filter whose program E6 Code can't find** refuses the worktree (see Consequences). The other ways are to
   make the worktree and say which files weren't filtered, or to let the user add folders to the search path in E6
   Code. Recommendation: refuse, as this pull request does, until filters run with BD-009's folders (see Not in this
   pull request). A worktree with unfiltered files looks right and isn't, and work committed from it could store
   those files unfiltered.

## Known limits

- **Only a command's first program is looked up.** `git lfs smudge`, `env filter`, `sh -c '…'` and the later stages
  of a pipe pass the check. Such a filter, when its program is missing, fails git when it is required, and leaves the
  file unfiltered when it isn't.
- **A filter that only a condition turns on for the new worktree** (an `includeIf` on `gitdir` or `onbranch`) isn't seen
  by the check, which runs in the repository folder, and isn't pinned.
- **A branch that the user makes at the same commit with the same name** after a forced quit and before the next start
  is deleted by that start's cleanup, when the earlier run had recorded the worktree and hadn't made its branch yet. It
  points at the base commit, so no commit is lost.
- **A make killed before git wrote where the worktree is** can leave a locked entry in the repository's git data. The
  cleanup can't name it, and `git worktree prune` leaves a locked entry, as git's manual says.
- **A forced quit between the start of git and the save of its process group** leaves no group in the record, so the
  next start doesn't wait. The watchdog ends the group as soon as the app's end closes the pipe. A new run of the app
  takes longer to open than that, but nothing makes its cleanup wait for it.
- **An empty `worktrees` folder** in the repository's git data that the user had before is removed by a failed make's
  cleanup, as git's own `worktree remove` would.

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
  `git-update-ref`, `git-rev-list`, `git-config`, `git-hook`, `githooks`, `gitattributes`, `git-submodule` and
  `gitsubmodules`, as listed in the [provenance note](../provenance/BD-012.md).
- The [gitattributes](https://git-scm.com/docs/gitattributes) page on git-scm.com, for what git does when a filter's
  program is missing or fails, and for `required`.
- Decisions [0002](0002-local-data.md) (stored data and its upgrades), [0004](0004-repositories.md) (finding and
  running git) and [0008](0008-branch-and-remote.md) (git's environment).
- libc 0.2.191, for `killpg`, `waitid` and `geteuid`. The provenance note lists what was read of its source.
- The experiments, as the provenance note lists them.
