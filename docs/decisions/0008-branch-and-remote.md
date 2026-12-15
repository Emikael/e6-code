# 0008: The branch line and the remote

Status: approved by the maintainer on 2026-12-10, with all five open questions as built, and the notes added in
round 2 on the same day. Task ENG-419, for [BD-007](../behaviour/BD-007-branch-and-remote.md) version 1, on `main` at
`1c65f43`, with [BD-004](../behaviour/BD-004-dock-and-places.md) and [BD-006](../behaviour/BD-006-remove-repository.md)
merged.

This slice adds no crate and no npm package. It asks the git already on the Mac, as decision
[0004](0004-repositories.md) does, and uses plain CSS.

The experiments ran with git 2.56.1 on this Mac, on fixture repositories made in a temporary folder under a temporary
home folder. Their records are in the pull request.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| How the branch and the remote are read | Git, run as 0004 runs it, answers four questions per repository: `rev-parse --path-format=absolute --git-dir --git-common-dir --show-toplevel` (where its git data is, and that the folder is its top); `symbolic-ref --quiet HEAD` (the branch, before the first commit too), else `rev-parse --short HEAD` (a detached checkout); `config --name-only -z --get-regexp '^remote\..*\.url$'` (the remotes' names); and `remote get-url -- <name>` for origin, else the first name. | — (the git on the Mac) | Shipped | `get-url` gives the address git uses, after the settings' `insteadOf` rules. On a fixture with `gh:` rewritten by such a rule, the setting's value is `gh:acme/alpha`, a shorthand that only this Mac knows; `get-url` gives the GitHub address, so the header shows `acme/alpha`. | The setting's value: it shows the shorthand. Reading `.git/HEAD` and `config` by hand: reftable, linked worktrees, includes and rewrites are git's to interpret, as 0004 says. |
| How outside changes are noticed | Every repository is read in full at start and each time the window gets focus. While it has focus, a round runs every 2 seconds and reads again only the repositories whose git data changed: it compares the disk, file number, size and change times of the `.git` in the folder, `HEAD`, `config.worktree` and `reftable/tables.list` in the git data, and `config` in the shared git data, with what the last read saw. Without focus, rounds read nothing. A repository has at most one read at a time, each on its own thread. Rounds wait on a clock that the tests replace. | — | Shipped | A round where nothing changed costs a median of 0.9 to 2.9 ms for 20 repositories, against 292 to 478 ms for a round that asks git (all at once; medians of 9 runs in each of three sessions, in a debug build). Plain runs of the same four commands took about as long, so that is git's own start, and the spread between sessions is the Mac's, not the read's. A change shows within the 2 seconds plus one read, inside BD-007's 5. | File events on the git data (kqueue experiment): a watch on the git data folder fires for `git status` and `git commit`, which change neither branch nor remote; a watch on `HEAD` fires once and then goes silent, because git replaces the file; a rule added to the home folder's settings fires nothing. They'd also need a crate for FSEvents, and none is in the lock file. Both together: the crate and those wasted reads, for no gain within 5 seconds. Asking git every round: 20 repositories cost about 80 git runs and up to half a second every 2 seconds. |
| How a GitHub remote is recognised, and how an address is reduced | Reduced where git's answer is read, into `Remote`, a type whose only way in drops the user part and refuses a result that holds an `@`. The user part ends where git's host begins: at the last `@` before a URL's first `/` after `//`, or before an scp-like address's first `:` outside an IPv6 address's brackets. GitHub is the host `github.com`, `www.github.com` or `ssh.github.com`, in any case, with a path of two parts once a `.git` and slashes are taken off: it shows as `owner/name`. Any other host shows as host and path without the port; a path on this Mac (or `file://`) shows as the path. An address the header can't show safely shows the folder's path instead: one with a query or a fragment, a port that isn't a number, a host with anything but letters, digits, `-`, `.` and `_` (a `%` for one), control characters, or a remote helper's `<transport>::<address>`. | — | Shipped | Git's answer goes nowhere else, so the page, the stored data and the logs can only get what `Remote` holds. Tests read remotes with a user name and token in https, ssh:// and scp-like forms, percent-encoded, and from an `insteadOf` rule, then search the page's events, the data file and the app's output. | Hiding the user part (`***@github.com`): the raw address would still travel through the app. Reducing in the page: the raw address would cross into the web view. A URL crate: scp-like addresses aren't URLs. |
| Where a long branch name is shortened | In the page, by CSS, at its end: one line, `text-overflow: ellipsis`, in a column that can shrink. The whole name is in the item's tooltip and VoiceOver label. | — | Shipped | The line takes what the dock's width leaves, which only layout knows, and CSS alone gives way only at the end. Design principle 5 shortens paths in the middle, not branches. | Shortening in the core by count: it doesn't know the font or the width. In the middle: needs script to measure each name as the dock's width changes. |

## Smaller choices

- **Labels.** A dock item reads "docs-site, on main", as design §8 writes it. Below 1120 px its tooltip is the name and
  the branch on two lines. The line itself is hidden from VoiceOver, since the label says it.
- **Running git** gains `GIT_TRACE2=0`, `GIT_TRACE2_EVENT=0` and `GIT_TRACE2_PERF=0`, which changes 0004's
  environment. With `trace2.*Target` in the home folder's settings, every git run wrote a trace file where they
  pointed, into a repository's git data too, and `-c` didn't stop it; the environment did. It also gains
  `GIT_NO_LAZY_FETCH=1`, which keeps a partial clone from fetching an object it lacks from its remote (git's manual,
  `git`). In the tests, a read of a partial clone checked out at a missing commit fetched nothing without it too; it is
  there for a read that would need such an object.
- **A linked worktree** has its own `reftable/tables.list`, so it is among the files a round compares. The shared git
  data's reftable isn't: for a main worktree it is the same file, and a linked worktree keeps its checked-out branch in
  its own.
- **An `@` outside the user part** shows the folder's path. `https://git.example.com/team/pkg@2.git`,
  `https://git.example.com/@acme/app.git` and `git@host.example:team/pkg@mirror.example:app.git` each show the
  folder's path; a user part that ran to the address's last `@` would show `2.git`, `acme/app` and
  `mirror.example/app`, a host taken from the path. So does an address whose password holds a `/` or a `:`, such as
  `https://e6user-ZQX:e6tok/SECRET@git.example.com/team/app.git` or
  `e6user-ZQX:e6tok-SECRET@git.example.com:team/app.git`, which would show `git.example.com/team/app`. In the forms
  tried, git doesn't connect there either: a stand-in ssh was told to connect to `e6user:tok` for
  `ssh://e6user:tok/SECRET@host.example/team/app.git`, and to `e6user` for `e6user:tok@host.example:team/app.git`.
  No `https://` address was tried, as git would go to the network; the read ends its host where it ends an
  `ssh://` address's.
- **A read already running** isn't started again (`Dock::start_reads`). A round, or a folder check that finds the folder
  back, skips a repository whose read hasn't ended; the next round reads it again if its git data changed meanwhile. A
  read in full, at start or at focus, is kept for later instead: once the running read ends, the repository is read
  again in full, once however many were asked for, so a change only in the home folder's settings shows at that focus
  (ENG-458).
- **Nothing is stored.** The branch and the remote travel with each view of the dock. They are `null` while the folder
  is missing or refused, and when git can't read the repository.

## Beside BD-006

BD-006 merged first, so this slice makes BD-007's meeting points hold (criterion 11). A missing or refused folder shows
BD-006's icon and words where the branch line would be, and in a narrow window its tooltip and label carry the words
with the name. Its header shows the folder's path. Only BD-006's folder check marks a folder missing or refused. A
branch read that finds it gone changes nothing; one that finds it back marks it found, and BD-006's check finding it
back starts a read. The line returns at whichever comes first.

## Open questions for the maintainer

1. **Where a long name gives way:** at its end, as now, or in the middle, which keeps a ticket number at either end.
2. **The first remote** is the first in git's settings order, the home folder's before the repository's. `git remote`
   lists them in alphabetical order instead.
3. **GitHub Enterprise** hosts show as host and path, not as "owner/name".
4. **A token inside a path,** such as `https://host/<token>/repo`, can't be told from a folder's name and shows.
5. **A rule added to the home folder's settings** shows at the next focus, not within 5 seconds.

## Sources

- Git's manual, installed with git 2.56.1 (`git help`): `git`, `git-rev-parse`, `git-symbolic-ref`, `git-config`,
  `git-remote`, `git-branch`, `git-fetch` and `git-init`, by section in the
  [provenance note](../provenance/BD-007.md).
- The design: [DIRECTION.md](../design/DIRECTION.md) §3, §4, §6 and §8, for the line's font, size and colour role,
  and the label.
- Decisions [0004](0004-repositories.md) (finding and running git) and [0007](0007-dock-and-places.md) (the path that
  gives way), and BD-006's words and icons through [0006](0006-remove-repository.md).
- The experiments' records, in the pull request.
