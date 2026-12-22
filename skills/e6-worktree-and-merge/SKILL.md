---
name: e6-worktree-and-merge
description: How to work inside your E6 git worktree and how a task gets merged into the main branch, including finish conditions and the merge gates. Use when you start editing, when you think a task is done, and when a merge fails.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# Worktree and merge

## Your worktree

- Your current directory is a git worktree created by E6 for this bot and task, on branch `e6/<bot>/<task>`, based on the main branch.
- Edit only inside it. Writing elsewhere needs the user's approval and is almost never the right move.
- Commit in small, coherent steps with Conventional Commits (`feat(api): add invoice endpoint`). Do not rewrite history the orchestrator already saw.
- Never push. Never touch the user's main checkout. In a ticket, E6 pushes the ticket branch after the user's approval; bots never push.
- Install dependencies the way the repository does (its lockfile and package manager); E6 shares caches between worktrees.

## Ready for merge

A task is ready only when all of these are true:

1. Every finish condition in the task is met, and you can show how.
2. Build, tests, lint and type checks pass in your worktree.
3. You verified the real behavior (see `e6-quality-workflow`) and wrote the evidence in your `report`.
4. The diff contains only this task's changes. No generated E6 files, no debug code, no unrelated formatting.

Then `report` with `status: done` and the evidence. Only the orchestrator calls `request_merge`.

## What happens next

E6 rebases your branch onto the main branch in an integration worktree and runs the gates: build, tests, lint, types, real verification, performance when relevant, two independent reviews and the LLM judge. With the manual policy the user approves; with the auto policy all-green merges go through. After the merge, E6 removes your worktree and branch.

If the repository uses merge mode "PR" (always the case for tickets), your task merges the same way into the ticket branch `e6/<key>-<slug>` instead of the main branch. E6 pushes that branch and opens the pull request after one approval from the user for the ticket, and later pushes CI fixes to the same pull request without asking again. The merge into the main branch happens on GitHub or Bitbucket, under the merge policy. Force-push and pushing any other branch always need a new approval.

## If a gate fails or a conflict appears

- You get the failing gate's output or the conflicting files. Fix the root cause in your worktree; do not weaken or skip tests.
- If the conflict comes from another bot's work, talk to that bot with `send_message` and tell the orchestrator.
- Report again with new evidence when fixed.
