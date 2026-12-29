import { defineConfig } from "vitest/config";

// Without `dir`, tests of the worktrees in `.claude/worktrees/` run too.
// Without `update`, a run writes missing inline snapshots into the test files.
export default defineConfig({ test: { dir: "packages", update: "none" } });
