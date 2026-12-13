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
import { afterEach, beforeEach, describe, expect, it } from "vitest";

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

function runCheck(shipped: string, devOnly: string) {
  writeFileSync(join(folder, "shipped.json"), shipped);
  writeFileSync(join(folder, "dev-only.json"), devOnly);
  const result = spawnSync(process.execPath, [script], {
    encoding: "utf8",
    env: {
      ...process.env,
      PATH: `${folder}${delimiter}${process.env.PATH ?? ""}`,
    },
  });
  const calls = join(folder, "calls.txt");
  return {
    status: result.status,
    stdout: result.stdout,
    stderr: result.stderr,
    calls: existsSync(calls)
      ? readFileSync(calls, "utf8").trim().split("\n")
      : [],
  };
}

// Each test starts the check, which starts pnpm twice: three programs. On a busy Mac they took up to 5.3 s together,
// past vitest's 5 s, and on a Mac slowed down about 3.5 times up to 17.3 s (ENG-447). This limit leaves room for more.
describe("the npm licence check", { timeout: 60_000 }, () => {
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

  it("exits 1 and names the package when a shipped package's licence is not allowed", () => {
    const result = runCheck(
      report({ "sample-gpl": "GPL-3.0-only" }),
      report({ vite: "MIT" }),
    );
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("sample-gpl@1.0.0 (shipped)");
  });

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
    const result = runCheck("{}", report({ vite: "MIT" }));
    expect(result.status).not.toBe(0);
  });
});
