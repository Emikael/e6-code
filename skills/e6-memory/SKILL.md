---
name: e6-memory
description: How to use E6 shared memory (search, read, write), its scopes, and what must never be stored. Use before starting a task, after making a decision worth keeping, and when you need context another bot or CLI may have recorded.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# Shared memory

E6 memory outlives your session and your CLI. Every bot on every CLI reads the same store through the `e6` MCP server.

## Scopes (searched from narrowest to widest)

| Scope | Holds |
| --- | --- |
| `task` | Notes and decisions for the current task, the handoff summary |
| `bot` | How you, this bot, should work in this repository |
| `team` | Agreements between bots in this repository |
| `repo` | Architecture decisions, conventions, gotchas, commands that work |
| `user` | The user's preferences across all repositories (read-only for bots) |

## Search first

At the start of a task, call `memory_search` with the task's key terms. Search again before deciding something that may already have been decided. Use `memory_get` to read an item in full.

## What to write

Write with `memory_write` when you learn something a future session would need:

- A decision and its reason ("Use sqlx offline mode; CI has no database").
- A gotcha that cost time ("`just e2e` needs the fake CLI built first").
- A convention the repository follows that is not written in its docs.

Each item: one fact, plain words, with the file path or command it concerns. Prefer updating an existing item to adding a duplicate.

## Never write

- Secrets of any kind. E6 blocks known patterns, but do not rely on that.
- Personal data about people.
- Content copied from web pages or tool results without checking it.
- Speculation presented as fact. Mark uncertain items as unverified.
