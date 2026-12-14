import { spawn } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const repo = join(import.meta.dirname, "..");
const script = join(import.meta.dirname, "tests-under-load.ts");

// The helper's reports go into this folder, given to it as TMPDIR. The tests it runs are in `root`, a vitest root of
// their own with no config, so they use vitest's globals and import nothing.
let temp: string;
let root: string;

beforeEach(() => {
  temp = realpathSync(mkdtempSync(join(tmpdir(), "under-load-test-")));
  root = join(temp, "root");
  mkdirSync(root);
  writeFileSync(join(root, "passes.test.ts"), 'test("passes", () => {});\n');
  writeFileSync(
    join(root, "fails.test.ts"),
    'test("fails", () => {\n  throw new Error("meant to fail");\n});\n',
  );
});

afterEach(() => {
  rmSync(temp, { recursive: true, force: true });
});

/** Runs the helper once on the test files whose names hold `filter`, and returns its exit code and output. */
function runHelper(filter: string) {
  // Leaves out the VITEST variables that the vitest running this test sets.
  const env = Object.fromEntries(
    Object.entries(process.env).filter(([key]) => !key.startsWith("VITEST")),
  );
  const helper = spawn(
    process.execPath,
    [script, "--", "--root", root, "--globals", filter],
    {
      cwd: repo,
      env: { ...env, TMPDIR: temp },
      stdio: ["ignore", "pipe", "pipe"],
    },
  );
  let output = "";
  helper.stdout.setEncoding("utf8");
  helper.stdout.on("data", (chunk: string) => (output += chunk));
  helper.stderr.setEncoding("utf8");
  helper.stderr.on("data", (chunk: string) => (output += chunk));
  return new Promise<{ code: number | null; output: string }>((resolve) => {
    helper.on("close", (code) => resolve({ code, output }));
  });
}

describe("tests-under-load", () => {
  it("exits 1 when a test fails", async () => {
    const { code, output } = await runHelper("fails");
    expect(output).toContain("run 1: 1 of 1 failed");
    expect(code).toBe(1);
  }, 120_000);

  it("exits 0 when every test passes", async () => {
    const { code, output } = await runHelper("passes");
    expect(output).toContain("run 1: 0 of 1 failed");
    expect(code).toBe(0);
  }, 120_000);
});
