# Behaviour descriptions

Each file here describes one slice of E6 Code: what the user sees, what the app guarantees, its limits and error cases,
and the acceptance criteria. It never says how the code is built. The implementer chooses the design and proposes the
open choices in the pull request.

A description is **released** when it is merged here. Its version goes up when its behaviour changes. Build only from
released descriptions, under the [clean-room rules](../clean-room-rules.md).

| Id | Slice | Version | Status |
|---|---|---|---|
| [BD-000](BD-000-foundation.md) | Project foundation: an empty app, tests, checks and CI | 2 | released |
| [BD-001](BD-001-local-data.md) | Local data: the window's size and place, and the storage guarantees | 2 | released |
| [BD-002](BD-002-shell.md) | App shell and visual system: the window, its columns and menus, light and dark, the released colours and art | 1 | released |
| [BD-003](BD-003-add-repository.md) | Add a local repository, with first run | 2 | released |
| [BD-004](BD-004-dock-and-places.md) | The repository dock and places | 1 | released |
| [BD-005](BD-005-settings.md) | Settings: Appearance and Keyboard shortcuts | 1 | released |
| [BD-006](BD-006-remove-repository.md) | Remove a repository, and missing folders | 1 | released |
| [BD-007](BD-007-branch-and-remote.md) | The branch line and the remote | 1 | released |
| [BD-008](BD-008-third-party-notices.md) | Third-party notices: the licence notices of everything the app ships | 1 | released |
| [BD-009](BD-009-coding-tools.md) | Coding tools on this Mac: which of five are installed, and whether Claude Code and Codex are signed in | 3.2 | released |
| [BD-010](BD-010-agents.md) | Agents and "Who works for you?": the first agents, their faces and the roster | 2.1 | released |
| [BD-011](BD-011-dispatch-and-tasks.md) | Dispatch a task: the dispatch bar, the task form and the task list | 2 | released |
| [BD-012](BD-012-worktree-per-task.md) | A worktree per task, with the repository's setup script | 2.1 | released: the worktree part; the setup script part is not final |
| [BD-013](BD-013-agent-at-work.md) | Agent at work: run Claude Code or Codex, its steps, messages and changed files, Stop | 2.8 | released |
| [BD-014](BD-014-needs-you.md) | Needs you: an agent's questions and approvals, the counts in the dock, default permissions | 2.2 | released |
| [BD-015](BD-015-steer.md) | Steer a task: a message to a working agent, Stop and send, carrying on after the end | 2.3 | released |
| [BD-016](BD-016-parallel-limit.md) | Parallel limit and queue, Settings › General | 2.3 | released |
| [BD-017](BD-017-checkpoints.md) | Checkpoints: go back to after an earlier turn | 1.4 | released |
| [BD-018](BD-018-your-shell.md) | Your shell in the task's folder | 1.2 | released |
| [BD-019](BD-019-alerts.md) | Alerts: notification, Dock badge, sound, Settings › Alerts | 1.2 | released |
| [BD-020](BD-020-review-changes.md) | Review changes: a task's diff by turn or whole, read marks, notes sent to the agent | 1.7 | released |
| [BD-021](BD-021-code-browser.md) | Code browser: a repository's files, agents' line marks, history, open in the Mac's text editor | 1.5 | released |
