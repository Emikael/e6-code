import { spawn } from "node:child_process";
import { mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const repo = join(import.meta.dirname, "..");
const script = join(import.meta.dirname, "process-start-cost.ts");

// The helper's scratch folder goes into this folder, given to it as TMPDIR.
let temp: string;

beforeEach(() => {
  temp = realpathSync(mkdtempSync(join(tmpdir(), "start-cost-test-")));
});

afterEach(() => {
  rmSync(temp, { recursive: true, force: true });
});

const scratchFolders = () =>
  readdirSync(temp).filter((name) => name.startsWith("e6-process-start-cost-"));

describe("process-start-cost", () => {
  it.each(["SIGINT", "SIGTERM", "SIGHUP", "SIGQUIT", "SIGALRM"] as const)(
    "stops and deletes its scratch folder on %s",
    async (signal) => {
      const helper = spawn(process.execPath, [script, "--runs", "1"], {
        cwd: repo,
        env: { ...process.env, TMPDIR: temp },
        stdio: ["ignore", "pipe", "ignore"],
      });
      const ended = new Promise<{ code: number | null; signal: string | null }>(
        (resolve) => {
          helper.on("exit", (code, by) => resolve({ code, signal: by }));
        },
      );
      // It prints this line after it made its scratch folder and before its first command.
      await new Promise<void>((resolve) => {
        let output = "";
        helper.stdout.setEncoding("utf8");
        helper.stdout.on("data", (chunk: string) => {
          output += chunk;
          if (output.includes("wall seconds")) resolve();
        });
        helper.on("exit", () => resolve());
      });
      expect(scratchFolders()).toHaveLength(1);

      helper.kill(signal);

      expect(await ended).toEqual({ code: 130, signal: null });
      expect(scratchFolders()).toEqual([]);
    },
    30_000,
  );
});
