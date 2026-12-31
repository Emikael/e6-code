import { defineConfig } from "vitest/config";

// Vitest's own pattern, but only in these two folders: tests of the worktrees in
// `.claude/worktrees/` stay out.
// Without `update`, a run writes missing inline snapshots into the test files.
export default defineConfig({
  test: {
    include: ["{apps,packages}/**/*.{test,spec}.?(c|m)[jt]s?(x)"],
    update: "none",
  },
});
