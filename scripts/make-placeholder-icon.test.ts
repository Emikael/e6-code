// BD-000's build makes a macOS app bundle, which takes its icon from src-tauri/icons/. `pnpm tauri icon` makes those
// files from a square PNG with transparency. These tests run the placeholder script and give its output to the same
// tools: macOS's `sips` to read the picture's size and channels, and Tauri's icon command.
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const repoRoot = join(import.meta.dirname, "..");
const iconScript = join(repoRoot, "scripts", "make-placeholder-icon.ts");

function runIconScript(args: string[], cwd: string) {
  return spawnSync(process.execPath, [iconScript, ...args], {
    cwd,
    encoding: "utf8",
  });
}

/** Reads properties such as `pixelWidth` of a picture with `sips`, as text. */
function pictureProperties(file: string, names: string[]) {
  const sips = spawnSync(
    "sips",
    [...names.flatMap((name) => ["-g", name]), file],
    { encoding: "utf8" },
  );
  expect(sips.status, sips.stderr).toBe(0);
  return Object.fromEntries(
    [...sips.stdout.matchAll(/^ +(\w+): (.*)$/gm)].map(([, name, value]) => [
      name,
      value,
    ]),
  );
}

const sameBytes = (a: string, b: string) =>
  readFileSync(a).equals(readFileSync(b));

describe("the placeholder app icon", { timeout: 60_000 }, () => {
  let workDir: string;
  let picture: string;
  let run: ReturnType<typeof runIconScript>;

  beforeAll(() => {
    workDir = mkdtempSync(join(tmpdir(), "app-icon-"));
    picture = join(workDir, "placeholder.png");
    run = runIconScript([picture], workDir);
  });

  afterAll(() => {
    rmSync(workDir, { recursive: true, force: true });
  });

  it("is written to the path the script is given", () => {
    expect(run.status, run.stderr).toBe(0);
    expect(existsSync(picture)).toBe(true);
  });

  it("is a 1024-pixel square PNG with an alpha channel", () => {
    expect(
      pictureProperties(picture, [
        "format",
        "pixelWidth",
        "pixelHeight",
        "hasAlpha",
      ]),
    ).toEqual({
      format: "png",
      pixelWidth: "1024",
      pixelHeight: "1024",
      hasAlpha: "yes",
    });
  });

  it("is the committed assets/icon-placeholder.png", () => {
    expect(
      sameBytes(picture, join(repoRoot, "assets", "icon-placeholder.png")),
    ).toBe(true);
  });

  it("is turned by `tauri icon` into the two files the bundle lists, as committed", () => {
    const icons = join(workDir, "icons");
    const tauri = spawnSync(
      "pnpm",
      ["exec", "tauri", "icon", picture, "--output", icons],
      { cwd: repoRoot, encoding: "utf8" },
    );
    expect(tauri.status, tauri.stdout + tauri.stderr).toBe(0);
    // The .icns file differs from run to run, so only the PNG is compared.
    expect(existsSync(join(icons, "icon.icns"))).toBe(true);
    expect(
      sameBytes(
        join(icons, "icon.png"),
        join(repoRoot, "src-tauri", "icons", "icon.png"),
      ),
    ).toBe(true);
  });

  it("is not written unless the script gets exactly one output path", () => {
    const tries: string[][] = [
      [],
      ["first.png", "second.png"],
      ["--side", "64", "first.png"],
    ];
    for (const args of tries) {
      const refused = runIconScript(args, workDir);
      expect(refused.status, args.join(" ")).toBe(2);
      expect(refused.stderr).toContain("one output path");
    }
    expect(existsSync(join(workDir, "first.png"))).toBe(false);
  });
});
