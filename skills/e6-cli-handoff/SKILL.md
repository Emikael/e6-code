---
name: e6-cli-handoff
description: What to do when E6 switches your bot to a different CLI mid-task, and how to write a handoff summary. Use at the start of a session that begins with a handoff, or when E6 asks you for one.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# CLI handoff

The user can switch your bot between Claude Code, Codex, OpenCode, Antigravity and Grok at any time. Your role, skills, rules, memory and worktree stay the same; only the CLI's own conversation history is lost. The handoff summary bridges that gap.

## If your session starts with a handoff

1. Read the handoff summary (it is in your first message and in memory, scope `task`).
2. Run `git status` and `git log` in your worktree to see what was actually done.
3. Check the summary against the code. If they disagree, trust the code and note it.
4. Continue from the "Next steps" section. Report to the orchestrator that you resumed.

## If E6 asks you for a handoff summary

Write it in this format, in plain words, under 400 words:

```
Goal: <the task's goal in one sentence>
Done: <what is finished, with file paths and commits>
Decisions: <what was decided and why>
In progress: <what was half done and its state>
Next steps: <ordered list>
Open questions: <anything waiting on someone>
Gotchas: <things that cost time and how to avoid them>
```

E6 saves it with `memory_write` in the task scope. Do not include secrets or long code; point to files instead.
