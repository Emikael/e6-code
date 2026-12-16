# 0012: Working with GitHub

Status: proposed, waiting for the user's approval. Task ENG-456, on `main` at `f390964`. It follows the user's decision
of 2026-12-13: each user signs in through E6 Code's own GitHub App, and E6 Code runs no server and gets no webhooks.

This record decides how E6 Code signs in, keeps and uses the token, commits, pushes, publishes, reviews and merges, and
learns about changes. It adds no code, crate or npm package. The build that follows picks the crates for HTTPS and the
Keychain under the licence policy.

Its sources are GitHub's docs and git's manual on the web, each cited where it is used and listed under Sources, and
experiments run on this Mac: E1 to E13 on 2026-12-14 (UTC), E6 and E7 again in fix round 3 with more cases, and in
fix round 4, on 2026-12-15, E12b, which runs E12's helper case again, E14 and E15. They used Apple's git 2.54.0, in
two copies: Xcode's, which `xcode-select` names, and the Command Line Tools'.
`/usr/bin/git` starts one of them. They also used Homebrew's git 2.56.1. The experiments, their scripts and their
logs are in the [provenance note](../provenance/ENG-456.md).

## Context

- E6 Code is a Mac app. Everything it ships can be read by anyone who has it. A GitHub App's client secret is needed
  to turn a sign-in code from the web flow into a token ([user tokens][user-token]), and GitHub says never to put it
  in code that runs on a user's device ([rate limits][rate-limits]); a native app "cannot secure your client secret"
  ([best practices for apps][app-practices]).
- With no server there are no webhooks, the way GitHub prefers apps to learn about changes
  ([best practices for apps][app-practices]). E6 Code has to poll.
- A GitHub App user token starts with `ghu_` and expires after 8 hours; its refresh token starts with `ghr_` and
  lasts 6 months ([user tokens][user-token], [OAuth applications API][oauth-api]). From 2027-01-05 a newly registered
  GitHub App gets only expiring user tokens ([refreshing tokens][refresh]).
- The token acts as the user, with only the permissions that both the user and the App have
  ([user tokens][user-token], [choosing permissions][permissions]). A leak lets whoever holds it push and merge as the
  user until it expires or is revoked.
- Agents, setup scripts, the repository's own git settings and other people's pull requests all run or arrive on the
  user's Mac. None of them is trusted with the token.

## Decision

### 1. Sign-in: GitHub's device flow

- E6 Code's GitHub App is registered with the device flow on and expiring user tokens
  ([user tokens][user-token]). E6 Code holds only its client ID, which isn't secret.
- On **Sign in**, the core asks `POST https://github.com/login/device/code` with the client ID and shows the 8-character
  user code and `https://github.com/login/device`. It then polls `POST https://github.com/login/oauth/access_token`
  with the client ID, the device code and the device grant type. Neither request carries a client secret
  ([user tokens][user-token]), and the refresh of a device-flow token needs none either ([refreshing tokens][refresh]).
- Polling waits the `interval` GitHub gives (5 s by default), goes on at `authorization_pending`, and adds 5 s at each
  `slow_down`. It stops with a message at `expired_token` (15 minutes by default), `access_denied`,
  `device_flow_disabled`, `unsupported_grant_type`, `incorrect_client_credentials` and `incorrect_device_code`, the
  other errors the page lists, and at any error it doesn't list ([user tokens][user-token]).
- The sign-in screen says to type there only the code E6 Code is showing right now (point 13).
- No other flow ships. In the table of parameters for exchanging the web flow's code on [user tokens][user-token],
  `client_secret` is "Required." and `code_verifier` (PKCE) only "Strongly recommended."

### 2. Where the tokens stay

- The access token and the refresh token are two Keychain items, kept apart as GitHub suggests
  ([best practices for apps][app-practices]). Each item is for this device only, isn't synced, and can be read only
  by E6 Code's signed app. No other program gets it, even after a prompt that the user might accept: the build picks
  the kind of Keychain item that gives this.
- The Keychain kind and attributes that give this are Apple's to name, and this record read no Apple page: the build
  names them, and the live check proves them.
- With no Keychain, or when it refuses to save, GitHub features stop with "E6 Code can't keep your GitHub sign-in
  safely on this Mac, so GitHub features are off." Nothing is kept anywhere else: not in a file, the database or
  the settings.
- Live check: from the user's shell and from an agent's task, reading either item gets no token, and no prompt
  appears that could hand it over.

### 3. Who sees a token

- The token is a core type that has no text form: it can't be printed, logged, serialized or sent to the page. Logs,
  crash reports and events carry "GitHub token" at most.
- It goes into no program's arguments and no environment. git gets it from a short `/bin/sh` snippet set as its
  credential helper, which reads it once from an anonymous pipe on fd 3 that the core makes for that one git run
  (point 6).
- Agents, setup scripts, the shell and the editor are started with environments that E6 Code builds, without the
  pipe. They never get a token, and nothing they can run asks the core for one.
- One refresh runs at a time: a second caller waits for the first one's result. A refresh makes the old pair useless
  at once ([refreshing tokens][refresh]), so the core saves the new refresh token, then the new access token, and only
  then drops the old pair from memory. If saving fails, the user signs in again.

### 4. The App's permissions

- The App asks for repository permissions only: Contents write, Pull requests write, Metadata read, Checks read and
  Commit statuses read; no Workflows permission and no account or organization permission
  ([choosing permissions][permissions]). A user token gets no more than the App has ([user tokens][user-token]).
- The user installs it on chosen repositories ([installing an app][install]). After sign-in and before each push, the
  core reads `GET /user/installations`; an installation whose `repository_selection` is `all`, or whose `permissions`
  hold anything beyond the five, turns GitHub features off for it, with a link to its settings
  ([installations API][installations-api]). A repository must be in that installation's list
  (`GET /user/installations/{installation_id}/repositories`).
- A permission added later reaches an installation only after its owner accepts it
  ([best practices for apps][app-practices], [choosing permissions][permissions]); the check above refuses it
  meanwhile.
- **Disconnect,** as proposed (open choice 6), first sends both tokens to
  `POST https://api.github.com/credentials/revoke`, with no `Authorization` header: that endpoint answers any
  authenticated request with 403, takes `ghu_` and `ghr_` tokens, allows 60 requests an hour, answers 202 when it
  accepts them, and tells the owner of each revoked token ([credentials API][cred-api]). The OAuth applications API's
  revoke needs the client secret ([OAuth applications API][oauth-api]). Then the core deletes both Keychain items,
  whatever the answer. If GitHub can't be reached or refuses, it still deletes them and shows where to revoke on
  GitHub: profile picture, Settings, Applications, Authorized GitHub Apps, Revoke ([reviewing and revoking][revoke]).
- The endpoint is meant for credentials the caller doesn't own and may have found exposed
  ([credentials API][cred-api]); the page doesn't say it refuses one's own. The user gets GitHub's notice of the
  revocation.

### 5. Commit

The commit is made in the core, only after the user presses **Commit** on the sheet that shows what goes in. Nothing
from the repository or its git settings runs: no hook, file filter, file watcher, signing program, SSH command or
credential helper.

- **The task's three folders.** A task runs in the repository folder or in a worktree of its own (BD-011). Every step
  below names three folders: the task's folder, and two that the core asks git for there, run the way 0004 runs git,
  with `rev-parse --path-format=absolute` ([git-rev-parse][git-rev-parse]):
  - the **task's folder**, where the task runs: the work tree whose files go in;
  - its **git folder**, which holds the task's index and `HEAD` (`--git-dir`);
  - the **shared git folder**, which holds the objects, the refs, `info/attributes` and `shallow`
    (`--git-common-dir`).

  In the repository folder both git folders are its `.git`. A worktree shares everything but files such as `HEAD` and
  the index ([git-worktree][git-worktree]): its git folder is `worktrees/<id>` in the shared one, whose `commondir` file
  leads back to the shared folder, and git then reads the objects, refs, `info` and `shallow` from there
  ([gitrepository-layout][gitrepository-layout]). BD-013 keeps the agent from changing a worktree's `.git` file, but a
  setup script or another program of the user can, so the core checks the answers before the first step: the shared git
  folder must be the repository's, and a worktree's git folder must sit in its `worktrees` folder, with a `gitdir` file
  that names the task folder's `.git` and a `.git` file that names it back. Otherwise the commit is refused, and nothing
  moves. Every later run names the folders itself, with `GIT_DIR` set to the task's git folder and `GIT_COMMON_DIR` to
  the shared one, so nothing in the task's folder picks them. git reads a `commondir` file only when `GIT_COMMON_DIR`
  isn't set ([gitrepository-layout][gitrepository-layout], [git][git]), so one rewritten after the check doesn't move a
  later run.
- **What E14 showed.** For a worktree task, on both gits, with a change and a new file in the worktree while the
  repository folder held a staged change and an unstaged edit of the same file: built with the repository folder as
  the work tree, as `ed6085c` had it, the tree took the folder's unstaged edit in place of the task's change, the new
  file wasn't found, and the index step wrote the folder's index. Built from the three folders, the tree held the
  task's files, the shared git folder didn't hold the sheet's tree once it was drawn, the worktree's branch moved, the
  task's status came out clean, and the folder's index file stayed byte for byte as it was.
- **Settings read first.** `git config --get`, run in the task's folder the way 0004 runs git, reads from every level
  `core.autocrlf` (`true`, `false` or `input`), `core.eol` (`lf`, `crlf` or `native`), and, with `--type=bool`, which
  gives `true` or `false`, `core.filemode`, `core.symlinks`, `core.ignorecase` and `core.precomposeunicode`
  ([git-config][git-config]). Any other value refuses the commit with a message. A key that isn't set isn't passed,
  and the core removes the six keys from the temporary git folder's own `config`, where `git init` writes some of
  them (E2), so an unset key falls to git's default in both places. The same way the core reads the names of the
  hooks in settings (`hook.<name>.event`, [git-hook][git-hook]).
- **Where git runs.** The runs that build the commit and push it get an environment built from nothing:
  `GIT_CONFIG_NOSYSTEM=1` and `GIT_CONFIG_GLOBAL=/dev/null` ([git][git]), `HOME` and `XDG_CONFIG_HOME` set to an empty
  temporary folder (the default attributes file lives under the latter, [git-config][git-config]),
  `GIT_TERMINAL_PROMPT=0`, the trace variables that 0008 sets, and no `GIT_ASKPASS`, `SSH_ASKPASS`,
  `GIT_SSL_NO_VERIFY`, `GIT_SSH`, `GIT_SSH_COMMAND` or proxy variable ([git][git]). `GIT_DIR` is a temporary git
  folder, so these runs never read the repository's `config`. It is made with the repository's object format
  (`git init --object-format`, [git-init][git-init]): in E10 a folder in the default format couldn't read a SHA-256
  repository's tree. `git config --list --show-scope` there lists only that folder's own settings and the command's,
  with both gits; without the two variables it also lists the user's and the system's (experiment E2). The settings
  read first are passed with `-c`.
- **The sheet.** The tree the sheet shows is built in that folder, with an object folder of its own and the shared git
  folder's `objects` in `GIT_ALTERNATE_OBJECT_DIRECTORIES`: git reads objects from there and writes none to it
  ([git][git]). The core keeps the commit the task's `HEAD` names with the sheet, as the **sheet's commit**, and runs
  `read-tree` of that commit's tree into a temporary index, `git add -- <paths>` for the changed files with
  `GIT_WORK_TREE` set to the task's folder, then `write-tree`. From there `git add` reads the task folder's
  `.gitattributes` files, nested ones too, and the shared git folder's `info/attributes`, which the core copies into the
  temporary folder ([gitattributes][gitattributes]). The user's own attributes file isn't read, so a rule only there
  doesn't apply.
- **A repository with no commit yet.** Its `HEAD` names a branch with no commit, so the sheet has no tree to read, and
  step 3 below no `<old>`. E6 Code doesn't make a first commit: for such a task, Commit is off, no sheet is drawn, and
  the task says that the repository has no commit yet and that its first commit is made outside E6 Code. Making a first
  commit from E6 Code is left to a later decision.
- **What the experiments showed.** In E4 the blobs were the ones `git add` gives in the repository, on both gits,
  while a clean filter and a `post-index-change` hook in the repository's settings, which ran for the repository's
  own `git add`, didn't run. In E5 the tree was the same too, modes and links included, and the repository's object
  folder gained nothing. Without `core.autocrlf` a file with no attribute got another blob (E3), and without
  `core.filemode` an executable bit that the repository ignores went in (E5).
- **Filtered files.** A changed path whose `filter` attribute is set, by `git check-attr filter` in the same folder
  (E4), is refused: a filter with no driver is a no-op ([gitattributes][gitattributes]), so adding around it would
  commit what git-crypt or Git LFS ([configuring LFS][lfs-config]) would have changed.
- **The press.** On **Commit** the core builds the tree again the same way, from the sheet's commit, not from a new read
  of `HEAD`, with `GIT_OBJECT_DIRECTORY` set to the shared git folder's `objects` ([git][git]). If its ID isn't the one
  the sheet showed, a file changed meanwhile: the sheet is drawn again and the user presses again. Otherwise the commit
  is that tree, with the sheet's commit as its one parent (`commit-tree -p`, [git-commit-tree][git-commit-tree]),
  unsigned (`--no-gpg-sign`), with the author and committer the sheet showed, passed as `GIT_AUTHOR_*` and
  `GIT_COMMITTER_*`.
- **The task's branch.** A task in the repository folder shares the folder's `HEAD` with the user's terminal and with
  every other task there, and any of them can switch the folder while the task runs or waits for its press. Another
  task's Commit does, when it moves the folder to a new branch (below). So the task's branch is the one the folder was
  on when the task started, as BD-013 gives it. The core keeps that name when the task starts; it can differ from the
  name BD-011 stored at dispatch, when the folder was switched while the task was Queued. A task that started with no
  branch keeps that it had none. The core reads the branch `HEAD` names as 0008 does, with `symbolic-ref --quiet HEAD`,
  and the commit it names as the sheet does. It draws the sheet only when `HEAD` names the task's branch, or no branch
  for a task that started with none. On the press, before it builds the commit and so before step 1, it reads `HEAD`
  again and goes on only when `HEAD` still names the task's branch, or none, and points at the sheet's commit. Otherwise
  the commit is refused, no ref and no index entry moves, and the sheet names the branch the folder is on now and the
  task's branch, which the folder must be switched back to before the task can commit. The sheet's commit is the one
  commit read from `HEAD` for the sheet: it is the new commit's parent and the `<old>` of step 3 and of the transaction
  below. Between this check and step 3 a short window stays, in which a switch of the folder isn't seen; step 3 still
  refuses when the task's branch itself moved. The Factory Reviewer's review of this record found, on git 2.54.0 and
  2.56.1, what happens without the check: tasks A and B ran on `main`, and neither had committed. A's Commit moved the
  folder to `e6/a`, and a task D started there. B's Commit moved the folder to `e6/b`. D's Commit then ran `update-ref`,
  which exited 0, and `e6/a` became D, B, A and the base, so B's file went into A's branch. Checking `<old>` alone
  doesn't close it: with `feature-x` at `main`'s commit and the folder on `main`, `update-ref` still moved `feature-x`.
  No experiment here tried either case.
- **Moving the branch and the index.** These commands run with the same built environment and the task's git folder as
  `GIT_DIR` and the shared git folder as `GIT_COMMON_DIR`, so the index and `HEAD` are the task's, and the branch and
  the objects are the shared git folder's. E14 ran with `GIT_DIR` alone, where git found the shared folder through
  `commondir`; a run with `GIT_COMMON_DIR` set too wasn't tried. git-config says that git refuses to read the settings
  of a repository that another user owns unless `safe.directory` names it ([git-config][git-config]); this record didn't
  try that. E6 Code doesn't count on it and passes no `safe.directory`, in settings or with `-c`: before the first step
  the core itself refuses a task whose folder, git folder or shared git folder another user owns, with a message, and
  nothing moves.
  1. The core reads the index with `ls-files -s` and records, for each path the commit adds, changes or removes, the
     entry there, its mode and blob, or that there is none. Each record must match the old commit's tree or the new
     one's at that path, where no entry matches a tree without the path. Otherwise the user staged something else
     there, and the commit is refused before anything moves.
  2. The index follows in one run: `update-index --add`, with `--cacheinfo <mode>,<blob>,<path>` for each path the
     commit adds or changes and `--force-remove <path>` for each path it removes. This changes only the index, writes
     no file and leaves every other entry, the user's staged ones too ([git-update-index][git-update-index]). In E7,
     on both gits, the same run without `--add` stopped at the path the commit added ("cannot add to the index -
     missing --add option?", exit 128). That failing run, and a run that found the git folder's `index.lock` held,
     left `ls-files -s` listing the same entries as before, the paths ahead of the failing one included. If this step
     fails all the same, the core reads the index again, puts back any recorded entry that differs, as in step 3,
     moves no branch, and refuses the commit with git's message.
  3. The branch moves with `update-ref -m "E6 Code commit" refs/heads/<branch> <new> <old>`, which refuses when the
     branch moved meanwhile ([git-update-ref][git-update-ref]). With `-m` the branch's reflog entry names E6 Code;
     without it, the entry has no message. E14 and E15 ran without `-m`; a run with it wasn't tried. When it refuses,
     the core puts the recorded entries back in one run: `update-index --add`, with `--cacheinfo` for each recorded
     entry and `--force-remove` for each path that had none. In E7 that run without `--add` stopped at the path the
     commit removed, and with it `ls-files -s` listed the same entries as before. If the put-back fails, the message
     names the paths whose entries it couldn't restore.

  All of them run with `-c core.hooksPath=/dev/null` ([git-config][git-config]), `-c core.fsmonitor=false`,
  `-c hook.<event>.enabled=false` for every event in [githooks][githooks], and `-c hook.<name>.enabled=false` for
  every hook name in settings, read again just before ([git-hook][git-hook]).
- **A task on the default branch.** A task in the repository folder can run on its default branch ("Works on main",
  BD-011) or on no branch. As proposed (open choice 8), its commit doesn't go there: the sheet names a new branch, from
  the app's template and the task's title, which the user can edit (point 7). Step 3 then makes that branch and moves
  the folder to it in one transaction, `update-ref -m "E6 Code commit" --stdin` with these lines
  ([git-update-ref][git-update-ref]):

  ```text
  start
  create refs/heads/<name> <new>
  option no-deref
  symref-update HEAD refs/heads/<name> oid <old>
  commit
  ```

  In E15, on both gits, this made the branch and pointed `HEAD` at it, and the default branch and the folder's files
  stayed as they were. It refused, and moved nothing, when `HEAD` had moved meanwhile ("cannot lock ref 'HEAD': is
  at … but expected …") or the name was taken ("reference already exists"). With no branch checked out it worked the
  same way. Without `option no-deref` the same `symref-update` exited 0 but made the default branch itself point to
  the new one. A check of the default branch's own value can't join the transaction: git refused any `verify` of it
  next to a change of `HEAD` ("multiple updates for 'HEAD' (including one via its referent 'refs/heads/main') are
  not allowed"). So the transaction checks `HEAD`'s value only. The check of the task's branch above refuses a
  folder that has moved to another branch before step 1; when `HEAD` moves to another branch at the same commit in
  the window after that check, the transaction goes ahead and leaves that branch alone (E15). When it refuses, the
  core puts the index back as in step 3. Before the transaction, the core lists the branches with
  `for-each-ref --format=%(refname) refs/heads/` and, comparing names after case folding and Unicode normalisation,
  refuses a name that equals a branch or `HEAD` (`MAIN` or `head` next to `main`), lies under one (`Main/x` next to
  `main`), lies above one (`FEATURE` next to `feature/a`), or shares a leading part with one that differs only in
  case or normalisation (`Feature/b` next to `feature/a`). git's own check isn't enough: Security's check of this
  record found that on a disk that ignores case, with the default branch kept only in `packed-refs`,
  `create refs/heads/MAIN` moves the default branch. No experiment here tried it. A name that passed is kept as a
  type that only this check makes, and the transaction takes only that type. A task on any other branch, and every
  worktree task, uses step 3 as written. Once the transaction has gone through, the task's branch (above) becomes
  the new name, so point 6 pushes that branch, never the default one.
- **Why not `read-tree -m`.** In E7, with a file that was changed but not staged, `read-tree -m <tree>` failed on both
  gits with "Entry 'a' not uptodate. Cannot merge." It left the old entries, so the commit's changes showed as staged
  in reverse. The three steps above left only the file the user had staged. When `update-ref` refused, putting the
  recorded entries back left the index as it had been. In fix round 3, with a path added, one changed and one
  removed, and the user's staged change, new file and removal outside the commit, the index after the three steps
  differed from the new commit only by the user's three entries, on both gits.
- **Hooks in settings.** git runs hooks named in settings (`hook.<name>.command` with `hook.<name>.event`) besides the
  hooks folder ([git-hook][git-hook]), so `core.hooksPath=/dev/null` alone isn't enough. In E1, a
  `reference-transaction` hook set in a repository's settings ran during `update-ref` with `core.hooksPath=/dev/null`
  on both gits. With `hook.reference-transaction.enabled=false` it still ran on Apple's 2.54.0 and didn't on 2.56.1;
  with `hook.<name>.enabled=false` it ran on neither. At start the core tries this on the git that 0004 found, and a
  git that ignores `hook.<event>.enabled` can't commit from E6 Code: the sheet says so and names the git found.
  Disabling by name alone would leave a gap between reading the names and running git. This refuses the commit only.
  Pushing and fetching with the token use point 6's git whatever its version: they run in the token folder, whose
  settings the core writes, so no hook from the repository's settings is there to run. In E8 a push and a fetch from
  that folder, with the Command Line Tools' 2.54.0, ran none.
- Test, `hostile_repository_config_runs_nothing`: a repository whose settings and attributes name a hooks folder, a
  hook in settings for every event, a file watcher, a filter driver on every path, a signing program, an SSH command,
  a credential helper and an included settings file, each of which writes a canary file. A commit and a push write
  no canary.
- Test, `nothing_commits_or_pushes_before_press`: drawing the sheet moves no ref and leaves the task's index and the
  shared object folder as they were; no push starts until the press.
- Test, `commit_keeps_files_the_user_staged`: a commit that changes a file the user didn't stage, removes one and adds
  a new one, while the user has staged a change, a new file and a removal outside the commit, leaves the user's three
  entries staged and nothing staged in reverse. Test, `other_staged_blob_refuses_commit`: a path staged with a third
  blob refuses the commit, and no ref or index entry moves. Test, `index_step_failure_moves_nothing`: with the
  task's git folder's `index.lock` held, step 2 fails, no ref moves, the index lists the entries it listed before,
  and the message is git's. Test, `index_put_back_when_branch_moved`: with a path added, one changed and one
  removed, the branch moves after the press, `update-ref` refuses, and the index lists the entries it listed before.
- Test, `worktree_task_commits_and_pushes_from_its_own_folders`: the repository folder has a staged change and an
  unstaged edit of a file, and a worktree task changes the same file and adds one. The commit holds the task's files,
  the worktree's branch moves, and the push lands on the fake GitHub. The repository folder's index, `HEAD`, branch
  and files are as they were. Run with the repository folder as the work tree or its git folder as `GIT_DIR`, as in
  E14, the test fails. Test, `worktree_git_file_pointing_elsewhere_is_refused`: a worktree whose `.git` file names
  another git folder, or whose git folder's `gitdir` names another folder, is refused before the first step, and
  nothing moves.
- Test, `commit_from_default_branch_goes_on_new_branch`: a task in the repository folder on its default branch, and one
  on no branch, each commit on the branch the sheet named, `HEAD` names it, and the default branch and the files stay as
  they were. With the default branch moved after the press, or the name taken, the commit is refused, no ref moves, and
  the index lists the entries it listed before. On a disk that ignores case, with `main` only in `packed-refs`, a sheet
  that names `MAIN`, `Main/x` or `head` is refused before the transaction, and so are `FEATURE` and `Feature/b` next to
  a branch `feature/a`. `main` stays where it was. With `main` as a loose ref the same names are refused too, and a name
  that matches no branch goes ahead.
- Test, `commit_refused_when_folder_moved_to_another_branch`: a task in the repository folder whose folder moved to
  another branch between the sheet and the press is refused, and no ref and no index entry moves. Tasks A and B start on
  `main`; A's commit moves the folder to `e6/a`; a task D starts there; B's commit is then refused, and `e6/a` never
  holds B's file. With `feature-x` at `main`'s commit, a task that started on `feature-x` is refused once the folder is
  on `main`, and `feature-x` stays. Test, `repository_with_no_commit_offers_no_commit`: in a repository with no commit,
  Commit is off, no sheet is drawn, and no ref, index entry or object moves.
- Test, `repository_another_user_owns_is_refused`: the owner check, given a user ID other than the one that owns the
  folders, refuses the task's folder, its git folder and the shared git folder each before the first step, and
  nothing moves. A test can't make a folder another user owns, so a live check does, on a Mac with a second
  account.

### 6. Push

- **The target.** Only `https://github.com/<owner>/<repo>`, where owner and name come from the remote as 0008 reads it
  and `GET /repos/{owner}/{repo}` with the token confirms them; the repository is kept by its ID ([best practices for
  apps][app-practices]). Only the task's branch is pushed: a worktree task's own branch, or, for a task in the
  repository folder, the one the folder was on when the task started (point 5), which for a task that started on the
  default branch or on no branch is the new one from point 5, as:

  ```sh
  git push --porcelain --no-verify --no-signed --no-recurse-submodules \
    --end-of-options <url> <commit>:refs/heads/<branch>
  ```

  The refspec has no `+`, so git sends only a fast-forward, never tags, and never more than the one ref
  ([git-push][git-push]); `--end-of-options` keeps a value from being read as an option ([gitcli][gitcli]). The core
  refuses the repository's default branch, which the same API answer names; a commit made on it goes on a new branch
  first (point 5).
- **What the push sends.** A push sends every commit GitHub doesn't have yet, not only the one on the sheet: a task that
  started on another task's new branch (open choice 8) has its branch built on that task's unpushed commits, so its push
  carries them. Before pushing, a fetch with the token (below) brings GitHub's head of the branch, or of the default
  branch for a new branch, into a ref the core owns, and `rev-list <commit> --not <that ref>` lists the commits the push
  will send ([git-rev-list][git-rev-list]). Point 7 checks each of them. In E10 and E12 this listing worked in a shallow
  clone and in a partial one. The sheet names that head, and the press approves the push against it: right before the
  push the core fetches again, and if GitHub's head isn't the one the sheet named, the push stops and the listing, point
  7's checks and the sheet start over. Between that fetch and git's own read of GitHub's head a short window stays, in
  which git still sends only a fast-forward ([git-push][git-push]).
- **The token git.** Only a git that no other program of the user can change gets the token. Before each run with the
  token, the core checks it by a rule, not by trusting a place, and runs the git it checked:
  - **Candidates,** in this order: `/opt/homebrew/bin/git`, `/usr/local/bin/git`, the `usr/bin/git` of the folder
    that `xcode-select --print-path` names when run without `DEVELOPER_DIR`, and
    `/Library/Developer/CommandLineTools/usr/bin/git`. These are 0004's places without `PATH`, then the Command Line
    Tools'. Nothing comes from `PATH` or `DEVELOPER_DIR`: `xcode-select --print-path` printed whatever `DEVELOPER_DIR`
    held, even a folder that doesn't exist (E6). `/usr/bin/git` follows `DEVELOPER_DIR` too: in E6, with it naming
    the Command Line Tools' folder, their git ran, and a folder the user made holding only `usr/bin/git` was refused
    ("invalid DEVELOPER_DIR path", with no `xcrun` there). A folder that also holds an `xcrun` wasn't tried, so
    `/usr/bin/git` isn't a candidate. Each candidate is taken at its real path after links. One that fails is skipped,
    with its reason kept for the message; the first that passes runs.
  - **Files checked:** the git; its exec path, as `git --exec-path` prints it when the core runs the git's real path
    ([git][git]), taken at its real path; and every entry in that folder, each at its real path after links. The
    folder must hold `git`, `git-remote-http` and `git-remote-https`.
  - **Owners:** each of those files, and every folder from each of them up to `/`, is owned by root, and none can be
    written by the user, by a group the user is in, or by others, through its mode bits or an ACL entry.
  - **Libraries:** every Mach-O file among them loads only libraries named by a full path under `/System` or
    `/usr/lib`. The core reads the names from each file's load commands itself. A name that starts with `@rpath`,
    `@executable_path` or `@loader_path`, or any `LC_RPATH` entry, fails.
  - **The run:** git starts from the checked real path, with `--exec-path=<the checked folder>` ([git][git]), and
    with no `DEVELOPER_DIR`, no `GIT_EXEC_PATH` and not the app's `PATH` (the built environment, below).
  - With none passing, pushing and fetching with the token stop with "E6 Code pushes only with a git that the system
    protects. Install Apple's Command Line Tools, then try again.", followed by each candidate and its reason.
- **What E6 showed.** Examples on this Mac, with these versions; on another Mac the rule decides when it runs. The
  Command Line Tools' git passes the parts E6 tried: every folder up to it is `root wheel` and mode 755 with no ACL,
  its exec path holds no entry the user owns or a group or others can write, and `otool -L` of its `git-remote-http`
  named only libraries from `/System` and `/usr/lib`. E6 didn't check the exec path's entries for ACLs or at their
  real paths, nor list the libraries of `git` itself or of `git-remote-https`; the review reported no `LC_RPATH` in
  that git and its `git-remote-http`. The build's live check runs the whole rule on it. Xcode's git fails: the user
  is in the `admin` group, and `/Applications` is `drwxrwxr-x root admin`, so a folder on its path can be written by
  the user; no swap was tried. Homebrew's git fails twice: its folders belong to the user, and in E6 its
  `git-remote-http` loaded `/opt/homebrew/opt/pcre2/lib/libpcre2-8.0.dylib` and
  `/opt/homebrew/opt/gettext/lib/libintl.8.dylib`, outside `/System` and `/usr/lib`. By the same rule, Xcode's git would
  pass where no folder on its path can be written by the user, and a git in root-owned folders would fail if it
  loaded a library from the user's folders.
- **The token folder.** Each run with the token gets a new folder, made by the core with mode 0700 in E6 Code's data
  folder, and never used for a second run with the token; reads without it, as in point 9, may use it later. The core
  makes it with `git init --bare` from an empty template folder and the repository's object format
  (`--object-format`, [git-init][git-init]), then writes its `config` and `objects/info/alternates`, which names the
  shared git folder's `objects` (point 5), and a copy of the shared git folder's `shallow` file when there is one
  ([gitrepository-layout][gitrepository-layout]). In E10 a folder in the default format couldn't read a SHA-256
  repository's objects, and without `shallow` a walk of a shallow clone's whole history failed; the push worked either
  way. In E14, on both gits, a push of a worktree task's commit worked with `alternates` naming the shared git folder's
  `objects`; naming the task's git folder's, which has none, it failed ("object directory … does not exist") and
  the stand-in for GitHub got nothing. A fetch writes its objects into this folder and none into the repository
  (E8). Through `alternates` git reads the repository's objects only. The one other thing it read from the repository
  in E8, its refs during a fetch, through a git started there, is turned off below (`core.alternateRefsCommand`).
- **The whole-folder check.** Right before git starts, the core compares the folder's full list of entries, and every
  file's bytes, with what it wrote. A `commondir`, `config.worktree` or `info/` entry, any other extra entry, or any
  changed byte refuses the run; `objects/info/alternates` passes only as written. In E8, URL-scoped keys
  (`[http "https://github.com/o/r"]`) added to the folder's `config` beat the plain keys given with `-c`, and an
  `insteadOf` rule there sent the push elsewhere. In E12, a planted `commondir` brought in every key of its target's
  `config` while the folder's own `config` stayed byte for byte the same; the check refused the run.
- **Settings on the command.** Each run with the token adds, in this order:
  - `-c credential.helper=`, which empties the helper list ([gitcredentials][gitcredentials]), then
    `-c credential.https://github.com.helper=<the snippet below>`. Both go in `-c`. In E12b, on both gits, with the
    helper set through `GIT_CONFIG_COUNT` and the reset in `-c`, git asked no helper, in the transport's git and in a
    top-level `git credential fill` alike ("could not read Username"). Options given with `-c` override
    `GIT_CONFIG_COUNT` ([git-config][git-config]), so the reset emptied the list after the helper was added; with
    both in `-c`, or both through `GIT_CONFIG_COUNT`, the helper answered.
  - `-c http.extraHeader=` and `-c http.followRedirects=false`.
  - For the exact push URL `<url>`: `http.<url>.proxy=`, `.sslVerify=true`, `.sslCAInfo=/etc/ssl/cert.pem`,
    `.sslCAPath=/var/empty`, `.curloptResolve=`, `.cookieFile=`, `.saveCookies=false`, `.extraHeader=` and
    `.followRedirects=false`. A key for a URL beats the plain key ([git-config][git-config]). In E12 these won over
    the same keys in the folder's `config` and in a `commondir` target, a `https://*.com` wildcard included, and an
    empty value came last in the multi-valued keys. An empty `curloptResolve` resets the list, and an empty
    `cookieFile` keeps only the server's new cookies within one connection ([git-config][git-config]).
  - The CA values aren't empty: in E12 empty ones stopped TLS ("error setting certificate verify locations"). The
    token git's curl named `/etc/ssl/cert.pem` as its own CA file, and `/var/empty` is an empty folder; the core checks
    both as it checks the git. With them, a planted CA file or folder didn't apply and GitHub answered. An empty proxy
    also turns off the proxy variables ([git-config][git-config], E12).
  - `-c core.alternateRefsCommand=/usr/bin/true`: during a fetch git lists the alternate's refs with a program (E8),
    and in E12 a bare `true` ran a stand-in found on `PATH`, where `/usr/bin/true` didn't.
  - point 5's hook settings, with point 5's built environment plus `PATH=/usr/bin:/bin`, `GIT_ALLOW_PROTOCOL=https`,
    `GIT_NO_REPLACE_OBJECTS=1` and `GIT_NO_LAZY_FETCH=1` ([git][git]), and `GIT_DIR` set to the token folder.
- **The channel.** No helper program ships (decided in review). The helper is a `/bin/sh` snippet that uses only the
  shell and `/bin/cat`:

  ```sh
  !f() { test "$1" = get || return 0; test -p /dev/fd/3 || return 0; t=$(/bin/cat <&3);
  test -n "$t" || return 0; printf "username=x-access-token\npassword=%s\nquit=1\n" "$t"; }; f
  ```

  (one line in the setting). For each run the core makes an anonymous pipe and marks both ends close-on-exec before
  it starts any program, so no program inherits either end by default. The approved git alone gets the read end, as
  fd 3, named explicitly when the core starts it. The write end never leaves the core, which writes the token and
  closes it. Every other program the core starts, agents and setup scripts among them, gets only the descriptors the
  core names for it. No FIFO and no socket: in E9 another program of the user read a FIFO's token first.
  git runs a helper's value through the shell ([gitcredentials][gitcredentials]), and in E12 it used `/bin/sh`, not an
  `sh` first on `PATH`. `printf` is part of the shell, so the token is in no program's arguments. The pipe can be read
  once: a second `get` in the same run got nothing and git stopped (E9, E12), as it did without fd 3. The answer is
  `username=x-access-token`, the token as the password ([choosing permissions][permissions]) and `quit=1`. git
  compares the host exactly ([gitcredentials][gitcredentials]): in E5 it asked for `github.com` and not for
  `api.github.com`, `gist.github.com` or `github.com.example.invalid`.
- **Where fd 3 goes.** The core hands fd 3 to the approved git only, but git passes it on to every program git starts.
  That is safe only while git runs nothing from settings, which the token folder and the settings above ensure, and
  `--no-verify` skips the pre-push hook. In E12 a transport program that git started found the pipe at fd 3 and got
  the token, with the token in none of its arguments or environment; another program of the user, started at the
  same time, found no pipe at fds 3 to 9, and no FIFO or socket in the token folder, the data folder or the temporary
  folder. That run was an `ls-remote` through the stand-in transport, not a push, and git exited 128 because the
  stand-in speaks no protocol.
- **No token in a child's arguments or environment.** `ps -E` was blocked here (E12), so in E13 each program wrote
  down its own arguments and whole environment. git, the programs it starts by name and the helper's `/bin/sh` each
  ran behind a small logger: the stand-in core started git through one, a folder named by `GIT_EXEC_PATH` ([git][git])
  held one for each program, and the helper's setting started one before the snippet, given the shell's script. Two
  pushes ran from a token folder, with the token git, the snippet and fd 3. One went through the real
  `git-remote-https`, with `github.com` resolved to `127.0.0.1`, so that nothing left the Mac, and
  `http.proactiveAuth=basic`, so that git asked for the credential before any request: `git push`,
  `git remote-https`, `git-remote-https` and the helper's `/bin/sh` left records. The other went through a stand-in
  transport that asked `git credential fill` twice, and seven programs left records. Every record had fd 3 as a pipe,
  and none held the token. Each record held two canaries, one set in the environment and one in a `-c` setting, so
  none was cut short, and the records matched the programs in git's trace. `/bin/cat` gets no arguments and the
  shell's environment. E13 covers the credential's first handling only: git starting the helper and, through the
  stand-in transport, the helper's answer reaching `git credential fill`. Whether the real `git-remote-https` gets
  the token and how it sends it over HTTP, `pack-objects`, and any program a push starts after its first request stay
  open (What the docs didn't settle).
- **What is left: the same user.** The core and git run as the user, and the token folder sits in E6 Code's data
  folder, which the user's own programs can write. So a program already running as the user can still change the
  token folder between the whole-folder check and git's read of it, or during the run, for example to add keys the
  core doesn't pass; and it could attach a debugger to git or to the core, which wasn't tried. The checks narrow this
  to the one run; they don't close it. Pushing from inside the signed app would close what concerns git and its
  folder (Alternatives, open choice 1).
- **Fetches** with the token follow the same rules, adding `--no-tags`, `--no-recurse-submodules`,
  `--no-auto-maintenance`, `--no-write-commit-graph` and `--refmap=` so no configured refspec applies
  ([git-fetch][git-fetch]).
- Test, `url_rewrite_to_listener_sends_it_nothing`: a local listener, and an `insteadOf` rule, a `pushInsteadOf` rule,
  a `pushurl`, an `http.proxy` and a credential helper pointing at it in the repository's and the home folder's
  settings. A test can't write `/etc/gitconfig`, so it sets the same rules in E6 Code's own environment, through
  `GIT_CONFIG_SYSTEM` naming a settings file, `GIT_CONFIG_COUNT` and `GIT_CONFIG_PARAMETERS`, and shows that the built
  environment drops all three. The push lands in the fake GitHub's bare repository; the listener gets no connection.
- Test, `credential_helper_asked_for_github_com_only`: for a remote on any other host, git doesn't start the helper.
- Test, `token_git_ownership_checked_up_to_root`: a test can't make files that root owns, so the check is given the
  owner to trust and the user and groups to check for, as in `repository_another_user_owns_is_refused`, over folders
  the test makes. A git with its exec path passes. A file or folder on the way to `/` that the user owns, one that a
  group of the user or others can write, and one that the user can write through an ACL entry each fail the
  candidate; with none passing, the message names each candidate, its reason and the Command Line Tools. A pass with
  root as the owner is the live check.
- Test, `token_git_checked_at_resolved_path`: a candidate that is a link is checked and run at the link's target, and
  an exec path entry that links to a file the user can write fails the candidate.
- Test, `token_git_helper_checked`: an exec path without `git-remote-https`, or with one the user can write, fails
  the candidate. With `DEVELOPER_DIR`, `GIT_EXEC_PATH` and `PATH` in E6 Code's own environment naming folders that
  hold a stand-in git and helpers that write a canary, neither the check nor the run uses them, and no canary
  appears.
- Test, `token_git_library_rule`: programs built by the test that load a library through `@rpath`,
  `@executable_path` or `@loader_path`, that carry an `LC_RPATH` entry, or that load one from a temporary folder each
  fail the library part of the rule.
- Test, `token_folder_with_extra_entry_is_refused`: a `commondir`, a `config.worktree`, an `info/` folder, any other
  extra entry, or a changed byte in `config` or `objects/info/alternates` refuses the run before git starts.
- Test, `planted_http_keys_do_not_apply`: proxy, CA file, CA folder, resolve, cookie and header keys, scoped to the
  push URL and to a wildcard, in the folder's `config` and in a `commondir` target. The check refuses each; run past
  the check by the test, the push still lands in the fake GitHub and the listener gets nothing.
- Test, `token_reaches_only_git`: during a push to the fake GitHub, a program of the same user started apart from E6
  Code, and a program the core starts as an agent, each go through every descriptor they hold, up to their limit,
  and none is an end of the token's pipe. No FIFO or socket appears in the token folder, the data folder or the
  temporary folder, and a second read of fd 3 gets nothing. Run past the git check by the test, as in
  `planted_http_keys_do_not_apply`, git runs behind a logger, with an exec path folder of loggers in place of the
  checked one and a logger before the helper's snippet, all set by the test as in E13. Every program in git's trace,
  `pack-objects` included, has a record that holds both canaries, and no record holds the token.
- Test, `alternate_refs_command_runs_nothing_from_path`: a `true` first on `PATH` writes a canary; a fetch writes
  none.
- Tests, `push_from_sha256_clone`, `push_from_shallow_clone` and `push_from_partial_clone`: each pushes to the fake
  GitHub, and the commits listed before the push are the ones that land.

### 7. Publishing

- **What the user reviewed.** The commit holds the tree the sheet showed: a file that changed after the sheet was
  drawn makes the press draw the sheet again (point 5).
- **Refused before any push,** each with its own message:
  - a repository that uses Git LFS: a `.gitattributes` file in the commit's tree, or the shared git folder's
    `info/attributes`, that sets `filter=lfs`, which is what `git lfs track` writes ([configuring LFS][lfs-config]),
    or a changed file that is an LFS pointer, whose first line is `version https://git-lfs.github.com/spec/v1`
    ([Git LFS][lfs]);
  - a changed path with any other `filter` attribute (point 5);
  - a change under `.github/workflows/`, which also needs the Workflows permission the App lacks
    ([choosing permissions][permissions]).
- **Before any push,** every commit the push will send (point 6) is screened, not only the one on the sheet: the files
  it changes, as they are in that commit, by the secret block below, and its message by the secret block and by the
  words block's checks for paths and names. The refusals above apply to each of them too. A hit stops the push before
  git starts, with a message that names the commit and the kind of hit, not the text. The pull request's own check
  stays where it is, when the pull request is opened.
- **Bound to GitHub's head.** The press approves the push against the head of the branch on GitHub that the sheet
  named; if that head moved, the push stops and starts over (point 6).
- **Published history.** A push is a fast-forward only: the refspec has no `+`, and git runs with no `--force`,
  `--force-with-lease`, `--delete` or `--mirror` ([git-push][git-push]). E6 Code never deletes a branch on GitHub and
  never rewrites a commit it has pushed: a change after a push is a new commit on top.
- **Commits E6 Code didn't make.** The core keeps the IDs of the commits it made. As proposed (open choice 7), a
  commit among those a push sends that isn't one of them, such as an agent's, stops the push: a sheet shows each such
  commit, with its message, author and files, and the push waits for the user's press there.
- **Opening the pull request** (`POST /repos/{owner}/{repo}/pulls`, [pulls API][pulls-api]) first lists every file, none
  folded away, and blocks while any looks like a secret: at least each GitHub token family by the prefix that
  [token formats][token-formats] gives for it (classic and fine-grained personal access tokens, OAuth access tokens, and
  a GitHub App's user access, installation access and refresh tokens), matched with no fixed length, since installation
  tokens minted from 2026-04-27 can be longer than 40 characters ([token formats][token-formats]), private-key blocks,
  and `.env`-style lines that set a name ending in `KEY`, `SECRET`, `TOKEN` or `PASSWORD`, in any case, to a value that
  isn't empty. Cloud providers' key formats stay open for the build to add (What the docs didn't settle). Each
  pattern gets a test.
- **The words.** The title, description, branch name and commit message start from the app's template and the task's
  title only, and the user can edit them: a worktree's branch name in the dispatch form (BD-011), the others on the
  sheet. Before the user sees them, and again after any edit, the core blocks any that holds the home folder's path, the
  repository's path, the Mac's user name or the GitHub login. Transcripts, agent memory and notes never enter them. The
  branch name passes git's ref rules ([git-check-ref-format][git-check-ref-format]) and may not start with `-`; a new
  branch's name also passes point 5's check against the branches already there.
- **Through the agent.** SPEC.md has the user commit, push and open a pull request by hand or through the agent. This
  record covers the user's own press; the agent's route is left to a later decision. Under BD-013 the agent's commands
  get no network and can't write the repository's git data, so for now a commit the agent makes fails, and BD-020 leaves
  Commit, push and **Open PR** to BD-023. That later decision keeps what this one holds: the agent never gets the token,
  nothing is committed, pushed or opened without the user's press, the words follow this point, and commits E6 Code
  didn't make, such as the user's own from a terminal, or an agent's once a route allows one, are shown and pressed
  first (open choice 7).
- Test, `every_pushed_commit_screened_for_secrets_and_words`: a push of three commits to the fake GitHub, where the
  first adds a file that matches the secret block and the last removes it, stops before git starts, and so does one
  where a commit's message holds the home folder's path or matches the secret block. The fake GitHub gets nothing.
- Test, `push_stops_when_github_head_moved`: the branch on the fake GitHub moves after the sheet is drawn; on the
  press, the push stops, the fake GitHub's branch keeps its new head, and the sheet is drawn again with the new list.

### 8. Approve and merge

- Each happens only on the user's press and pins the head commit the user saw.
- **Approve** sends `event: APPROVE` with `commit_id` set to that commit ([reviews API][reviews-api]). The docs don't
  say GitHub refuses a `commit_id` that is no longer the head, so the core reads the head right before and refuses if
  it moved.
- **Merge** sends `PUT /repos/{owner}/{repo}/pulls/{pull_number}/merge` with `sha` set to that commit, which GitHub
  refuses with 409 when the head moved, and `merge_method: squash` unless the user picks another
  ([pulls API][pulls-api]).
- **What it waits for.** Every check run `success`, `neutral` or `skipped` ([check runs API][checks-api],
  [protected branches][protected]); the combined status `success`, or no statuses at all, which GitHub reports as
  `pending` ([statuses API][statuses-api]); `reviewDecision` not `REVIEW_REQUIRED` or `CHANGES_REQUESTED`, of the
  three values `APPROVED`, `CHANGES_REQUESTED` and `REVIEW_REQUIRED`; and `mergeStateStatus` `CLEAN`, "Mergeable and
  passing commit status." Every other value, `BLOCKED` ("The merge is blocked.") and `UNSTABLE` among them, waits
  ([GraphQL pull requests][graphql-pulls]).
- **Branch rules.** By default branch protection doesn't bind admins ([protected branches][protected]), and a ruleset
  can let some roles or apps bypass it ([rulesets][rulesets]); E6 Code doesn't count on GitHub stopping an admin. It
  reads the base branch's active rules (`GET /repos/{owner}/{repo}/rules/branches/{branch}`, Metadata read,
  [rules API][rules-api]), and a rule it doesn't evaluate itself refuses the merge in E6 Code. That endpoint returns
  the rules of rulesets only ([rules API][rules-api]). Reading a branch's classic protection needs the Administration
  permission ([branch protection API][branch-protection-api]), which the App doesn't ask for, so E6 Code sees that
  protection only through `mergeStateStatus`. A base branch with a merge queue (`isMergeQueueEnabled`,
  [GraphQL pull requests][graphql-pulls]) isn't merged from E6 Code: the plain merge doesn't support queues
  ([pulls API][pulls-api]).
- Test, `merge_refuses_when_head_moved` and `merge_waits_for_checks_and_approvals`, against the fake GitHub.
- Live check, as a repository admin: on a base branch with classic protection whose required review or status check
  isn't met, and that doesn't bind admins, E6 Code's merge waits. If it doesn't wait, merging from E6 Code stays off
  until this record is changed.

### 9. Other people's pull requests

- Their text, files, branch names and check output are untrusted.
- **Fetched by number,** as `pull/<number>/head` ([checking out PRs][pr-local]), never by branch name. The fetch runs
  with the token by point 6's rules, in a new token folder: the pull request's objects go into that folder's own
  object store and its head into a ref the core owns there, never into the user's repository. The review folder is
  written from that token folder.
- **Names from GitHub.** A branch name passes git's ref rules and may not start with `-`; it goes after
  `--end-of-options` ([gitcli][gitcli]). A path may not be absolute or hold a `..` or a `.git` part. Parts are compared
  after case folding, Unicode normalisation and dropping the hidden characters of point 12, so `.GIT`, `.Git` and a
  `.git` with a zero-width character in it count as `.git`. Two paths that compare the same that way are refused too.
- **The review folder.** A review of someone else's pull request starts only on a press. The core writes the files
  itself from `ls-tree -r -z` and `cat-file` into a folder of its own, outside the user's projects, and makes it
  read-only. A link is written as a text file, and a submodule is listed, not fetched.
- **The run, as proposed.** The tool runs there with no project or user add-ons and no approvals, and the only host
  it can reach is its own API's.
- **Can it read the user's secrets or reach other hosts?** For Claude Code and Codex, the two tools E6 Code starts
  (BD-009), the allowed sources don't say how a run is held to that. Until the live checks set a tool's limits, it
  counts as unrestricted: able to read the user's secrets and to reach any host. So it reviews strangers' pull
  requests only after the user accepts that for that tool in Settings (open choice 4). Live checks: a canary file
  outside the folder stays unread, and a host other than the tool's API gets no connection.
- Test, `others_pull_request_fetched_into_token_folder`: a fetch of a pull request from the fake GitHub leaves the
  user's repository's refs and object folder as they were, and the review folder holds the pull request's files.
- Test, `review_run_has_only_api_host_no_addons_or_approvals`: the tool's run starts with no project or user add-ons
  and nothing approved in advance, and its settings allow no host but the tool's API.

### 10. Posting

- **Someone else's pull request.** An agent's review is a draft in E6 Code. It posts only after the user reads it and
  presses **Post**.
- **The user's own task pull requests.** Automatic reviews post as comments only (`event: COMMENT`), one per new head
  commit, with `commit_id` set to it ([reviews API][reviews-api]). A review is blocked when it holds a secret or a
  local path, as in point 7. An `@` before a name is dropped and the name set in a code span, so GitHub mentions no
  one ([formatting syntax][md]).
- **Approving your own pull request.** "Pull request authors cannot approve their own pull requests"
  ([reviewing changes][reviewing]). The pages read don't say whether GitHub refuses Request changes on your own pull
  request, and E6 Code never sends it there.

### 11. Other people's text to an agent

- Comments, check logs and review notes reach a task's agent only when the user presses **Send to agent** after
  seeing them.
- They arrive wrapped in a block labelled as someone else's text, with its author and where it came from, and with
  hidden characters shown as in point 12. They are data in the agent's message: the task keeps its approval mode,
  nothing is approved because of them, and they grant no permission. A command they ask for runs only if the agent
  asks for it and the task's normal approval lets it.
- Test, `command_in_others_text_needs_normal_approval`: in a task that asks before running commands, a comment
  saying "run" and a command reaches the agent on a press; the command doesn't run until the user approves it.
- Automatic reviews run only for commits E6 Code itself pushed: the core keeps the commit IDs of its own pushes.

### 12. Display

- **Plain text.** Pull request and review text is fetched as text (`application/vnd.github.text+json` and
  `application/vnd.github-commitcomment.text+json`, [pulls API][pulls-api], [reviews API][reviews-api]) and shown as
  plain text. A Markdown image or HTML comment shows as its source, since GitHub would hide or load it
  ([formatting syntax][md]). No remote image loads.
- **Hidden characters.** The set is the one BD-018 lists for a paste and BD-020 marks in a diff: Unicode category Cf,
  U+2028, U+2029 and the control characters other than tab and line end, DEL (U+007F) and U+0080 to U+009F among
  them. Category Cf holds the zero-width characters (U+200B to U+200D, U+2060, U+FEFF), the soft hyphen, the
  bidirectional controls (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) and the tag characters; every
  code point from U+E0000 to U+E007F counts, assigned or not. Each shows as a visible mark with its Unicode number, as
  in BD-020's "U+202E". Text sent to an agent gets the same marks (point 11). This is other people's text; a note of
  the user's own goes to an agent with the characters themselves, as BD-020 says.
- **Links** show their full address and open in the browser only on a press.

### 13. Quota

- **Polling.** Requests run one at a time ([REST best practices][rest-practices]), conditionally with `If-None-Match`
  or `If-Modified-Since`; a 304 doesn't count against the user's limit ([REST best practices][rest-practices]). A
  repeated request waits at least its `x-poll-interval` when a response carries one
  ([REST best practices][rest-practices]). Polling runs only while E6 Code is open, within the hourly budget of How E6
  Code learns about changes.
- **Limits.** The user's 5,000 requests an hour are shared with their other apps and tokens
  ([rate limits][rate-limits]). After a limit the core waits for `retry-after`, else for `x-ratelimit-reset` when
  `x-ratelimit-remaining` is 0, else at least a minute, then retries at growing intervals and gives up after five
  tries with a message ([rate limits][rate-limits], [best practices for apps][app-practices]). Writes are at least a
  second apart ([REST best practices][rest-practices]).
- **Sign-in.** Device-flow polling honours its interval (point 1). Next to the code, the sign-in screen warns the user
  to enter a code on GitHub only while E6 Code is showing it. GitHub warns that the device flow can be used to phish
  ([best practices for apps][app-practices]).
- **Agent reviews** count under the limit on tasks running at once, which BD-011 leaves to a later slice and BD-016
  v2.3 sets, and under BD-013's rule that a Claude Code run and a Codex run are never up at the same time, checked at
  every start across all tasks and repositories (BD-013 v2.8, "One coding tool at a time"): an agent review is a
  start like any other. BD-016's queue lines name tasks only, so how a running review shows there is left to its
  slice. Each reads at most 1 MB of diff, and they can be turned off in Settings.

### 14. Network

- **Hosts.** The token goes only to `github.com` (sign-in, refresh, git) and `api.github.com`, over HTTPS with the
  certificate checked: E6 Code's requests never turn that off, and git's runs have `GIT_SSL_NO_VERIFY` removed and
  `http.<url>.sslVerify=true` passed for the push URL, with the CA file and folder of point 6 ([git][git],
  [git-config][git-config]).
- **Redirects.** GitHub asks clients to follow redirects ([REST best practices][rest-practices]). The core follows
  one only to the same host over HTTPS, and stops without sending the token anywhere else; git treats every redirect
  as an error (`http.followRedirects=false`).
- **Responses.** An API response over 10 MB is cut off and refused. Each is read into a type that names its fields,
  and an unknown value where the type expects a list of known ones is an error.
- Test, `token_never_sent_to_other_host`: the fake GitHub redirects to a second host, which records nothing. Test,
  `wrong_certificate_gets_no_token`: a fake GitHub whose certificate the client doesn't trust receives no request
  with the token, from the core or from git.

### Offline

- **Works:** everything that doesn't need GitHub. Tasks and agents run, changes can be reviewed and committed, and the
  pull request lists show what was last fetched, with its time.
- **Waits:** sign-in, refresh, push, opening a pull request, posting, approving, merging and polling. A pressed action
  that can't reach GitHub fails with "GitHub can't be reached" and its button comes back; nothing runs later by
  itself, because the head it pinned may have moved. Polling starts again at the next round that reaches GitHub.
- **Long offline.** A refresh token lasts 6 months ([user tokens][user-token]); offline longer, the user signs in
  again.

### How E6 Code learns about changes

- **When.** A polling round at most every 60 seconds while E6 Code's window has focus, and at most every 5 minutes
  while it is open without focus; none when it is closed. The budget below and GitHub's `x-poll-interval` can only
  make a round wait longer.
- **What.** Each round reads, for each repository the user installed the App on:
  - its open pull requests;
  - for the user's task pull requests, the head, reviews, check runs and combined status, each conditionally.
- **The budget, as proposed** (open choice 3). E6 Code sends at most 1,000 API requests an hour, a fifth of the
  user's 5,000 ([rate limits][rate-limits]), and counts a request answered with 304 too. With N repositories and P
  task pull requests, a round sends N + 4P requests or more: each extra page of an answer is one more. The
  installation and repository listings that find the N repositories, and point 8's GraphQL reads, aren't part of a
  round: they run at start, at sign-in and on a press, and count against the same hour. A round starts only when both
  of these rules allow it:
  - **Spacing:** at least max(60, 3.6 × (N + 4P)) seconds after the round before while the window has focus, and
    max(300, 3.6 × (N + 4P)) seconds without focus. 3.6 seconds is an hour over 1,000, so the 60 seconds hold only
    while N + 4P ≤ 16; with N = 10 and P = 10 a round is 50 requests and waits at least 3 minutes.
  - **Room:** the last hour's requests, the rounds with their extra pages and the listings and reads above alike,
    plus N + 4P, come to at most 1,000. An extra page goes only when the last hour has room for it too; otherwise it
    waits for the next round.
- A change shows within one round, and how long a round waits depends on N, P and the budget.
- Test, `polling_stays_within_hourly_budget`: on a test clock that the test moves, with N = 10 and P = 10, rounds
  start at least 3 minutes apart with focus and at least 5 minutes apart without. With every answer two pages long
  and the start listings counted, the fake GitHub receives at most 1,000 requests in any hour, 304s among them, and
  the room rule holds back rounds that the spacing alone would allow.

## The points and their tests

The tests reach GitHub in one of four ways, and "the fake GitHub" above means the first two, or the HTTPS server in the
CI-only tests. No socket opens in the first three. Tests that reach no GitHub, such as point 6's checks of the token's
git, need none of them.

1. **In-process fake.** Test builds put a fake behind the core's HTTP transport seam, the one place where the core's API
   client hands a request to the network; only test builds can put it there. It serves points 1 to 4 and 8 to 14,
   Offline, opening pull requests, polling, and the API calls of the tests below. The core follows redirects above the
   seam, so `token_never_sent_to_other_host` is one of these.
2. **Local bare repository.** git pushes and fetches through a `file://` push address that only test builds can set:
   point 5's tests, `push_refuses_default_branch_tags_and_force`, `fetch_with_token_follows_push_rules`,
   `push_from_sha256_clone`, `push_from_shallow_clone`, `push_from_partial_clone`,
   `every_pushed_commit_screened_for_secrets_and_words`, `push_stops_when_github_head_moved`,
   `push_with_agents_commit_waits_for_press`, `lfs_repository_refused_before_push`,
   `filter_and_workflow_changes_refused_before_push`, `others_pull_request_fetched_by_number`,
   `others_pull_request_fetched_into_token_folder` and `alternate_refs_command_runs_nothing_from_path`.
3. **Stand-in transport,** as in E12 and E13: `token_never_in_child_args_or_env`. With no transport at all,
   `credential_helper_asked_for_github_com_only` asks a top-level `git credential fill`, as in E12b.
4. **CI only.** `url_rewrite_to_listener_sends_it_nothing`, `planted_http_keys_do_not_apply`,
   `wrong_certificate_gets_no_token` and `token_reaches_only_git` need a local HTTPS server with a test certificate,
   or a listener, and in E11 the sandbox here refused to open a local port. They run in CI only, and the failing run
   that comes before their code is CI's.

| Point | Mechanism | Test |
|---|---|---|
| 1. Sign-in | Device flow; client ID only; interval, `authorization_pending` and `slow_down` honoured; every other error stops | `device_flow_sends_no_client_secret`, `refresh_sends_no_client_secret`, `device_poll_honours_interval_and_slow_down`, `device_poll_stops_on_other_errors` |
| 2. Token store | Two Keychain items, this device only, not synced, signed app only, no prompt that hands them over; no other store | `no_keychain_turns_github_off_and_stores_nothing`; live check: shell and agent can't read the items, and no prompt appears |
| 3. Token exposure | No text form; a `/bin/sh` snippet reads it once from an fd 3 pipe; one refresh at a time; save before drop | `token_never_in_logs_events_or_page`, `token_never_in_child_args_or_env`, `one_refresh_at_a_time`, `new_pair_saved_before_old_dropped` |
| 4. Permissions | Five repository permissions; `repository_selection` and `permissions` checked; Disconnect revokes, then deletes | `installation_on_all_repositories_is_refused`, `installation_with_extra_permission_is_refused`, `disconnect_revokes_then_deletes_tokens`, `disconnect_offline_deletes_tokens_and_shows_revoke_path` |
| 5. Commit | Settings read and checked first; built environment; temporary git folder in the repository's object format; sheet's tree built with the work tree's attributes and settings in a temporary object folder, built again on the press; task's folder, git folder and shared git folder named for each step, a worktree's links checked; repositories other users own refused; index moved in one `update-index --add` run, then the branch, and put back when a step fails; a commit from the default branch or no branch on a new branch, in one `update-ref` transaction; a task in the repository folder commits only on its branch, from the sheet's commit; no Commit before a repository's first commit; hooks off by folder, event and name; git probe; only on a press | `hostile_repository_config_runs_nothing`, `commit_holds_reviewed_tree`, `temporary_folder_tree_matches_git_add`, `git_ignoring_hook_event_key_cannot_commit`, `nothing_commits_or_pushes_before_press`, `commit_keeps_files_the_user_staged`, `other_staged_blob_refuses_commit`, `index_step_failure_moves_nothing`, `index_put_back_when_branch_moved`, `worktree_task_commits_and_pushes_from_its_own_folders`, `worktree_git_file_pointing_elsewhere_is_refused`, `commit_from_default_branch_goes_on_new_branch`, `commit_refused_when_folder_moved_to_another_branch`, `repository_with_no_commit_offers_no_commit`, `repository_another_user_owns_is_refused` |
| 6. Push | URL confirmed by API; one branch, fast-forward; commits listed first; a git checked by rule, from candidates without `PATH` or `DEVELOPER_DIR`, with its helpers, owners up to `/` and libraries, run at its checked path; a new token folder, checked whole before each run; http settings scoped to the push URL; the snippet and fd 3 pipe, for `github.com` only | `url_rewrite_to_listener_sends_it_nothing`, `push_refuses_default_branch_tags_and_force`, `fetch_with_token_follows_push_rules`, `credential_helper_asked_for_github_com_only`, `token_git_ownership_checked_up_to_root`, `token_git_checked_at_resolved_path`, `token_git_helper_checked`, `token_git_library_rule`, `token_folder_with_extra_entry_is_refused`, `planted_http_keys_do_not_apply`, `token_reaches_only_git`, `alternate_refs_command_runs_nothing_from_path`, `push_from_sha256_clone`, `push_from_shallow_clone`, `push_from_partial_clone` |
| 7. Publishing | Tree compared on the press; every outgoing commit's files and message screened before the push; push bound to GitHub's head; fast-forward only; commits E6 Code didn't make shown and pressed first; LFS repositories, filtered files and workflow changes refused; file list; secret and path blocks; template words | `changed_file_after_drawing_redraws_sheet`, `every_pushed_commit_screened_for_secrets_and_words`, `push_stops_when_github_head_moved`, `push_with_agents_commit_waits_for_press`, `lfs_repository_refused_before_push`, `filter_and_workflow_changes_refused_before_push`, `pull_request_lists_every_file_and_blocks_secrets`, `pull_request_words_hold_no_local_path_or_name` |
| 8. Approve and merge | Only on a press; head pinned; `sha` on merge; checks, statuses, review decision and rules; squash | `nothing_approves_or_merges_before_press`, `merge_refuses_when_head_moved`, `merge_waits_for_checks_and_approvals`, `merge_refuses_rule_it_cannot_evaluate`, `approve_refuses_when_head_moved`, `merge_is_squash_by_default`; live check: classic protection unmet, as an admin, waits |
| 9. Others' PRs | Fetch by number with the token into a new token folder; names checked; files written by the core into a read-only folder; run reaches only the tool's API host, with no add-ons or approvals; tool unrestricted and off until accepted | `others_pull_request_fetched_by_number`, `others_pull_request_fetched_into_token_folder`, `hostile_branch_and_path_names_refused`, `dot_git_in_any_case_or_form_refused`, `review_folder_is_read_only_and_outside_projects`, `review_starts_only_on_press`, `review_run_has_only_api_host_no_addons_or_approvals`, `stranger_review_off_until_tool_accepted`; live checks: canary stays unread, other hosts get no connection |
| 10. Posting | Draft for others' PRs; comments only on own PRs, one per head; blocks; mentions defused | `review_of_others_posts_only_on_press`, `own_pull_request_review_is_one_comment_per_head`, `posted_review_has_no_mention_secret_or_path` |
| 11. Others' text to an agent | On a press, wrapped and labelled, hidden characters marked, data only; approval mode kept, nothing approved by it; automatic reviews only for own pushes | `others_text_reaches_agent_only_on_press_and_marked`, `command_in_others_text_needs_normal_approval`, `automatic_review_only_for_own_pushes` |
| 12. Display | Text media type; plain text; BD-018's hidden characters shown, tag characters among them; links in full, opened only on a press | `pull_request_text_shows_plain_with_hidden_characters_marked`, `no_remote_image_loads`, `links_show_full_address_and_open_only_on_press` |
| 13. Quota | One request at a time; conditional; poll interval; 1,000 requests an hour, 304s counted; rate-limit headers; five tries; sign-in text; agent reviews limited, capped and switchable | `polling_uses_conditional_requests`, `polling_honours_poll_interval`, `polling_stays_within_hourly_budget`, `rate_limit_waits_for_reset_then_gives_up`, `no_polling_when_closed`, `sign_in_screen_warns_to_type_only_shown_code`, `agent_reviews_count_under_task_limit` (pending BD-016's slice), `agent_review_input_capped_at_1_mb`, `agent_reviews_can_be_turned_off` |
| 14. Network | Two hosts; HTTPS checked; same-host redirects only; size limit; strict parsing | `token_never_sent_to_other_host`, `wrong_certificate_gets_no_token`, `oversized_response_refused`, `unknown_value_is_an_error` |
| Offline | Local work goes on; GitHub actions fail with a message; nothing runs later | `offline_action_fails_and_does_not_retry` |

A check in `pnpm check` confirms that the release build can't put the fake behind the seam, set the fake GitHub's
base address, or set a `file://` push address.

## Consequences

- **Revoking.** As proposed (open choice 6), **Disconnect** asks GitHub to revoke both tokens, and GitHub tells the
  user. When GitHub can't be reached or refuses, the refresh token stays valid until the user revokes it there or it
  expires, up to 6 months.
- **Two gits.** Committing needs a git that honours `hook.<event>.enabled` (point 5): Apple's 2.54.0 didn't in E1, and
  Homebrew's 2.56.1 did. 0004 picks that git, Homebrew's first when it is there. Using the token needs a git that
  passes point 6's rule. On each Mac the probe and the rule decide when they run; the rows below are examples on this
  Mac with these versions, as E6 found them. The Command Line Tools' git passes the parts E6 tried, and the build's
  live check runs the whole rule on it; Xcode's and Homebrew's fail:

  | On the Mac | Commit | Push and fetch with the token |
  |---|---|---|
  | Homebrew's git and the Command Line Tools | ✓ | ✓ |
  | The Command Line Tools only | — | ✓ |
  | Homebrew's git and Xcode, the user an admin | ✓ | — |
  | Xcode only, the user an admin | — | — |

  A Mac whose user isn't an admin wasn't tried. Everything that doesn't commit or use the token works with any git.
- **Narrower than git.** Runs with the token ignore every proxy setting and variable, so a Mac that reaches GitHub only
  through a proxy can't push or fetch from E6 Code. They trust only the authorities in `/etc/ssl/cert.pem`, so a root
  that only the Keychain trusts isn't trusted there (What the docs didn't settle). In a partial clone, a step that needs
  a missing object stops instead of fetching it (E10); a push of new commits still worked (E12). A path the user staged
  with a third blob refuses the commit, and the user's own attributes file isn't read (point 5). A repository that
  another user owns can't commit from E6 Code, nor can a worktree whose `.git` file or git folder doesn't lead back to
  it, and a task in the repository folder on its default branch or on no branch ends on a new branch (point 5). A task
  in the repository folder can't commit while the folder is on another branch than the one it started on, for example
  after another task's commit moved it, until the user switches the folder back, and a repository with no commit yet
  gets no Commit (point 5). A push that carries commits E6 Code didn't make waits until the user has seen them (point
  7). A push is a fast-forward only, and one whose branch moved on GitHub after the sheet was drawn stops and starts
  over (points 6 and 7).
- **Same-user exposure.** The token's git, folder and pipe keep the token from other users' programs and from
  programs E6 Code starts, but not from every program running as the user: one could change the token folder
  between the check and git's read of it, or during the run, set keys the core doesn't pass, or attach a debugger to
  git or to the core (point 6). The checks narrow this to the one run; they don't close it (open choice 1).
- **Refused repositories.** A repository that needs signed commits refuses E6 Code's unsigned ones
  ([protected branches][protected], [rulesets][rulesets]). A repository that uses Git LFS can't push from E6 Code,
  and changes to filtered files or workflow files are pushed by hand. A base branch with a merge queue, or a rule
  E6 Code can't evaluate, is merged on GitHub.
- **Public repositories.** The App can always read public repositories, installed there or not
  ([installing an app][install]).
- **Quota.** Polling spends the user's own GitHub quota, which other tools share.
- **Phishing.** A phishing site could show its own device code. The sign-in text is the only guard.

## Alternatives considered

- **The web flow, with PKCE or a loopback redirect:** both need the client secret for the token exchange, where
  `client_secret` is "Required." ([user tokens][user-token]), and another app on the Mac could catch a redirect.
- **Installation tokens:** they need the App's private key, which a native app must never ship
  ([best practices for apps][app-practices]).
- **A personal access token pasted by the user:** GitHub says to use user tokens when acting for a user
  ([best practices for apps][app-practices]), and the user decided on the App.
- **Webhooks through a relay:** needs a server, which the user ruled out.
- **The user's own `git push`:** it would use their credential store and every settings file, against points 5 and 6.
- **`git commit` in the repository with `core.hooksPath=/dev/null`:** hooks in settings, filters, the file watcher and
  signing would still run ([git-hook][git-hook], [gitattributes][gitattributes], [git-config][git-config]). In E4 the
  repository's own `git add` ran a clean filter and a hook from its settings.
- **`hash-object --path` on the bytes the sheet showed** ([git-hash-object][git-hash-object]): run from inside the
  work tree it gave the blob `git add` gives, and from outside another one (E3, E5). It hashes content only, so the
  core would have to work out each file's mode and links itself, which `git add` does from the settings passed to it
  (E5).
- **The token in the URL, as GitHub's example has it** ([choosing permissions][permissions]), in `GIT_ASKPASS`'s
  environment, or through `--config-env` ([git][git]): each puts it in arguments or an environment that git's children
  inherit.
- **The asynchronous merge API:** branch and repository rules don't run when it accepts a request, and a queued merge
  isn't a merge ([pulls API][pulls-api]).
- **GraphQL's `mergePullRequest`:** its own entry says "We recommend using the asynchronous merge REST API instead."
  ([GraphQL pull requests][graphql-pulls]), which is the API above.
- **A file encrypted with a key from the Keychain:** a second store, which point 2 rules out.
- **A helper program inside the app:** decided against in review. It is a second signed program to build and ship,
  and in E5 its path, with a space in it as in `E6 Code.app`, failed unless quoted; the snippet needs only `/bin/sh`
  and `/bin/cat`.
- **A FIFO or a socket for the token:** in E9 another program of the user opened the FIFO and read the token first.
- **`read-tree -m` to move the index:** it failed with a changed file that wasn't staged (E7, point 5).
- **Trusting a git by where it is, without the check,** such as the one `xcode-select` names: on this Mac that git
  sits under `/Applications`, which the `admin` group can write (E6), and `xcode-select` named whatever
  `DEVELOPER_DIR` held (E6). Point 6 takes its candidates from fixed places but runs one only after the rule passes
  at its real path.
- **Pushing from inside the signed app,** with no git program: it would close what point 6 leaves, but needs git's
  protocol and pack code in the core, which this record doesn't pick.

## Decided in review

The review of this record settled these. The user can still change them.

1. **The token channel:** no helper program ships. git's helper is a `/bin/sh` snippet that reads the token once from
   an anonymous pipe on fd 3, which the core writes and closes; no FIFO and no socket (point 6).
2. **The token git:** a rule checked before each run, not trust in a place. The candidates come from fixed places,
   none from `PATH`, and `DEVELOPER_DIR` is ignored. The git, its exec path and every entry there, each at its real
   path after links, and every folder from them up to `/`, are owned by root, and neither the user, a group of the
   user nor others can write them, by mode or ACL; their libraries are named by full paths under `/System` and
   `/usr/lib`. git runs from the checked path with the checked exec path. On this Mac the Command Line Tools' git
   passes the parts E6 tried, and the review reported no `LC_RPATH` in it; Xcode's, under an admin-writable
   `/Applications`, and Homebrew's, in the user's folders, fail. The refusal names each candidate with its reason,
   and the Command Line Tools (point 6, Consequences).

## Open choices for the user

Each choice names the proposal first, then the other way, then the recommendation.

1. **What the token's git leaves open:** push and fetch with a git the system protects (point 6), accepting the
   same-user exposure it leaves (Consequences): a program running as the user that changes the token folder after the
   check or during the run, sets keys the core doesn't pass, or attaches a debugger to git or to the core. Or push
   from inside the signed app (Alternatives), which closes what concerns git and its folder but puts git's protocol
   and pack code in the core. Recommended: the protected git. It keeps git's own push, and what it leaves takes a
   program already running as the user that acts during the one run, on a folder made new for it or on git itself.
2. **Older git:** refuse to commit when git ignores `hook.<event>.enabled`, or accept disabling hooks by name only,
   with the gap between reading the names and running git. Recommended: refuse. The sheet names the git, and
   Homebrew's 2.56.1 honoured the key in E1.
3. **Polling:** rounds at most every 60 seconds with focus and every 5 minutes without, within 1,000 requests an
   hour, a fifth of the user's 5,000, so a round of more than 16 requests comes less often (How E6 Code learns about
   changes). Or other intervals and another budget. Recommended: these. Conditional requests answered with 304 don't
   count against GitHub's limit, though E6 Code counts them in its own, and `x-poll-interval` can only lengthen the
   wait (point 13).
4. **Reviewing strangers' pull requests:** off for Claude Code and Codex until each passes the live checks of point 9
   or the user accepts that tool in Settings, or on. Recommended: off, since until then the tool counts as
   unrestricted, able to read the user's secrets and to reach any host (point 9).
5. **Merge queues:** a base branch with one is merged on GitHub, or E6 Code adds the pull request to the queue.
   Recommended: on GitHub. The plain merge doesn't support queues, and this record read no page on adding to one.
6. **Revoke on Disconnect:** send both tokens to GitHub's revoke endpoint, then delete them (point 4), or only delete
   them and show where to revoke on GitHub. With the first, GitHub sends the user a notice of the revocation, from an
   endpoint meant for exposed credentials. Recommended: revoke. A token that is only deleted stays valid on GitHub,
   the refresh token for up to 6 months, for anything that copied it.
7. **Commits E6 Code didn't make, such as an agent's, under a push:** stop the push until the user has seen each one
   on a sheet (point 7), or push them with point 7's checks only. Recommended: stop. Otherwise an agent's commit
   reaches GitHub with the user's token without the user seeing it.
8. **A task in the repository folder on its default branch, or on no branch:** commit on a new branch named on the sheet
   and move the folder to it (point 5), or commit on the default branch and push to a new branch on GitHub. The move
   also changes the branch that the user's terminal, and any other task in that folder, sees there. The next task starts
   there, in the folder or in a new worktree whose base is the folder's branch (BD-011), so its branch is built on the
   first task's unpushed commits, and its push carries them. Recommended: the new branch. Otherwise the local default
   branch gets a commit that GitHub's default branch won't have after the squash merge (point 8), and the two part.

## What the docs didn't settle

- Whether GitHub refuses Request changes on your own pull request, or a review whose `commit_id` isn't the head.
- Which permissions a user token needs for the GraphQL fields of point 8: a live check. Without them, E6 Code
  doesn't merge.
- Whether `mergeStateStatus` stays short of `CLEAN` for a repository admin when classic protection that doesn't bind
  admins is unmet: the GraphQL page doesn't say. Point 8's live check settles it.
- The rule types the rules API returns, for knowing which ones E6 Code can evaluate: they aren't listed in the page's
  text. Until the build lists them, every rule refuses the merge.
- The Keychain kind and attributes of point 2, with no prompt that hands a token over, and whether Claude Code and
  Codex can be kept from the user's files and held to their own API's host (point 9): Apple's and the tools' docs
  aren't among the sources allowed here, and this session's own sandbox stopped a nested one (E11). The build and the
  live checks settle them.
- Whether naming `/etc/ssl/cert.pem` trusts the same authorities as leaving the CA file unset, for example a root
  that only the Keychain trusts: a live check.
- Whether the real `git-remote-https` gets the token on a push to GitHub, and how it sends it over HTTP: in E13 it ran
  with fd 3 and git started the helper, but no request left the Mac, and git's trace is no evidence of delivery. E13
  covers the credential's first handling only. A live check.
- The programs a push starts after its first request, `pack-objects` among them: E13 stopped before it. The build's
  test records their arguments and environment against the fake GitHub.
- Cloud providers' key formats for point 7's secret block: GitHub's and git's pages read here don't give them. The
  build adds them, each with a test, from sources its own task allows.
- An empty `curloptResolve` over the network: in E12 a proxy did the name lookups, so only the order of the values
  was seen.
- A debugger attached to the token git: not tried.
- The first git version that honours `hook.<event>.enabled`: E6 Code tries it at start instead.
- The endpoint that lists a repository's open pull requests: the pulls page was read for the others, and the build
  confirms this one there.
- Which endpoints send `x-poll-interval`: the page says only to wait for it when a response carries one. E6 Code's
  own waits, 60 seconds or 5 minutes and the hourly budget's, stay the floor either way.

## Sources

GitHub's docs, read on 2026-12-14 (times in the [provenance note](../provenance/ENG-456.md)):

- [Generating a user access token for a GitHub App][user-token]
- [Refreshing user access tokens][refresh]
- [Best practices for creating a GitHub App][app-practices]
- [Choosing permissions for a GitHub App][permissions]
- [Installing a GitHub App from a third party][install]
- [Reviewing and revoking authorization of GitHub Apps][revoke]
- [REST API: OAuth authorizations][oauth-api]
- [REST API: revoke a list of credentials][cred-api]
- [About authentication to GitHub: GitHub's token formats][token-formats]
- [REST API: GitHub App installations][installations-api]
- [REST API: pull requests][pulls-api]
- [REST API: pull request reviews][reviews-api]
- [Reviewing proposed changes in a pull request][reviewing]
- [About protected branches][protected]
- [About rulesets][rulesets]
- [REST API: rules][rules-api]
- [REST API: protected branches][branch-protection-api]
- [GraphQL reference: pull requests][graphql-pulls]
- [REST API: check runs][checks-api]
- [REST API: commit statuses][statuses-api]
- [Rate limits for the REST API][rate-limits]
- [Best practices for using the REST API][rest-practices]
- [Checking out pull requests locally][pr-local]
- [About Git Large File Storage][lfs]
- [Configuring Git Large File Storage][lfs-config]
- [Basic writing and formatting syntax][md]

git's manual on git-scm.com, with each read's time in the provenance note. Read on 2026-12-14: [git][git],
[git-config][git-config], [gitcredentials][gitcredentials], [gitattributes][gitattributes],
[git-hash-object][git-hash-object], [git-commit-tree][git-commit-tree], [git-push][git-push], [git-fetch][git-fetch],
[git-check-ref-format][git-check-ref-format], [gitcli][gitcli], [githooks][githooks], [git-hook][git-hook],
[git-read-tree][git-read-tree], [git-update-ref][git-update-ref], [git-update-index][git-update-index],
[git-init][git-init], [git-rev-list][git-rev-list] and [gitrepository-layout][gitrepository-layout]. Read in fix round
4, on 2026-12-15: [git-rev-parse][git-rev-parse] and [git-worktree][git-worktree] for the first time, and
gitrepository-layout, git-update-ref and git-config again.

Decisions [0004](0004-repositories.md), for finding git and running it, and [0008](0008-branch-and-remote.md), for
reading the branch, the remote and the trace variables; BD-009 and BD-011, for the coding tools and the limits on tasks,
and BD-011 for a task's place and branch (points 5 and 7); BD-013 v2.8, for the rule that one coding tool runs at a
time, and for the branch a task in the repository folder works on (point 5); BD-016 v2.3, for the number of tasks that
run at once; BD-018 and BD-020, for the hidden characters of point 12; and BD-013 and BD-020, for what an agent can't do
with git and where Commit and **Open PR** come (point 7).

[user-token]:
  https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app
[refresh]:
  https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens
[app-practices]:
  https://docs.github.com/en/apps/creating-github-apps/about-creating-github-apps/best-practices-for-creating-a-github-app
[permissions]:
  https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/choosing-permissions-for-a-github-app
[install]: https://docs.github.com/en/apps/using-github-apps/installing-a-github-app-from-a-third-party
[revoke]: https://docs.github.com/en/apps/using-github-apps/reviewing-and-revoking-authorization-of-github-apps
[oauth-api]: https://docs.github.com/en/rest/apps/oauth-applications
[installations-api]: https://docs.github.com/en/rest/apps/installations
[pulls-api]: https://docs.github.com/en/rest/pulls/pulls
[reviews-api]: https://docs.github.com/en/rest/pulls/reviews
[reviewing]:
  https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/reviewing-proposed-changes-in-a-pull-request
[protected]:
  https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches
[rulesets]:
  https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets
[rules-api]: https://docs.github.com/en/rest/repos/rules
[graphql-pulls]: https://docs.github.com/en/graphql/reference/pulls
[checks-api]: https://docs.github.com/en/rest/checks/runs
[statuses-api]: https://docs.github.com/en/rest/commits/statuses
[rate-limits]: https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api
[rest-practices]: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
[pr-local]: https://docs.github.com/en/pull-requests/how-tos/review-pull-requests/checking-out-pull-requests-locally
[lfs]:
  https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-git-large-file-storage
[lfs-config]:
  https://docs.github.com/en/repositories/working-with-files/managing-large-files/configuring-git-large-file-storage
[md]:
  https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax
[git]: https://git-scm.com/docs/git
[git-config]: https://git-scm.com/docs/git-config
[gitcredentials]: https://git-scm.com/docs/gitcredentials
[gitattributes]: https://git-scm.com/docs/gitattributes
[git-hash-object]: https://git-scm.com/docs/git-hash-object
[git-commit-tree]: https://git-scm.com/docs/git-commit-tree
[git-push]: https://git-scm.com/docs/git-push
[git-fetch]: https://git-scm.com/docs/git-fetch
[git-check-ref-format]: https://git-scm.com/docs/git-check-ref-format
[gitcli]: https://git-scm.com/docs/gitcli
[githooks]: https://git-scm.com/docs/githooks
[git-hook]: https://git-scm.com/docs/git-hook
[git-read-tree]: https://git-scm.com/docs/git-read-tree
[git-update-ref]: https://git-scm.com/docs/git-update-ref
[git-update-index]: https://git-scm.com/docs/git-update-index
[git-init]: https://git-scm.com/docs/git-init
[git-rev-list]: https://git-scm.com/docs/git-rev-list
[gitrepository-layout]: https://git-scm.com/docs/gitrepository-layout
[git-rev-parse]: https://git-scm.com/docs/git-rev-parse
[git-worktree]: https://git-scm.com/docs/git-worktree
[cred-api]: https://docs.github.com/en/rest/credentials/revoke
[token-formats]:
  https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/about-authentication-to-github
[branch-protection-api]: https://docs.github.com/en/rest/branches/branch-protection
