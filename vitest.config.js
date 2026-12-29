import { defineConfig } from "vitest/config";

// Without `dir`, tests of the worktrees in `.claude/worktrees/` run too.
export default defineConfig({ test: { dir: "packages" } });
