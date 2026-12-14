import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

// BD-002, criterion 3, and the clean-room rules: art is copied unchanged from docs/design/art/ into assets/, at the
// same path, and only files listed in docs/design/art/SHA256SUMS go there.
const ASSETS = fileURLToPath(new URL("../assets/", import.meta.url));
const SUMS = new URL("../docs/design/art/SHA256SUMS", import.meta.url);

const listed = new Map(
  readFileSync(SUMS, "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => {
      const match = /^([0-9a-f]{64}) {2}(\S.*)$/.exec(line);
      if (!match)
        throw new Error(`can't read this line of SHA256SUMS: ${line}`);
      return [match[2] ?? "", match[1] ?? ""] as const;
    }),
);

const files = readdirSync(ASSETS, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile() && entry.name !== ".DS_Store")
  .map((entry) => relative(ASSETS, join(entry.parentPath, entry.name)))
  .sort();

const sha256 = (file: string) =>
  createHash("sha256")
    .update(readFileSync(join(ASSETS, file)))
    .digest("hex");

describe("the art in assets/", () => {
  it("holds the files the app uses: the Loop in light and dark, and the app icon", () => {
    expect(files).toEqual(
      expect.arrayContaining([
        "loop/loop-mark.svg",
        "loop/loop-mark-on-dark.svg",
        "tauri-icons/icon.icns",
        "tauri-icons/icon.png",
      ]),
    );
  });

  // BD-010, "The face": the Visor parts the looks of design §5.1 use. The happy face, the resting mood file and the
  // sheet aren't drawn: resting shows the look's own face.
  it("holds the Visor parts the eight looks use", () => {
    const heads = [
      "arch",
      "bubble",
      "circle",
      "hex",
      "oct",
      "pill",
      "shield",
      "tile",
    ];
    expect(files.filter((file) => file.startsWith("visor/"))).toEqual(
      [
        ...["antenna", "earmuffs", "ears", "tuft"].map(
          (name) => `visor/accessories/${name}.svg`,
        ),
        ...[
          "attentive",
          "curious",
          "excited",
          "neutral",
          "proud",
          "shy",
          "surprised",
        ].map((name) => `visor/faces/${name}.svg`),
        ...["asking", "blocked", "finished", "running"].map(
          (name) => `visor/moods/${name}.svg`,
        ),
        ...heads.map((name) => `visor/shapes/${name}.svg`),
        ...heads.map((name) => `visor/small/${name}.svg`),
      ].sort(),
    );
  });

  it.each(files)("has the SHA-256 listed for it in SHA256SUMS: %s", (file) => {
    expect(listed.has(file), `${file} isn't listed in SHA256SUMS`).toBe(true);
    expect(sha256(file)).toBe(listed.get(file));
  });
});
