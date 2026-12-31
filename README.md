# E6 Code

A desktop app for building software with a team of AI coding agents, on top of the CLIs you already use.

> **Status: early development.** There is nothing to download yet. This page describes what we are building, not what works today.

## What it will do

- **A team, or a single agent.** Work with several specialized agents, or with one. Either way an orchestrator sits at the center and only asks you what it can't resolve.
- **Your own CLIs.** Agents run on Claude Code, Codex, OpenCode, Antigravity or Grok, with the logins you already have. Each agent can use a different CLI, and you can switch at any time.
- **Memory that stays.** Context, skills and tools belong to E6 Code instead of to one CLI, so switching loses nothing.
- **One git worktree per agent.** Agents work in parallel without stepping on each other. Merging waits for you by default.
- **One approval queue.** Permission requests from every agent arrive in one place, with an autonomy level per agent.
- **From ticket to pull request.** Pick up tickets from GitHub Issues, Jira and Linear, and review pull requests on GitHub and Bitbucket. Nothing is published without your approval.
- **Disk use you can see.** Temporary files are removed after use, and the app shows how much space each agent and repository takes.

## Roadmap

| Phase | What | Platform |
| --- | --- | --- |
| 1 | Desktop app | macOS 26 or later, Apple silicon |
| 2 | Companion app that connects to your computer | iPhone |
| 3 | Desktop app | Windows and Linux |
| 4 | Companion app | Android |

The interface will ship in English and Brazilian Portuguese.

## How it is built

A Rust core runs the agents, the shared memory and the approval queue. The desktop app uses Tauri and React, and talks to the core over a local connection.

## Building from source

These steps prepare a clone and run every check. You need a Mac with Apple silicon, Xcode 26 or later, [Homebrew](https://brew.sh) and [rustup](https://rustup.rs). Install the full Xcode from the App Store: the command line tools alone cannot compile the app's icon.

```sh
brew install just
git clone https://github.com/Emikael/e6-code.git
cd e6-code
just setup
just check
```

`just check` opens the app on your screen for a few seconds, to test it. `just dev` opens the app, which for now is an empty window. `just build` makes "E6 Code.app" for your machine.

`just setup` lists what is missing and asks before it installs a global tool. `just --list` shows the other commands.

By default, rustup downloads the Rust version a project pins, about 470 MB here, as soon as you run `cargo` in it. To be asked first, run `rustup set auto-install disable`. This changes rustup for all your projects.

## Contributing

Issues with ideas and questions are welcome. Pull requests from outside are closed for now, because the contributor agreement is not ready yet.

To report a security problem, see [SECURITY.md](SECURITY.md).

## License

E6 Code is source-available under the [Functional Source License 1.1, ALv2 Future License](LICENSE) (`FSL-1.1-ALv2`).

You may use it for any purpose, including at work, except to offer a competing commercial product or service. Each version also becomes available under Apache 2.0 two years after we make it available. The [license text](LICENSE) is what counts.
