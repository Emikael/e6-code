import {
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { isMain } from "./is-main.ts";

let folder: string;
let program: string;
let url: string;

beforeEach(() => {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "is-main-")));
  program = join(folder, "program.ts");
  writeFileSync(program, "");
  url = pathToFileURL(program).href;
});

afterEach(() => {
  rmSync(folder, { recursive: true, force: true });
});

describe("isMain", () => {
  it("follows import.meta.main when Node sets it", () => {
    const other = join(folder, "other.ts");
    writeFileSync(other, "");
    expect(isMain({ main: true, url }, other)).toBe(true);
    expect(isMain({ main: false, url }, program)).toBe(false);
  });

  describe("when Node leaves import.meta.main unset", () => {
    it("is true for the file Node was started with", () => {
      expect(isMain({ url }, program)).toBe(true);
    });

    it("is true when Node was started through a link to the file", () => {
      const link = join(folder, "link.ts");
      symlinkSync(program, link);
      expect(isMain({ url }, link)).toBe(true);
    });

    it("is false when Node was started with another file", () => {
      const other = join(folder, "other.ts");
      writeFileSync(other, "");
      expect(isMain({ url }, other)).toBe(false);
    });

    it("throws when Node was started with no file", () => {
      expect(() => isMain({ url }, undefined)).toThrow(/can't tell/);
    });

    it("throws when the start file can't be found", () => {
      expect(() => isMain({ url }, join(folder, "gone.ts"))).toThrow(
        /can't tell/,
      );
    });
  });
});

describe("the scripts", () => {
  it("leave the choice to isMain, so a check still runs where Node leaves import.meta.main unset", () => {
    const scripts = readdirSync(import.meta.dirname).filter(
      (name) =>
        name.endsWith(".ts") &&
        !name.endsWith(".test.ts") &&
        name !== "is-main.ts",
    );
    const readers = scripts.filter((name) =>
      readFileSync(join(import.meta.dirname, name), "utf8").includes(
        "import.meta.main",
      ),
    );
    expect(readers).toEqual([]);
  });
});
