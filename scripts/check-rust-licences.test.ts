import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const script = join(import.meta.dirname, "check-rust-licences.ts");

let folder: string;

const LISTS_APP = '[workspace]\nmembers = ["app"]\nresolver = "3"\n';

function writeCrate(dir: string, manifest: string, source: string): void {
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "Cargo.toml"), manifest);
  writeFileSync(join(dir, "src", source), "");
}

/** A crate for the sample workspace's app to depend on, and its folder, relative to the workspace folder. */
interface Dependency {
  name: string;
  manifest: string;
  folder: string;
}

function dependency(
  name: string,
  licence: string,
  publishLine: string,
  folder = "../outside",
): Dependency {
  const manifest = [
    "[package]",
    `name = "${name}"`,
    'version = "0.1.0"',
    'edition = "2024"',
    `license = "${licence}"`,
    publishLine,
    "",
  ].join("\n");
  return { name, manifest, folder };
}

/** A crate in a folder next to the workspace, so outside it. */
function outsideCrate(licence: string, publishLine: string): Dependency {
  return dependency("outside-crate", licence, publishLine);
}

/**
 * Writes a sample workspace and returns its manifest. Its crate app sets publish = false, as E6 Code's own crates do,
 * and depends by path on the crate `dep`. The workspace manifest lists only app, unless `workspaceManifest` says else.
 */
function writeWorkspace(
  name: string,
  dep: Dependency,
  workspaceManifest = LISTS_APP,
): string {
  const root = join(folder, name, "workspace");
  mkdirSync(root, { recursive: true });
  writeFileSync(join(root, "Cargo.toml"), workspaceManifest);
  writeCrate(
    join(root, "app"),
    [
      "[package]",
      'name = "sample-app"',
      'version = "0.1.0"',
      'edition = "2024"',
      "publish = false",
      "",
      "[dependencies]",
      `${dep.name} = { path = "../${dep.folder}" }`,
      "",
    ].join("\n"),
    "lib.rs",
  );
  writeCrate(join(root, dep.folder), dep.manifest, "lib.rs");
  const lock = spawnSync("cargo", ["generate-lockfile", "--offline"], {
    cwd: root,
    encoding: "utf8",
  });
  expect(lock.status, lock.stderr).toBe(0);
  return join(root, "Cargo.toml");
}

function runCheck(...args: string[]) {
  const result = spawnSync(process.execPath, [script, ...args], {
    encoding: "utf8",
  });
  return { status: result.status, output: result.stdout + result.stderr };
}

// Each test runs the check, which runs cargo. On a Mac slowed down about eight times (scripts/tests-under-load.ts
// --paused=0.9), one took up to 132 s, though none takes more than 4.5 s on an idle Mac (ENG-447). This limit leaves
// more than twice that.
describe("the Rust licence check", { timeout: 300_000 }, () => {
  let skippedOutside: string;
  let checkedOutside: string;
  let rejectedOutside: string;
  let skippedInside: string;
  let listedInside: string;

  // It runs cargo five times, 0.6 s together on an idle Mac. The tests that run cargo ran up to 66 times slower on a
  // slowed-down Mac (ENG-447), which would bring this to 40 s, close to its old limit of 60 s.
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
    skippedInside = writeWorkspace(
      "skipped-inside",
      dependency("inside-crate", "GPL-3.0-only", "publish = false", "vendored"),
    );
    listedInside = writeWorkspace(
      "listed-inside",
      dependency("listed-crate", "GPL-3.0-only", "publish = false", "lib"),
      '[workspace]\nmembers = ["app", "lib"]\nresolver = "3"\n',
    );
  }, 300_000);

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
    expect(result.output).toContain(
      "0 skipped that the workspace doesn't list",
    );
    expect(result.output).toContain("outside-crate");
    expect(result.status, result.output).not.toBe(0);
  });

  it("passes when only the workspace's own crates are skipped and every other licence is allowed", () => {
    const result = runCheck("--manifest-path", checkedOutside);
    expect(result.status, result.output).toBe(0);
  });

  it("fails when a crate in the workspace folder sets publish = false and the workspace doesn't list it, though cargo makes it a member", () => {
    const result = runCheck("--manifest-path", skippedInside);
    expect(result.status, result.output).not.toBe(0);
    expect(result.output).toContain("inside-crate");
  });

  it("still skips a crate in the workspace folder that the workspace lists in its members", () => {
    const result = runCheck("--manifest-path", listedInside);
    expect(result.status, result.output).toBe(0);
  });

  it.each([
    [
      "a wildcard",
      "wildcard",
      '[workspace]\nmembers = ["ap*"]\nresolver = "3"\n',
    ],
    [
      "an inline table",
      "inline-table",
      'workspace = { members = ["app"], resolver = "3" }\n',
    ],
    [
      "dotted keys",
      "dotted-keys",
      'workspace.members = ["app"]\nworkspace.resolver = "3"\n',
    ],
    [
      "a quoted key",
      "quoted-key",
      '[workspace]\n"members" = ["app"]\nresolver = "3"\n',
    ],
  ])(
    "fails when the workspace manifest lists its members with %s, which the check doesn't read",
    (_way, name, workspaceManifest) => {
      const manifest = writeWorkspace(
        name,
        outsideCrate("MIT", ""),
        workspaceManifest,
      );
      const result = runCheck("--manifest-path", manifest);
      expect(result.status, result.output).not.toBe(0);
      expect(result.output).toContain("members");
    },
  );

  // cargo-deny also reads licence exceptions from these files. The sample's outside crate is GPL and publishable, so
  // cargo-deny rejects it unless such a file allows it.
  const ALLOWS_GPL =
    'exceptions = [{ allow = ["GPL-3.0-only"], crate = "outside-crate" }]\n';

  function writeExceptions(path: string): void {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, ALLOWS_GPL);
  }

  it.each([
    ["deny.exceptions.toml", "plain"],
    [".deny.exceptions.toml", "hidden"],
    [join(".cargo", "deny.exceptions.toml"), "cargo-folder"],
  ])(
    "fails when %s beside the workspace manifest adds licence exceptions",
    (file, name) => {
      const manifest = writeWorkspace(
        `exceptions-${name}`,
        outsideCrate("GPL-3.0-only", ""),
      );
      const exceptions = join(dirname(manifest), file);
      writeExceptions(exceptions);
      const result = runCheck("--manifest-path", manifest);
      expect(result.status, result.output).not.toBe(0);
      expect(result.output).toContain(exceptions);
    },
  );

  it("fails when such a file is beside the member manifest it is given, or in a folder above it in the workspace", () => {
    const manifest = writeWorkspace(
      "exceptions-member",
      outsideCrate("GPL-3.0-only", ""),
    );
    const member = join(dirname(manifest), "app", "Cargo.toml");
    for (const exceptions of [
      join(dirname(member), "deny.exceptions.toml"),
      join(dirname(manifest), "deny.exceptions.toml"),
    ]) {
      writeExceptions(exceptions);
      const result = runCheck("--manifest-path", member);
      expect(result.status, result.output).not.toBe(0);
      expect(result.output).toContain(exceptions);
      rmSync(exceptions);
    }
  });
});
