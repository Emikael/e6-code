---
name: e6-subagents
description: When and how to run parallel work with sub-agents in E6, using your CLI's native sub-agents or the e6 spawn_subagent tool. Use when a task splits into independent parts.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# Sub-agents

Sub-agents are short-lived helpers that work in parallel for you. They are not bots: they have no identity in the team and disappear when done. Only the orchestrator creates bots.

## When to use them

- The work splits into parts that do not depend on each other (research three libraries, write tests for four modules).
- Each part can be described fully in a few sentences.

Do not use them for small tasks, for parts that edit the same files, or to avoid a decision you should make.

## How

1. Prefer your CLI's native sub-agents when it has them; E6 shows them in the UI automatically.
2. If your CLI has none, call `spawn_subagent` from the `e6` MCP server. It starts a parallel session of the same CLI in your worktree.
3. Give each sub-agent everything it needs, because it starts empty: the goal, file paths, constraints, and the exact result you expect back.
4. Assign disjoint files to each sub-agent that edits code. Read-only research needs no split.
5. Review what each sub-agent returns before using it. You are responsible for the result.

E6 limits how many sessions run at once. If `spawn_subagent` is refused for that reason, run the parts in sequence.
