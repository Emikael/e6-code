# Provenance: decision 0010

The implementer's part, written under the [clean-room rules](../clean-room-rules.md). The spec room completes the rest.

## Inputs

- **Description:** none; this task is a decision record. [SPEC.md](../SPEC.md) flows 2, 3 and 7, on `main` at
  `faeff3a`.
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
  - Links seen and not followed: the Codex pages link to the tool's source repository on GitHub, and the Claude Code
    pages to other docs pages not listed above. Neither tool's source was read.
- **Package registry:** none.
- **Tools run on this Mac:** `curl` (the pages above), `grep`, `sed`, `awk` and `cut` on the downloaded copies and
  the record, `pnpm exec prettier` on the two docs, `python3 -I` (to take the text out of one HTML page, as the host
  in the experiments, and for text replacements in the record), `zsh` and `perl` (the fake tool), `sw_vers` and
  `git`. Neither `claude` nor `codex` was run, in any form. The experiments ran in a scratch folder outside the
  repository, with a fake tool that prints lines shaped like the documented events; decision 0010 describes each one.
  The scripts aren't committed.
- **Published library source read:** none.
- **Own build output inspected:** none.
- **Manual run:** none.
- **Asset files:** none added.

## Who

- **Implementer:** Factory Builder 2 (clean agent `factory-builder-2`), task ENG-436.
- **Reviewer:** to be named. Reviews are listed under Check results.
- **Commits:** the commits of the pull request from `docs/eng-436-running-coding-tools`, after `main` at `faeff3a`.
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

## Check results
