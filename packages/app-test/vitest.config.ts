import { defineConfig } from "vitest/config";

// The root config never matches `*.app-test.ts`, so `just test-ts` never opens the app.
export default defineConfig({
  test: {
    root: import.meta.dirname,
    include: ["src/**/*.app-test.ts"],
    // One process: when it dies, however it dies, the pipe to the app closes.
    pool: "threads",
    testTimeout: 30_000,
    hookTimeout: 60_000,
    update: "none",
    // The log of the gate names every case.
    reporters: ["verbose"],
  },
});
