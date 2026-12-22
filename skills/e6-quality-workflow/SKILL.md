---
name: e6-quality-workflow
description: The E6 development workflow for bug fixes, features, refactors and performance work, with the verification each one needs before it can be merged. Required for every task when the repository uses auto merge; recommended always.
license: FSL-1.1-ALv2
metadata:
  e6-version: "1.0.0"
  audience: all-bots
---

# Quality workflow

Pick the playbook that matches the task, follow its steps in order, and keep the evidence for your `report`. A passing build is not proof that something works.

## Bug fix

1. Reproduce the bug with a failing test or a script before changing code.
2. Find the root cause; rule out other explanations with evidence (logs, a minimal case).
3. Fix the cause, not the symptom.
4. Re-run the original reproduction and the related tests.

## Feature

1. Restate the finish conditions from the task. If one is vague, ask the orchestrator before building.
2. Write tests at the lowest level that can catch a failure, plus one test of the user-visible flow.
3. Implement the smallest change that meets the conditions.
4. Verify the real behavior: run the command, call the endpoint, walk the UI flow.

## Refactor

1. Pin current behavior with characterization tests before moving code.
2. Change structure in small steps; tests stay green after each one.
3. No behavior change. If you find a bug, report it as new work.

## Performance

1. Measure a baseline with a repeatable method (same machine, same build profile).
2. Change one thing at a time.
3. Measure again the same way and report before and after numbers. "Feels faster" does not count.

## Before reporting done

- Read your own diff top to bottom as a reviewer would.
- Remove debug output, dead code and noise comments.
- Confirm no secrets, no generated E6 files and no unrelated changes are in the diff.
- Write the evidence: commands and their results, screenshots for UI, numbers for performance.

The merge gates and the LLM judge score your work on: matching the task, correctness, evidence, security, performance, maintainability and, for UI, accessibility and translations. Missing evidence fails the gate.
