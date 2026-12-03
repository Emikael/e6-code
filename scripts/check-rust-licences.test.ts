import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const script = join(import.meta.dirname, "check-rust-licences.ts");

let folder: string;

function writeCrate(dir: string, manifest: string, source: string): void {
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "Cargo.toml"), manifest);
  writeFileSync(join(dir, "src", source), "");
}

/**
 * Writes a sample workspace and returns its manifest. Its one crate sets publish = false, as E6 Code's own crates do,
 * and depends on the crate `outsideManifest` in a folder next to the workspace, so outside it.
 */
function writeWorkspace(name: string, outsideManifest: string): string {
  const root = join(folder, name);
  mkdirSync(join(root, "workspace"), { recursive: true });
  writeFileSync(
    join(root, "workspace", "Cargo.toml"),
    '[workspace]\nmembers = ["app"]\nresolver = "3"\n',
  );
  writeCrate(
    join(root, "workspace", "app"),
    [
      "[package]",
      'name = "sample-app"',
      'version = "0.1.0"',
      'edition = "2024"',
      "publish = false",
      "",
      "[dependencies]",
      'outside = { path = "../../outside", package = "outside-crate" }',
      "",
    ].join("\n"),
    "lib.rs",
  );
  writeCrate(join(root, "outside"), outsideManifest, "lib.rs");
  const lock = spawnSync("cargo", ["generate-lockfile", "--offline"], {
    cwd: join(root, "workspace"),
    encoding: "utf8",
  });
  expect(lock.status, lock.stderr).toBe(0);
  return join(root, "workspace", "Cargo.toml");
}

function outsideCrate(licence: string, publishLine: string): string {
  return [
    "[package]",
    'name = "outside-crate"',
    'version = "0.1.0"',
    'edition = "2024"',
    `license = "${licence}"`,
    publishLine,
    "",
  ].join("\n");
}

function runCheck(...args: string[]) {
  const result = spawnSync(process.execPath, [script, ...args], {
    encoding: "utf8",
  });
  return { status: result.status, output: result.stdout + result.stderr };
}

describe("the Rust licence check", { timeout: 60_000 }, () => {
  let skippedOutside: string;
  let checkedOutside: string;
  let rejectedOutside: string;

  beforeAll(() => {
    folder = mkdtempSync(join(tmpdir(), "rust-licences-"));
    skippedOutside = writeWorkspace(
      "skipped-outside",
      outsideCrate("GPL-3.0-only", "publish = false"),
    );
    checkedOutside = writeWorkspace("checked-outside", outsideCrate("MIT", ""));
    rejectedOutside = writeWorkspace(
      "rejected-outside",
      outsideCrate("GPL-3.0-only", ""),
    );
  }, 60_000);

  afterAll(() => {
    rmSync(folder, { recursive: true, force: true });
  });

  it("fails when a crate outside the workspace sets publish = false, which cargo-deny would skip", () => {
    const result = runCheck("--manifest-path", skippedOutside);
    expect(result.status, result.output).not.toBe(0);
    expect(result.output).toContain("outside-crate");
  });

  it("fails the same way when it reads a saved cargo metadata file", () => {
    const metadata = spawnSync(
      "cargo",
      [
        "metadata",
        "--format-version",
        "1",
        "--frozen",
        "--manifest-path",
        skippedOutside,
      ],
      { encoding: "utf8" },
    );
    expect(metadata.status, metadata.stderr).toBe(0);
    const saved = join(folder, "metadata.json");
    writeFileSync(saved, metadata.stdout);

    const result = runCheck("--metadata-path", saved);
    expect(result.status, result.output).not.toBe(0);
    expect(result.output).toContain("outside-crate");
  });

  it("fails when cargo-deny rejects the licence of a crate it checks", () => {
    const result = runCheck("--manifest-path", rejectedOutside);
    expect(result.output).toContain("0 skipped outside the workspace");
    expect(result.output).toContain("outside-crate");
    expect(result.status, result.output).not.toBe(0);
  });

  it("passes when only the workspace's own crates are skipped and every other licence is allowed", () => {
    const result = runCheck("--manifest-path", checkedOutside);
    expect(result.status, result.output).toBe(0);
  });
});
