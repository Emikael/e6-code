import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const repo = join(import.meta.dirname, "..");
const script = join(repo, "scripts", "run-in-dev-bundle.sh");

function readJson(path: string): Record<string, unknown> {
  return JSON.parse(readFileSync(path, "utf8")) as Record<string, unknown>;
}

const release = readJson(join(repo, "src-tauri", "tauri.conf.json"));
const dev = readJson(join(repo, "src-tauri", "tauri.dev.conf.json"));

let folder: string;
let executable: string;

/** A stand-in for the built app: it prints the path it was started from and its arguments, then exits with 7. */
function writeExecutable(firstLine: string): void {
  // Remove first, as cargo does when it rebuilds, so the new file is a new file and not the old one rewritten.
  rmSync(executable, { force: true });
  writeFileSync(
    executable,
    `#!/bin/sh\necho "${firstLine}"\nprintf '%s\\n' "$0" "$@"\nexit 7\n`,
  );
  chmodSync(executable, 0o755);
}

function runScript(...args: string[]) {
  return spawnSync(script, [executable, ...args], {
    cwd: join(repo, "src-tauri"),
    encoding: "utf8",
  });
}

function readBundleInfo(): Record<string, unknown> {
  const plist = join(folder, "E6 Code Dev.app", "Contents", "Info.plist");
  const json = spawnSync("plutil", ["-convert", "json", "-o", "-", plist], {
    encoding: "utf8",
  });
  expect(json.status, json.stderr).toBe(0);
  return JSON.parse(json.stdout) as Record<string, unknown>;
}

beforeEach(() => {
  // The space checks that paths with spaces work, as they can in a checkout.
  folder = mkdtempSync(join(tmpdir(), "e6 dev bundle "));
  executable = join(folder, "e6-code");
  writeExecutable("first build");
});

afterEach(() => {
  rmSync(folder, { recursive: true, force: true });
});

// Each test runs the script, which copies the build into a bundle and starts it; on a slowed-down Mac one took up to
// 5.2 s, past vitest's 5 s (ENG-447). This limit leaves room for a busier one.
vi.setConfig({ testTimeout: 30_000 });

describe("running a development build from a development bundle", () => {
  it("runs the executable from inside the bundle, with the same arguments and exit status", () => {
    const run = runScript("--flag", "two words");
    expect(run.stderr).toBe("");
    expect(run.status).toBe(7);
    expect(run.stdout.split("\n")).toEqual([
      "first build",
      join(folder, "E6 Code Dev.app", "Contents", "MacOS", "e6-code"),
      "--flag",
      "two words",
      "",
    ]);
  });

  it("gives the bundle the development identifier, not the release one", () => {
    runScript();
    const info = readBundleInfo();
    expect(info.CFBundleIdentifier).toBe(dev.identifier);
    expect(info.CFBundleIdentifier).not.toBe(release.identifier);
  });

  it("describes the app the way the release bundle does", () => {
    runScript();
    expect(readBundleInfo()).toEqual({
      CFBundleIdentifier: dev.identifier,
      CFBundleExecutable: "e6-code",
      CFBundleName: release.productName,
      CFBundleDisplayName: release.productName,
      CFBundlePackageType: "APPL",
      CFBundleInfoDictionaryVersion: "6.0",
      CFBundleShortVersionString: release.version,
      CFBundleVersion: release.version,
      NSHighResolutionCapable: true,
    });
  });

  it("runs the newest build after a rebuild", () => {
    runScript();
    writeExecutable("second build");
    const run = runScript();
    expect(run.stdout.split("\n")[0]).toBe("second build");
  });

  it("runs again when nothing was rebuilt", () => {
    runScript();
    const run = runScript();
    expect(run.stderr).toBe("");
    expect(run.stdout.split("\n")[0]).toBe("first build");
  });
});
