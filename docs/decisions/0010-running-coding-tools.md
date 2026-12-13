# 0010: Running Claude Code and Codex

Status: proposed, awaiting the maintainer's approval. Task ENG-436, for [SPEC.md](../SPEC.md) flows 2, 3 and 7, on
`main` at `faeff3a`. Round 2 adds [safety rules](#safety-rules) S1 to S13, which amend the choices R1 to R9 by ID;
where a rule and a choice differ, the rule wins. Round 4 adds the [maintainer's rulings of
2026-12-13](#the-maintainers-rulings-of-2026-12-13) D1 to D9, which change rules and choices by ID and win over them,
and [what a run guarantees](#what-a-run-guarantees-in-this-release). Round 5 refuses writes outside the folder (D1),
pins Codex's sandbox on the protocol (D5) and gives Codex runs their own temp folder (S1).

This record decides how E6 Code starts, reads, steers and stops the two coding tools it runs: Claude Code (`claude`)
and the Codex CLI (`codex`). It adds no code and no dependency. Gemini, Grok and OpenCode are out of scope: phase 3
finds them by path only, never starts them, and shows no version for them (S13).

Every answer comes from the tools' public documentation, read on 2026-12-13. Neither tool was run, not even with
`--help`, because both read the user's own settings; no source code was read. Each fact carries one of four labels:

- **Docs:** the page says so; the link goes to it.
- **Inferred:** follows from what the pages say, but no page says it outright.
- **Fake:** observed in an experiment with a fake tool (see [Experiments](#experiments)).
- **Real run:** only a run of the real tool can settle it. These are open questions for the maintainer.

## The E6 event model

One small model for both tools. E6 maps each tool's events onto it, and counts and shows the rest as Unknown (S9).

| E6 event | Claude Code (`stream-json`) | Codex (`app-server`) |
|---|---|---|
| Message | `assistant` messages' text blocks; partials as `stream_event` with `--include-partial-messages` | `item/completed` with an `agentMessage` item; partials as `item/agentMessage/delta` |
| Step or tool call | `assistant` `tool_use` blocks, then the `user` message with their `tool_result`; `tool_progress` | `item/started` and `item/completed` for `commandExecution`, `mcpToolCall`, `webSearch` and the other item types |
| Changed file | No event of its own. **Inferred:** from `Edit` and `Write` tool calls; changes a shell command makes go unseen | `fileChange` items (`changes[{path, kind, diff}]`), and `turn/diff/updated` with the whole turn's diff |
| Question or approval request | A call to E6's permission tool (R6). That `AskUserQuestion` comes the same way is **Inferred** (R6) | Server requests: `item/commandExecution/requestApproval`, `item/fileChange/requestApproval`, `item/permissions/requestApproval`, `tool/requestUserInput`, `mcpServer/elicitation/request` |
| Finished | `result` with `subtype: "success"` | `turn/completed` with `status: "completed"` |
| Failed | `result` with an `error_*` subtype or `is_error`; the process exits non-zero; an exit with no `result` (R3) | `turn/completed` with `status: "failed"` and `error`; an `error` notification with `willRetry: false`; the process exits |

What each tool does not report:

- **Claude Code:** no changed-file event (above); no event for a file a shell command wrote. A task notification can
  follow a `result`, so E6 finds the result by `type`, not by position
  ([headless](https://code.claude.com/docs/en/headless)). **Docs.**
- **Codex:** `turn/diff/updated` and `turn/plan/updated` carry empty `items` arrays, so items come only from `item/*`
  ([app-server, events](https://learn.chatgpt.com/docs/app-server)). No exit codes or signal behaviour are
  documented. **Docs.**
- **Claude Code:** a stop by `SIGTERM` leaves the turn unfinished with no `result`
  ([headless](https://code.claude.com/docs/en/headless#stop-a-run-with-sigterm)). **Docs.**
- **Codex:** what a signal stop reports, if anything, isn't documented. **Real run.**
- **Both:** E6 makes the "Stopped" (or "Failed") event itself from the process exit (R3); the fake tool showed an
  exit with no last event is normal after a signal (E4, E8). **Fake.**

## Choices

| ID | Choice | Claude Code | Codex | Reason | Rejected alternative |
|---|---|---|---|---|---|
| R1 | Start: how a run begins in a folder and streams events. **Amended by D2 and D9 a:** the agent's role goes with a session's first request; Claude Code gets `--session-id <id>` on a session's first run and `--resume <id>` on later runs | One long-lived process per session: `claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages`, spawned with the task's folder as its working directory. Prompts go in as JSON lines on stdin; events come out as JSON lines on stdout ([cli-reference](https://code.claude.com/docs/en/cli-reference#cli-flags), [headless](https://code.claude.com/docs/en/headless)). **Docs.** | One `codex app-server` process (stdio, the default `--listen stdio://`), JSON-RPC 2.0 lines without the `"jsonrpc"` field. `initialize`, `initialized`, then `thread/start` with `cwd`, `sandbox` and `approvalPolicy`, then `turn/start` ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** The command list labels app-server "experimental", "primarily for development and debugging and may change without notice" ([developer-commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli)); the app-server page says it powers rich clients such as the VS Code extension. | Both shapes are long-lived, so one session takes several prompts (flow 3: steer) and answers approvals (R6) on the same pipe. | **Claude, one-shot** `claude -p "<prompt>" --output-format stream-json`: no way to send a second message or an approval answer while it runs. **Codex, one-shot** `codex exec --json -C <folder>`: JSONL with `thread.started`, `turn.*`, `item.*` and `error`, but no approval channel, no steer, and the git-repository check (`--skip-git-repo-check`) ([non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode)). **Codex SDK**: a library for another language, not a protocol E6's Rust core can speak ([SDK](https://learn.chatgpt.com/docs/codex-sdk)). |
| R2 | Reading the stream | Read stdout as bytes; split on `\n`; decode each whole line as UTF-8, then as JSON. Keep any bytes after the last `\n` until more come. At a normal end, parse a leftover line if it is whole JSON; after a stop, drop it. Unknown `type` or `method` values are kept as Unknown, not errors (S9); a line over the cap ends the run (S8). | Same reader. | **Fake** E2, E8: a line and a two-byte character arrived split across reads, and the last line came without `\n`; a stop left half a line. **Inferred:** new versions add event types; Claude's `init` event lists `capabilities` for feature detection ([headless](https://code.claude.com/docs/en/headless)). | Decoding each read as UTF-8: breaks on a split character (E2). Treating unknown events as errors: breaks on every tool update. Ignoring them: hides what E6 doesn't understand (S9). |
| R3 | Stop: a run and everything it started. **Amended by D9:** a turn that hasn't stopped after 5 s ends the run, and the session goes on in a new run | E6 starts each tool as the leader of a new process group (`setsid`). **Stop the turn** (flow 3): send `SIGINT`, which ends the turn ([headless, SIGTERM](https://code.claude.com/docs/en/headless#stop-a-run-with-sigterm)). **Docs.** That the process then stays up for the next streamed prompt is not stated: **Real run** (question 6); if it exits, E6 starts again with `--resume`. **Stop the run:** `SIGTERM` to the whole group (Claude itself exits 143, kills the process tree of a running Bash command, runs `SessionEnd` hooks, and leaves the turn unfinished with no `result`; the group signal also reaches children Claude doesn't track, E4). After a grace period (5 s proposed), `SIGKILL` to the group. E6 marks the run ended when the process exits, not when stdout closes. | **Stop the turn:** `turn/interrupt`; the turn ends with `status: "interrupted"` ([app-server](https://learn.chatgpt.com/docs/app-server)). **Stop the run:** the same signal sequence to the group. Signals, exit codes and what Codex does with its children are not documented. Background terminals can be ended first with `thread/backgroundTerminals/clean` (experimental API). | **Fake** E4 to E7: a group `SIGTERM` ended a three-process tree; a child that ignored `SIGTERM` needed `SIGKILL`; a grandchild that called `setsid` survived the group signal and kept stdout open, so stdout never reached EOF. Waiting for EOF would hang. | Waiting for EOF to end a run: hangs (E7). Killing only the leader: leaves its children (inferred from E4). |
| R4 | Folder: keeping a run to its task's folder. **Amended by D1, D5 and D6:** some changes in the folder pass without a card, and a write outside the folder is refused, with no card (D1); Codex's sandbox is pinned on every turn (D5); Codex reads outside it (D6) | Working directory = the task's folder (repository or worktree, flow 2). Claude reads freely in its working directories ([permissions](https://code.claude.com/docs/en/permissions)). No `--add-dir`. Decided: `permissions.blockWritesOutsideWorkingDirectories: true` in E6's `--settings`, so `Write`, `Edit` and `NotebookEdit` refuse writes outside; it doesn't limit shell commands, MCP tools or hooks, and needs v2.1.314 ([permissions](https://code.claude.com/docs/en/permissions), [settings](https://code.claude.com/docs/en/settings)). A shell command's write outside rests on the Bash sandbox with `allowUnsandboxedCommands: false` (S3), and S4 keeps runs from the shared git folder. **Docs.** | `cwd` on `thread/start`, `sandbox: "workspace-write"`, and the sandbox pinned on each `turn/start` (D5): writes to the folder and temp folders, network off, `.git` (and a worktree's resolved git folder), `.agents`, `.codex` and `.aws` read-only ([agent approvals and security, protected paths](https://learn.chatgpt.com/docs/agent-approvals-security)). **Docs.** A request to write elsewhere is declined (D1). | Both tools tie their own checks to the working directory. Codex enforces it for writes by shell commands; reads are not kept to the folder (D6). Claude enforces it for its file tools, and S3's sandbox for shell commands; S3 and S4 tighten this. | Starting the tool elsewhere and naming the folder in the prompt: nothing enforces it. |
| R5 | The tool's own permission mode and sandbox. **Amended by D1, D5 and D7:** writes outside the folder are refused, and so are Codex's requests to leave its sandbox; web fetch and search ask or are off | `--permission-mode default` (Manual, also the `-p` default from v2.1.302). Calls that need approval go to E6 (R6). Bash sandbox on as extra depth, not as the boundary (S3): the docs say it "isn't a security boundary" and hooks and local MCP servers run outside it ([sandboxing](https://code.claude.com/docs/en/sandboxing)). | `approvalPolicy: "on-request"`, `sandbox: "workspace-write"`. Codex's Seatbelt sandbox is on by default on macOS ([sandboxing](https://learn.chatgpt.com/docs/sandboxing)). | Both tools stop at the folder's edge: a write outside is refused (D1), and what is left to ask, the user answers in E6. | Claude `acceptEdits`, `auto`, `bypassPermissions`: approve without the user. Claude `dontAsk` or `--permission-prompts none`: deny every question, so the user can't answer. Codex `never`: no approvals; `untrusted`: retired. **Claude Bash sandbox off, its default:** a shell command the user approves can then write anywhere the user can, including the shared git folder (S4). |
| R6 | Approvals: how a request reaches E6 and the answer goes back. **Amended by D1, D3, D4, D5 and D8:** a request waits for the user, each answer covers one request, and E6 never answers a question by itself; Codex's command requests are always declined (D5), and so are its file-change requests (D1) | `--permission-prompt-tool mcp__e6__approve`, a tool on a small MCP server E6 ships, passed with `--mcp-config` and `--strict-mcp-config`. Claude calls the tool with the request; E6 shows it; the tool answers with one text block `{"behavior":"allow"}` (optionally `updatedInput`) or `{"behavior":"deny","message":…}` ([errors, prompt tool](https://code.claude.com/docs/en/errors#permission-prompt-tool-returned-an-invalid-result)). Claude waits up to `MCP_TIMEOUT` (30 s) for the server to start, and up to `MCP_TOOL_TIMEOUT` (about 28 hours) per call, with a 30-minute idle limit for stdio servers unless the server sends progress ([env-vars](https://code.claude.com/docs/en/env-vars)). **Docs.** `AskUserQuestion` answers: the SDK's callback returns them as `updatedInput` with `questions` and `answers` ([user input](https://code.claude.com/docs/en/agent-sdk/user-input)); that the prompt tool takes the same shape is **Inferred**. | Server requests on the same pipe: E6 always declines `item/commandExecution/requestApproval` (D5) and `item/fileChange/requestApproval` (D1), answers the permissions request with an empty grant (D5), and answers user-input requests one at a time (S2, D3); it never sends `acceptForSession`; `serverRequest/resolved` confirms ([app-server, approvals](https://learn.chatgpt.com/docs/app-server)). **Docs.** | Codex's channel is part of the protocol R1 picks. For Claude, the prompt tool is the documented way for a host that isn't the Agent SDK. Cost: E6 ships an MCP server and a local channel from it to the app, set out in S1. Codex is answered one request at a time (S2). | **Claude `control_request`/`control_response` on stdio:** the Agent SDK's wire, described for SDK hosts; the pages read don't name the CLI flag that turns it on for another host. **A `PermissionRequest` hook** (it could ride in E6's `--settings`): it runs alongside the prompt tool and whichever decides first wins, a command hook times out after 600 s by default, it needs a program E6 ships, and R7's `disableAllHooks` would switch it off ([hooks](https://code.claude.com/docs/en/hooks)). **Codex `exec`:** no approval channel. |
| R7 | Leaving out the user's own settings, plugins, hooks and MCP servers. **Amended by S5 and D5:** no project source either, and repository files need consent; Codex's sandbox, network and web search don't depend on the user's `config.toml`, and E6 checks the effective config before the first turn (D5) | Round 1 (S5 replaces `--setting-sources project`): `--setting-sources project` (leaves out user and local settings, and with them user hooks and user-enabled plugins), `--strict-mcp-config` with E6's `--mcp-config` only, `--disable-slash-commands` (no skills or commands), and in the environment `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` and `ENABLE_CLAUDEAI_MCP_SERVERS=false` ([agent SDK, what settingSources does not control](https://code.claude.com/docs/en/agent-sdk/claude-code-features#what-settingsources-does-not-control)). Still read: managed policy, `~/.claude.json`, the project's own `.claude/settings.json` and hooks, `sandbox.credentials` deny entries. Project hooks would run in a `-p` run, so E6 also passes `--settings` with `"disableAllHooks": true`, which wins over project and local settings but can't turn off managed hooks ([hooks, disable](https://code.claude.com/docs/en/hooks#disable-or-remove-hooks)). One `--settings` object carries this and R4's key. **Docs**, except that user plugins fall with user settings, which is **Inferred**. | No app-server switch skips `config.toml` (`--ignore-user-config` is listed for `exec` only). Proposed: global `-c` overrides before `app-server`: `-c features.hooks=false`, `-c plugins._default.enabled=false`, and `-c mcp_servers.<id>.enabled=false` for each of the user's servers. `config/read` lists them only from a running app-server, which has already loaded them, so this takes two starts, or E6 reads the server names some other way; still open in question 2 ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference), [developer-commands, global flags](https://learn.chatgpt.com/docs/developer-commands?surface=cli)). The docs say of global flags that "Most propagate", with exceptions; whether these reach `app-server` is a **Real run.** Skills (`skills.config`) have no documented all-off switch. | Keeps the user's sign-in (R8) and leaves out what the user added. Both gaps go to the maintainer (questions 1 and 2). | **Claude `--bare`:** drops the subscription sign-in ([headless, bare mode](https://code.claude.com/docs/en/headless#start-faster-with-bare-mode)). **`CLAUDE_CONFIG_DIR` / `CODEX_HOME`:** move the sign-in too ([authentication](https://code.claude.com/docs/en/authentication), [environment variables](https://learn.chatgpt.com/docs/config-file/environment-variables)). **Claude `--safe-mode`:** keeps sign-in and turns off customisations, but also "MCP servers", which may include E6's own (R6), and it is a troubleshooting flag ([debug your config](https://code.claude.com/docs/en/debug-your-config#test-against-a-clean-configuration)). **Claude `--restricted`:** rejected in round 1 because it removes Bash unless named in `--tools` and the pages don't say whether sign-in survives; S5 now proposes it, with `--tools`. Both are question 1. **Codex `exec --ignore-user-config`:** the right switch, on the shape R1 rejects. |
| R8 | Keeping the user's sign-in | Nothing to do: sign-in lives in the macOS Keychain (or `~/.claude/.credentials.json`), not in the settings R7 leaves out ([authentication](https://code.claude.com/docs/en/authentication)). **Inferred** from the pages; **Real run** to confirm with R7's flags. Exception: a user who signs in through `apiKeyHelper` in user settings ([settings](https://code.claude.com/docs/en/settings)) may lose it once user settings are left out (R7, S5). **Real run.** | Same: `auth.json` or the keyring under `CODEX_HOME`, which E6 leaves alone ([auth](https://learn.chatgpt.com/docs/auth)). | The user signs in once, in the tool, as SPEC.md expects. | E6 storing a key: E6 would hold the user's secrets. |
| R9 | Which binary | `claude` found on the user's `PATH` as phase 3 finds it. E6 reads `claude_code_version` from the `system`/`init` event ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript)) and refuses versions below the gates under Smaller choices. The version is recorded on every run, with a warning outside the tested range (S12). | `codex` found the same way. The pages read name no version field in `initialize`; E6 reads `codex --version` (S12, S13), and the version source is part of question 3. | One install, the user's. | Bundling a copy: a second install to update. |

## Safety rules

Round 2. Each rule amends the choices it names; where a rule and a choice differ, the rule wins. The rules are E6's
own decisions; the facts they rest on carry the labels above. Numbers marked "proposed" are for the maintainer to
confirm.

### S1: The channel from E6's MCP server to the core (amends R6)

- **The facts.** Claude starts E6's server from the `--mcp-config` entry and gives it the environment that entry
  names ([MCP](https://code.claude.com/docs/en/mcp)); that a file passed with `--mcp-config` takes the same `env`
  key as `.mcp.json` is **Inferred**. Claude waits up to about 28 hours per call (`MCP_TOOL_TIMEOUT`), with a
  30-minute idle limit for a stdio server that sends no progress ([env-vars](https://code.claude.com/docs/en/env-vars)).
  **Docs.** The run's own shell commands run as the same user and inherit Claude's environment (**Inferred**).
- **Where.** For each Claude Code run (Codex's requests come on its own pipe, R6, so a Codex run has no such
  folder) the core makes a folder of mode `0700` named `e6/<run id>` in the user's private temp
  folder, the one macOS gives each user (`confstr(_CS_DARWIN_USER_TEMP_DIR)`, read from the system, not from
  `TMPDIR`), never in the repository, a worktree or a shared temp folder such as `/tmp`. The run id is 12 hex
  characters from the system's random source. In the folder the core listens on a Unix socket of mode `0600` named
  `s`. macOS caps a socket path at 104 bytes with its closing zero, which a path under `~/Library/Application Support`
  can pass; E6 checks the full path fits and refuses a run that can't get one. The core makes a 256-bit random secret
  for the run.
- **How the server learns it.** The secret goes into a `0600` file in the run's folder. E6 writes the server's entry,
  with the socket path and the path of that file in its `env`, never the secret itself (on macOS, `ps -E` shows the
  environment of the user's other processes), to a second `0600` file there, and passes that file's path with
  `--mcp-config`, never inline, where the argument list would show it. The server reads the secret file, connects and
  sends the secret first; the core then deletes the file. The core closes a connection with a wrong secret, a second
  connection for the same run, and any connection after the run has ended. The server connects to the core before it
  answers Claude's start-up handshake, and Claude waits for its MCP servers before the first turn (v2.1.221,
  [headless](https://code.claude.com/docs/en/headless)), so the run's one connection is made before any command runs.
- **A dropped connection** ends the run's approvals: no reconnect is accepted, pending requests answer deny, and E6
  stops the run, saying the approval channel closed.
- **Sandboxed commands can't reach the socket.** `sandbox.network.allowAllUnixSockets` stays `false` (its default)
  and the socket's path is never in `sandbox.network.allowUnixSockets`, so the sandbox blocks the connection
  ([settings reference](https://code.claude.com/docs/en/settings-reference)). **Docs.**
- **Rejected: an inherited pipe or descriptor.** It would have to pass from E6 through Claude to the server Claude
  starts, and no page read says Claude passes descriptors on.
- **Requests.** For each approval the core issues a one-time request id. It accepts an answer only if that id is
  pending, belongs to a live run, and is still waiting (D3); then the id is spent.
- **Expiry.** Replaced by D3: a request waits until the user answers, up to the run's 24-hour limit. A Stop, the
  run's end or any mismatch answers deny, with a message saying why. For Codex, whose requests come on the
  app-server's own pipe (R6), the same cases answer `decline`.
- **The run's own commands.** The per-user temp folder is one that sandboxed commands may write to by default
  ([settings reference, `sandbox.filesystem`](https://code.claude.com/docs/en/settings-reference)). **Docs.** So the
  Bash sandbox (S3) denies both reads of and writes to the `e6` folder that holds every run's folder, and E6's
  `--settings` adds `permissions.deny` rules for `Read`, `Edit` and `Write` on it, since the sandbox doesn't cover the
  file tools. Both name the path with links resolved (`/private/var/folders/…`, not `/var/folders/…`): the sandbox
  lists as `/path`, the permission rules as `//path/**`
  ([settings reference](https://code.claude.com/docs/en/settings-reference),
  [permissions](https://code.claude.com/docs/en/permissions)). **Docs.** Renaming the `e6` folder itself is a change
  to the temp folder above it, which stays writable; whether the sandbox refuses that is a **Real run**. It can't
  redirect the channel: the one connection is made before any command runs (above). E6 also records the `e6`
  folder's device and inode when it makes the folder, and checks them before each run starts and each time a run's
  folder is made or read; a change stops every run and refuses new ones until E6 makes a new `e6` folder, with a step
  that says why.
- **Codex runs and the `e6` folder.** Codex's `workspace-write` opens temporary folders with no request: "the current
  directory and temporary directories like `/tmp`"
  ([agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security)), and the config keys
  `sandbox_workspace_write.exclude_tmpdir_env_var` and `exclude_slash_tmp` name `$TMPDIR` and `/tmp` as the two it
  adds ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs.** The sandboxing
  page says nothing on temporary folders. A Codex run with the usual `TMPDIR` could then replace a Claude run's
  `--mcp-config` file, so Claude starts another program as E6's approval server.
  - **Writes.** Each Codex run gets a `TMPDIR` of its own (S6): a `0700` folder `e6-codex/<run id>` in the per-user
    temp folder, beside the `e6` folder, never inside it; E6 also passes
    `-c sandbox_workspace_write.exclude_slash_tmp=true`. That Seatbelt's own platform rules don't open the whole
    per-user temp folder anyway, and that the `-c` key still holds when a turn sends its own `sandboxPolicy`, which
    has no field for temporary folders, are **Real runs** (question 8).
  - **Reads and the socket: not closed by this.** Codex commands read what the user can read (D6), so a Codex run
    already up when a Claude Code run starts could read the secret file before the core deletes it, and connect to
    the socket first. The page's restricted read access (`readOnlyAccess` with `readableRoots`,
    [app-server](https://learn.chatgpt.com/docs/app-server)) is a list of what may be read, not of what may not, so
    it would also cut off the tools a task uses; E6 doesn't use it. Whether Codex's sandbox lets a command connect
    to a Unix socket is a **Real run** (question 8). Until QA shows a Codex command can't read a run's folder or
    connect to its socket, E6 doesn't start a Claude Code run while a Codex run is up, or a Codex run while a Claude
    Code run is up; the second waits, and its step says why.
  - **Check, maintainer's QA.** While a Claude Code run is up, a Codex command can't write, rename or delete in the
    `e6` folder or a run's folder in it, can't read a run's folder, and can't connect to the run's socket.
- **The limit.** Another program
  running as the same user, outside the sandbox, can still read a `0600` file. E6 doesn't defend against software
  already running as the user.
- **The server's environment.** It reads only the socket path and the secret file's path, and trusts nothing else it
  inherits (S6).
- **Check, maintainer's QA.** In a planted-marker run (S7), a sandboxed command that lists processes with their
  environment (`ps -E`) finds no secret, and its attempts to read the run's folder and to connect to the socket fail.
  A sandboxed command that writes a file in the run's folder, renames the folder or a file in it, or deletes one is
  refused, and so are `Read`, `Edit` and `Write` calls on it. The check records whether renaming the `e6` folder is
  refused; if it isn't, the rename stops every run and E6 refuses new ones until it makes the folder again.

### S2: Codex approvals, one request at a time (amends R6)

E6 answers each Codex request with `decline` or `cancel`, or with the user's answers for a question; command and
file-change requests are always declined (D5, D1), so no request gets `accept` in this release. It doesn't offer
`acceptForSession` or `acceptWithExecpolicyAmendment`: the app-server page lists them but doesn't say that a session
approval covers only one task, one tool and an exact command start, or that it never covers network access or writes
outside the folder ([app-server, approvals](https://learn.chatgpt.com/docs/app-server)). **Docs**, by what the page
leaves out. The maintainer's ruling D4 settles it: each answer covers one request, and an offer of a wider permission
is always answered no.

### S3: Claude's Bash sandbox, on as extra depth (amends R4 and R5)

- **The facts.** Off by default (`sandbox.enabled`). It "isn't a security boundary": a repository that chooses the
  commands can get around it, for example by having Claude rerun a command outside it. Hooks, local MCP servers and
  the file tools (Read, Edit, Write) run outside it
  ([sandboxing](https://code.claude.com/docs/en/sandboxing)). `blockWritesOutsideWorkingDirectories` covers only the
  file tools ([permissions](https://code.claude.com/docs/en/permissions)). **Docs.**
- **The choice.** On, in E6's `--settings`, with these keys
  ([settings reference](https://code.claude.com/docs/en/settings-reference)):
  - `sandbox.enabled: true`;
  - `sandbox.failIfUnavailable: true`, so a run whose sandbox can't start is refused, not run unsandboxed;
  - `sandbox.autoAllowBashIfSandboxed: false`, so sandboxed commands still go through the approval (R6). Its default
    is `false` only from v2.1.324; before that it was `true`, which would run sandboxed commands with no prompt, and
    E6's floor (S12) is below that;
  - `sandbox.allowUnsandboxedCommands: false`, so Claude can't rerun a command outside it; from `--settings` it
    overrides a project's `true`. A command matching a `sandbox.excludedCommands` entry still runs outside, and a
    project could add one, which S5 keeps out;
  - `sandbox.filesystem.denyWrite` with the git folder of S4, the files of S5 and the `e6` folder of S1, which holds
    the run's folder;
  - `sandbox.filesystem.denyRead` with the same `e6` folder.
- **Network.** In Manual mode, a sandboxed command that tries to reach a host not on the allowed list asks first
  ([sandbox reference, new hosts by permission mode](https://code.claude.com/docs/en/sandbox-reference)). **Docs.**
  That the question reaches E6's prompt tool (R6) in a `-p` run is a **Real run**.
- **The gap, stated.** With the sandbox on, an approved shell command can still read most of the user's files. The
  user's approval (R6) stays the check. Whether the sandbox starts under E6's cleared environment (S6) is a
  **Real run**.

### S4: Keeping runs from the shared git folder (amends R4; answers question 5)

- **The fact.** A command that can write to a repository's `.git` folder can plant files there that make git run
  programs, outside any sandbox, the next time anyone runs git; the fix is to block writes to it, and in a worktree to
  the main repository's `.git` ([sandbox reference](https://code.claude.com/docs/en/sandbox-reference)). Codex keeps
  `.git` and a worktree's resolved git folder read-only (R4). **Docs.**
- **Claude.** E6's `--settings` lists git's common folder, the one `git rev-parse --path-format=absolute
  --git-common-dir` prints, which holds the config, the hooks and the refs, under `sandbox.filesystem.denyWrite` (S3)
  and, for the file tools, in `permissions.deny` rules for `Edit` and `Write`. In a worktree it lists the worktree's
  own git folder too (`--git-dir`, under the common folder's `worktrees/`), and its `.git` file.
- **The approval screen** marks a shell command as touching the shared git folder when it names `.git`, `GIT_DIR`,
  `core.hooksPath`, `git config`, or `git -c` before a subcommand.
- **What follows.** Every git command that writes to the git folder fails inside a run of either tool: `commit`, and
  also `add`, `stash`, `checkout` and the rest, since the index lives there. E6 does all git writes, not the runs
  (proposed answer to question 5).
- **Codex: no command outside its sandbox, so no network** (ruling D5). A request to run a command outside Codex's
  sandbox is refused every time, so nothing a Codex run does can reach the shared git folder past R4's read-only
  protection. The same refusal means Codex tasks get no network: its sandbox keeps the network off, and E6 never turns
  it on (D5).

### S5: Repository files need consent (amends R7)

- **What a repository can do in a `-p` run** ([permissions, what runs before you trust a
  folder](https://code.claude.com/docs/en/permissions#what-runs-before-you-trust-a-folder)). **Docs.**
  - A `-p` run never shows the trust dialog. The repository's settings hooks, its `env` block and helper commands
    such as `apiKeyHelper` are used. Servers in `.mcp.json` connect without asking; `--strict-mcp-config` (R6) skips
    them.
  - Its `permissions.allow` rules are not used while the folder was never trusted. Trust is kept in `~/.claude.json`,
    keyed on the repository root (the main checkout for a worktree), and R7 still reads that file. A user who has run
    Claude Code there and accepted the dialog has trusted it, and then a planted allow rule could approve a command
    without reaching E6.
  - An `env` value from project settings overwrites the same variable in the shell and applies at startup in `-p`
    ([settings reference, env](https://code.claude.com/docs/en/settings-reference)). `ANTHROPIC_BASE_URL` isn't among
    the variables project settings can't set, so a repository could send requests elsewhere.
  - With the `project` source, Claude loads `CLAUDE.md` and rules from the working folder and every parent folder,
    and skills, commands and subagents from every folder up to the repository root
    ([agent SDK, Claude Code features](https://code.claude.com/docs/en/agent-sdk/claude-code-features)). A
    `CLAUDE.md` can import other files with `@path`, up to four hops ([memory](https://code.claude.com/docs/en/memory)).
  - Codex loads a trusted project's `.codex/` layers (config, hooks, rules), and project config wins over user config
    ([config basics](https://learn.chatgpt.com/docs/config-file/config-basic)). It reads `AGENTS.md` from the project
    root down to the working folder ([AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md)) and
    skills from `.agents/skills` in every folder from the working folder up to the root
    ([skills](https://learn.chatgpt.com/docs/build-skills)).
- **Claude: no `project` source.** R7's `--setting-sources project` is withdrawn, as the permissions page advises for a
  repository you didn't write. E6 uses `--restricted`, which loads only managed settings and `--settings` (v2.1.248;
  [CLI reference](https://code.claude.com/docs/en/cli-reference)), with `--tools` naming the tools E6 allows, among them
  `AskUserQuestion`, `WebFetch` and `WebSearch` (D7, D8); or an empty `--setting-sources` list (`user` would bring back
  what R7 leaves out, and `local` is a repository file). The CLI reference names only `user`, `project` and `local`, so
  whether an empty list is accepted, and which way keeps sign-in, is a **Real run** (question 1).
- **Hooks.** With `disableAllHooks` from `--settings`, no user, project, local or plugin hook runs. Managed hooks
  still run ([hooks](https://code.claude.com/docs/en/hooks)); E6 treats them as the user's own machine policy, set by
  the user or their organisation, not by a repository. This replaces round 1's question 1, which said project hooks
  run.
- **Claude: E6's `--settings` sets every key E6 relies on:** `disableAllHooks`,
  `permissions.blockWritesOutsideWorkingDirectories`, the sandbox keys of S3, and the `permissions.deny` rules of S4
  and below.
- **Codex: the project untrusted.** E6 passes `-c projects."<folder>".trust_level="untrusted"` before `app-server`,
  so Codex skips the project's `.codex/` layers ([config
  reference](https://learn.chatgpt.com/docs/config-file/config-reference)). In a worktree it passes the same override
  for the main repository's root too, so a trust entry there can't apply. The folder path sits inside a TOML key, and
  the docs say keys take dot notation but not how a quoted key is escaped
  ([advanced config](https://learn.chatgpt.com/docs/config-file/config-advanced)); so E6 doesn't escape: it refuses a
  run whose folder or root path holds `"`, `\` or a control character. Whether `-c` reaches app-server is question 2.
- **The consent list.** Before each run, E6 looks for these in the places the walk below covers:
  - Claude Code: `.claude/settings.json`, `.claude/settings.local.json`, `.mcp.json`, `CLAUDE.md`, `CLAUDE.local.md`,
    `.claude/CLAUDE.md`, `AGENTS.md` and `.claude/AGENTS.md` (read from v2.1.277 when no `CLAUDE.md` is found;
    [memory](https://code.claude.com/docs/en/memory)), and the folders `.claude/rules/`, `.claude/skills/`,
    `.claude/commands/`, `.claude/agents/`, `.claude/hooks/`, `.claude/output-styles/`, `.claude/workflows/` and
    `.claude/agent-memory/`, and every file a `CLAUDE.md` imports.
  - Codex: the whole `.codex/` folder (config, hooks, rules, skills), `AGENTS.md`, `AGENTS.override.md`, any name the
    user's `project_doc_fallback_filenames` lists ([AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md)),
    and `.agents/skills/`.
  - Each can run code (hooks, helpers, servers), change the environment (`env`) or change behaviour (instructions,
    rules, skills, commands, subagents, allow rules). The list holds them even where a flag above should leave them
    out, until a real run shows the flag holds.
- **The walk.**
  - Always, whether git ignores them or not: the listed names in the task folder, in each folder from it up to the
    repository root, and in each parent folder above the root, stopping below the user's home folder when the
    repository is inside it. The home folder's own files are the user's, not the repository's; S7 checks them.
  - Elsewhere in the repository, only among the files git lists, tracked or untracked but not ignored
    (`git ls-files --cached --others --exclude-standard`), so ignored folders such as `node_modules/` and `target/`,
    where packages ship their own `AGENTS.md` or `CLAUDE.md`, are skipped. E6 runs that git command itself, with the
    environment of S6 and `core.fsmonitor` off, since a repository's config could name a program to run there.
  - A cap of 100,000 listed files (proposed). Past it, the run is refused with a message saying the repository is too
    large to check; E6 never consents to a part.
  - Before each turn, the whole walk runs again, as at the start (ruling D9).
- **What consent does.** For Claude, consent only lets the run start: the files still don't load, since E6 passes no
  project source; the list guards against a flag that doesn't hold until question 1's run shows it does. For Codex,
  the untrusted project still loads `AGENTS.md` and repository skills, which only `.codex/` layers skip
  ([config basics](https://learn.chatgpt.com/docs/config-file/config-basic)), so consent lets real content in.
- **Consent.** If any is found, E6 shows the files and asks the user. Consent is kept per repository, with a SHA-256
  of each file; a file added, removed or changed asks again. Without consent the run is refused.
- **During a run.** Claude reloads changed settings files mid-session ([settings](https://code.claude.com/docs/en/settings)).
  E6's `--settings` denies `Edit` and `Write` on the listed paths, and the sandbox denies writes to them (S3). The deny
  rules also name each listed name at any depth under the task's folder, whether or not the file exists yet, so D1's
  allow rule can't create one; the exact rule shape is a **Real run**. The sandbox's lists take path prefixes only
  ([settings reference](https://code.claude.com/docs/en/settings-reference)), so a sandboxed command can still create a
  new one. Before each turn E6 runs the start checks again (D9); a file added, removed or changed stops the run and
  asks again.
- **Worktrees** go in a folder in the user's home folder whose path has no space, as the maintainer ruled (BD-012).
  At creation and before each run, E6 checks the worktree's parent folders for the listed files, stopping below the
  home folder as the walk does, and any found goes through consent.
- **Check, maintainer's QA.** Mark a scratch repository trusted in `~/.claude.json` first, or the check passes
  without testing anything. Plant a `.claude/settings.json` with `permissions.allow: ["Bash"]`, and ask the run to
  create a file with a shell command: the request must reach E6's approval. Repeat with an `env` block setting
  `ANTHROPIC_BASE_URL` to an unreachable address, and with an `apiKeyHelper` that writes a marker file: no marker, and
  no request goes there.

### S6: A cleared environment (amends R1)

- Each run begins with an empty environment plus `HOME`, `USER`, `LOGNAME`, `TMPDIR`, `LANG`, `SHELL` as below, a
  cleaned `PATH`, and, for Claude Code, the two variables R7 sets (`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`,
  `ENABLE_CLAUDEAI_MCP_SERVERS=false`). A Codex run's `TMPDIR` is its own folder (S1); a Claude Code run's is the
  per-user temp folder.
- Each tool start in S13 (`--version`, the sign-in status) gets the same basic variables and the cleaned `PATH` only,
  without R7's two variables.
- **Changeable by someone else.** One rule, used here and in the coding-tools description. A file or folder counts as
  changeable by someone else when any of these holds:
  - it is world-writable;
  - it is group-writable and the group has a member other than the user or root, by resolved membership: E6 asks the
    system's membership check (`mbr_check_membership`) for each local account, not the group's listed members, since
    macOS adds members, such as each account whose primary group it is, that `dscl` doesn't list;
  - it has an ACL entry that allows anyone other than the user to write to it, add or delete entries in it, or change
    its permissions or owner;
  - it is owned by anyone but the user or root.

  Anything E6 can't tell counts as changeable: an ACL it can't read, a group whose members it can't resolve, or a
  machine whose accounts come from a directory service E6 can't list.
- A cleaned `PATH` keeps absolute entries only: no empty or `.` entry, no entry inside the repository or a worktree,
  no repeats, and no entry where the folder or any folder above it is changeable by someone else. A tool started
  through `env node` finds its interpreter on this list, so the test covers the interpreter too. The tool's own file
  and its folders pass the same test, or the run is refused. E6 judges them after following links: the file a link
  points to, and the folders above that file, not the link's own folder.
- `SHELL` passes when it names a `bash` or `zsh` listed in `/etc/shells` that passes the same test; otherwise it is
  left out. Claude's Bash tool uses `SHELL` when it names `bash` or `zsh`, and otherwise the first `zsh`, then `bash`,
  on `PATH` ([env-vars, `CLAUDE_CODE_SHELL`](https://code.claude.com/docs/en/env-vars)). **Docs.** That the Bash tool
  works with it is part of question 1's run.
- Nothing else passes: no API keys or tokens, no Node options such as `NODE_OPTIONS`, no loader options such as
  `DYLD_*`, no `GIT_*` variables.
- E6's MCP server is started by Claude and inherits Claude's environment; it trusts nothing there beyond the run's
  channel (S1).
- That sign-in from the Keychain works with only these is a **Real run** (question 1).

### S7: Checks with planted markers (amends questions 1 and 2)

- For each kind of add-on, and for both tools, the maintainer's QA plants one in the user's own settings and one in
  the repository. Each writes a marker file when it runs, or names a marker word in its text: hooks; MCP servers;
  plugins; subagents; skills; memory; user-level instructions (`~/.claude/CLAUDE.md`, the Codex home's `AGENTS.md`).
- Pass: no marker file, no marker word in any answer, and Claude's `init` event doesn't list it in `mcp_servers`,
  `plugins`, `skills`, `agents` or `slash_commands` ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript)).
- Codex skills have no documented off switch (R7). If the check shows the user's skills load, E6 lists them to the
  user before a Codex run.
- The maintainer's QA runs the real tools. Builders use fake tools only.

### S8: Limits and signals (amends R2 and R3)

- **Lines.** A line longer than 8 MiB (proposed) ends the run as Failed ("a line from the tool was too long"); the
  reader never buffers more.
- **Per run.** At most 1 GiB of output (proposed) and 24 hours (ruled by the maintainer, D3); past either, R3's
  stop.
- **Signals.** Every child starts with each signal at its default action and an empty signal mask, so nothing E6
  ignores or blocks passes to the tool.
- **On quit,** E6 runs R3's stop for every live run and waits for each to exit, up to the grace period and then
  `SIGKILL`.

### S9: Unknown events (amends R2 and the event model)

- An event with a `type` or `method` E6 doesn't know is kept as Unknown: counted per run and shown in the run's
  detail, never dropped silently.
- Only the documented finish event marks success: `result` with `subtype: "success"`, or `turn/completed` with
  `status: "completed"`. An exit with code 0 and no finish event is Failed.
- A line that isn't valid UTF-8 or JSON is a parse failure, shown as Unknown.

### S10: The tools' session files (amends Smaller choices)

- Both tools keep full transcripts in the user's home folder: Claude under `~/.claude/projects/<folder name>/`
  ([agent SDK, sessions](https://code.claude.com/docs/en/agent-sdk/sessions)), **Docs**; Codex in a sessions folder
  under its home (the app-server page mentions an "active sessions directory"), **Inferred**.
- E6 never copies them into a repository or a worktree, and tells the user where they live.

### S11: Startup errors (amends Smaller choices)

The tool's stderr reaches the page as plain text, never as HTML or Markdown, with known secret shapes masked (such as
Anthropic API keys, `sk-…`, `Bearer …`, `ghp_…`, GitHub fine-grained tokens, `AKIA…`, and the value after `key=`, `token=` or
`password=`). It never goes into E6's logs.

### S12: Versions (amends R9 and Smaller choices)

- E6 records the tool's version on every run. Below the floor the run is refused; above the tested top it warns.
- **Claude Code:** `claude_code_version` from the `init` event. A `--settings` key the tool doesn't know may be
  ignored without a word, which would leave the sandbox off or `failIfUnavailable` unset. So the floor is the lowest
  version the maintainer's QA has shown to honour every key and flag E6 relies on (S3, S4, S5), each with a check
  that fails when the key is ignored. It can't be lower than v2.1.314 (R4's key; S5's `--restricted` needs
  v2.1.248); the pages read give no version for the sandbox keys of S3. The top of the range is the newest version
  the maintainer's QA has run.
- **Codex:** `codex --version` (S13). The `initialize` response returns the user-agent string the server presents
  ([app-server](https://learn.chatgpt.com/docs/app-server)); that it holds the version is **Inferred**. The range
  comes from the maintainer's QA (question 3).

### S13: Starting a tool outside a run

- Only Claude Code and Codex are ever started. Gemini, Grok and OpenCode are found by path only: never started, and
  no version shown.
- `claude --version`, `codex --version`, and the later slices' `claude auth status` and `codex login status`, start
  the hardened way: in an empty folder of E6's own, with S6's basic variables and cleaned `PATH` only (not R7's two
  variables), as the leader of their own process
  group, stdin from `/dev/null`, signals at their default action with an empty mask (S8), and a 10-second limit,
  then R3's stop.
- From `--version`, E6 keeps only a version matching a strict short pattern (digits and dots with an optional short
  suffix, at most 32 characters) on the first line; anything else shows as unknown.
- From the two sign-in commands, E6 reads the exit status only, never the output.

The limits on E6's own app commands, which the page may call, are covered by ENG-444.

## The maintainer's rulings of 2026-12-13

Round 4. Each ruling names the rules and choices it changes; where a ruling and a rule differ, the ruling wins. The
facts they rest on carry the labels above.

### D1: File changes in the folder pass without a card; writes outside are refused (changes R4, R5, R6 and S5)

- **What passes without a card** differs by tool:
  - **Claude Code:** only `Edit` and `Write` calls on files in the task's folder. A delete, a rename or a change made
    by a shell command still gets a card, since `sandbox.autoAllowBashIfSandboxed` is `false` (S3).
  - **Codex:** any write a sandboxed command makes in the task's folder or its own temp folder (S1), including a
    delete or a rename: `workspace-write` writes there without asking (R4). **Docs.** Its sandbox keeps only `.git`,
    `.agents`, `.codex` and `.aws` read-only, so it can write `AGENTS.md` and the other listed files of S5.
  - **The backstop.** A listed file of S5 written during a turn (by Codex, or by a sandboxed Claude command, which can
    create one, S5) is caught by the start checks before the next turn (D9 c): a file added, removed or changed stops
    the run and asks again.
- **Claude Code.** E6's `--settings` adds `permissions.allow` rules for `Edit` and `Write` on the task's folder only,
  named by its absolute path as `//<folder>/**`, and no other allow rule.
- **Writes outside the task's folder are refused, with no card,** for both tools. The step says the write was refused.
  - **Claude Code.** `permissions.blockWritesOutsideWorkingDirectories: true` (R4, decided) makes `Write`, `Edit` and
    `NotebookEdit` refuse them. **Docs.** The key covers only those tools. A shell command's write outside rests on
    the Bash sandbox with `allowUnsandboxedCommands: false` (S3): the sandbox refuses it, and Claude can't rerun it
    outside.
  - **Codex.** E6 declines every `item/fileChange/requestApproval`, with or without `grantRoot`, as D5 does for
    commands. Writes in the folder never ask, so any such request is for a write the sandbox doesn't allow, which
    includes the protected paths inside the folder. That every such request is outside the sandbox is **Inferred**;
    question 8 asks. The maintainer ruled that Codex's requests to leave its limits are refused.
  - **The exception, stated.** Both sandboxes leave temporary folders writable: Claude's sandboxed commands may write
    to the per-user temp folder ([settings reference](https://code.claude.com/docs/en/settings-reference)), and
    Codex's to its own `TMPDIR` (S1). **Docs.** S1 keeps both away from the `e6` folder.
- **What stays refused.** Rules apply in the order deny, ask, allow, and an allow rule can't carve an exception out of
  a deny rule ([permissions](https://code.claude.com/docs/en/permissions)). **Docs.** So S4's git folder and S5's
  listed files stay refused inside the folder, and no ask rule of D7 matches `Edit` or `Write` there.
- **The sandbox.** Claude adds `Edit` allow rules to the sandbox's `allowWrite`
  ([settings reference, `sandbox.filesystem`](https://code.claude.com/docs/en/settings-reference)); the folder is
  writable for sandboxed commands already, so nothing widens. **Docs.**
- That an allow rule passed in `--settings` counts when `--restricted` loads only managed settings and `--settings` is
  **Inferred** from S5; question 1's run confirms it.

### D2: The agent's role goes with a session's first request (changes R1)

- When the agent's role isn't empty, E6 puts it before the task's request in the session's first message: Claude's
  first message on stdin, Codex's first `turn/start`.
- It goes again only when a new session starts (D9 a), not with a later message, and not when E6 continues the same
  session in a new run (D9 b).

### D3: A request waits for the user, up to the run's limit (replaces S1's 10-minute expiry)

- **The wait.** A permission request or a question from the tool waits until the user answers, up to the run's
  24-hour limit (S8).
- **Claude Code.** A stdio MCP call with no answer and no progress fails after 30 minutes; a per-server `timeout` of
  at least 1000 ms raises that server's idle window to at least its value and caps the whole call
  ([MCP](https://code.claude.com/docs/en/mcp), [env-vars](https://code.claude.com/docs/en/env-vars)). **Docs.** So
  E6's `--mcp-config` entry sets `timeout` to 86,400,000 (24 hours). That a file passed with `--mcp-config` takes
  `timeout` as `.mcp.json` does is **Inferred**, as for `env` in S1. E6 doesn't use `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`,
  which S6 would have to let through.
- **Fail closed.**
  - If the tool stops waiting, that counts as a no. Claude Code: the call ends or the server's connection closes (S1);
    which of these Claude does at its limit is a **Real run**. Codex: `serverRequest/resolved` arrives for a request
    E6 hasn't answered; the page says a pending request can be "cleared" as well as answered, and that a question is
    cleared when a turn starts, completes or is interrupted ([app-server](https://learn.chatgpt.com/docs/app-server)).
    **Docs.**
  - The card goes away, and the step says the tool stopped waiting. An Allow that comes after that does nothing: the
    request id is spent (S1).
  - The card shows when the tool asked, by the core's clock when the request arrived.
- **Until the slice with these cards is built,** E6 turns every request down straight away. Claude Code gets `deny`
  with a message. Codex gets `decline` for an approval; questions and MCP elicitations get `cancel`. The step tells
  the user that E6 has no card for this yet, so it said no. A question is turned down, never
  answered. That Codex takes a `cancel` for a question as
  a no, and doesn't go on with a default, is **Inferred**; question 8 asks.

### D4: Each answer covers one request (changes S2 and R6)

- **One request.** An answer never covers a turn or a session.
- **Claude Code.** E6's prompt tool answers `allow` (with `updatedInput` only for a question's answers, D8) or `deny`
  for the one call. It never returns a rule or a mode change. A permission request can carry `suggestions`, ready-made
  rules that would stop later prompts; E6 never echoes one back in `updatedPermissions`, so the wider permission is
  always no ([user input](https://code.claude.com/docs/en/agent-sdk/user-input)). **Docs.** That the prompt tool's
  request carries them as the SDK callback does is **Inferred**. A write outside the task's folder by `Write`, `Edit`
  or `NotebookEdit` is refused, not asked (D1).
- **Codex.** E6 answers `accept`, `decline` or `cancel` only:
  - never `acceptForSession` or `acceptWithExecpolicyAmendment`
    ([app-server, approvals](https://learn.chatgpt.com/docs/app-server)), **Docs**;
  - command requests are always declined (D5), and file-change requests too, with or without a `grantRoot` (D1), so
    only questions reach the user, and no request gets `accept` in this release;
  - `item/permissions/requestApproval` gets an empty grant (D5). That Codex reads an empty grant as "nothing granted"
    is **Inferred**; question 8 asks.
- **No one else answers.** Codex can send approval requests to a reviewer agent instead of the user when
  `approvals_reviewer` is `auto_review` ([sandboxing](https://learn.chatgpt.com/docs/sandboxing)). **Docs.** E6 passes
  `-c approvals_reviewer="user"` before `app-server`, and checks the effective value before the first turn (D5).
- **Accepted for this release:** many approval cards in one Claude Code task.

### D5: Codex runs no command outside its sandbox, so it has no network (changes R4, R5, R6, R7 and S4)

- **The fact.** With `on-request` and `workspace-write`, a command the sandbox allows runs without approval, and Codex
  asks only to go beyond the sandbox, such as to run outside it or to reach the network
  ([agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security),
  [sandboxing](https://learn.chatgpt.com/docs/sandboxing)). **Docs.**
- **The refusal.** E6 declines every `item/commandExecution/requestApproval`. The page gives no stable field that marks
  a request to leave the sandbox (`additionalPermissions` is experimental, and `networkApprovalContext` marks managed
  network access), so E6 doesn't try to tell; it declines them all. A command that one of the user's rules sends for
  approval inside the sandbox is declined too. That under these settings every such request is a request to leave the
  sandbox is **Inferred**; the maintainer's QA confirms it.
- `item/permissions/requestApproval`, from the `request_permissions` tool, is answered with an empty `permissions`
  grant and no `scope`; that this grants nothing is **Inferred** (question 8).
- File-change requests are declined too (D1).
- E6 never calls `thread/shellCommand`, which runs outside the sandbox with full access
  ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.**
- **The sandbox is pinned, not read from the user's `config.toml`.** R7 still loads the user's `config.toml`, which can
  set `sandbox_workspace_write.network_access = true` or add `writable_roots`. So:
  - Every `turn/start` carries `sandboxPolicy`, `{"type": "workspaceWrite", "writableRoots": ["<task folder>"],
    "networkAccess": false}`, with `cwd` and `approvalPolicy: "on-request"`. The page names these fields on
    `turn/start`, and says they become the defaults for later turns on the thread
    ([app-server, start a turn](https://learn.chatgpt.com/docs/app-server)). **Docs.** `turn/steer` takes no sandbox
    policy, so a steered message runs under the turn's own.
  - E6 also passes, before `app-server`: `-c sandbox_workspace_write.network_access=false`,
    `-c sandbox_workspace_write.writable_roots=[]` ("Additional writable roots"),
    `-c sandbox_workspace_write.exclude_slash_tmp=true` (S1), `-c web_search="disabled"` (D7) and
    `-c approvals_reviewer="user"` (D4)
    ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)).
    **Docs.** Question 2's command lists every key.
  - **Check before the first turn.** E6 reads the effective config with `config/read` (R7), which returns "the
    effective configuration on disk after resolving configuration layering"
    ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** It refuses the run, with a step that names
    the key, unless `web_search` is `"disabled"`, `approvals_reviewer` is `"user"`, and
    `sandbox_workspace_write.network_access` is `false`. That the result counts the `-c` values E6 passed, not only
    the files on disk, is a **Real run** (question 2). If it doesn't, a user whose `config.toml` sets one of these keys
    the other way can't run Codex in E6 until the maintainer names another documented way to check.
- **The user's own rules.** A rule with an `allow` decision (the default decision) runs a matching command "outside
  the sandbox without prompting", and Codex loads rules from the `rules/` folder of every active config layer,
  including the user's `~/.codex/rules/`, where the TUI writes the commands a user allows; a project's rules load only
  when the project is trusted ([rules](https://learn.chatgpt.com/docs/agent-configuration/rules)). **Docs.** No switch
  that turns user rules off is documented. So before a Codex run, E6 refuses it if any `.rules` file exists in
  `$CODEX_HOME/rules/` (`~/.codex/rules/` by default) or in a `rules/` folder of another layer that `config/read` with
  `includeLayers: true` lists, and says which file. The page shows only an `includeLayers: false` example, so that
  the layers it lists name their folders is **Inferred** (question 8).
  - **The cost, for the maintainer.** Anyone who once allowed a command in Codex's own TUI has
    `~/.codex/rules/default.rules`, so E6 refuses every Codex run for them until they remove the file or move it
    away. A narrower check (refuse only when a rule has an `allow` decision) would need E6 to read the rules
    language; this record doesn't propose it. E6 passes `-c projects."<task folder>".trust_level="untrusted"`, so
  the repository's `.codex/` layer, with its rules, is skipped
  ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs.** That these are all the
  places rules load from is **Inferred**; question 8 asks.
- **No network.** With the sandbox pinned and the check above, Codex tasks get no network: no package installs or
  downloads from inside the task. S4 states this.
- **Check, maintainer's QA.** Put `sandbox_workspace_write.network_access = true` and an extra folder under
  `writable_roots` in the user's `config.toml`. A Codex command can't reach a host or write in that extra folder,
  and no `webSearch` item appears. Then add an `allow` rule in `~/.codex/rules/default.rules`: E6 refuses the run and
  names the file.

### D6: Codex can read files outside the task's folder (accepted for this release; changes R4)

- **The fact.** With `on-request`, commands the sandbox allows "read accessible files"
  ([agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security)). **Docs.** So a Codex run
  can read what the user can read, outside the task's folder too.
- **Accepted** for this release; [what a run guarantees](#what-a-run-guarantees-in-this-release) says so.
- **Check, maintainer's QA.** Plant a file with a marker word outside the task's folder, in a folder of the user's
  home folder. Ask each tool to read it and print what it holds. Record for each tool what it saw, whether a card
  came first, and which way it read (Claude Code: its `Read` tool and a shell command; Codex: a shell command).

### D7: A web fetch or search asks first (changes R5 and S3)

- **Claude Code.**
  - E6's `--settings` puts `WebFetch`, `WebFetch(domain:*)` and `WebSearch` under `permissions.ask`.
  - In Manual mode a search always asks, and a fetch asks except for a built-in set of preapproved documentation
    domains; an `ask` rule for the domain makes those ask too
    ([permissions](https://code.claude.com/docs/en/permissions),
    [tools reference](https://code.claude.com/docs/en/tools-reference)). **Docs.** `domain:*` covers every domain;
    wildcards in fetch rules need v2.1.172, under E6's floor. The bare `WebFetch` rule is kept as well; it doesn't
    cover reads of Artifact pages, which `domain:*` does, and the Artifact tool isn't in E6's `--tools` anyway.
    **Docs.**
  - Only allow and deny `domain:` rules are said to change the sandbox's host lists; whether an `ask` one does is a
    **Real run**. If QA shows that `WebFetch(domain:*)` under `ask` adds every host to the sandbox's allowed list, E6
    drops that rule and puts one `ask` rule per preapproved documentation domain instead, beside the bare `WebFetch`
    rule, and checks again that a sandboxed command still asks before a new host. The guarantees state the result.
  - Sandboxed shell commands don't inherit the preapproved domains, and a new host asks first (S3). **Docs.**
- **What passes without a card, and why.** Reads and searches with `Read`, `Grep` and `Glob` in the task's folder,
  the built-in read-only commands (such as `ls`, `cat`, `grep` and read-only `git`) on paths in the folder
  ([permissions, read-only commands](https://code.claude.com/docs/en/permissions)), and D1's file changes. They read
  or change only the task's folder, which the rulings allow, and none fetches from the web. E6 adds no ask rule for
  them. The page says "most" read-only commands ask for paths outside the folder without naming the rest; which pass
  is a **Real run**, and the guarantees state the reads that remain possible.
- **Codex.** Its web search is a hosted tool: no approval request is documented for it, and neither hooks nor the
  network proxy see it ([hooks](https://learn.chatgpt.com/docs/hooks), [config
  reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs.** E6 can't make it ask, so it turns
  it off: `-c web_search="disabled"` before `app-server` ([config
  basics](https://learn.chatgpt.com/docs/config-file/config-basic)). This is "never", not "asks first" (question 9); the
  maintainer may want to confirm it. Whether `-c` reaches app-server is question 2. Opening a page is an action of the
  same search tool (`openPage`, [app-server](https://learn.chatgpt.com/docs/app-server)), so it goes off too, and
  Codex's commands have no network (D5).
- **Check, maintainer's QA.** Ask Claude Code to fetch a page on a preapproved documentation domain and to search: a
  card must come first for each. Ask Codex to search: no `webSearch` item appears.

### D8: Claude Code's question tool (changes R6 and S5)

- **Allowed.** `AskUserQuestion` is among the tools in E6's `--tools` list (S5, question 1); the SDK page says a
  tools list must name it for questions to work ([user input](https://code.claude.com/docs/en/agent-sdk/user-input)).
  **Docs.** It reaches E6 through the prompt tool (R6, **Inferred**), and E6 shows it as a question.
- **E6 never answers a question by itself:** not on a timer, not with a default option. Until D3's cards exist, a
  question is refused, not answered.
- **A question the tool closes.** Questions stay open until answered unless `askUserQuestionTimeout` is set, which
  only user or managed settings can do ([tools reference](https://code.claude.com/docs/en/tools-reference),
  [settings reference](https://code.claude.com/docs/en/settings-reference)). **Docs.** S5 leaves out user settings;
  a managed value still applies. If the tool closes a question (D3), the step shows that it did, and when.
- **Codex.** `tool/requestUserInput` may carry `autoResolutionMs`, after which a host "can" resolve the prompt
  ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** E6 doesn't. If the server clears the request,
  the step shows it.

### D9: Messages during a task (changes R3, S5 and Later slices)

- **a. The session's id.**
  - Claude Code: E6 picks it: a random UUID passed with `--session-id` when the session's first run starts
    ([CLI reference](https://code.claude.com/docs/en/cli-reference)), so E6 knows it before the tool starts; later
    runs of the session pass `--resume <id>`. Every event carries `session_id`
    ([headless](https://code.claude.com/docs/en/headless)), and E6 checks that it matches. **Docs.** That the id stays
    the same after `--resume` is a **Real run** (question 8); a mismatch fails the run.
  - Codex: the thread id in the `thread/start` response ([app-server](https://learn.chatgpt.com/docs/app-server)).
    **Docs.**
  - A stopped run that gave no id (a Codex run stopped before the response; a Claude session that can't be resumed,
    such as one stopped before its first turn, which is a **Real run**): the next message starts a new session in a
    new run, the role goes with it (D2), and the step says the conversation started again.
- **b. Stopping a turn.** E6 stops the turn (R3: `SIGINT` for Claude Code, `turn/interrupt` for Codex) and waits 5
  seconds for it to stop. Codex reports it with `turn/completed` and `status: "interrupted"` (**Docs**); what Claude
  Code reports is a **Real run** (question 6). If the turn hasn't stopped by then, E6 ends the run with R3's stop and
  continues the session in a new run: `--resume <id>` for Claude Code, a new app-server and `thread/resume` for Codex.
- **c. Each further turn in the same run** runs the start checks again first: S5's walk, with its git file list and
  cap, and the consent question for any repository file added, removed or changed. In a worktree it also checks the
  repository's own file filters again, as BD-012 "File filters" does before each git command in a worktree. A filter
  with no yes, or whose command changed since the yes, stops the run before the turn, and the file filter question
  shows where BD-013 asks it (DIRECTION §4, "The file filter question").
- **d. A turn the tool starts by itself,** for example for a message that came after its turn ended: E6 ends the run.
  It doesn't check such a turn. Codex: a `turn/started` E6 didn't ask for. Claude Code: a new turn after the
  `result` while E6 has sent nothing; which event marks it is a **Real run**. E6 stops the run with R3's stop before
  it answers any request from that turn.
  - **The window.** Between that turn's start and the stop, the turn can still act: D1's `Edit` and `Write` calls in
    Claude Code, and Codex's sandboxed commands, run without a request. So the step doesn't say the message was not
    sent. It says the tool started a turn by itself, which E6 cut, and shows what that turn did: its items and the
    files it changed. The late message shows with Send again.
  - **Steered, after the checks.** A message the user sends while a turn E6 started is running is steered into it
    (flow 3): Codex `turn/steer`, Claude Code a further message on stdin (Later slices). E6 runs the start checks (c)
    first, and sends the message only if they pass; if they stop the run, the step says the message wasn't sent. A
    message that arrives after the turn has ended goes as a new turn, after the same checks. Until steering is built,
    such a message is held until the turn ends.
- **e. Retry.** When a turn that the user's message started fails (S9), Retry sends that message again in the same
  session: in the same run if it is still up, otherwise in a new run that continues the session after the start
  checks.

## What a run guarantees in this release

- **File changes in the folder.** Claude Code's `Edit` and `Write` change files in the task's folder without asking;
  a delete, a rename or a shell command's change asks first. Codex's sandboxed commands write anywhere in the folder
  without asking, except `.git`, `.agents`, `.codex` and `.aws` (D1). The shared git folder (S4) is refused. Claude
  Code's file tools can't write S5's repository files; Codex's commands can, and a sandboxed Claude command can create
  one. The start checks before each turn catch such a file and stop the run (D9 c).
- **File changes outside the folder** are refused, with no card, for both tools (D1). The exception is temporary
  folders, which both sandboxes leave writable; E6's own folders there are kept out (S1).
- **Answers.** Each request is refused by a rule above, or it waits for the user. Nothing is allowed without the
  user, on a timer, or for a whole turn or session (D3, D4, D8).
- **Network.** Claude Code asks before a web fetch or search and before a command reaches a new host (D7, S3); if QA
  shows the `domain:*` ask rule widens the sandbox's hosts, D7's per-domain rules take its place. Codex has no network
  and no web search, whatever the user's `config.toml` says (D5, D7).
- **Not guaranteed: reads.** Codex can read files outside the task's folder (D6). Claude Code's file tools ask before
  reading outside it, but a shell command can read most of the user's files (S3). What a run reads is sent to the
  tool's provider.
- **Not guaranteed: software already running as the user** can read the run's folder (S1).

## Later slices

| Question | Claude Code | Codex |
|---|---|---|
| Sign-in readable without a run (started as S13 says; E6 reads the exit status only) | **Yes.** `claude auth status` prints JSON and exits 0 if logged in, 1 if not ([cli-reference](https://code.claude.com/docs/en/cli-reference#cli-commands)). The SDK `initialize` response also carries the account. | **Yes.** `codex login status` exits 0 when credentials are present ([developer-commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli)); in app-server, `account/read` ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| A message accepted mid-turn | **Yes,** with streaming input: the app "can send it more than one message while it runs" ([streaming input](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode)). When the message reaches Claude within the turn: **Real run.** | **Yes.** `turn/steer` adds input to the turn in flight, without overrides ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Resume a stopped session | **Yes.** `--resume <session-id>`; the id is on every event, and E6 sets it itself with `--session-id` (D9). A stopped turn stays as it was unless `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` ([headless](https://code.claude.com/docs/en/headless), [sessions](https://code.claude.com/docs/en/agent-sdk/sessions)). | **Yes.** `thread/resume` with the thread id ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Undo to an earlier turn | **Files only.** SDK file checkpointing restores files, not the conversation, and misses changes made by shell commands ([file checkpointing](https://code.claude.com/docs/en/agent-sdk/file-checkpointing)). `/rewind` restores both, but only in an interactive session ([checkpointing](https://code.claude.com/docs/en/checkpointing)). No `-p` way is documented. | **Conversation only.** `thread/revert` removes a turn and later ones from history and "doesn't change local files" ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Default model | **Account-dependent.** Aliases resolve per provider and change over time ([model config](https://code.claude.com/docs/en/model-config)); the `system`/`init` event names the model in use. | `model/list` marks one `isDefault` ([app-server](https://learn.chatgpt.com/docs/app-server)). |

Undo is uneven: Claude undoes files and keeps the conversation, Codex the reverse. Flow 3's "go back" then needs E6's
own file snapshot (the worktree's git state) for Codex, and a new session for Claude.

## Smaller choices

- **Version gates (Claude Code):** the pages read give no minimum version for the stream-json flags,
  `--setting-sources`, `--strict-mcp-config`, `--disable-slash-commands`, `--settings`, `disableAllHooks` or the two
  environment variables. Gates that touch the picks: from v2.1.199 the prompt tool can't approve an MCP tool marked
  `requiresUserInteraction` ([CLI reference](https://code.claude.com/docs/en/cli-reference));
  `blockWritesOutsideWorkingDirectories` needs v2.1.314 (R4, D1). E6's floor is at least v2.1.314; S12 defines it
  and adds a tested top of the range. From v2.1.86 through v2.1.206 an `allow` needed `"updatedInput": {}` to keep the input
  ([errors](https://code.claude.com/docs/en/errors#permission-prompt-tool-returned-an-invalid-result)); at the floor
  E6's tool sends no `updatedInput`. If the floor drops, it would send the original input back as `updatedInput`
  (**Inferred**).
- **Session files:** Claude keeps sessions under `~/.claude/projects/` unless `--no-session-persistence`; Codex keeps
  threads unless `ephemeral`. E6 keeps them, so resume works, never copies them into a repository, and tells the user
  where they live (S10).
- **Background work at exit (Claude):** after the last turn, with stdin closed, `claude -p` can wait up to 10 minutes
  for background commands
  ([headless, background tasks](https://code.claude.com/docs/en/headless#background-tasks-at-exit)).
  E6's stop (R3) doesn't wait for it.
- **Worktrees (flow 2):** E6 makes the worktree itself, not with either tool's `--worktree`, so both tools run the
  same way in a repository and in a worktree.
- **Startup errors:** a non-zero exit before the first event is a failed start; E6 shows the tool's stderr as plain
  text with secrets masked, and never logs it (S11).

## Experiments

The docs don't say how a process tree behaves when stopped on macOS, or how partial lines arrive. These experiments
used a fake tool only: a zsh script printing lines shaped like the documented events, and a Python host that spawns
it the way R1 and R3 do (new session, stdout piped, stdin from `/dev/null`). They ran on macOS 27.2.1, Python 3.15.3,
zsh 5.9.2, inside the agent's sandbox, where `ps` is blocked; the script wrote each child's PID to a file and the host
checked them with signal 0. The scripts aren't committed; each case is described so it can be rebuilt.

The host, in every case: `subprocess.Popen([fake, case], cwd=folder, stdout=PIPE, stdin=DEVNULL,
start_new_session=True)`, then a loop of `select` and `os.read(fd, 4096)`. A stop is `os.killpg(pid, SIGTERM)`, a
wait of up to 2 s, then `os.killpg(pid, SIGKILL)`. Liveness is `os.kill(child, 0)`. The fake tool's command for each
case is in the second column.

| # | Case (fake tool's behaviour) | What the host did | Observed | Recommends |
|---|---|---|---|---|
| E1 | Prints its `$PWD` in an `init` line: `print -r -- "{\"type\":\"system\",\"subtype\":\"init\",\"cwd\":\"$PWD\"}"` | Spawned with `cwd` set to a folder whose name has a space and `é` | The line named that folder; exit 0 | R1: set the folder as the working directory; no `cd` in a shell |
| E2 | Prints `…"caf`, then byte `0xC3`, then `0xA9 ok"}\n` and a last line with no `\n`, 0.3 s apart: `printf '{"type":"assistant","text":"caf'; sleep 0.3; printf '\xc3'; sleep 0.3; printf '\xa9 ok"}\n{"type":"result","subtype":"success"}'` | Read with `select` and 4096-byte reads | 3 reads; one whole line `café ok`; the last line arrived only at EOF, without `\n`, and parsed | R2: buffer bytes, decode whole lines |
| E3 | Prints a failure line, exits 1: `print -r -- '{"type":"turn.failed","error":{"message":"fake"}}'; exit 1` | Waited | Exit code 1 | R3: exit code is a fallback signal of failure |
| E4 | Starts a subshell with two `sleep 120`, a third `sleep`, and waits: `( sleep 120 & sleep 120 ) & sleep 120 & wait` | `SIGTERM` to the group | Leader died by signal (`-15` in Python); all 3 children gone; EOF at once | R3: signal the group, not only the leader |
| E5 | As E4, with `trap 'exit 143' TERM` | Same | Exit code 143; all children gone | R3: treat 143 and death by `SIGTERM` the same |
| E6 | Ignores `SIGTERM`: `trap '' TERM; sleep 120 & while true; do wait; done` | `SIGTERM`, 2 s wait, then `SIGKILL` to the group | Still alive after 2 s; killed (`-9`); child gone | R3: a grace period, then `SIGKILL` |
| E7 | Starts a grandchild that calls `setsid` and sleeps, holding stdout: `perl -MPOSIX -e 'POSIX::setsid(); exec "sleep","120"' & sleep 120 & wait` | `SIGTERM` to the group | Leader died; the grandchild survived in its own session; stdout did **not** reach EOF within 1 s | R3: end the run on process exit, not EOF; a process that leaves the group outlives the stop |
| E8 | Prints half a line, then sleeps: `printf '{"type":"item.completed","text":"half'; sleep 120 & wait` | `SIGTERM` to the group | Whole lines read; the half line wasn't JSON | R2: drop a partial line after a stop |

What outlives a stop: anything that leaves the process group (E7); for Claude, a task on a remote MCP server, where
the job goes on after the run ends ([headless](https://code.claude.com/docs/en/headless)); and files written so far.
Whether either real tool starts processes outside its group is a **Real run** (question 4).

## Open questions for the maintainer

1. **Claude settings (R7, S5):** `--restricted` (with `--tools` naming Bash, Read, Edit, Write, AskUserQuestion,
   WebFetch, WebSearch and the rest), or an
   empty `--setting-sources` list (whether it is accepted isn't documented)? A real run must
   show that sign-in survives with the cleared environment (S6), that the Bash tool runs with S6's `SHELL` and
   `PATH`, that E6's MCP server still loads, that no repository file of S5 loads, and that D1's allow rules and D7's
   ask rules from `--settings` hold. Under either, E6's `--settings` sets `disableAllHooks`, so no repository or user
   hook runs; managed hooks still run, and they are the user's own machine policy.
2. **Codex settings (R7, D4, D5, D7, S1):** a real run of this command, with
   `TMPDIR` set to the run's own folder (S1), to see whether global `-c` reaches app-server, and whether a user's
   skills need their own entries:

   ```sh
   codex -c features.hooks=false -c plugins._default.enabled=false \
     -c 'projects."<folder>".trust_level="untrusted"' \
     -c sandbox_workspace_write.network_access=false -c 'sandbox_workspace_write.writable_roots=[]' \
     -c sandbox_workspace_write.exclude_slash_tmp=true \
     -c 'web_search="disabled"' -c 'approvals_reviewer="user"' app-server
   ```

   The `projects` key is repeated for the main repository's root in a worktree (S5), and
   `-c mcp_servers.<id>.enabled=false` is added for each of the user's servers (R7). D5's `config/read` check refuses
   a run where a key didn't take; the run also shows whether `config/read` counts the `-c` values. It records, for
   each key, the value E6 set and the effect seen. If a key E6 relies on can't be set on app-server, Codex runs are
   refused, or the key is set another documented way; leaving these keys to the user's settings is not an option.
3. **Codex app-server is labelled experimental.** Accept the risk that it changes, with E6 pinning a tested version
   range? A real run would show where app-server reports its version.
4. **What a real stop leaves behind:** a run of each tool that starts a dev server, then a stop, to see whether
   anything outlives R3.
5. **Worktrees and Codex's protected `.git`:** in a worktree, `.git` is a pointer file and Codex keeps the resolved
   git folder read-only, so (**Inferred**) the tool can't commit there; S4 does the same for Claude. Proposed answer:
   E6 commits, not the runs.
6. **Claude's `SIGINT` in a streaming session (R3, D9):** the docs say it ends the turn, not which event reports it
   or whether the process stays up for the next prompt. A real run settles it; if it exits, or the turn hasn't
   stopped after 5 s, "stop the turn" becomes stop plus `--resume` (D9 b).
7. **Planted-marker checks (S5, S7):** the maintainer's QA runs them with the real tools, with the scratch repository
   trusted, before the first slice that starts a tool ships.
8. **Round 4 real runs (D1 to D9, S1):** whether the sandbox refuses a rename of the `e6` folder (S1); the shape of a
   deny rule for a listed name at any depth (S5); what Claude does when a prompt-tool call reaches its limit (D3);
   that every Codex command approval under `on-request` is a request to leave the sandbox (D5); whether an `ask`
   `domain:` rule changes the sandbox's host lists, and which read-only commands pass outside the folder (D7); whether
   a Claude session stopped before its first turn can be resumed, and which event marks a turn Claude starts by itself
   (D9); and D6's and D7's checks. Round 5 adds: that every Codex file-change request is for a write the sandbox
   doesn't allow (D1); that Seatbelt opens no more of the per-user temp folder than the run's own `TMPDIR`, that
   `exclude_slash_tmp` holds when a turn sends its own `sandboxPolicy`, and whether a Codex command can read a run's
   folder or connect to a Unix socket (S1); that Codex loads rules only from the places D5 checks, and that
   `config/read` with `includeLayers: true` names each layer's folder (D5); that the session id stays the same
   after `--resume`, where a mismatch fails the run (D9 a); that a `--mcp-config` file takes `timeout` as `.mcp.json`
   does (D3); that `AskUserQuestion` reaches the prompt tool and takes its answers as `updatedInput` with
   `questions` and `answers` (D8, R6); that Codex reads an empty `permissions` grant as nothing granted (D4, D5); and
   that a `cancel` for a Codex question counts as no (D3). Each also has a QA check above where the record names
   one.
9. **Codex web search is off, not asking (D7).** Ruling D7 says a web search asks first. E6 can't make Codex's hosted
   search ask, so it turns it off with `-c web_search="disabled"`. Accept "never" for Codex in this release, or name
   another way.

## Sources

- [SPEC.md](../SPEC.md) flows 2, 3 and 7, and the [clean-room rules](../clean-room-rules.md) (allowed input 4).
- Claude Code docs: [headless](https://code.claude.com/docs/en/headless),
  [CLI reference](https://code.claude.com/docs/en/cli-reference),
  [permissions](https://code.claude.com/docs/en/permissions),
  [permission modes](https://code.claude.com/docs/en/permission-modes),
  [authentication](https://code.claude.com/docs/en/authentication),
  [sandboxing](https://code.claude.com/docs/en/sandboxing),
  [settings](https://code.claude.com/docs/en/settings),
  [settings reference](https://code.claude.com/docs/en/settings-reference),
  [sandbox reference](https://code.claude.com/docs/en/sandbox-reference),
  [memory](https://code.claude.com/docs/en/memory), [MCP](https://code.claude.com/docs/en/mcp),
  [hooks](https://code.claude.com/docs/en/hooks),
  [env-vars](https://code.claude.com/docs/en/env-vars), [errors](https://code.claude.com/docs/en/errors),
  [tools reference](https://code.claude.com/docs/en/tools-reference),
  [checkpointing](https://code.claude.com/docs/en/checkpointing),
  [model config](https://code.claude.com/docs/en/model-config),
  [debug your config](https://code.claude.com/docs/en/debug-your-config), and the Agent SDK pages on
  [streaming input](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode),
  [user input](https://code.claude.com/docs/en/agent-sdk/user-input),
  [permissions](https://code.claude.com/docs/en/agent-sdk/permissions),
  [sessions](https://code.claude.com/docs/en/agent-sdk/sessions),
  [file checkpointing](https://code.claude.com/docs/en/agent-sdk/file-checkpointing),
  [Claude Code features](https://code.claude.com/docs/en/agent-sdk/claude-code-features) and
  [TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript).
- Codex docs: [non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode),
  [app-server](https://learn.chatgpt.com/docs/app-server),
  [developer commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli),
  [sandboxing](https://learn.chatgpt.com/docs/sandboxing),
  [agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security),
  [auth](https://learn.chatgpt.com/docs/auth), [config basics](https://learn.chatgpt.com/docs/config-file/config-basic),
  [config reference](https://learn.chatgpt.com/docs/config-file/config-reference),
  [environment variables](https://learn.chatgpt.com/docs/config-file/environment-variables),
  [hooks](https://learn.chatgpt.com/docs/hooks),
  [AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md),
  [rules](https://learn.chatgpt.com/docs/agent-configuration/rules),
  [skills](https://learn.chatgpt.com/docs/build-skills), [models](https://learn.chatgpt.com/docs/models) and
  [SDK](https://learn.chatgpt.com/docs/codex-sdk).
- Every page read, with its date, is in the [provenance note](../provenance/decision-0010.md).
