# E6 Code: product spec

Status: draft, 2026-12-02. It changes as each feature is refined. Each feature is built from a behaviour description
in [behaviour/](behaviour/), under the [clean-room rules](clean-room-rules.md).

## Problem and user

A developer runs several AI coding agents across their repositories. Today they juggle terminals, editor windows,
GitHub tabs and chat apps. They want one place where they pick a repository, hand work to agents, see what the agents
did, review the pull requests and merge them, with a calm and beautiful interface.

The release 1 user is one developer who also dispatches the work: they assign tasks to agents and decide what runs.

## Core flows (release 1)

1. **Pick a repository.** Add a repository folder that is already on your computer. Each repository has its own
   space. Cloning from GitHub comes after release 1.
2. **Dispatch work.** Write a task, choose an agent, and choose where it runs: in the repository folder or in its own
   git worktree. Several tasks run in parallel.
3. **Watch and steer.** See an agent at work: its steps, the files it changed, a terminal. Stop it, steer it, or go back
   to an earlier point.
4. **Review the code.** See the changes of one step or of the whole task, and browse the code, with each agent's
   changes marked.
5. **Open a pull request.** Commit, push and open a pull request, by hand or through the agent.
6. **Pull requests waiting for you.** See the pull requests that wait for your approval across your repositories, in a
   suggested order. Ask an agent to review one.
7. **Persistent agents.** Agents keep a name, a role, memory and skills across tasks.
8. **Agent teamwork.** One agent can pass a task or a question to another and get the answer back. Several agents can
   share one task. Work can start at a set time or when an outside event arrives. Agents can open the app's own
   browser to try what they built.

## Platform

- A macOS desktop app built with Tauri.
- GitHub repositories, through E6 Code's own GitHub app.
- AI providers through their own command-line tools, signed in with your own accounts.
- Your data stays on your computer. There is no E6 Code account.

## Not in release 1

Teams and accounts, a server, phone and web apps, code hosts other than GitHub, paid features, and Windows and Linux
builds.
