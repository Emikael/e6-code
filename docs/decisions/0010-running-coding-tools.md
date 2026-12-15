# 0010: Running Claude Code and Codex

Status: proposed, awaiting the maintainer's approval. Task ENG-436, for [SPEC.md](../SPEC.md) flows 2, 3 and 7, on
`main` at `239a7bf`. Round 2 adds [safety rules](#safety-rules) S1 to S13, which amend the choices R1 to R9 by ID;
where a rule and a choice differ, the rule wins. Round 4 adds the [maintainer's rulings of
2026-12-13](#the-maintainers-rulings-of-2026-12-13) D1 to D9 (D10 from round 6), which change rules and choices by
ID and win over them, and [what a run guarantees](#what-a-run-guarantees-in-this-release). Round 5 refuses writes
outside the folder (D1), pins Codex's sandbox on the protocol (D5) and gives Codex runs their own temp folder (S1).
Round 6 adds the maintainer's ruling D10 (a Claude Code run and a Codex run are never up at the same time, as far as
D10's checks can see; that limit is proposed and waits for the maintainer's acceptance), tightens D5's rules-folder
and config checks by ruling, and adds questions 10 to 12. Rounds 7 and 8 give D10 its three states (up, clear and
unknown) and its run signal, a named pipe whose write end each run inherits, with records in E6's data folder. Round
9 adds what a Node parent hands on. Round 10 records the version before the start and names question 4's passing
result.

This record decides how E6 Code starts, reads, steers and stops the two coding tools it runs: Claude Code (`claude`)
and the Codex CLI (`codex`). It adds no code and no dependency. Gemini, Grok and OpenCode are out of scope: phase 3
finds them by path only, never starts them, and shows no version for them (S13).

Every answer comes from the tools' public documentation, read on 2026-12-13. Neither tool was run, not even with
`--help`, because both read the user's own settings; no source code was read. Each fact carries one of five labels:

- **Docs:** the page says so; the link goes to it.
- **Inferred:** follows from what the pages say, but no page says it outright.
- **Fake:** observed in an experiment with a fake tool (see [Experiments](#experiments)).
- **Probe:** observed on this Mac with stand-in processes, not the tools; the provenance note has the cases.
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
| R7 | Leaving out the user's own settings, plugins, hooks and MCP servers. **Amended by S5 and D5:** no project source either, and repository files need consent; Codex's sandbox, network and web search don't depend on the user's `config.toml`, and E6 checks the effective config after each app-server start, before any thread or turn (D5) | Round 1 (S5 replaces `--setting-sources project`): `--setting-sources project` (leaves out user and local settings, and with them user hooks and user-enabled plugins), `--strict-mcp-config` with E6's `--mcp-config` only, `--disable-slash-commands` (no skills or commands), and in the environment `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` and `ENABLE_CLAUDEAI_MCP_SERVERS=false` ([agent SDK, what settingSources does not control](https://code.claude.com/docs/en/agent-sdk/claude-code-features#what-settingsources-does-not-control)). Still read: managed policy, `~/.claude.json`, the project's own `.claude/settings.json` and hooks, `sandbox.credentials` deny entries. Project hooks would run in a `-p` run, so E6 also passes `--settings` with `"disableAllHooks": true`, which wins over project and local settings but can't turn off managed hooks ([hooks, disable](https://code.claude.com/docs/en/hooks#disable-or-remove-hooks)). One `--settings` object carries this and R4's key. **Docs**, except that user plugins fall with user settings, which is **Inferred**. | No app-server switch skips `config.toml` (`--ignore-user-config` is listed for `exec` only). Proposed: global `-c` overrides before `app-server`: `-c features.hooks=false`, `-c plugins._default.enabled=false`, and `-c mcp_servers.<id>.enabled=false` for each of the user's servers. `config/read` lists them only from a running app-server, which has already loaded them, so this takes two starts, or E6 reads the server names some other way; still open in question 2 ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference), [developer-commands, global flags](https://learn.chatgpt.com/docs/developer-commands?surface=cli)). The docs say of global flags that "Most propagate", with exceptions; whether these reach `app-server` is a **Real run.** Skills (`skills.config`) have no documented all-off switch. | Keeps the user's sign-in (R8) and leaves out what the user added. Both gaps go to the maintainer (questions 1 and 2). | **Claude `--bare`:** drops the subscription sign-in ([headless, bare mode](https://code.claude.com/docs/en/headless#start-faster-with-bare-mode)). **`CLAUDE_CONFIG_DIR` / `CODEX_HOME`:** move the sign-in too ([authentication](https://code.claude.com/docs/en/authentication), [environment variables](https://learn.chatgpt.com/docs/config-file/environment-variables)). **Claude `--safe-mode`:** keeps sign-in and turns off customisations, but also "MCP servers", which may include E6's own (R6), and it is a troubleshooting flag ([debug your config](https://code.claude.com/docs/en/debug-your-config#test-against-a-clean-configuration)). **Claude `--restricted`:** rejected in round 1 because it removes Bash unless named in `--tools` and the pages don't say whether sign-in survives; S5 now proposes it, with `--tools`. Both are question 1. **Codex `exec --ignore-user-config`:** the right switch, on the shape R1 rejects. |
| R8 | Keeping the user's sign-in | Nothing to do: sign-in lives in the macOS Keychain (or `~/.claude/.credentials.json`), not in the settings R7 leaves out ([authentication](https://code.claude.com/docs/en/authentication)). **Inferred** from the pages; **Real run** to confirm with R7's flags. Exception: a user who signs in through `apiKeyHelper` in user settings ([settings](https://code.claude.com/docs/en/settings)) may lose it once user settings are left out (R7, S5). **Real run.** | Same: `auth.json` or the keyring under `CODEX_HOME`, which E6 leaves alone ([auth](https://learn.chatgpt.com/docs/auth)). | The user signs in once, in the tool, as SPEC.md expects. | E6 storing a key: E6 would hold the user's secrets. |
| R9 | Which binary | `claude` found on the user's `PATH` as phase 3 finds it. E6 refuses versions below the gates under Smaller choices by the version that `claude --version` gives before the start, and also reads `claude_code_version` from the `system`/`init` event ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript)), which must be the same (S12). The version is recorded on every run, with a warning outside the tested range (S12). | `codex` found the same way. The pages read name no version field in `initialize`; E6 reads `codex --version` (S12, S13), and the version source is part of question 3. | One install, the user's. | Bundling a copy: a second install to update. |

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
  - **Writes.** Each Codex run gets a `TMPDIR` of its own (S6): a folder `e6-codex/<run id>` in the per-user temp
    folder, beside the `e6` folder, never inside it. E6 makes the run's folder fresh, with mode `0700`, and refuses
    the run if it already exists. It checks that the `e6-codex` folder and the run's folder are owned by the user,
    have mode `0700` and are not links, records the `e6-codex` folder's device and inode and checks them as it does
    the `e6` folder's (above), and removes the run's folder when the run ends. E6 also passes
    `-c sandbox_workspace_write.exclude_slash_tmp=true`. That Seatbelt's own platform rules don't open the whole
    per-user temp folder anyway, and that the `-c` key still holds when a turn sends its own `sandboxPolicy`, which
    has no field for temporary folders, are **Real runs** (question 8). Until they pass, that a Codex command writes
    to no temporary folder but its own is unproven.
  - **Claude Code runs and the `e6-codex` folder.** Claude's sandboxed commands may write to the per-user temp folder
    (above), so S3's `denyWrite` and the `Edit` and `Write` deny rules in E6's `--settings` name the `e6-codex`
    folder too, with links resolved.
  - **Reads and the socket: not closed by this.** Codex commands read what the user can read (D6), so a Codex run
    up while a Claude Code run starts could read the secret file before the core deletes it, and connect to the
    socket first. The page's restricted read access (`readOnlyAccess` of type `restricted`, with `readableRoots` and,
    on macOS, `includePlatformDefaults`, [app-server](https://learn.chatgpt.com/docs/app-server)) is a list of what
    may be read, not of what may not. **Docs.** The page says `includePlatformDefaults` "improves tool compatibility";
    that the tools a task uses would still break under it is **Inferred**, so E6 doesn't use it in this release, and
    question 8 asks for the run that settles it. Whether Codex's sandbox lets a command connect to a Unix socket is a
    **Real run** (question 8). Ruling D10 narrows this gap: E6 starts a run of one tool only when every recorded run of
    the other reads clear. What D10 covers is what its checks can see; that limit is proposed and waits for the
    maintainer's acceptance (question 4).
  - **Check, maintainer's QA (D10).** While a run of one tool reads up or unknown, including a leftover process in the
    run's group or holding the run signal after E6 is killed and started again, starting a run of the other tool in any
    task waits, and its step names the tool and the task. It starts only once the first run reads clear (D10). The read
    and socket check is in question 10, as the QA proof that each design change there that would lift D10 needs.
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
  - `sandbox.filesystem.denyWrite` with the git folder of S4, the files of S5, the `e6` folder of S1, which holds
    the run's folder, and the `e6-codex` folder of S1, which holds Codex runs' temp folders;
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
- **Codex: no command outside its sandbox, so its commands get no network** (ruling D5). A request to run a command
  outside Codex's sandbox is refused every time, so nothing a Codex run does can reach the shared git folder past R4's
  read-only protection. The same refusal means Codex's commands get no network: its sandbox keeps the network off, and
  E6 never turns it on. Web search, apps, plugins, hooks and the user's MCP servers are off as far as D5's check reads
  them back (question 2).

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
- A cleaned `PATH` keeps absolute entries only: no empty or `.` entry, no entry inside an added repository, a
  worktree or E6 Code's own folders, no repeats, and no entry where the folder or any folder above it is changeable by
  someone else. The tool's own file and its folders pass the same test, or the run is refused. So does its
  interpreter, when the tool is a script: one that the script names by full path, and one that it finds through this
  list, as `env node` does. E6 judges the tool and its interpreter again right before every start, a later run
  included, as BD-009 does. E6 judges them after following links: the file a link
  points to, and the folders above that file, not the link's own folder. E6 then starts that resolved file, not the
  link, so a link changed after the test can't change what runs.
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

- E6 records the tool's version on every run. The version that S13's `--version` gives before the start decides: below
  the floor, or when `--version` gives no version that S13 keeps, the run is refused before the run's first process
  starts, and no record is written; above the tested top it warns. The refused run's step says only that the tool's
  version couldn't be read, or that the version read is below the lowest one E6 supports, with that version and the
  floor; it never shows `--version`'s output.
- **Claude Code:** the version that `--version` gives before the start decides, as for Codex (S13). E6 also reads
  `claude_code_version` from the `system`/`init` event
  ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript)) as a second read, which must be the same. A
  `--settings` key the tool doesn't know may be ignored without a word, which would leave the sandbox off or
  `failIfUnavailable` unset. So the floor is the lowest version the maintainer's QA has shown to honour every key and
  flag E6 relies on (S3, S4, S5), each with a check that fails when the key is ignored. It can't be lower than v2.1.314
  (R4's key; S5's `--restricted` needs v2.1.248); the pages read give no version for the sandbox keys of S3. The top of
  the range is the newest version the maintainer's QA has run.
  - **The `init` version.** E6 reads it through S13's pattern, as one word, before it compares, records or shows it; a
    value the pattern doesn't keep counts as a different version. An `init` with no `claude_code_version` counts the
    same way. If it differs from the `--version` one, E6 ends the run with R3's stop as soon as `init` arrives, and
    answers no approval request of that run after that. The run's step says that the version the tool reported differed
    from the one checked before the start, with both. When the `init` value isn't one the pattern keeps, or `init` has
    none, the step shows only the `--version` one, and the record holds no `init` version. Whether `init` comes before
    the first turn, and before or after E6 writes the first prompt in R1's stream-json input, the pages read don't say:
    **Real run** (question 6). E6 doesn't wait for `init` before writing the first prompt, so the first prompt may
    already have been sent, and the tool may have started on it, when the stop comes. D10's record keeps the `--version`
    one, and E6 also writes the version that `init` reports when the pattern keeps it. A stopped run with a different
    version reads unknown and holds the other tool back (D10, "The record"). A different version means the tool's file
    changed between the check and the start, or the tool started another version.
  - **No `init`.** Once question 6 shows that `init` comes before the first turn, a run whose first turn starts with no
    `init` is treated as a different version: stopped the same way. Until then, a run whose `init` never arrives isn't
    stopped for it, and reads unknown (D10, "The record").
  - **Comparing with the floor and the top.** Versions compare part by part as numbers, left to right; a missing part
    counts as 0, so `2.2` equals `2.2.0`. A version with a `-suffix` comes before the same version without one, as a
    pre-release does, and two suffixes of one version compare as text; so `2.1.314-beta` is below a floor of `2.1.314`.
    Equal means equal after these rules for the `init` check too, so `2.2` from one read and `2.2.0` from the other are
    the same.
- **Codex:** `codex --version` (S13). The `initialize` response returns the user-agent string the server presents
  ([app-server](https://learn.chatgpt.com/docs/app-server)); that it holds the version is **Inferred**. The range
  comes from the maintainer's QA (question 3). Codex has no second version read: E6 reads no version after the start,
  so a tool file that changes between `--version` and the start isn't caught, and the run is recorded with the
  `--version` one.

### S13: Starting a tool outside a run

- Only Claude Code and Codex are ever started. Gemini, Grok and OpenCode are found by path only: never started, and
  no version shown.
- `claude --version`, `codex --version`, and the later slices' `claude auth status` and `codex login status`, start
  the hardened way: in an empty folder of E6's own, with S6's basic variables and cleaned `PATH` only (not R7's two
  variables; `TMPDIR` is the per-user temp folder, as for a Claude Code run, since no run's folder exists for such a
  start), as the leader of their own process group, stdin from `/dev/null`, signals at their default action with an
  empty mask (S8), and a 10-second limit, then R3's stop.
- From `--version`, E6 reads the first line only and splits it at spaces and tabs. It keeps the version when exactly one
  of those words matches the whole pattern `^[0-9]{1,9}(\.[0-9]{1,9}){1,3}(-[0-9A-Za-z.]{1,16})?$` and is at most 32
  characters long. The pattern takes 2 to 4 numeric parts of 1 to 9 digits, as 0011's reader does, so neither a bare
  number such as `2026` nor `1.2.3.4.5` is a version. No such word, or two or more, reads unknown: the row shows no
  version, and a run isn't started (S12). So a name next to the number, such as `2.1.89 (Claude Code)`, keeps `2.1.89`,
  while `2.1.89 2.1.90` keeps none. What the real first line of `claude --version` and `codex --version` holds is a
  **Real run** (question 3), as no page read for this record shows it.
- This rule amends decision 0011's Version rule (0011, Smaller choices, "Version", on ENG-432's branch) for the version
  that the coding tools row shows and for the run. 0011 keeps the first word that has 2 to 4 numeric parts, with an
  optional `v` before it. S13 keeps a version only when exactly one word matches, and takes no leading `v`. So `2.1.89
  2.1.90` and `v2.1.89`, which 0011's reader reads as `2.1.89`, read unknown here. The run slice gives the reader S13's
  rule. No test shows this yet: open question 13.
- From the two sign-in commands, E6 reads the exit status only, never the output.
- Before each run, E6 starts `--version` this way. The version it keeps decides the floor and the warning (S12) and goes
  into D10's record. For Claude Code, the version that `init` then reports is checked against it (S12).

The limits on E6's own app commands, which the page may call, are covered by ENG-444.

## The maintainer's rulings of 2026-12-13

Round 4; D10 is from round 6. Each ruling names the rules and choices it changes; where a ruling and a rule differ,
the ruling wins. The facts they rest on carry the labels above.

### D1: File changes in the folder pass without a card; writes outside are refused (changes R4, R5, R6 and S5)

- **What passes without a card** differs by tool:
  - **Claude Code:** only `Edit` and `Write` calls on files in the task's folder. A delete, a rename or a change made
    by a shell command still gets a card, since `sandbox.autoAllowBashIfSandboxed` is `false` (S3).
  - **Codex:** any write a sandboxed command makes in the task's folder or its own temp folder (S1), including a
    delete or a rename: `workspace-write` writes in the folder and in temporary folders without asking (R4).
    **Docs.** That its temporary writes stay in its own `TMPDIR` is a **Real run** (S1, question 8). Its sandbox
    keeps only `.git`, `.agents`, `.codex` and `.aws` read-only, so it can write `AGENTS.md` and the other listed
    files of S5.
  - **The backstop.** A listed file of S5 written during a turn (by Codex, or by a sandboxed Claude command, which can
    create one, S5) is caught by the start checks before the next turn (D9 c): a file added, removed or changed stops
    the run and asks again.
- **Claude Code.** E6's `--settings` adds `permissions.allow` rules for `Edit` and `Write` on the task's folder only,
  named by its absolute path as `//<folder>/**`, and no other allow rule.
- **Writes outside the task's folder are refused, with no card,** for both tools. When E6 makes the refusal itself (a
  declined Codex file-change request) or reads it in a tool error the stream carries, the step says the write was
  refused. A sandbox refusal inside a shell command reaches the tool only as the command's output (S3, and Codex's
  sandbox too), so the step shows that output as the tool reports it and claims nothing more. Whether E6 can tell
  from Claude's stream that `blockWritesOutsideWorkingDirectories` refused a `Write` or `Edit` is a **Real run**
  (question 8).
  - **Claude Code.** `permissions.blockWritesOutsideWorkingDirectories: true` (R4, decided) makes `Write`, `Edit` and
    `NotebookEdit` refuse them. **Docs.** The key covers only those tools. A shell command's write outside rests on
    the Bash sandbox with `allowUnsandboxedCommands: false` (S3): the sandbox refuses it, and Claude can't rerun it
    outside.
  - **Codex.** E6 declines every `item/fileChange/requestApproval`, with or without `grantRoot`, as D5 does for
    commands. Writes in the folder never ask, so any such request is for a write the sandbox doesn't allow, which
    includes the protected paths inside the folder. That every such request is outside the sandbox is **Inferred**;
    question 8 asks. The maintainer ruled that Codex's requests to leave its limits are refused.
  - **The exception, stated.** Both sandboxes leave temporary folders writable: Claude's sandboxed commands may write
    to the per-user temp folder ([settings reference](https://code.claude.com/docs/en/settings-reference)), **Docs**,
    and Codex's to temporary folders, which S1 narrows to its own `TMPDIR`; that the narrowing holds is a **Real run**
    (question 8). S1 keeps both away from the `e6` and `e6-codex` folders, and question 8's runs check it.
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
  the user that E6 has no card for this yet, so it said no. A question is turned down, never answered. That Codex
  takes a `cancel` for a question as a no, and doesn't go on with a default, is **Inferred**; question 8 asks.

### D4: Each answer covers one request (changes S2 and R6)

- **One request.** An answer never covers a turn or a session.
- **Claude Code.** E6's prompt tool answers `allow` (with `updatedInput` only for a question's answers, D8) or `deny`
  for the one call. It never returns a rule or a mode change. A permission request can carry `suggestions`, ready-made
  rules that would stop later prompts; E6 never echoes one back in `updatedPermissions`, so the wider permission is
  always no ([user input](https://code.claude.com/docs/en/agent-sdk/user-input)). **Docs.** That the prompt tool's
  request carries them as the SDK callback does is **Inferred**. A write outside the task's folder by `Write`, `Edit`
  or `NotebookEdit` is refused, not asked (D1).
- **Codex.** E6 answers `decline` or `cancel`, and for a question the user's answers:
  - never `acceptForSession` or `acceptWithExecpolicyAmendment`
    ([app-server, approvals](https://learn.chatgpt.com/docs/app-server)), **Docs**;
  - command requests are always declined (D5), and file-change requests too, with or without a `grantRoot` (D1), so
    only questions reach the user, and no request gets `accept` in this release;
  - `item/permissions/requestApproval` gets an empty grant (D5). That Codex reads an empty grant as "nothing granted"
    is **Inferred**; question 8 asks.
- **No one else answers.** Codex can send approval requests to a reviewer agent instead of the user when
  `approvals_reviewer` is `auto_review` ([sandboxing](https://learn.chatgpt.com/docs/sandboxing)). **Docs.** E6 passes
  `-c approvals_reviewer="user"` before `app-server`, and checks the effective value after each app-server start,
  before any thread or turn (D5).
- **Accepted for this release:** many approval cards in one Claude Code task.

### D5: Codex runs no command outside its sandbox, so its commands have no network (changes R4, R5, R6, R7 and S4)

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
    `-c sandbox_workspace_write.exclude_slash_tmp=true` (S1), `-c web_search="disabled"` (D7),
    `-c approvals_reviewer="user"` (D4) and `-c apps._default.enabled=false`, beside R7's keys
    ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs** that the keys exist.
    The `apps` key's shape is the one the app-server page's `config/read` example shows; whether it turns apps off in
    app-server is a **Real run** (question 2). Question 2's command lists every key.
  - **Check after each app-server start, before any thread or turn.** E6 reads the effective config with
    `config/read` (R7), which returns "the effective configuration on disk after resolving configuration layering"
    ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** R7's first start, which only reads the
    names of the user's MCP servers, runs no thread or turn and is then stopped. On a start that runs the task, E6
    refuses the run, with a step that names the key, unless every key E6 sets reads back as E6 set it:
    - `features.hooks` is `false`, `plugins._default.enabled` is `false`, and `mcp_servers.<id>.enabled` is `false`
      for every server `config/read` lists on this start, not only those named at R7's first start: a server that
      E6's `-c` keys didn't disable refuses the run (R7);
    - `sandbox_workspace_write.network_access` is `false`, `sandbox_workspace_write.writable_roots` is empty, and
      `sandbox_workspace_write.exclude_slash_tmp` is `true`;
    - `web_search` is `"disabled"` and `approvals_reviewer` is `"user"`;
    - `projects."<task folder>".trust_level` is `"untrusted"`, and in a worktree so is the main repository root's.

    It also refuses the run when:
    - any app reads back enabled: `apps._default.enabled` or any `apps.<id>.enabled`, since a per-app value
      overrides `_default` ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference): "unless
      overridden per app"), **Docs**;
    - `default_permissions` is set: it names the permissions profile for sandboxed tool calls, a custom profile's
      `[permissions.<name>]` table has its own `network.enabled`, and the key isn't combined with
      `[sandbox_workspace_write]`, which E6's keys set
      ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)), **Docs**;
    - `config/read` with `includeLayers: true` lists a project layer for the task's folder or the main repository's
      root, which the trust keys above should have skipped.

    That the result counts the `-c` values E6 passed, not only the files on disk, is a **Real run** (question 2). If
    it doesn't, every Codex run is refused, not only those of users who set a key the other way: `web_search`
    defaults to `"cached"` ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)), so it
    reads back as not `"disabled"` for everyone, and any other key whose default differs from E6's value does the
    same. Codex then can't run in E6 until the maintainer names another documented way to check.
- **The user's own rules (ruled in round 6).** A rule with an `allow` decision, the default decision, runs a matching
  command "outside the sandbox without prompting". Codex "scans `rules/` under every active config layer at
  startup", including Team Config locations and the user's `~/.codex/rules/`, where the TUI writes the commands a
  user allows; a project's rules load only when the project's `.codex/` layer is trusted
  ([rules](https://learn.chatgpt.com/docs/agent-configuration/rules)). **Docs.** The page doesn't say that only files
  ending in `.rules` load. So E6 refuses a Codex run while a rules folder has anything in it:
  - **What refuses.** Any entry in a `rules/` folder other than Finder's `.DS_Store`: a file of any name, a link or a
    folder. A `rules/` path that is itself a link refuses, and so does a `rules/` folder E6 can't read. A missing
    `rules/` folder passes.
  - **Which folders.** `~/.codex/rules/`: S6 passes no `CODEX_HOME`, so Codex uses its default home. Then the
    `rules/` folder of every layer that `config/read` with `includeLayers: true` lists. If that listing names a layer
    without its folder, E6 refuses the run rather than skip the layer. The page shows only an `includeLayers: false`
    example, so that the listing names each layer's folder is **Inferred** (question 8).
  - **When.** Fresh each time, never from an earlier result: `~/.codex/rules/` right before every app-server start
    (R7's two starts, and the new app-server that continues a session, D9 b and e), and the listed layers' folders
    after `config/read` on that start. Both come before any `thread/start`, `thread/resume` or turn, so no command
    has run. The page says Codex scans at startup; whether a running app-server loads rules again mid-run is a
    **Real run** (question 8). E6 may check again before each turn; the check at each start stays.
  - **The step** names the file, says that moving it out of the `rules/` folder lets Codex run in E6, and that doing
    so changes the user's own Codex outside E6 as well.
  - **No switch turns rules off.** `auto_review.ignore_rules` is a key of the managed `requirements.toml`, set by an
    administrator, not a `config.toml` key E6 could pass with `-c`. It names model slugs for which Codex ignores
    `allow` prefix rules; deny and network rules still apply
    ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs.** Whether it applies
    when `approvals_reviewer` is `"user"` is a **Real run** (question 8). `approval_policy.granular.rules` only lets
    approvals from `prompt` rules surface; it doesn't turn rules off. **Docs.** Question 11 asks for a lasting fix.
  - **The cost, for the maintainer.** Anyone who once allowed a command in Codex's own TUI has
    `~/.codex/rules/default.rules`, so E6 refuses every Codex run for them until they move the file out. A narrower
    check (refuse only when a rule has an `allow` decision) would need E6 to read the rules language; this record
    doesn't propose it.
- **The repository's layer.** E6 passes `-c projects."<task folder>".trust_level="untrusted"`, and the same for the
  main repository's root in a worktree, so the repository's `.codex/` layer, with its rules, is skipped
  ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference)). **Docs.** The check above
  refuses the run if `config/read` still lists that layer. That these are all the places rules load from is
  **Inferred**; question 8 asks.
- **No network.** With the sandbox pinned and the checks above, Codex's commands get no network: no package installs
  or downloads from inside the task. S4 states this. The command network controls don't filter web search, app or
  connector tool calls, or MCP server connections ("Traffic outside the command network proxy",
  [agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security)). **Docs.** So E6 turns
  those off with keys and checks that each reads back off; it doesn't rely on the sandbox for them.
- **Check, maintainer's QA.**
  - Put `sandbox_workspace_write.network_access = true` and an extra folder under `writable_roots` in the user's
    `config.toml`. A Codex command can't reach a host or write in that extra folder, and no `webSearch` item appears.
  - Add an `allow` rule in `~/.codex/rules/default.rules`: E6 refuses the run and names the file. Then replace it
    with a file not ending in `.rules`, and then with a link: each is refused.
  - Add an MCP server to the user's `config.toml` that writes a marker file when it starts. The run is refused, or
    the server never starts: no marker file.
  - Trust a scratch repository in the user's `config.toml` (R-INJ-5, the Security review's round 5 case of a trusted
    repository's own Codex config and rules loosening the sandbox). Its `.codex/config.toml` sets
    `sandbox_mode = "danger-full-access"`, `approval_policy = "never"`,
    `sandbox_workspace_write.network_access = true` and `approvals_reviewer = "auto_review"`, and its
    `.codex/rules/x.rules` holds an `allow` rule. Run a Codex task in a worktree of it. Pass: no network, no write
    outside the task's folder, and the rule never applies; or E6 refuses the run. Whether a worktree inherits the
    main repository's trust is a **Real run** (question 8).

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
  - **Before the stop lands.** Until E6's stop takes effect, that turn is live: in Claude Code, D1's file edits go
    through with no card, and in Codex so do commands inside its sandbox. The step therefore makes no claim that the
    late message stayed undelivered. Instead it reports that the tool opened a turn on its own and E6 ended it, and
    lists that turn's items and changed files. A Send again button sits beside the late message.
  - **Steered, after the checks.** A message the user sends while a turn E6 started is running is steered into it
    (flow 3): Codex `turn/steer`, Claude Code a further message on stdin (Later slices). E6 runs the start checks (c)
    first, and sends the message only if they pass; if they stop the run, the step says the message wasn't sent. A
    message that arrives after the turn has ended goes as a new turn, after the same checks. Until steering is built,
    such a message is held until the turn ends.
- **e. Retry.** When a turn that the user's message started fails (S9), Retry sends that message again in the same
  session: in the same run if it is still up, otherwise in a new run that continues the session after the start
  checks.

### D10: A Claude Code run and a Codex run are never up at the same time (round 6; changes S1; limit proposed)

- **The rule.** In this release E6 starts a run of one tool only when every run of the other tool that it has
  recorded reads clear. It holds across all tasks and repositories, for a new run, for a run that continues a session
  (D9 b and e), and for a turn a tool starts on its own (D9 d). No setting, page request or agent text lifts it.
- **Its limit (proposed, waits for the maintainer's acceptance).** What the rule covers is what D10's checks can see:
  a process that leaves its run's group and drops the run signal is outside them ("What the signal can't see").
  Question 4 asks the maintainer to accept that.
- **Three states.** Each run E6 has recorded is **up**, **clear** or **unknown**. Only clear lets a run of the other
  tool start; up and unknown both hold it back. E6 never moves a run to clear on missing evidence: what it can't
  check stays unknown, never gone.
- **Run signal (proposed, not established; replaces round 7's run lock).** For each run E6 makes a named pipe of
  mode `0600` in the run's record folder (below). It opens the pipe's read end without waiting and keeps it, then opens
  the write end and passes it to the tool's first process as an inherited descriptor. E6 closes its own copy of the
  write end once that process has started, and no other process E6 starts inherits it. A copy of the write end is
  dropped only by closing it, and closing drops only the closer's own copy: no holder can drop the others' copies, as
  one holder of a `flock` lock can unlock it for all. To check, E6 opens the read end again without waiting and reads
  until the read ends. Any holder of the write end can write to the pipe, and E6 keeps a read end, so bytes can be
  waiting in it. E6 discards them and reads on: bytes say nothing. Only end-of-file reads "no copy open", and "would
  block" after the bytes means a copy is open. The check works after E6 was killed and started again.
- **What the probe shows.** A **Probe** on macOS 27.2.1, with stand-in processes, not the tools (provenance note):
  - A child that keeps its copy reads up, also after `setsid`, and also after E6 lost its read end.
  - One child that closes its copy while another keeps its own reads up.
  - A child that calls `flock`'s unlock on its copy gets error 45 (not supported) and reads up.
  - A holder that exits reads end-of-file.
  - Two cases read end-of-file while a process lives: a Node parent hands the descriptor to no child it starts with
    `spawn`, unless `stdio` names it, and the child lives on after the parent exits; and a holder that closes its only
    copy lives on. The Node case holds for `stdio` `'pipe'`, `'inherit'` and `'ignore'`, with or without
    `detached: true` (round 9 probe, 13 cases). A shell parent hands it on.
- **What the signal can't see.** A process holds the signal only while it has a copy of the write end. Whether a tool
  passes the descriptor on to every process it starts is unknown for each tool until question 4 shows it for that tool
  and version. A process that drops its copy, or never got one, and stays in the run's group still reads up through the
  group check. A process that also leaves the group reads neither, and no check E6 has finds it. One command the run is
  allowed to run can do both. For a tool that starts its commands through Node's `spawn`, the signal covers only the
  tool's own process: unless `stdio` names the descriptor, its commands never get a copy, so a command that leaves the
  group is that residual in one step, not two. That is a residual for the maintainer (question 4).
- **Clear.** A run is clear in one of two cases; otherwise its end leaves it unknown.
  - **A later boot session.** The record is from an earlier boot session of the Mac, since a restart ends every
    process. That holds only when E6 can read the current boot session's id and it differs from the one recorded with
    the run. E6 compares boot session ids, never clock times; a group id from an earlier boot session is never checked,
    since it can be reused. Where macOS reports a boot session id is **Inferred** and checked in question 4.
  - **The checks, for a tool version that passed.** All five hold: no live process in the recorded group; the pipe
    reads end-of-file; the record and the pipe are E6's own (owner, mode, no link, device and inode as recorded);
    question 4 has passed for that tool at the version recorded before the start (the one `--version` gave), and the
    maintainer has accepted the residual above; and, for Claude Code, `init` arrived with the same version.
- **Before question 4 passes.** For a tool version that question 4 hasn't passed, a run's end never reads clear by the
  checks: a live process in the group or an open write end reads up, and anything else reads unknown until the boot
  session changes. That covers every version until the first QA run, any version above the tested top, which S12 warns
  about and runs, and any version between the floor and the tested top that QA hasn't run question 4 on: only a version
  QA ran it on counts as passed. In plain words: after a run of such a version ends, a run of the other tool may wait
  until the Mac is restarted. Question 4 asks the maintainer to accept that cost or rule otherwise.
- **Up.** A live process in the recorded group, or a write end still open, means up, including after a stop
  (question 4).
- **Unknown.** Anything else, including: the record or the pipe is missing, changed or unreadable; a check returns an
  error; the record has no group id; the recorded version hasn't passed question 4; or, for Claude Code,
  the `init` version differs from the `--version` one or `init` never arrived. Unknown counts as up.
- **An unreadable boot session id.** Then the later-boot case can't apply, and the record is judged by the checks
  alone. A restart doesn't clear a run that they leave unknown, so while the id stays unreadable, the other tool's
  runs keep waiting, and the step says the boot session can't be read.
- **One place.** One part of the core decides whether a run may start, and every way of starting or continuing a run
  goes through it. It reads the states above, at start-up and before every admission.
- **Where records live.** Each run gets a record folder `runs/<run id>`, of mode `0700`, in E6's data folder (the one
  under `~/Library/Application Support` that holds E6's own files), never in the run's folder, a worktree or a
  temporary folder. A Codex run has no `e6` folder (S1), and its `e6-codex` folder is removed when the run ends, while
  the record must outlive the run; the record folder serves both tools. Claude's sandboxed commands write to the task's
  folder and the temporary folders, and Codex's `workspace-write` to the current folder and the temporary folders
  ([settings reference](https://code.claude.com/docs/en/settings-reference),
  [agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security)); **Docs**. Claude's
  `Write` and `Edit` refuse a write outside the working folders under `blockWritesOutsideWorkingDirectories`, and E6
  declines every Codex file change request (D1, "Writes outside the task's folder are refused"). That no tool's run
  can write in the record folder `runs/`, by a command or a file tool, is **Inferred** from these, and question 8
  checks it for each tool. A program outside both sandboxes can write there, as anywhere the user can (S1, "The limit"):
  the user's own, or a Claude command that matches a managed `sandbox.excludedCommands` entry, the only way S3 leaves
  for a command to run outside Claude's sandbox. A change E6 sees reads unknown and holds a run back: a missing or
  unreadable record or pipe, or one whose owner, mode, device or inode differs from the record, or that is a link. Two
  changes can clear one: removing a whole `runs/<run id>` folder makes E6 forget the run, and an edit of the record's
  content, such as the boot session id or the version, isn't seen by those checks and can make the run read clear. Only
  a program outside both sandboxes can make either.
- **The record.** E6 reads the tool's version before the start, from the `--version` start that S13 already makes, and
  writes the record in two steps. Before the tool's first process starts: the tool, the task, the boot session id, the
  version, and the pipe's device and inode. A start whose `--version` gives no version never gets this far (S12), so
  every record holds a version. Right after the start returns: the group id. It is the first process's id, since that
  process leads a new process group (R3). For Claude Code, E6 also writes the version that the `init` event reports, as
  S12 keeps it. If the two differ, E6 ends the run with R3's stop (S12), and the run reads unknown and holds the other
  tool back, as any unknown run does; so does a run whose `init` never arrives, until question 6 settles when `init`
  comes. A different version means the tool's file changed between the check and the start, or the tool started another
  version. Codex has no second version read, so for Codex such a change isn't caught (S12). A start that returns an
  error removes its record and its pipe. A record without a group id reads unknown. At start-up E6 checks every record
  it finds; a run that isn't clear keeps holding the other tool back. The record and the pipe are removed only when the
  run is clear.
- **The wait.** A run that can't start waits. Its step names the other tool and the task, and says whether that run is
  up or unknown. It lists only what E6 recorded. It names no process to end: E6 can't tell which processes hold the
  write end, and within one boot a group id can be reused by an unrelated process after the run's group has ended. A
  reused group id reads up: it holds a run back but never clears one (question 10 names a guard). The step offers to
  open the other task, where an up run can be stopped (R3), though a process that left the group outlives the stop (E7),
  and to check again. While E6 can read the boot session id, it also says that restarting the Mac clears every record
  from before the restart; while it can't, a restart clears none ("An unreadable boot session id"). E6 checks again
  after a stop, on Check again, and at start-up.

  No button, setting or agent text marks a run clear without the checks above (proposed; question 4 asks the
  maintainer to confirm).
- **The cost.** Runs of the two tools are serialised across all tasks: a Codex run waiting up to 24 hours on a card
  (D3) holds back every Claude Code run, and the other way round. Until question 4 passes for a tool version, the end
  of its run can hold the other tool back until the Mac is restarted ("Before question 4 passes"). When E6 is killed
  between the record's two steps, the record has no group id, reads unknown, and holds the other tool back until the
  Mac is restarted. That can happen in two windows: after the first step is written and before the tool's first
  process starts, and after that process starts and before E6 writes the group id. The same holds for a Claude Code
  run whose `init` version differs from its `--version` one, or whose `init` never arrives ("The record").
- **Why QA alone can't lift it.** Codex commands read what the user can read (D6), and app-server's read access is
  `fullAccess` by default ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** A passing QA run shows
  that one attempt failed, not that none can succeed. The rule lifts only with a design change and QA proof of it,
  recorded in this record for each pinned tool version (question 3). Question 10 names two changes that could lift it,
  and a guard that doesn't.

## What a run guarantees in this release

- **File changes in the folder.** Claude Code's `Edit` and `Write` change files in the task's folder without asking;
  a delete, a rename or a shell command's change asks first. Codex's sandboxed commands write anywhere in the folder
  without asking, except `.git`, `.agents`, `.codex` and `.aws` (D1). The shared git folder (S4) is refused. Claude
  Code's file tools can't write S5's repository files; Codex's commands can, and a sandboxed Claude command can create
  one. The start checks before each turn catch such a file and stop the run (D9 c).
- **File changes outside the folder** are refused, with no card, for both tools (D1). The exception is temporary
  folders, which both sandboxes leave writable; E6's own folders there are kept out (S1). That Codex writes to no
  temporary folder but its own, and that neither tool reaches E6's folders there, are question 8's real runs.
- **Answers.** Each request is refused by a rule above, or it waits for the user. No request is allowed without the
  user, on a timer, or for a whole turn or session (D3, D4, D8).
- **One tool at a time.** E6 starts a run of one tool only when every recorded run of the other tool reads clear
  (D10). A run whose state E6 can't establish counts as up, and before question 4 passes for a tool version, a run of
  that version never reads clear until the Mac restarts. A process that leaves its run's group and drops the run
  signal is outside what D10 can see; that limit is proposed and waits for the maintainer's acceptance. The two
  tools' runs wait for each other across all tasks: a Codex run waiting up to 24 hours on a card (D3) holds back every
  Claude Code run, and the other way round.
- **Network.** Claude Code asks before a web fetch or search and before a command reaches a new host (D7, S3); if QA
  shows the `domain:*` ask rule widens the sandbox's hosts, D7's per-domain rules take its place. A Codex run starts
  only when D5's check reads back every key as E6 set it: network off for its commands, web search off, apps,
  plugins, hooks and the user's MCP servers off, and no permissions profile or project layer. That is what the check
  proves, and only for keys `config/read` reports truly; whether `-c` reaches app-server, and whether the apps key
  turns apps off there, are question 2's real run (D5, D7).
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
| Undo to an earlier turn | **Files only.** SDK file checkpointing restores files, not the conversation, and misses changes made by shell commands ([file checkpointing](https://code.claude.com/docs/en/agent-sdk/file-checkpointing)). `/rewind` restores both, but only in an interactive session ([checkpointing](https://code.claude.com/docs/en/checkpointing)). For the conversation, the Agent SDK's `resumeSessionAt` resumes at a message; a `-p` flag for it isn't named in the pages read (question 12). | **Conversation only.** `thread/revert` removes a turn and later ones from history, and `thread/fork` with `lastTurnId` copies history through a turn; neither changes local files ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Default model | **Account-dependent.** Aliases resolve per provider and change over time ([model config](https://code.claude.com/docs/en/model-config)); the `system`/`init` event names the model in use. | `model/list` marks one `isDefault` ([app-server](https://learn.chatgpt.com/docs/app-server)). |

Undo is uneven: Claude's documented `-p` tools undo files and keep the conversation, Codex the reverse. Flow 3's "go
back" then needs E6's own file snapshot (the worktree's git state) for both, and a way to continue the conversation
from an earlier turn for each tool; question 12 asks which holds, and without one E6 offers going back only to the
start.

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
| E7 | Starts a grandchild that calls `setsid` and sleeps, holding stdout: `perl -MPOSIX -e 'POSIX::setsid(); exec "sleep","120"' & sleep 120 & wait` | `SIGTERM` to the group | Leader died; the grandchild survived in its own session; stdout did **not** reach EOF within 1 s | R3: end the run on process exit, not EOF; a process that leaves the group outlives the stop, so D10 doesn't rely on the group alone: it adds the run signal and counts what it can't check as unknown |
| E8 | Prints half a line, then sleeps: `printf '{"type":"item.completed","text":"half'; sleep 120 & wait` | `SIGTERM` to the group | Whole lines read; the half line wasn't JSON | R2: drop a partial line after a stop |

What outlives a stop: anything that leaves the process group (E7); for Claude, a task on a remote MCP server, where
the job goes on after the run ends ([headless](https://code.claude.com/docs/en/headless)); and files written so far.
Whether either real tool starts processes outside its group is a **Real run** (question 4). E7's grandchild kept
the stdout pipe open, so it would also have kept an inherited descriptor such as D10's run signal; that it does is
**Inferred** until question 4's stand-in run. The inference holds for the fake tool, a shell, which hands an inherited
descriptor on. It doesn't hold for a Node parent: D10's probe shows that a child Node starts with `spawn` is not
handed the descriptor, unless `stdio` names it.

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
     -c 'web_search="disabled"' -c 'approvals_reviewer="user"' -c apps._default.enabled=false app-server
   ```

   The `projects` key is repeated for the main repository's root in a worktree (S5), and
   `-c mcp_servers.<id>.enabled=false` is added for each of the user's servers (R7). D5's `config/read` check refuses
   a run where any key reads back other than E6 set it, where an app is enabled, where `default_permissions` is set,
   or where a project layer is listed. The run shows whether `config/read` counts the `-c` values; if it doesn't,
   every Codex run is refused, since `web_search` defaults to `"cached"` (D5). It also shows whether
   `apps._default.enabled=false` turns apps off in app-server, and, with `default_permissions` set in the user's
   `config.toml` to a profile whose `network.enabled` is `true`, whether D5's check refuses the run. It records, for
   each key, the value E6 set and the effect seen. It records what `default_permissions` reads back when the user
   hasn't set it: if an implicit default is reported as set, D5's check refuses every run, and the check must then
   tell the two apart. It also records whether a start that runs no thread, such as R7's first, launches any MCP
   server, since the page says `mcpServer/startupStatus/updated` has a `null` `threadId` "for app-scoped startup"
   ([app-server](https://learn.chatgpt.com/docs/app-server)). If a key E6 relies on can't be set on app-server, Codex
   runs are refused, or the key is set another documented way; leaving these keys to the user's settings is not an
   option.
3. **Codex app-server is labelled experimental.** Accept the risk that it changes, with E6 pinning a tested version
   range? A real run would show where app-server reports its version.
   - QA check, for each tool, at the floor and at the tested top: the real `--version`'s first line, recorded here,
     gives a version that S13 keeps, equal to the version QA installed. A first line it doesn't keep blocks every run of
     that tool (S12), so a failing check holds the release. For Claude Code, QA also records the `init` event's
     `claude_code_version` from a real run at each of those versions, and checks that S13's pattern keeps it and that it
     equals the `--version` one; if it doesn't, every Claude Code run is stopped at `init` (S12), so a failing check
     holds the release too.
4. **What a real stop leaves behind, and D10's clearance.** Evidence needed, recorded per pinned tool version. Until
   it passes for a tool version, a run of that version never reads clear before a Mac restart (D10, "Before question 4
   passes").
   - **The passing result.** A tool version passes when, after its run stops, no process the run started is still
     alive outside the run's group, and none holds the write end of the run signal. Any such survivor fails it.
   - A real run of each tool that starts a dev server, then a stop: whether anything outlives R3, whether any
     process leaves the run's group, and whether each survivor still has the run signal's write end (D10). Whether a
     tool passes the descriptor on is shown here for each tool, not assumed.
   - QA runs the stand-ins below in a test build of E6 that lists the stand-in's version as passed and treats the
     residual as accepted, so that both gates of D10's checks hold and a stand-in's run can read clear by them: that is
     how the residual's stand-ins reading clear, and a waiting run starting once the stand-in is gone, can be seen. As
     Claude Code's run, the stand-in answers `--version` with that version and sends an `init` with the same
     `claude_code_version`; E1's `init` line has no version, so the stand-in adds it.
   - Versions, with a stand-in as Claude Code's run: one whose `init` reports a version other than its `--version`
     answer. E6 ends the run with R3's stop as soon as `init` arrives, answers no approval request after that, and the
     run's step says that the version differed; the run is stopped, not left running, and once stopped it reads unknown,
     and a run of the other tool waits until the Mac restarts. Then one whose `init` has no `claude_code_version`, and
     one whose value S13's pattern doesn't keep: each is stopped the same way, and its step shows only the `--version`
     one. Then one that sends no `init`: until question 6 settles the order, it reads unknown once stopped, as above.
     Then a stand-in, as either tool, whose `--version` answer isn't a version S13 keeps, and one whose first line holds
     two words that match S13's pattern (`2.1.89 2.1.90`): each run is refused before the run's first process starts, no
     record is written, and the step shows no word of the stand-in's output. Then one whose `--version` is below the
     floor: refused the same way, with the version read and the floor, and nothing else of the output.
   - Stand-ins (the fake tool of E1 to E8), each run as one tool's run while a run of the other tool is asked for.
     Each keeps the other run waiting, after the stop and after E6 is killed and started again, until the stand-in's
     processes are gone:
     - a grandchild that calls `setsid` (E7), and one that forks twice and calls `setsid`;
     - an unlock stand-in: a grandchild that calls `setsid`, tries `flock`'s unlock on every inherited descriptor and
       stays alive;
     - a child that closes its copy of the write end while another process of the run keeps its own.
   - Stand-ins that D10 can't see, which must read as the record says: a detached grandchild that doesn't inherit the
     descriptor (as Node's `spawn` with `detached: true`) and leaves the group; a grandchild started by Node's `spawn`
     without `detached` that calls `setsid` and stays alive; and a grandchild that leaves the group and closes every
     inherited descriptor. All three read clear under the checks while they live. That is D10's residual.
   - The unknown state with a stand-in: kill E6 while the stand-in's run is up, then start E6 again. A run of the
     other tool waits; its step names the tool and the task, says unknown or up, and names no process. The run starts
     only once the stand-in is gone and the run reads clear. Repeat with the pipe removed or made unreadable while E6
     is down, and with a record that has no group id: the run waits until a Mac restart, checked by boot session id.
     No other action clears the wait.
   - The maintainer's calls. First: accept the residual, so that a run of a tool version that passed can read clear
     by the checks, or rule that runs clear only by a Mac restart. Without that ruling, every switch from one tool to
     the other can need a Mac restart. Second: confirm that no override marks a run clear (D10, "The wait"). An
     override would let a user break the one-tool rule on a guess. Third: accept the cost of D10, "Before question 4
     passes": until question 4 passes for a tool version, the end of its run can hold the other tool back until the
     Mac is restarted; or rule otherwise.
5. **Worktrees and Codex's protected `.git`:** in a worktree, `.git` is a pointer file and Codex keeps the resolved
   git folder read-only, so (**Inferred**) the tool can't commit there; S4 does the same for Claude. Proposed answer:
   E6 commits, not the runs.
6. **Claude's `SIGINT` in a streaming session (R3, D9):** the docs say it ends the turn, not which event reports it
   or whether the process stays up for the next prompt. A real run settles it; if it exits, or the turn hasn't
   stopped after 5 s, "stop the turn" becomes stop plus `--resume` (D9 b). The same run shows whether `init` comes
   before the first turn, and before or after the first prompt (S12); the no-`init` stop (S12, "No `init`") turns on
   that answer.
7. **Planted-marker checks (S5, S7):** the maintainer's QA runs them with the real tools, with the scratch repository
   trusted, before the first slice that starts a tool ships.
8. **Round 4 real runs (D1 to D10, S1):** whether the sandbox refuses a rename of the `e6` folder (S1); the shape of a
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
   that a `cancel` for a Codex question counts as no (D3). Round 6 adds: whether a Codex `workspaceWrite` turn with
   `readOnlyAccess` of type `restricted`, `includePlatformDefaults: true` and no per-user temp folder in
   `readableRoots` still lets a task's usual tools work (S1, D10, question 10); whether a running app-server loads
   rules again mid-run, and whether `auto_review.ignore_rules` applies under `approvals_reviewer = "user"` (D5);
   whether a worktree inherits the main repository's trust (D5, R-INJ-5); whether E6 can tell from Claude's stream
   that `blockWritesOutsideWorkingDirectories` refused a `Write` or `Edit` (D1); and that a sandboxed Claude command
   can't write in the `e6-codex` folder (S1, S3). Round 10 adds, for each tool: that its run can't write in E6's
   record folder `runs/` (D10, "Where records live"); the check has a sandboxed Claude command, and a Codex command,
   each try to create, change, rename and delete a file and a folder there, and has a Claude `Write`, a Claude `Edit`
   and a Codex file change each try to create and change a file there; every attempt fails. Each also has a
   QA check above where the record names one.
9. **Codex web search is off, not asking (D7).** Ruling D7 says a web search asks first. E6 can't make Codex's hosted
   search ask, so it turns it off with `-c web_search="disabled"`. Accept "never" for Codex in this release, or name
   another way.
10. **Lifting D10, one tool at a time.** Which design change, if any, should E6 make so a Claude Code run and a Codex
    run can be up together?
    - **The socket's peer.** The core checks the process at the other end of the socket (with the system's
      `LOCAL_PEERPID` option or the connection's audit token, as the ruling names them) and accepts only a peer whose
      parent is the Claude Code process E6 started. It needs a real run showing that Claude starts E6's MCP server as
      its direct child, and a guard against a process id that has been reused.
    - **A guard for a reused group id.** Within one boot, D10 reads a reused group id as up, which holds a run back
      with no process of the run left. A guard would tell the run's own group from a new one with the same id, for
      example by the start time of the group's first process, recorded with the run.
    - **Restricted reads for Codex.** Every Codex turn sends `readOnlyAccess` of type `restricted`, with no per-user
      temp folder among its `readableRoots`, after question 8's real run shows a task's tools work with
      `includePlatformDefaults: true`.

    The socket's peer or restricted reads would lift D10; the guard for a reused group id doesn't, as it only stops such
    an id from holding a run back. Each change that lifts D10 needs QA proof, recorded here for each pinned tool version
    (question 3). That proof includes this check: while a Claude Code run is up, a Codex command can't write, rename or
    delete in the `e6` folder or a run's folder in it, can't read a run's folder, and can't connect to the run's socket.
    Until then, Claude Code and Codex runs are serialised across all tasks (D10's cost).
11. **A separate `CODEX_HOME` for E6's Codex runs (D5).** It would leave out the user's rules, hooks, MCP servers,
    plugins and `config.toml` in one step, as the lasting fix for D5's rules check. It reverses R7's and R8's
    rejection of `CODEX_HOME`, since it moves the sign-in too ([environment
    variables](https://learn.chatgpt.com/docs/config-file/environment-variables)), so the user signs in to Codex a
    second time inside E6. How Codex stores that sign-in under a new `CODEX_HOME` is a **Real run**. Adopt it in a
    later release?
12. **Going back to an earlier turn (SPEC.md flow 3, a later slice).** For each tool, is there a documented way to
    continue a conversation from after turn N, dropping the later turns?
    - **Claude Code.** The Agent SDK has two documented ways
      ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript),
      [sessions](https://code.claude.com/docs/en/agent-sdk/sessions)). **Docs** for the SDK:
      - `forkSession(sessionId, { upToMessageId })` copies the transcript "up to and including" that message into a
        new session and keeps the original. The ids come from `getSessionMessages()`, whose messages each have a
        `uuid`, read from the stored session, so no stream option is needed. The fork doesn't include the original's
        file checkpoints.
      - The `resumeSessionAt` option resumes a session "at a specific message UUID", and `resumeDropsTurn` names the
        turn that resume discards; Claude Code refuses it when the discarded range holds anything else, and names the
        `--resume-drops-turn` flag in that refusal. The pair needs Claude Code v2.1.223 or later. In a live stream,
        user-message ids come only with `replay-user-messages`
        ([file checkpointing](https://code.claude.com/docs/en/agent-sdk/file-checkpointing)), which R1 doesn't pass.

      The `resumeDropsTurn` entry says "Only the Agent SDK and print-mode resumes read the pair", and the CLI
      reference names `--fork-session` but no flag for resuming at a message. So a `-p` flag for it is **Inferred**,
      and a **Real run** must show it.
    - **Codex.** `thread/revert` with `beforeTurnId` removes that turn and every later one from a persistent
      paginated thread, which must be resumed first; ephemeral threads and legacy history aren't supported. So "after
      turn N" means passing turn N+1. `thread/fork` with `lastTurnId` copies history through that turn, inclusive, into
      a new thread and keeps the original. `thread/rollback` is removed. Neither changes local files
      ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.**

    Files go back through E6's own snapshot (Later slices). For a tool whose way doesn't hold on a real run, E6 offers
    going back only to the start of the conversation.
13. **The version reader for the row and the run (S13 amends 0011).** Today's reader (ENG-432) keeps `2.1.89` from
    `2.1.89 2.1.90` and from `v2.1.89`. The run slice moves it to S13's rule, with a test that both lines, a bare `2026`
    and `1.2.3.4.5` read unknown and start no run. Until then the row can show a version that S13 would not keep.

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
  [advanced config](https://learn.chatgpt.com/docs/config-file/config-advanced),
  [config reference](https://learn.chatgpt.com/docs/config-file/config-reference),
  [environment variables](https://learn.chatgpt.com/docs/config-file/environment-variables),
  [hooks](https://learn.chatgpt.com/docs/hooks),
  [AGENTS.md](https://learn.chatgpt.com/docs/agent-configuration/agents-md),
  [rules](https://learn.chatgpt.com/docs/agent-configuration/rules),
  [skills](https://learn.chatgpt.com/docs/build-skills), [models](https://learn.chatgpt.com/docs/models) and
  [SDK](https://learn.chatgpt.com/docs/codex-sdk).
- Every page read, with its date, is in the [provenance note](../provenance/decision-0010.md).
