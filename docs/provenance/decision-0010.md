# Provenance: decision 0010

The implementer's part, written under the [clean-room rules](../clean-room-rules.md). The spec room completes the rest.

## Inputs

- **Description:** none; this task is a decision record. [SPEC.md](../SPEC.md) flows 2, 3 and 7, on `main` at
  `239a7bf` (unchanged since `faeff3a`).
- **Design:** none; this task changes no screen.
- **Other repository files:** [the clean-room rules](../clean-room-rules.md), read in full;
  [decision 0009](../decisions/0009-third-party-notices.md) and the [BD-008 provenance note](BD-008.md), for their
  form. [Decision 0010](../decisions/0010-running-coding-tools.md) is made in this pull request; the maintainer has
  not approved it yet.
- **Task messages:** the Manager's message for task ENG-436, 2026-12-13. It contains no code. It asks for decision
  0010 in 0009's form, answering for each tool, from its docs: start, events, stop, folder, approvals, the user's own
  settings, and five later-slice questions; experiments with a fake tool only, kept out of the commit; this note in
  BD-008's form with every documentation URL and its date and the check results left empty; no run of `claude` or
  `codex` in any form; no reading of either tool's source; Gemini, Grok and OpenCode out of scope; and no push.
- **Round 2 task message:** the Manager's message of 2026-12-13 with the review findings for ENG-436 (items a to m)
  and the maintainer's notes of the same day. It contains no code. It asks for safety rules on the approval channel,
  shell commands outside the folder, repository content loaded without consent, the environment, limits and signals,
  planted-marker checks, session files and startup errors, hooks, the shared git folder, sign-in checks, Codex session
  approvals, unknown events and versions; that only Claude Code and Codex are started; and that the limits on E6's own
  commands point to ENG-444.
- **Round 3 task message:** the Manager's message of 2026-12-13 with the review findings on `f8517f0` (items 1 to
  10). It contains no code. It gives the maintainer's ruling that worktrees go in a folder in the home folder with no
  space in its path (BD-012, not yet on `main` and not read), and asks for git's common folder in S4, the run's secret
  passed as a file, a socket path that fits, a safe Codex trust override, bounds on the consent walk, a `PATH` free of
  entries another user can change, a floor defined by the keys E6 relies on, and two wording fixes.
- **Round 4 task message:** the Manager's message of 2026-12-13 with the review findings on `38bdf5f` (items 1 and
  2) and the maintainer's rulings of the same day (items 3 to 11). It contains no code. It asks for writes to the
  run's folder to be denied, one rule for a folder changeable by someone else, and a line for each ruling: file
  changes in the task's folder, the agent's role, waiting for answers, one answer per request, Codex's sandbox and
  network, Codex's reads, web fetch and search, the question tool, and messages during a task.
- **Round 5 task message:** the Manager's message of 2026-12-13 with the review findings on `3ebc62b` (items 1 to
  20) and Security's pre-push findings on the same head (items 21 to 23). It contains no code. It asks for writes
  outside the task's folder to be refused, Codex's sandbox to be pinned on the protocol and checked before the first
  turn, Codex runs kept from Claude Code runs' `e6` folder, a file filter check before each turn, and wording fixes.
- **Round 6 task message:** the Manager's message of 2026-12-13 with three maintainer's rulings (Claude Code and
  Codex runs never up together, a stricter rules-folder check, a question on going back to an earlier turn) and the
  review findings on `48a2f63` (items 1 to 15). It contains no code.
- **Round 7 task message:** the Manager's message of 2026-12-13 with the review findings on `67cb689` (five should,
  seven nit). It contains no code. "R-INJ-5" is the Security review's round 5 case of a trusted repository's own Codex
  config and rules loosening the sandbox.
- **Round 7 addition:** the Manager's message of 2026-12-13 passing on Security's finding on `7b3a0ef` (D10 treated an
  untracked leftover as gone after recovery). It contains no code. No page was read for it; the run lock's `flock`
  behaviour is labelled **Inferred** and left to question 4.
- **Round 7b task message:** the Manager's review of `4227cda` (two must, one should), restating Security's finding.
  It contains no code. No page was read for it.
- **Round 8 task message:** the Manager's message of 2026-12-13 with the Factory Reviewer's report on `c65121b`
  (one must, three should, six nit), and the order to merge `main` at `239a7bf` first. The report quotes `man 2 flock`
  and gives the reviewer's own probe of `flock` on macOS 27.2.1 with node 26.14.0. It contains no code of either tool.
  No page was read for it. Round 8 replaces the run lock with a run signal on a named pipe, and checked it with the
  probe below.
- **Repository files read for round 5,** from `origin/main`: `docs/behaviour/BD-012-worktree-per-task.md` (the "File
  filters" section, for D9 c) and `docs/design/DIRECTION.md` §4 ("The file filter question", for D9 c). The commit
  read then wasn't recorded. Read again for round 8 at `main` `239a7bf`, where the parts used match D9 c: BD-012
  version 2.1, last changed in `475c8e5`, and DIRECTION.md, last changed in `f36ba0f`.
- **Repository files read for round 8,** at `main` `239a7bf`: `docs/behaviour/BD-009-coding-tools.md` version 3.2,
  last changed in `597f09b` (the folder list and "Programs that another user can change", for S6), and
  `docs/SPEC.md` flow 3 (for question 12).
- **Round 8 probe,** on macOS 27.2.1 (Darwin 27.2.0), Python 3.15.3 and node v26.15.0, in a scratch folder outside
  the repository; the script isn't committed. E6's part is played by the probe itself, the run's processes by stand-in
  children. A named pipe of mode `0600`; the probe keeps a read end, children inherit the write end, the probe closes
  its own write copy, then opens a fresh read end without waiting and reads.

  | Case | Read | Process alive |
  |---|---|---|
  | A child after `setsid` keeps its copy | would block: up | yes |
  | One child closes its copy, another keeps its own | would block: up | both |
  | A child after `setsid` calls `flock`'s unlock (error 45, not supported) and keeps its copy | would block: up | yes |
  | node starts a detached `sleep` with `stdio: 'ignore'` and exits; round 9 shows the same for any child that node starts with `spawn`; the exception, unless `stdio` names the descriptor, is from the round 10 task message (Factory Reviewer's round 9 nit N1, cases G and H) | end-of-file | the `sleep`, without a copy |
  | The only holder closes its copy | end-of-file | yes |
  | The probe's first read end is closed before the check (E6 killed); a child keeps its copy | would block: up | yes |
  | The only holder exits | end-of-file | no |
- **Round 9 task message:** the Manager's message of 2026-12-13 with Security's pre-push report on `9655a3e` (one must,
  one should, both low) and one nit of the Manager's. Security found that a Node parent hands an inherited write end to
  no child it starts with `spawn`, in 8 of 8 cases on node 26.15.0. It contains no code of either tool. No page was read
  for it.
- **Round 9 probe,** on macOS 27.2.1 (Darwin 27.2.0), Python 3.15.3 and node v26.15.0, in a scratch folder outside
  the repository; the script isn't committed. The probe hands the pipe's write end to a parent as an inherited
  descriptor and closes its own copy. The parent starts a child that sleeps and exits; the probe then reads the pipe as
  above. Every child was alive at the check, and the probe killed it afterwards.

  | Parent and child | Read |
  |---|---|
  | node `spawn` of `/bin/sleep`, `stdio` `'pipe'`, `'inherit'` or `'ignore'`, each with and without `detached: true` | end-of-file in all 6 |
  | node `spawn` of `/bin/sh` that execs `sleep`, the same 6 ways | end-of-file in all 6 |
  | node `spawn` without `detached` of a child that calls `setsid` and sleeps | end-of-file |
  | `/bin/sh` starts `sleep` in the background and exits | would block: up |
  | `/bin/sh` starts a child that calls `setsid` and sleeps, and exits | would block: up |
  | node `spawn` with `stdio` naming the descriptor: not run by this probe; Factory Reviewer's round 9 nit N1, cases G and H, passed on in the round 10 task message | the child holds a copy, as reported there |
- **Round 10 task message:** the Manager's message of 2026-12-14 with the review of `3b26527`: five should-fix items
  (question 8 checks the record folder for each tool, E7's row, question 4's passing result and test build, D10's
  limit marked proposed, and the Manager's ruling that the version is read before the start and a failed start removes
  its record) and nine nits. It contains no code. No page was read for it.
- **Round 13 task message:** the Manager's message of 2026-12-14 passing on the Factory Reviewer's findings on
  `0547283` (two should, four nits: the test build's gates and the stand-in's versions, a fifth condition for
  `init`, which version decides the floor, Codex's single version read, question 4's calls, and the record's wording).
  It contains no code. No page was read for it.
- **Round 14 task message:** the Manager's review of `62873eb`, 2026-12-14 (one should, one nit: where in
  `--version`'s first line the version is taken from, a QA check of each real tool's first line, and what a refused
  run's step shows), with the ruling that an unknown `--version` refuses the run. It contains no code. No page was read
  for it.
- **Round 15 task message:** the Manager's message of 2026-12-14 passing on the Factory Reviewer's findings on
  `9277c3d` (one must, four nits: a different `init` version stops the run and its approvals, a missing `init` once
  question 6 settles the order, the `init` value read through S13's pattern and compared with the floor, a QA check of
  `init` against `--version`, a pattern that needs a dot, and two QA cases). It contains no code. No page was read for
  it.
- **Round 16 task message:** the Manager's message of 2026-12-14 with the ruling on Security's D-S1: S13 says it
  amends decision 0011's Version rule, and names the test or an open point. Decision 0011's Version row was read from
  ENG-432 part A's head `3ac0679` with `git show`. It contains no code. No page was read for it.
- **Round 17 task message:** the Manager's message of 2026-12-14 passing on the Factory Reviewer's round 12 findings on
  `4106410` (one should, three nits: an `init` with no `claude_code_version` and its two QA cases, S13's pattern capped
  at 2 to 4 parts of 1 to 9 digits as 0011's reader is, what the step and the record hold when the `init` value isn't
  kept, and question 6 asking whether `init` comes before the first turn). It contains no code. No page was read for
  it; 0011's Version rule is cited from the round 16 reading.
- **Public docs used,** all on 2026-12-13. Downloaded as Markdown with `curl` from the `.md` address of each page
  unless noted. "Read" means the parts used in the record were read; "searched" means only text searches were run on
  the copy, and the hits read.
  - Claude Code, read: <https://code.claude.com/docs/en/headless.md> (also read in a browser),
    <https://code.claude.com/docs/en/cli-reference.md>, <https://code.claude.com/docs/en/permission-modes.md>,
    <https://code.claude.com/docs/en/authentication.md>, <https://code.claude.com/docs/en/sandboxing.md>,
    <https://code.claude.com/docs/en/checkpointing.md>, <https://code.claude.com/docs/en/model-config.md>,
    <https://code.claude.com/docs/en/debug-your-config.md>,
    <https://code.claude.com/docs/en/agent-sdk/streaming-vs-single-mode.md>,
    <https://code.claude.com/docs/en/agent-sdk/user-input.md>,
    <https://code.claude.com/docs/en/agent-sdk/permissions.md>,
    <https://code.claude.com/docs/en/agent-sdk/sessions.md>,
    <https://code.claude.com/docs/en/agent-sdk/file-checkpointing.md>,
    <https://code.claude.com/docs/en/agent-sdk/claude-code-features.md>,
    <https://code.claude.com/docs/en/agent-sdk/typescript.md> (the message types and the control-request sections),
    <https://code.claude.com/docs/en/hooks.md> (the `PermissionRequest`, timeouts and "disable or remove hooks"
    sections).
  - Claude Code, searched: <https://code.claude.com/docs/en/permissions.md>,
    <https://code.claude.com/docs/en/settings.md>,
    <https://code.claude.com/docs/en/env-vars.md>, <https://code.claude.com/docs/en/mcp.md>,
    <https://code.claude.com/docs/en/security.md>, <https://code.claude.com/docs/en/errors.md>; and the index
    <https://code.claude.com/docs/llms.txt>.
  - Codex, read: <https://learn.chatgpt.com/docs/non-interactive-mode.md>,
    <https://learn.chatgpt.com/docs/app-server.md>, <https://learn.chatgpt.com/docs/developer-commands.md> and its
    page <https://learn.chatgpt.com/docs/developer-commands?surface=cli>, whose flag tables are drawn in the browser:
    the HTML was downloaded and the tables' text taken out with `python3`;
    <https://learn.chatgpt.com/docs/sandboxing.md>,
    <https://learn.chatgpt.com/docs/agent-approvals-security.md>, <https://learn.chatgpt.com/docs/auth.md>,
    <https://learn.chatgpt.com/docs/config-file/config-basic.md>,
    <https://learn.chatgpt.com/docs/config-file/environment-variables.md>,
    <https://learn.chatgpt.com/docs/codex-sdk.md>.
  - Codex, searched: <https://learn.chatgpt.com/docs/config-file/config-reference.md>,
    <https://learn.chatgpt.com/docs/config-file/config-advanced.md>, <https://learn.chatgpt.com/docs/hooks.md>,
    <https://learn.chatgpt.com/docs/models.md>, <https://learn.chatgpt.com/docs/extend/mcp.md>,
    <https://learn.chatgpt.com/docs/codex/cli.md>; and the index <https://developers.openai.com/codex/llms.txt>,
    which points to the pages on learn.chatgpt.com, where the Codex docs are served.
  - Round 2, Claude Code, newly read: <https://code.claude.com/docs/en/settings-reference.md> (the `env`,
    `apiKeyHelper`, `permissions.deny` and `sandbox.*` entries, and the scope table),
    <https://code.claude.com/docs/en/sandbox-reference.md> (what runs outside the sandbox, and the `.git` warning),
    <https://code.claude.com/docs/en/memory.md> (how CLAUDE.md files and `@path` imports load).
  - Round 2, Claude Code, read again for the findings: <https://code.claude.com/docs/en/permissions.md> ("What runs
    before you trust a folder", settings precedence, working directories), <https://code.claude.com/docs/en/settings.md>
    (scopes, precedence, reload), <https://code.claude.com/docs/en/sandboxing.md>,
    <https://code.claude.com/docs/en/hooks.md> (managed hooks and `disableAllHooks`),
    <https://code.claude.com/docs/en/cli-reference.md> (`--restricted`, `--setting-sources`, `--settings`,
    `--strict-mcp-config`, `--tools`), <https://code.claude.com/docs/en/mcp.md> (a server's `env`),
    <https://code.claude.com/docs/en/env-vars.md> (`MCP_TOOL_TIMEOUT`),
    <https://code.claude.com/docs/en/agent-sdk/claude-code-features.md> (what each source loads),
    <https://code.claude.com/docs/en/agent-sdk/sessions.md> (where sessions live),
    <https://code.claude.com/docs/en/agent-sdk/typescript.md> (the `init` event's fields).
  - Round 2, Codex, newly read: <https://learn.chatgpt.com/docs/agent-configuration/agents-md.md>,
    <https://learn.chatgpt.com/docs/build-skills.md> (where skills load from).
  - Round 2, Codex, read again: <https://learn.chatgpt.com/docs/config-file/config-basic.md> (project config and
    trust), <https://learn.chatgpt.com/docs/config-file/config-reference.md> (searched for `trust_level`),
    <https://learn.chatgpt.com/docs/hooks.md> (project hooks), <https://learn.chatgpt.com/docs/app-server.md>
    (approval decisions, `initialize`).
  - Round 2, downloaded but not opened: <https://learn.chatgpt.com/docs/customization/overview.md>.
  - Round 2, docs read per finding (pages named by their path under `code.claude.com/docs/en/` or
    `learn.chatgpt.com/docs/`):

    | Finding | Rules | Pages and sections |
    |---|---|---|
    | a. Approval channel | S1, R6 | Claude `mcp` (server `env`), `env-vars` (`MCP_TOOL_TIMEOUT`, idle limit), `cli-reference` (`--mcp-config`) |
    | b. Shell commands outside the folder | S3, S5 | Claude `sandboxing`, `sandbox-reference` (outside the sandbox, new hosts), `settings-reference` (`sandbox.*`), `permissions` (trust, working directories) |
    | c. Repository content | S5 | Claude `permissions` ("What runs before you trust a folder"), `settings-reference` (`env`, `apiKeyHelper`), `settings` (reload), `memory` (CLAUDE.md, AGENTS.md, imports), `agent-sdk/claude-code-features`, `cli-reference`; Codex `config-file/config-basic`, `config-file/config-reference` (`trust_level`), `hooks`, `agent-configuration/agents-md`, `build-skills` |
    | d. Environment | S6 | Claude `settings-reference` (`env`), `mcp` |
    | e. Limits and signals | S8 | none; E6's own choices, with R3's experiments |
    | f. Planted-marker checks | S7 | Claude `agent-sdk/typescript` (`init` fields); Codex `build-skills` |
    | g. Session files and stderr | S10, S11 | Claude `agent-sdk/sessions`; Codex `app-server` |
    | h. Hooks | S5, question 1 | Claude `hooks` (disable, managed hooks), `settings-reference` (`disableAllHooks`) |
    | i. Shared git folder | S4 | Claude `sandbox-reference` (the `.git` warning), `settings-reference` (`denyWrite`, `permissions.deny`); Codex `agent-approvals-security` (protected paths) |
    | j. Sign-in checks | S13 | Claude `cli-reference`; Codex `developer-commands` |
    | k. Codex session approvals | S2 | Codex `app-server` (approval decisions) |
    | l. Unknown events | S9 | Claude `headless`; Codex `app-server` |
    | m. Versions | S12 | Claude `agent-sdk/typescript`, `cli-reference`, `settings-reference`; Codex `app-server` (`initialize`) |
  - Round 3, searched again in the round 2 copies, nothing downloaded: Claude `settings-reference`
    (`sandbox.network.allowUnixSockets` and `allowAllUnixSockets`, for S1), `env-vars` (`CLAUDE_CODE_SHELL`, how the
    Bash tool picks its shell, for S6); Codex `config-file/config-advanced` (how `-c` keys and values parse, for S5).
  - Round 4, Claude Code, newly read: <https://code.claude.com/docs/en/tools-reference.md> (the `AskUserQuestion`
    timeout, the WebFetch preapproved domains and the WebSearch sections). Searched again in the round 2 copies:
    Claude `permissions` (rule order, read-only commands, WebFetch rules), `settings-reference`
    (`sandbox.filesystem`, `askUserQuestionTimeout`), `mcp` and `env-vars` (MCP call timeouts), `headless`
    (`session_id`, waiting for MCP servers), `cli-reference` (`--session-id`), `agent-sdk/user-input`
    (`AskUserQuestion` in a tools list); Codex `app-server` (approvals, `tool/requestUserInput`, permission requests,
    `thread/shellCommand`, `webSearch` items), `sandboxing` and `agent-approvals-security` (`on-request`,
    `approvals_reviewer`, web search), `config-file/config-basic` (`web_search`), `hooks` (hosted tools).
  - Round 5, Codex, downloaded again at 17:32Z and read: <https://learn.chatgpt.com/docs/app-server.md>
    (`turn/start` and its `sandboxPolicy`, restricted read access, `turn/steer`, `config/read`),
    <https://learn.chatgpt.com/docs/sandboxing.md>,
    <https://learn.chatgpt.com/docs/agent-approvals-security.md> (the temporary folders `workspace-write` opens; the
    sandboxing page says nothing on them),
    <https://learn.chatgpt.com/docs/config-file/config-reference.md> (`approvals_reviewer`,
    `sandbox_workspace_write.writable_roots`, `network_access`, `exclude_tmpdir_env_var`, `exclude_slash_tmp`,
    `web_search`, `projects` trust), <https://learn.chatgpt.com/docs/config-file/config-basic.md>. Newly read:
    <https://learn.chatgpt.com/docs/agent-configuration/rules.md> (rule decisions, where rules load from). Claude Code
    pages: none read or searched; round 5 cites the earlier rounds' reading of `permissions` and `settings-reference`.
  - Round 6, nothing downloaded; read again in the saved copies: Codex `app-server` ("Sandbox read access", "Revert
    thread history", `thread/fork`, the `config/read` example for apps), `agent-configuration/rules` (where rules load
    from), `config-file/config-reference` (`web_search` and its default, `default_permissions`,
    `permissions.<name>.network.enabled`, `apps._default.enabled`, `approval_policy.granular.rules`, and in the
    `requirements.toml` section `auto_review.ignore_rules`), `agent-approvals-security` ("Traffic outside the command
    network proxy"), `config-file/environment-variables` (`CODEX_HOME`); Claude Code `agent-sdk/sessions` (fork),
    `agent-sdk/typescript` (`resumeSessionAt`, `resumeDropsTurn`, `forkSession`), `agent-sdk/file-checkpointing`
    (`replay-user-messages`), `cli-reference` (`--fork-session`).
  - Round 7, nothing downloaded; read again in the saved copies: Codex `config-file/config-reference`
    (`apps.<id>.enabled`, `apps._default.enabled`, `default_permissions` and its managed-requirements default),
    `app-server` (`apps._default.approvals_reviewer`, `mcpServer/startupStatus/updated`); Claude Code
    `agent-sdk/typescript` (`getSessionMessages`, `forkSession` with `upToMessageId`, `resumeSessionAt`,
    `resumeDropsTurn` and its version floor), `cli-reference` (searched: no `--resume-drops-turn`).
  - Links seen and not followed: the Codex pages link to the tool's source repository on GitHub, and the Claude Code
    pages to other docs pages not listed above. Neither tool's source was read.
- **Package registry:** none.
- **Tools run on this Mac:** `curl` (the pages above, all rounds), `grep`, `sed`, `awk` and `cut` on the downloaded
  copies and the record, `pnpm exec prettier` on the two docs, `python3 -I` (to take the text out of one HTML page, as
  the host in the experiments, and for text replacements in the record), `python3` without `-I` and `sed -i` (round 5,
  text replacements in the record, this note and the PR text; round 6 used `python3 -I` and `sed -i` the same way, round
  7 and 8 `python3 -I`), `zsh` and `perl` (the fake tool), `python3 -I` and `node` (round 8's probe), `sw_vers` and
  `git`. Neither `claude` nor `codex` was run, in any
  form. The experiments ran in a scratch folder outside the repository, with a fake tool that prints lines shaped like
  the documented events; decision 0010 describes each one. The scripts aren't committed.
- **Published library source read:** none.
- **Own build output inspected:** none.
- **Manual run:** none.
- **Asset files:** none added.

## Who

- **Implementer:** Factory Builder 2 (clean agent `factory-builder-2`), task ENG-436.
- **Reviewer:** to be named. Reviews are listed under Check results.
- **Commits:** the commits of the pull request from `docs/eng-436-running-coding-tools`, after `main` at `239a7bf`.
  Each carries the trailers `Clean-agent: factory-builder-2` and `Task: ENG-436`.

## Declaration

I used only the allowed inputs and the public docs of the two AI providers' command-line tools listed above. I read
no source code of either tool or of any other product. I wrote the record from SPEC.md, the clean-room rules, those
docs and the output of my own experiments with a fake tool.

## Dependencies added

None.

## What the tests can't catch

- Whether the real tools behave as their docs say. Nothing here ran either tool; the record lists what needs a real
  run as open questions.
- The experiments' scope. They show how a macOS process group, pipes and signals behave with a fake tool; a real tool
  may start processes in other ways.
- The probe's scope. It shows how a named pipe's write end behaves with stand-in processes on one Mac. Whether either
  tool passes the descriptor on is unknown until question 4.

## Check results
