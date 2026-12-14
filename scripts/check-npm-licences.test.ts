import { spawnSync } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { format } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { checkNpmLicences } from "./check-npm-licences.ts";
import type { LicenceReport } from "./licence-policy.ts";

const script = join(import.meta.dirname, "check-npm-licences.ts");

let folder: string;

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "npm-licences-"));
  // A stand-in for pnpm, found first on PATH. It records its arguments, then prints the report saved for the scope it
  // was asked for. Any other call fails.
  writeFileSync(
    join(folder, "pnpm"),
    [
      "#!/bin/sh",
      `printf '%s\\n' "$*" >> '${folder}/calls.txt'`,
      'case "$*" in',
      `  "licenses list --json --prod") cat '${folder}/shipped.json' ;;`,
      `  "licenses list --json --dev") cat '${folder}/dev-only.json' ;;`,
      "  *) exit 2 ;;",
      "esac",
      "",
    ].join("\n"),
  );
  chmodSync(join(folder, "pnpm"), 0o755);
});

afterEach(() => {
  rmSync(folder, { recursive: true, force: true });
});

/** A `pnpm licenses list --json` report with one version of each package, grouped by licence as pnpm does. */
function report(packages: Record<string, string>): string {
  const grouped: LicenceReport = {};
  for (const [name, license] of Object.entries(packages)) {
    (grouped[license] ??= []).push({ name, versions: ["1.0.0"], license });
  }
  return JSON.stringify(grouped);
}

/**
 * Saves the two reports pnpm prints, then runs the check. It runs in this process, with what it prints caught, since
 * starting Node is most of a run's time; `asProcess` starts it as a program, as `pnpm check:licences` does.
 */
function runCheck(
  shipped: string,
  devOnly: string,
  { asProcess = false } = {},
) {
  writeFileSync(join(folder, "shipped.json"), shipped);
  writeFileSync(join(folder, "dev-only.json"), devOnly);
  const PATH = `${folder}${delimiter}${process.env.PATH ?? ""}`;
  const result = asProcess ? runAsProcess(PATH) : runInProcess(PATH);
  const calls = join(folder, "calls.txt");
  return {
    ...result,
    calls: existsSync(calls)
      ? readFileSync(calls, "utf8").trim().split("\n")
      : [],
  };
}

function runAsProcess(PATH: string) {
  const result = spawnSync(process.execPath, [script], {
    encoding: "utf8",
    env: { ...process.env, PATH },
  });
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

function runInProcess(PATH: string) {
  const stdout: string[] = [];
  const stderr: string[] = [];
  const log = vi.spyOn(console, "log").mockImplementation((...line) => {
    stdout.push(`${format(...line)}\n`);
  });
  const error = vi.spyOn(console, "error").mockImplementation((...line) => {
    stderr.push(`${format(...line)}\n`);
  });
  const pathBefore = process.env.PATH;
  process.env.PATH = PATH;
  try {
    const status = checkNpmLicences();
    return { status, stdout: stdout.join(""), stderr: stderr.join("") };
  } finally {
    log.mockRestore();
    error.mockRestore();
    if (pathBefore === undefined) delete process.env.PATH;
    else process.env.PATH = pathBefore;
  }
}

describe("the npm licence check", () => {
  it("lists shipped packages with --prod and dev-only packages with --dev", () => {
    const result = runCheck(
      report({ react: "MIT" }),
      report({ vite: "MIT", eslint: "MIT" }),
    );
    expect(result.calls).toEqual([
      "licenses list --json --prod",
      "licenses list --json --dev",
    ]);
    expect(result.stdout).toContain(
      "npm licences, shipped: 1 packages checked, 0 denied",
    );
    expect(result.stdout).toContain(
      "npm licences, dev-only: 2 packages checked, 0 denied",
    );
    expect(result.status, result.stderr).toBe(0);
  });

  // This test starts the check as a program, so that its exit code stays tested. A run as a program took up to 5.3 s on
  // a busy Mac, past vitest's 5 s, and up to 17.3 s on a Mac slowed down about 3.5 times (scripts/tests-under-load.ts
  // --paused=0.75). This limit leaves more than three times that (ENG-447).
  it(
    "exits 1 and names the package when a shipped package's licence is not allowed",
    { timeout: 60_000 },
    () => {
      const result = runCheck(
        report({ "sample-gpl": "GPL-3.0-only" }),
        report({ vite: "MIT" }),
        { asProcess: true },
      );
      expect(result.status).toBe(1);
      expect(result.stderr).toContain("sample-gpl@1.0.0 (shipped)");
    },
  );

  it("allows a dev-only package a licence that shipped packages may not use", () => {
    const result = runCheck(
      report({ react: "MIT" }),
      report({ "sample-gpl": "GPL-3.0-only" }),
    );
    expect(result.status, result.stderr).toBe(0);
  });

  it("exits 1 when a dev-only package has a licence denied even for dev-only packages", () => {
    const result = runCheck(
      report({ react: "MIT" }),
      report({ "sample-agpl": "AGPL-3.0-only" }),
    );
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("sample-agpl@1.0.0 (dev-only)");
  });

  it("fails when pnpm lists no packages", () => {
    expect(() => runCheck("{}", report({ vite: "MIT" }))).toThrow(
      "pnpm licenses list listed no packages",
    );
  });
});
