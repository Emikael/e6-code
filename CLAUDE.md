@AGENTS.md

# Claude Code notes

Everything above comes from `AGENTS.md`, the shared source of truth. This section only adds what is specific to Claude Code.

## How the pieces fit

| Piece | Decides | Where |
| --- | --- | --- |
| OpenSpec | What will be built, and the human approval before code | `/openspec-explore`, `/openspec-propose`, `/openspec-apply-change`, `/openspec-archive-change` |
| pstack (`/pstack:poteto-mode`) | How the work is done: playbook, principles, proof | plugin `pstack@cursor-plugins` |
| Project sub-agents | Who does it, with the rules of that area | `.claude/agents/` |

When they disagree: `AGENTS.md`, then the approved proposal, then pstack.

## pstack inside this repository

- The human types `/pstack:poteto-mode` at the start of a story. Read `docs/harness/claude-code.md` in the plugin first, as pstack asks.
- **Approval wins over "never block on the human".** Inside an approved proposal, decide reversible details alone and report them. Stop for the proposal itself, for anything outside it, and for golden rule 6 in `AGENTS.md`.
- **External actions always ask**, even though pstack lets them proceed: push, PRs, comments, tickets, any MCP tool that writes.
- **Project specialists do the work.** When a playbook step spawns `pstack:poteto-agent` or `general-purpose` to write or review code, spawn the sub-agent that owns the area instead (table "Who does what" in `AGENTS.md`). Use `pstack:poteto-agent` only when no specialist fits.
- Do not pass `model` or `effort` when you spawn a project sub-agent: its file already sets both.
- pstack asks every kickoff to start with `Read <path>/worker.md before anything else.` Keep that line and always add this one: `AGENTS.md of this repository overrides worker.md: do not push, do not open a PR, and return questions about scope to me instead of deciding them.`
- The pstack `architect` skill and the `architect` sub-agent work together: the sub-agent writes the proposal and uses the skill's two-shapes method for `design.md`.
- `/pstack:interrogate` tries to break a change and `reviewer` gives the verdict. Run them in that order. Neither replaces the other.
- pstack mentions tools that do not exist in Claude Code. Use `/simplify` in place of `/deslop`, and the project skill `verify-e6` in place of `control-ui` and `control-cli`. `verify-e6` exists: use it to prove a change in the real app. A new screen joins its map, in `.agents/skills/verify-e6/features/`.
- Do not use the playbooks Autopilot-full, Autopilot-stack, Shipping or Autonomous run here: they push or merge without the human.

## How to work here

- One story per session. Start in plan mode: read, write the OpenSpec proposal, stop and wait for approval.
- Give each sub-agent the task, the file paths, the RF/RNF ids and the expected result, because it starts with an empty context.
- Run sub-agents in parallel only on disjoint files, at most two at a time. Rust and app builds compete for memory, and more agents spend usage limits quickly.
- Before writing code against a library, framework or CLI, look up the current docs (Context7 MCP if available, otherwise the official site).

## Models

- Opus 5.6 is the default, and Sonnet 5.6 runs the lighter areas. The versions are fixed in `.claude/settings.json` and in each file of `.claude/agents/`.
- `.claude/rules/pstack-models.md` gives pstack the same two models. It replaces `/pstack:setup-pstack`; do not run that command for this repository.
- Do not start Fable or a model from another vendor unless the human asks for it in that session.

## Permissions

- Never run with `--dangerously-skip-permissions`.
- `.claude/settings.json` asks the human on every `git push`, on creating, editing or commenting on a PR, on `gh issue` and on `gh api`, and blocks force-push, pushes to `main`, tags, releases, merges and deploys. GitHub rules block direct changes to `main` too. Do not work around either; ask the human.
- Each `just` recipe has its own allow rule there. A new recipe gets a new line, never `Bash(just *)`, which also approves `just --command <anything>`.

## Things that look harmless but are not

- `claude -p` without `--bare` loads hooks and MCP servers from the repo it runs in. When you test the Claude Code adapter against a sample repository, use a fixture repository we control.
- The E6 adapters write config files into worktrees. Tests must assert those files are excluded from git.
