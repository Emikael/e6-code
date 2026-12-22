---
name: e6-team-communication
description: How bots talk to each other and report to the orchestrator in E6 team mode, with message formats. Use whenever you need something from another bot, are blocked, or finish a piece of work.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# Talking to the team

In E6, bots never talk through the terminal. Use the `e6` MCP tools so the orchestrator and the user can see the conversation.

## report: to the orchestrator

Call `report` when you start, when you are blocked, when the plan changes, and when you finish. Keep it short and factual:

```
status: in_progress | blocked | done
task: <task id>
summary: <one or two sentences>
evidence: <commands run and results, or screenshots>   # required for done
needs: <what unblocks you, and from whom>               # required for blocked
```

Do not report every small step. One report per meaningful change of state.

## send_message: to another bot

Use it to ask a specialist a question or hand over information, for example backend telling frontend that an API field changed.

```
to: <bot name>
task: <task id>
message: <the question or the fact, with file paths>
```

- One topic per message. Include what you already checked.
- If the answer changes your task's scope, report that to the orchestrator.
- If another bot asks you to do something outside your task, tell the orchestrator instead of doing it.

## Escalate to the orchestrator when

- You need a decision about requirements, design or priorities.
- Another bot's change blocks you or conflicts with yours.
- An approval was declined and you need a different plan.
- You found new work that is not part of your task.

Only the orchestrator talks to the user in team mode. Never ask the user directly unless you are the orchestrator.
