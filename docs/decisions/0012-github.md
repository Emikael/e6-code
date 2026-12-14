# 0012: Working with GitHub

Status: proposed, waiting for the user's approval. Task ENG-456, on `main` at `239a7bf`. It follows the user's decision
of 2026-12-13: each user signs in through E6 Code's own GitHub App, and E6 Code runs no server and gets no webhooks.

This record decides how E6 Code signs in, keeps and uses the token, commits, pushes, publishes, reviews and merges, and
learns about changes. It adds no code, crate or npm package. The build that follows picks the crates for HTTPS and the
Keychain under the licence policy.

Its sources are GitHub's docs and git's manual on the web, each cited where it is used and listed under Sources, and
five experiments (E1 to E5) run on 2026-12-14 (UTC) with the two gits on this Mac: Apple's git 2.54.0, which is
`/usr/bin/git` and the developer tools' git, and Homebrew's git 2.56.1. The experiments are in the
[provenance note](../provenance/ENG-456.md).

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
- Polling waits the `interval` GitHub gives (5 s by default), adds 5 s at each `slow_down`, and stops at
  `expired_token` (15 minutes by default), `access_denied` or `device_flow_disabled` with a message
  ([user tokens][user-token]).
- The sign-in screen says to type there only the code E6 Code is showing right now (point 13).
- No other flow ships. The web flow needs the client secret to exchange its code, with or without PKCE
  ([user tokens][user-token], [best practices for apps][app-practices]).

### 2. Where the tokens stay

- The access token and the refresh token are two items in the user's login Keychain, kept apart as GitHub suggests
  ([best practices for apps][app-practices]). Each item is for this device only, isn't synced, and can be read only
  by E6 Code's signed app.
- The Keychain attributes that give this are Apple's to name, and this record read no Apple page: the build names
  them, and the live check proves them.
- With no Keychain, or when it refuses to save, GitHub features stop with "E6 Code can't keep your GitHub sign-in
  safely on this Mac, so GitHub features are off." Nothing is kept anywhere else: not in a file, the database or
  the settings.
- Live check: from the user's shell and from an agent's task, reading either item gets no token.

### 3. Who sees a token

- The token is a core type that has no text form: it can't be printed, logged, serialized or sent to the page. Logs,
  crash reports and events carry "GitHub token" at most.
- It goes into no program's arguments and no environment. git gets it from E6 Code's own credential helper (point 6),
  which reads it from a pipe the core opens for that one git run.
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
- **Disconnect** deletes both Keychain items and shows where to revoke on GitHub: profile picture, Settings,
  Applications, Authorized GitHub Apps, Revoke ([reviewing and revoking][revoke]). The API that revokes a token needs
  the client secret ([OAuth applications API][oauth-api]), so E6 Code can't revoke it itself.

### 5. Commit

The commit is made in the core, only after the user presses **Commit** on the sheet that shows what goes in. Nothing
from the repository or its git settings runs: no hook, file filter, file watcher, signing program, SSH command or
credential helper.

- **Settings read first.** `git config --get`, run in the repository the way 0004 runs git, reads from every level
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
  folder, so these runs never read the repository's `config`. `git config --list --show-scope` there lists only that
  folder's own settings and the command's, with both gits; without the two variables it also lists the user's and
  the system's (experiment E2). The settings read first are passed with `-c`.
- **The sheet.** The tree the sheet shows is built in that folder, with an object folder of its own and the
  repository's object folder in `GIT_ALTERNATE_OBJECT_DIRECTORIES`: git reads objects from there and writes none to it
  ([git][git]). The core runs `read-tree` of the branch's tree into a temporary index, `git add -- <paths>` for the
  changed files with `GIT_WORK_TREE` set to the repository folder, then `write-tree`. From there `git add` reads the
  work tree's `.gitattributes` files, nested ones too, and the repository's `info/attributes`, which the core copies
  into the temporary folder ([gitattributes][gitattributes]). The user's own attributes file isn't read, so a rule
  only there doesn't apply.
- **What the experiments showed.** In E4 the blobs were the ones `git add` gives in the repository, on both gits,
  while a clean filter and a `post-index-change` hook in the repository's settings, which ran for the repository's
  own `git add`, didn't run. In E5 the tree was the same too, modes and links included, and the repository's object
  folder gained nothing. Without `core.autocrlf` a file with no attribute got another blob (E3), and without
  `core.filemode` an executable bit that the repository ignores went in (E5).
- **Filtered files.** A changed path whose `filter` attribute is set, by `git check-attr filter` in the same folder
  (E4), is refused: a filter with no driver is a no-op ([gitattributes][gitattributes]), so adding around it would
  commit what git-crypt or Git LFS ([configuring LFS][lfs-config]) would have changed.
- **The press.** On **Commit** the core builds the tree again the same way, with `GIT_OBJECT_DIRECTORY` set to the
  repository's object folder ([git][git]). If its ID isn't the one the sheet showed, a file changed meanwhile: the
  sheet is drawn again and the user presses again. Otherwise the commit is that tree (`commit-tree`,
  [git-commit-tree][git-commit-tree]), unsigned (`--no-gpg-sign`), with the author and committer the sheet showed,
  passed as `GIT_AUTHOR_*` and `GIT_COMMITTER_*`.
- **Moving the branch and the index.** These two commands run in the repository, with the same built environment and
  the repository's git folder as `GIT_DIR`. The branch moves with
  `update-ref refs/heads/<branch> <new> <old>`, which refuses when the branch moved meanwhile
  ([git-update-ref][git-update-ref]), and the index follows with `read-tree -m <tree>` without `-u`, which writes no
  file ([git-read-tree][git-read-tree]). Both run with `-c core.hooksPath=/dev/null` ([git-config][git-config]),
  `-c core.fsmonitor=false`, `-c hook.<event>.enabled=false` for every event in [githooks][githooks], and
  `-c hook.<name>.enabled=false` for every hook name in settings, read again just before ([git-hook][git-hook]).
- **Hooks in settings.** git runs hooks named in settings (`hook.<name>.command` with `hook.<name>.event`) besides the
  hooks folder ([git-hook][git-hook]), so `core.hooksPath=/dev/null` alone isn't enough. In E1, a
  `reference-transaction` hook set in a repository's settings ran during `update-ref` with `core.hooksPath=/dev/null`
  on both gits. With `hook.reference-transaction.enabled=false` it still ran on Apple's 2.54.0 and didn't on 2.56.1;
  with `hook.<name>.enabled=false` it ran on neither. At start the core tries this on the git that 0004 found, and a
  git that ignores `hook.<event>.enabled` can't commit from E6 Code: the sheet says so and names the git found.
  Disabling by name alone would leave a gap between reading the names and running git.
- Test, `hostile_repository_config_runs_nothing`: a repository whose settings and attributes name a hooks folder, a
  hook in settings for every event, a file watcher, a filter driver on every path, a signing program, an SSH command,
  a credential helper and an included settings file, each of which writes a canary file. A commit and a push write
  no canary.
- Test, `nothing_commits_or_pushes_before_press`: drawing the sheet moves no ref and leaves the repository's index
  and object folder as they were; no push starts until the press.

### 6. Push

- **The target.** Only `https://github.com/<owner>/<repo>`, where owner and name come from the remote as 0008 reads
  it and `GET /repos/{owner}/{repo}` with the token confirms them; the repository is kept by its ID
  ([best practices for apps][app-practices]). Only the task's branch is pushed, as:

  ```sh
  git push --porcelain --no-verify --no-signed --no-recurse-submodules \
    --end-of-options <url> <commit>:refs/heads/<branch>
  ```

  The refspec has no `+`, so git sends only a fast-forward, never tags, and never more than the one ref
  ([git-push][git-push]); `--end-of-options` keeps a value from being read as an option ([gitcli][gitcli]). The core
  refuses the repository's default branch, which the same API answer names.
- **Settings that never apply.** The push runs in a temporary git folder as in point 5, with the repository's object
  folder as its own, so no `url.<base>.insteadOf`, `pushInsteadOf`, `pushurl`, proxy, `http.extraHeader` or credential
  helper from any settings file reaches it; a rewrite's base is in the key's name, so `-c` couldn't cancel one
  ([git-config][git-config]). The command adds `-c credential.helper=` (an empty value empties the helper list,
  [gitcredentials][gitcredentials]), then `-c credential.https://github.com.helper=<E6 Code's helper>`,
  `-c http.extraHeader=`, `-c http.followRedirects=false` ([git-config][git-config]), and the environment
  `GIT_ALLOW_PROTOCOL=https` ([git][git]).
- **The channel.** E6 Code's helper is its own signed program inside the app. git runs a helper's value through the
  shell ([gitcredentials][gitcredentials]), and in E5 a bare absolute path with a space in it, as in `E6 Code.app`,
  failed. So the value is `!` and the helper's absolute path in single quotes, which worked; a path that holds a `'`
  turns pushing off with a message. git compares the host exactly ([gitcredentials][gitcredentials]): in E5 it asked
  the helper for `github.com` and not for `api.github.com`, `gist.github.com` or `github.com.example.invalid`. The
  helper answers `get` only for `https` and `github.com`, with `username=x-access-token`, the token as the password
  ([choosing permissions][permissions]) and `quit=1`; it ignores `store` and `erase`. It never touches the user's own
  credential store.
- **Fetches** with the token follow the same rules, adding `--no-tags`, `--no-recurse-submodules`,
  `--no-auto-maintenance`, `--no-write-commit-graph` and `--refmap=` so no configured refspec applies
  ([git-fetch][git-fetch]).
- Test, `url_rewrite_to_listener_sends_it_nothing`: a local listener, and an `insteadOf` rule, a `pushInsteadOf` rule,
  a `pushurl`, an `http.proxy` and a credential helper pointing at it in the repository's, the home folder's and the
  system's settings. The push lands in the fake GitHub's bare repository; the listener gets no connection.
- Test, `credential_helper_path_with_space_works`: an app folder with a space in its name pushes to the fake GitHub.
  Test, `credential_helper_asked_for_github_com_only`: for a remote on any other host, git doesn't start the helper.

### 7. Publishing

- **What the user reviewed.** The commit holds the tree the sheet showed: a file that changed after the sheet was
  drawn makes the press draw the sheet again (point 5).
- **Refused before any push,** each with its own message:
  - a repository that uses Git LFS: a `.gitattributes` file in the commit's tree, or the repository's
    `info/attributes`, that sets `filter=lfs`, which is what `git lfs track` writes ([configuring LFS][lfs-config]),
    or a changed file that is an LFS pointer, whose first line is `version https://git-lfs.github.com/spec/v1`
    ([Git LFS][lfs]);
  - a changed path with any other `filter` attribute (point 5);
  - a change under `.github/workflows/`, which also needs the Workflows permission the App lacks
    ([choosing permissions][permissions]).
- **Opening the pull request** (`POST /repos/{owner}/{repo}/pulls`, [pulls API][pulls-api]) first lists every file,
  none folded away, and blocks while any looks like a secret: at least GitHub's token prefixes (`ghu_`, `ghr_`,
  `gho_`, [OAuth applications API][oauth-api]) and private-key blocks.
- **The words.** The title, description, branch name and commit message come from the app's template and the task's
  title only. Before the user sees them, and again after any edit, the core blocks any that holds the home folder's
  path, the repository's path, the Mac's user name or the GitHub login. Transcripts, agent memory and notes never
  enter them. The branch name passes git's ref rules ([git-check-ref-format][git-check-ref-format]) and may not start
  with `-`.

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
  `pending` ([statuses API][statuses-api]); `reviewDecision` not `REVIEW_REQUIRED` or `CHANGES_REQUESTED` and
  `mergeStateStatus` `CLEAN` ([GraphQL pull requests][graphql-pulls]).
- **Branch rules.** By default branch protection doesn't bind admins ([protected branches][protected]), and a ruleset
  can let some roles or apps bypass it ([rulesets][rulesets]); E6 Code doesn't count on GitHub stopping an admin. It
  reads the base branch's active rules (`GET /repos/{owner}/{repo}/rules/branches/{branch}`, Metadata read,
  [rules API][rules-api]), and a rule it doesn't evaluate itself refuses the merge in E6 Code. A base branch with a
  merge queue (`isMergeQueueEnabled`, [GraphQL pull requests][graphql-pulls]) isn't merged from E6 Code: the plain
  merge doesn't support queues ([pulls API][pulls-api]).
- Test, `merge_refuses_when_head_moved` and `merge_waits_for_checks_and_approvals`, against the fake GitHub.

### 9. Other people's pull requests

- Their text, files, branch names and check output are untrusted.
- **Fetched by number,** as `pull/<number>/head` into a ref the core owns ([checking out PRs][pr-local]), never by
  branch name.
- **Names from GitHub.** A branch name passes git's ref rules and may not start with `-`; it goes after
  `--end-of-options` ([gitcli][gitcli]). A path may not be absolute, hold a `..` or a `.git` part, or differ from
  another only in case.
- **The review folder.** A review of someone else's pull request starts only on a press. The core writes the files
  itself from `ls-tree -r -z` and `cat-file` into a folder of its own, outside the user's projects, and makes it
  read-only. A link is written as a text file, and a submodule is listed, not fetched.
- **The run.** The tool runs there with no network, no project or user add-ons, and no approvals.
- **Can it read the user's secrets?** For Claude Code and Codex, the two tools E6 Code starts (BD-009), the
  allowed sources don't say. Until the live check passes for a tool, it counts as able to read them, so it reviews
  strangers' pull requests only after the user accepts that for that tool in Settings. Live check: a canary file
  outside the folder stays unread.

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
- They arrive marked as someone else's text, with its author and where it came from. They are data in the agent's
  message: nothing in them starts a tool command, and they grant no approval or permission.
- Automatic reviews run only for commits E6 Code itself pushed: the core keeps the commit IDs of its own pushes.

### 12. Display

- **Plain text.** Pull request and review text is fetched as text (`application/vnd.github.text+json` and
  `application/vnd.github-commitcomment.text+json`, [pulls API][pulls-api], [reviews API][reviews-api]) and shown as
  plain text. A Markdown image or HTML comment shows as its source, since GitHub would hide or load it
  ([formatting syntax][md]). No remote image loads.
- **Hidden characters.** Hidden and direction-changing characters (zero-width ones and the bidirectional controls)
  show as visible marks such as `⟨U+202E⟩`.
- **Links** show their full address and open in the browser only on a press.

### 13. Quota

- **Polling.** Requests run one at a time ([REST best practices][rest-practices]), conditionally with `If-None-Match`
  or `If-Modified-Since`; a 304 doesn't count against the user's limit ([REST best practices][rest-practices]). A
  repeated request waits at least its `x-poll-interval` when a response carries one
  ([REST best practices][rest-practices]). Polling runs only while E6 Code is open.
- **Limits.** The user's 5,000 requests an hour are shared with their other apps and tokens
  ([rate limits][rate-limits]). After a limit the core waits for `retry-after`, else for `x-ratelimit-reset` when
  `x-ratelimit-remaining` is 0, else at least a minute, then retries at growing intervals and gives up after five
  tries with a message ([rate limits][rate-limits], [best practices for apps][app-practices]). Writes are at least a
  second apart ([REST best practices][rest-practices]).
- **Sign-in.** Device-flow polling honours its interval (point 1). Next to the code, the sign-in screen warns the user
  to enter a code on GitHub only while E6 Code is showing it. GitHub warns that the device flow can be used to phish
  ([best practices for apps][app-practices]).
- **Agent reviews** count under the limit on tasks running at once, which BD-011 leaves to a later slice (BD-016),
  and under the one-tool rule (open question 3). Each reads at most 1 MB of diff, and they can be turned off in
  Settings.

### 14. Network

- **Hosts.** The token goes only to `github.com` (sign-in, refresh, git) and `api.github.com`, over HTTPS with the
  certificate checked: E6 Code's requests never turn that off, and git's runs have `GIT_SSL_NO_VERIFY` removed and
  `http.sslVerify` at its default, true ([git][git], [git-config][git-config]).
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

- **When.** A polling round every 60 seconds while E6 Code's window has focus, and every 5 minutes while it is open
  without focus; none when it is closed. GitHub's `x-poll-interval` can only make a round wait longer.
- **What.** Each round reads, for each repository the user installed the App on:
  - its open pull requests;
  - for the user's task pull requests, the head, reviews, check runs and combined status, each conditionally.
- A change shows within one round.

## The points and their tests

The tests run against a fake GitHub (an HTTPS server with a test certificate, reached through a base address that
only test builds can set) or a local bare repository.

| Point | Mechanism | Test |
|---|---|---|
| 1. Sign-in | Device flow; client ID only; interval and `slow_down` honoured | `device_flow_sends_no_client_secret`, `refresh_sends_no_client_secret`, `device_poll_honours_interval_and_slow_down` |
| 2. Token store | Two Keychain items, this device only, not synced, signed app only; no other store | `no_keychain_turns_github_off_and_stores_nothing`; live check: shell and agent can't read the items |
| 3. Token exposure | No text form; pipe to E6 Code's helper; one refresh at a time; save before drop | `token_never_in_logs_events_or_page`, `token_never_in_child_args_or_env`, `one_refresh_at_a_time`, `new_pair_saved_before_old_dropped` |
| 4. Permissions | Five repository permissions; `repository_selection` and `permissions` checked; Disconnect | `installation_on_all_repositories_is_refused`, `installation_with_extra_permission_is_refused`, `disconnect_deletes_tokens_and_shows_revoke_path` |
| 5. Commit | Settings read and checked first; built environment; temporary git folder; sheet's tree built with the work tree's attributes and settings in a temporary object folder, built again on the press; hooks off by folder, event and name; git probe; only on a press | `hostile_repository_config_runs_nothing`, `commit_holds_reviewed_tree`, `temporary_folder_tree_matches_git_add`, `git_ignoring_hook_event_key_cannot_commit`, `nothing_commits_or_pushes_before_press` |
| 6. Push | URL confirmed by API; one branch, fast-forward; settings isolated; E6 Code's helper, quoted, for `github.com` only | `url_rewrite_to_listener_sends_it_nothing`, `push_refuses_default_branch_tags_and_force`, `fetch_with_token_follows_push_rules`, `credential_helper_path_with_space_works`, `credential_helper_asked_for_github_com_only` |
| 7. Publishing | Tree compared on the press; LFS repositories, filtered files and workflow changes refused; file list; secret and path blocks; template words | `changed_file_after_drawing_redraws_sheet`, `lfs_repository_refused_before_push`, `filter_and_workflow_changes_refused_before_push`, `pull_request_lists_every_file_and_blocks_secrets`, `pull_request_words_hold_no_local_path_or_name` |
| 8. Approve and merge | Only on a press; head pinned; `sha` on merge; checks, statuses, review decision and rules; squash | `nothing_approves_or_merges_before_press`, `merge_refuses_when_head_moved`, `merge_waits_for_checks_and_approvals`, `merge_refuses_rule_it_cannot_evaluate`, `approve_refuses_when_head_moved`, `merge_is_squash_by_default` |
| 9. Others' PRs | Fetch by number; names checked; files written by the core into a read-only folder; run with no network, add-ons or approvals; tool off until accepted | `others_pull_request_fetched_by_number`, `hostile_branch_and_path_names_refused`, `review_folder_is_read_only_and_outside_projects`, `review_starts_only_on_press`, `review_run_has_no_network_addons_or_approvals`, `stranger_review_off_until_tool_accepted`; live check: canary stays unread |
| 10. Posting | Draft for others' PRs; comments only on own PRs, one per head; blocks; mentions defused | `review_of_others_posts_only_on_press`, `own_pull_request_review_is_one_comment_per_head`, `posted_review_has_no_mention_secret_or_path` |
| 11. Others' text to an agent | On a press, marked, data only; automatic reviews only for own pushes | `others_text_reaches_agent_only_on_press_and_marked`, `automatic_review_only_for_own_pushes` |
| 12. Display | Text media type; plain text; hidden characters shown; links in full, opened only on a press | `pull_request_text_shows_plain_with_hidden_characters_marked`, `no_remote_image_loads`, `links_show_full_address_and_open_only_on_press` |
| 13. Quota | One request at a time; conditional; poll interval; rate-limit headers; five tries; sign-in text; agent reviews limited, capped and switchable | `polling_uses_conditional_requests`, `polling_honours_poll_interval`, `rate_limit_waits_for_reset_then_gives_up`, `no_polling_when_closed`, `sign_in_screen_warns_to_type_only_shown_code`, `agent_reviews_count_under_task_limit`, `agent_review_input_capped_at_1_mb`, `agent_reviews_can_be_turned_off` |
| 14. Network | Two hosts; HTTPS checked; same-host redirects only; size limit; strict parsing | `token_never_sent_to_other_host`, `wrong_certificate_gets_no_token`, `oversized_response_refused`, `unknown_value_is_an_error` |
| Offline | Local work goes on; GitHub actions fail with a message; nothing runs later | `offline_action_fails_and_does_not_retry` |

A check in `pnpm check` confirms that the release build can't set the fake GitHub's base address.

## Consequences

- **Revoking.** E6 Code can't revoke a token on GitHub. After **Disconnect**, the refresh token stays valid on GitHub
  until the user revokes it there or it expires, up to 6 months.
- **Older git.** Apple's git 2.54.0 ignored `hook.<event>.enabled` in E1. It is the developer tools' git, the one
  0004 falls back to, so a Mac without Homebrew's or another git can't commit or push from E6 Code until one is
  installed; when Homebrew's git is there, 0004 picks it first, and 2.56.1 passed. Everything else works.
- **Refused repositories.** A repository that needs signed commits refuses E6 Code's unsigned ones
  ([protected branches][protected], [rulesets][rulesets]). A repository that uses Git LFS can't push from E6 Code,
  and changes to filtered files or workflow files are pushed by hand. A base branch with a merge queue, or a rule
  E6 Code can't evaluate, is merged on GitHub.
- **Public repositories.** The App can always read public repositories, installed there or not
  ([installing an app][install]).
- **Quota.** Polling spends the user's own GitHub quota, which other tools share.
- **Phishing.** A phishing site could show its own device code. The sign-in text is the only guard.

## Alternatives considered

- **The web flow, with PKCE or a loopback redirect:** both need the client secret for the token exchange
  ([user tokens][user-token], [best practices for apps][app-practices]), and another app on the Mac could catch a
  redirect.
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
  isn't a merge ([pulls API][pulls-api]). GraphQL's `mergePullRequest`: GitHub recommends that API instead
  ([GraphQL pull requests][graphql-pulls]).
- **A file encrypted with a key from the Keychain:** a second store, which point 2 rules out.

## Open questions for the user

1. **Older git:** refuse commit and push when git ignores `hook.<event>.enabled`, as proposed, or accept disabling
   hooks by name only, with the gap between reading the names and running git.
2. **Polling:** every 60 seconds with focus and every 5 minutes without, or other intervals.
3. **The one-tool rule** in point 13 isn't in a released behaviour description. What does it say?
4. **Reviewing strangers' pull requests:** off for Claude Code and Codex until each passes the canary check, or on.
5. **Merge queues:** a base branch with one is merged on GitHub, as proposed, or E6 Code adds the pull request to the
   queue.

## What the docs didn't settle

- Whether GitHub refuses Request changes on your own pull request, or a review whose `commit_id` isn't the head.
- Which permissions a user token needs for the GraphQL fields of point 8: a live check. Without them, E6 Code
  doesn't merge.
- The rule types the rules API returns, for knowing which ones E6 Code can evaluate: they aren't listed in the page's
  text. Until the build lists them, every rule refuses the merge.
- The Keychain attributes of point 2, and whether Claude Code and Codex can be kept from the user's files and the
  network (point 9): Apple's and the tools' docs aren't among the sources allowed here. The build and the live checks
  settle them.
- The first git version that honours `hook.<event>.enabled`: E6 Code tries it at start instead.
- The endpoint that lists a repository's open pull requests: the pulls page was read for the others, and the build
  confirms this one there.
- Which endpoints send `x-poll-interval`: the page says only to wait for it when a response carries one. E6 Code's
  60 seconds and 5 minutes stay the floor either way.

## Sources

GitHub's docs, read on 2026-12-14 (times in the [provenance note](../provenance/ENG-456.md)):

- [Generating a user access token for a GitHub App][user-token]
- [Refreshing user access tokens][refresh]
- [Best practices for creating a GitHub App][app-practices]
- [Choosing permissions for a GitHub App][permissions]
- [Installing a GitHub App from a third party][install]
- [Reviewing and revoking authorization of GitHub Apps][revoke]
- [REST API: OAuth authorizations][oauth-api]
- [REST API: GitHub App installations][installations-api]
- [REST API: pull requests][pulls-api]
- [REST API: pull request reviews][reviews-api]
- [About pull request reviews][pr-reviews]
- [Reviewing proposed changes in a pull request][reviewing]
- [About protected branches][protected]
- [About rulesets][rulesets]
- [REST API: rules][rules-api]
- [GraphQL reference: pull requests][graphql-pulls]
- [REST API: check runs][checks-api]
- [REST API: commit statuses][statuses-api]
- [Rate limits for the REST API][rate-limits]
- [Best practices for using the REST API][rest-practices]
- [Checking out pull requests locally][pr-local]
- [About Git Large File Storage][lfs]
- [Configuring Git Large File Storage][lfs-config]
- [Basic writing and formatting syntax][md]

git's manual on git-scm.com, read on 2026-12-14: [git][git], [git-config][git-config],
[gitcredentials][gitcredentials], [gitattributes][gitattributes], [git-hash-object][git-hash-object],
[git-commit-tree][git-commit-tree], [git-push][git-push], [git-fetch][git-fetch],
[git-check-ref-format][git-check-ref-format], [gitcli][gitcli], [githooks][githooks], [git-hook][git-hook],
[git-read-tree][git-read-tree] and [git-update-ref][git-update-ref].

Decisions [0004](0004-repositories.md), for finding git and running it, and [0008](0008-branch-and-remote.md), for
reading the remote and the trace variables; BD-009 and BD-011, for the coding tools and the limits on tasks.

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
[pr-reviews]: https://docs.github.com/en/pull-requests/reference/pull-request-reviews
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
