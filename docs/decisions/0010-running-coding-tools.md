# 0010: Running Claude Code and Codex

Status: proposed, awaiting the maintainer's approval. Task ENG-436, for [SPEC.md](../SPEC.md) flows 2, 3 and 7, on
`main` at `faeff3a`. A second round will add safety rules; each choice has an ID (R1 to R9) so that round can amend
it by reference.

This record decides how E6 Code starts, reads, steers and stops the two coding tools it runs: Claude Code (`claude`)
and the Codex CLI (`codex`). It adds no code and no dependency. Gemini, Grok and OpenCode are out of scope: phase 3
finds them but never runs them.

Every answer comes from the tools' public documentation, read on 2026-12-13. Neither tool was run, not even with
`--help`, because both read the user's own settings; no source code was read. Each fact carries one of four labels:

- **Docs:** the page says so; the link goes to it.
- **Inferred:** follows from what the pages say, but no page says it outright.
- **Fake:** observed in an experiment with a fake tool (see [Experiments](#experiments)).
- **Real run:** only a run of the real tool can settle it. These are open questions for the maintainer.

## The E6 event model

One small model for both tools. E6 maps each tool's events onto it and drops the rest.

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
| R1 | Start: how a run begins in a folder and streams events | One long-lived process per session: `claude -p --input-format stream-json --output-format stream-json --verbose --include-partial-messages`, spawned with the task's folder as its working directory. Prompts go in as JSON lines on stdin; events come out as JSON lines on stdout ([cli-reference](https://code.claude.com/docs/en/cli-reference#cli-flags), [headless](https://code.claude.com/docs/en/headless)). **Docs.** | One `codex app-server` process (stdio, the default `--listen stdio://`), JSON-RPC 2.0 lines without the `"jsonrpc"` field. `initialize`, `initialized`, then `thread/start` with `cwd`, `sandbox` and `approvalPolicy`, then `turn/start` ([app-server](https://learn.chatgpt.com/docs/app-server)). **Docs.** The command list labels app-server "experimental", "primarily for development and debugging and may change without notice" ([developer-commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli)); the app-server page says it powers rich clients such as the VS Code extension. | Both shapes are long-lived, so one session takes several prompts (flow 3: steer) and answers approvals (R6) on the same pipe. | **Claude, one-shot** `claude -p "<prompt>" --output-format stream-json`: no way to send a second message or an approval answer while it runs. **Codex, one-shot** `codex exec --json -C <folder>`: JSONL with `thread.started`, `turn.*`, `item.*` and `error`, but no approval channel, no steer, and the git-repository check (`--skip-git-repo-check`) ([non-interactive mode](https://learn.chatgpt.com/docs/non-interactive-mode)). **Codex SDK**: a library for another language, not a protocol E6's Rust core can speak ([SDK](https://learn.chatgpt.com/docs/codex-sdk)). |
| R2 | Reading the stream | Read stdout as bytes; split on `\n`; decode each whole line as UTF-8, then as JSON. Keep any bytes after the last `\n` until more come. At a normal end, parse a leftover line if it is whole JSON; after a stop, drop it. Unknown `type` or `method` values are ignored, not errors. | Same reader. | **Fake** E2, E8: a line and a two-byte character arrived split across reads, and the last line came without `\n`; a stop left half a line. **Inferred:** new versions add event types; Claude's `init` event lists `capabilities` for feature detection ([headless](https://code.claude.com/docs/en/headless)). | Decoding each read as UTF-8: breaks on a split character (E2). Treating unknown events as errors: breaks on every tool update. |
| R3 | Stop: a run and everything it started | E6 starts each tool as the leader of a new process group (`setsid`). **Stop the turn** (flow 3): send `SIGINT`, which ends the turn ([headless, SIGTERM](https://code.claude.com/docs/en/headless#stop-a-run-with-sigterm)). **Docs.** That the process then stays up for the next streamed prompt is not stated: **Real run** (question 6); if it exits, E6 starts again with `--resume`. **Stop the run:** `SIGTERM` to the whole group (Claude itself exits 143, kills the process tree of a running Bash command, runs `SessionEnd` hooks, and leaves the turn unfinished with no `result`; the group signal also reaches children Claude doesn't track, E4). After a grace period (5 s proposed), `SIGKILL` to the group. E6 marks the run ended when the process exits, not when stdout closes. | **Stop the turn:** `turn/interrupt`; the turn ends with `status: "interrupted"` ([app-server](https://learn.chatgpt.com/docs/app-server)). **Stop the run:** the same signal sequence to the group. Signals, exit codes and what Codex does with its children are not documented. Background terminals can be ended first with `thread/backgroundTerminals/clean` (experimental API). | **Fake** E4 to E7: a group `SIGTERM` ended a three-process tree; a child that ignored `SIGTERM` needed `SIGKILL`; a grandchild that called `setsid` survived the group signal and kept stdout open, so stdout never reached EOF. Waiting for EOF would hang. | Waiting for EOF to end a run: hangs (E7). Killing only the leader: leaves its children (inferred from E4). |
| R4 | Folder: keeping a run to its task's folder | Working directory = the task's folder (repository or worktree, flow 2). Claude reads freely in its working directories; edits elsewhere need approval ([permissions](https://code.claude.com/docs/en/permissions)). No `--add-dir`. Proposed: `permissions.blockWritesOutsideWorkingDirectories: true` in E6's `--settings`, so `Write`, `Edit` and `NotebookEdit` refuse writes outside; it doesn't limit shell commands, MCP tools or hooks, and needs v2.1.314 ([permissions](https://code.claude.com/docs/en/permissions), [settings](https://code.claude.com/docs/en/settings)). With the Bash sandbox off (R5), a shell command the user approves isn't kept to the folder; the approval is the only check. **Docs.** | `cwd` on `thread/start`, `sandbox: "workspace-write"`: writes to the folder and temp folders, network off by default, `.git` (and a worktree's resolved git folder), `.agents`, `.codex` and `.aws` read-only ([agent approvals and security, protected paths](https://learn.chatgpt.com/docs/agent-approvals-security)). **Docs.** | Both tools tie their own checks to the working directory. Codex enforces it for shell commands too; Claude, with its sandbox off, only for its file tools, and asks the user for the rest. The safety round may tighten this. | Starting the tool elsewhere and naming the folder in the prompt: nothing enforces it. |
| R5 | The tool's own permission mode and sandbox | `--permission-mode default` (Manual, also the `-p` default from v2.1.302). Calls that need approval go to E6 (R6). Bash sandbox off, as by default: the docs say it "isn't a security boundary" and hooks and local MCP servers run outside it ([sandboxing](https://code.claude.com/docs/en/sandboxing)). | `approvalPolicy: "on-request"`, `sandbox: "workspace-write"`. Codex's Seatbelt sandbox is on by default on macOS ([sandboxing](https://learn.chatgpt.com/docs/sandboxing)). | Both tools ask before stepping outside the folder, and the user answers in E6. The safety round sets the final values. | Claude `acceptEdits`, `auto`, `bypassPermissions`: approve without the user. Claude `dontAsk` or `--permission-prompts none`: deny every question, so the user can't answer. Codex `never`: no approvals; `untrusted`: retired. **Claude Bash sandbox on:** would keep shell writes to the folder, but the docs call it not a security boundary, and it doesn't cover hooks or local MCP servers; left to the safety round. |
| R6 | Approvals: how a request reaches E6 and the answer goes back | `--permission-prompt-tool mcp__e6__approve`, a tool on a small MCP server E6 ships, passed with `--mcp-config` and `--strict-mcp-config`. Claude calls the tool with the request; E6 shows it; the tool answers with one text block `{"behavior":"allow"}` (optionally `updatedInput`) or `{"behavior":"deny","message":…}` ([errors, prompt tool](https://code.claude.com/docs/en/errors#permission-prompt-tool-returned-an-invalid-result)). Claude waits up to `MCP_TIMEOUT` (30 s) for the server to start, and up to `MCP_TOOL_TIMEOUT` (about 28 hours) per call, with a 30-minute idle limit for stdio servers unless the server sends progress ([env-vars](https://code.claude.com/docs/en/env-vars)). **Docs.** `AskUserQuestion` answers: the SDK's callback returns them as `updatedInput` with `questions` and `answers` ([user input](https://code.claude.com/docs/en/agent-sdk/user-input)); that the prompt tool takes the same shape is **Inferred**. | Server requests on the same pipe: E6 answers `item/commandExecution/requestApproval` with `accept`, `acceptForSession`, `decline` or `cancel`, and the file-change, permissions and user-input requests likewise; `serverRequest/resolved` confirms ([app-server, approvals](https://learn.chatgpt.com/docs/app-server)). **Docs.** | Codex's channel is part of the protocol R1 picks. For Claude, the prompt tool is the documented way for a host that isn't the Agent SDK. Cost: E6 ships an MCP server and a local channel from it to the app. | **Claude `control_request`/`control_response` on stdio:** the Agent SDK's wire, described for SDK hosts; the pages read don't name the CLI flag that turns it on for another host. **A `PermissionRequest` hook** (it could ride in E6's `--settings`): it runs alongside the prompt tool and whichever decides first wins, a command hook times out after 600 s by default, it needs a program E6 ships, and R7's `disableAllHooks` would switch it off ([hooks](https://code.claude.com/docs/en/hooks)). **Codex `exec`:** no approval channel. |
| R7 | Leaving out the user's own settings, plugins, hooks and MCP servers | `--setting-sources project` (leaves out user and local settings, and with them user hooks and user-enabled plugins), `--strict-mcp-config` with E6's `--mcp-config` only, `--disable-slash-commands` (no skills or commands), and in the environment `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` and `ENABLE_CLAUDEAI_MCP_SERVERS=false` ([agent SDK, what settingSources does not control](https://code.claude.com/docs/en/agent-sdk/claude-code-features#what-settingsources-does-not-control)). Still read: managed policy, `~/.claude.json`, the project's own `.claude/settings.json` and hooks, `sandbox.credentials` deny entries. Project hooks would run in a `-p` run, so E6 also passes `--settings` with `"disableAllHooks": true`, which wins over project and local settings but can't turn off managed hooks ([hooks, disable](https://code.claude.com/docs/en/hooks#disable-or-remove-hooks)). One `--settings` object carries this and R4's key. **Docs**, except that user plugins fall with user settings, which is **Inferred**. | No app-server switch skips `config.toml` (`--ignore-user-config` is listed for `exec` only). Proposed: global `-c` overrides before `app-server`: `-c features.hooks=false`, `-c plugins._default.enabled=false`, and `-c mcp_servers.<id>.enabled=false` for each of the user's servers. `config/read` lists them only from a running app-server, which has already loaded them, so this takes two starts, or E6 reads the server names some other way; still open in question 2 ([config reference](https://learn.chatgpt.com/docs/config-file/config-reference), [developer-commands, global flags](https://learn.chatgpt.com/docs/developer-commands?surface=cli)). The docs say of global flags that "Most propagate", with exceptions; whether these reach `app-server` is a **Real run.** Skills (`skills.config`) have no documented all-off switch. | Keeps the user's sign-in (R8) and leaves out what the user added. Both gaps go to the maintainer (questions 1 and 2). | **Claude `--bare`:** drops the subscription sign-in ([headless, bare mode](https://code.claude.com/docs/en/headless#start-faster-with-bare-mode)). **`CLAUDE_CONFIG_DIR` / `CODEX_HOME`:** move the sign-in too ([authentication](https://code.claude.com/docs/en/authentication), [environment variables](https://learn.chatgpt.com/docs/config-file/environment-variables)). **Claude `--safe-mode`:** keeps sign-in and turns off customisations, but also "MCP servers", which may include E6's own (R6), and it is a troubleshooting flag ([debug your config](https://code.claude.com/docs/en/debug-your-config#test-against-a-clean-configuration)). **Claude `--restricted`:** loads only managed settings and `--settings` and keeps file tools in the working directories, but removes Bash unless named in `--tools`, and the pages don't say whether sign-in survives. Both are question 1. **Codex `exec --ignore-user-config`:** the right switch, on the shape R1 rejects. |
| R8 | Keeping the user's sign-in | Nothing to do: sign-in lives in the macOS Keychain (or `~/.claude/.credentials.json`), not in the settings R7 leaves out ([authentication](https://code.claude.com/docs/en/authentication)). **Inferred** from the pages; **Real run** to confirm with R7's flags. Exception: a user who signs in through `apiKeyHelper` in user settings ([settings](https://code.claude.com/docs/en/settings)) may lose it under `--setting-sources project`. **Real run.** | Same: `auth.json` or the keyring under `CODEX_HOME`, which E6 leaves alone ([auth](https://learn.chatgpt.com/docs/auth)). | The user signs in once, in the tool, as SPEC.md expects. | E6 storing a key: E6 would hold the user's secrets. |
| R9 | Which binary | `claude` found on the user's `PATH` as phase 3 finds it. E6 reads `claude_code_version` from the `system`/`init` event ([TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript)) and refuses versions below the gates under Smaller choices. | `codex` found the same way. The pages read name no version field in `initialize`; the version source is part of question 3. | One install, the user's. | Bundling a copy: a second install to update. |

## Later slices

| Question | Claude Code | Codex |
|---|---|---|
| Sign-in readable without a run | **Yes.** `claude auth status` prints JSON and exits 0 if logged in, 1 if not ([cli-reference](https://code.claude.com/docs/en/cli-reference#cli-commands)). The SDK `initialize` response also carries the account. | **Yes.** `codex login status` exits 0 when credentials are present ([developer-commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli)); in app-server, `account/read` ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| A message accepted mid-turn | **Yes,** with streaming input: the app "can send it more than one message while it runs" ([streaming input](https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode)). When the message reaches Claude within the turn: **Real run.** | **Yes.** `turn/steer` adds input to the turn in flight, without overrides ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Resume a stopped session | **Yes.** `--resume <session-id>`; the id is on `result`. A stopped turn stays as it was unless `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` ([headless](https://code.claude.com/docs/en/headless), [sessions](https://code.claude.com/docs/en/agent-sdk/sessions)). | **Yes.** `thread/resume` with the thread id ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Undo to an earlier turn | **Files only.** SDK file checkpointing restores files, not the conversation, and misses changes made by shell commands ([file checkpointing](https://code.claude.com/docs/en/agent-sdk/file-checkpointing)). `/rewind` restores both, but only in an interactive session ([checkpointing](https://code.claude.com/docs/en/checkpointing)). No `-p` way is documented. | **Conversation only.** `thread/revert` removes a turn and later ones from history and "doesn't change local files" ([app-server](https://learn.chatgpt.com/docs/app-server)). |
| Default model | **Account-dependent.** Aliases resolve per provider and change over time ([model config](https://code.claude.com/docs/en/model-config)); the `system`/`init` event names the model in use. | `model/list` marks one `isDefault` ([app-server](https://learn.chatgpt.com/docs/app-server)). |

Undo is uneven: Claude undoes files and keeps the conversation, Codex the reverse. Flow 3's "go back" then needs E6's
own file snapshot (the worktree's git state) for Codex, and a new session for Claude.

## Smaller choices

- **Version gates (Claude Code):** the pages read give no minimum version for the stream-json flags,
  `--setting-sources`, `--strict-mcp-config`, `--disable-slash-commands`, `--settings`, `disableAllHooks` or the two
  environment variables. Gates that touch the picks: from v2.1.199 the prompt tool can't approve an MCP tool marked
  `requiresUserInteraction` ([CLI reference](https://code.claude.com/docs/en/cli-reference));
  `blockWritesOutsideWorkingDirectories` needs v2.1.314 (R4). E6's floor is v2.1.314 unless the maintainer drops
  that key. From v2.1.86 through v2.1.206 an `allow` needed `"updatedInput": {}` to keep the input
  ([errors](https://code.claude.com/docs/en/errors#permission-prompt-tool-returned-an-invalid-result)); at the floor
  E6's tool sends no `updatedInput`. If the floor drops, it would send the original input back as `updatedInput`
  (**Inferred**).
- **Session files:** Claude keeps sessions under `~/.claude/projects/` unless `--no-session-persistence`; Codex keeps
  threads unless `ephemeral`. E6 keeps them, so resume works.
- **Background work at exit (Claude):** after the last turn, with stdin closed, `claude -p` can wait up to 10 minutes
  for background commands
  ([headless, background tasks](https://code.claude.com/docs/en/headless#background-tasks-at-exit)).
  E6's stop (R3) doesn't wait for it.
- **Worktrees (flow 2):** E6 makes the worktree itself, not with either tool's `--worktree`, so both tools run the
  same way in a repository and in a worktree.
- **Startup errors:** a non-zero exit before the first event is a failed start; E6 shows the tool's stderr.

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

1. **Claude settings (R7):** keep `--setting-sources project` and the flags with it, or try `--restricted` (with
   `--tools` naming Bash, Read, Edit, Write and the rest) or `--safe-mode` in a real run? Each needs a run to show
   that sign-in survives and that E6's MCP server still loads. The project's own `.claude/settings.json` hooks run
   under R7 as proposed.
2. **Codex settings (R7):** a real run of `codex -c features.hooks=false -c plugins._default.enabled=false app-server`
   to see whether global `-c` reaches app-server, and whether a user's skills need their own entries. If not, the
   choice is `codex exec --ignore-user-config` without approvals, or app-server with the user's settings.
3. **Codex app-server is labelled experimental.** Accept the risk that it changes, with E6 pinning a tested version
   range? A real run would show where app-server reports its version.
4. **What a real stop leaves behind:** a run of each tool that starts a dev server, then a stop, to see whether
   anything outlives R3.
5. **Worktrees and Codex's protected `.git`:** in a worktree, `.git` is a pointer file and Codex keeps the resolved
   git folder read-only, so (**Inferred**) the tool can't commit there. Should runs commit at all, or does E6 commit?
6. **Claude's `SIGINT` in a streaming session (R3):** the docs say it ends the turn, not whether the process stays up
   for the next prompt. A real run settles it; if it exits, "stop the turn" becomes stop plus `--resume`.

## Sources

- [SPEC.md](../SPEC.md) flows 2, 3 and 7, and the [clean-room rules](../clean-room-rules.md) (allowed input 4).
- Claude Code docs: [headless](https://code.claude.com/docs/en/headless),
  [CLI reference](https://code.claude.com/docs/en/cli-reference),
  [permissions](https://code.claude.com/docs/en/permissions),
  [permission modes](https://code.claude.com/docs/en/permission-modes),
  [authentication](https://code.claude.com/docs/en/authentication),
  [sandboxing](https://code.claude.com/docs/en/sandboxing),
  [settings](https://code.claude.com/docs/en/settings), [hooks](https://code.claude.com/docs/en/hooks),
  [env-vars](https://code.claude.com/docs/en/env-vars), [errors](https://code.claude.com/docs/en/errors),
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
  [hooks](https://learn.chatgpt.com/docs/hooks), [models](https://learn.chatgpt.com/docs/models) and
  [SDK](https://learn.chatgpt.com/docs/codex-sdk).
- Every page read, with its date, is in the [provenance note](../provenance/decision-0010.md).
