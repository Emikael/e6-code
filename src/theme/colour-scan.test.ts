import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

import {
  coloursInConfig,
  coloursInCss,
  coloursInRust,
  coloursInScript,
  coloursInText,
} from "../test-support/colours.ts";
import { declarations } from "../test-support/css.ts";

// BD-002, criterion 2: no colour value is written in the app's code or styles outside the shared set
// (src/theme/values.css). Tests and their helpers draw nothing, and art files in assets/ are exempt.
const UI = new URL("../", import.meta.url);
const CORE = new URL("../../src-tauri/src/", import.meta.url);
const read = (folder: URL, file: string) =>
  readFileSync(new URL(file, folder), "utf8");

/** Every file under a folder, as a path relative to it. Files whose names start with a dot, such as .DS_Store, aren't the app's. */
function filesUnder(folder: URL): string[] {
  const root = fileURLToPath(folder);
  return readdirSync(root, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile() && !entry.name.startsWith("."))
    .map((entry) => relative(root, join(entry.parentPath, entry.name)))
    .sort();
}

const isExempt = (file: string) =>
  /\.test\.tsx?$/.test(file) ||
  file.startsWith("test-support/") ||
  file === "theme/values.css";
const uiFiles = filesUnder(UI).filter((file) => !isExempt(file));
const coreFiles = filesUnder(CORE);

function coloursInUiFile(file: string): string[] {
  const text = read(UI, file);
  if (file.endsWith(".css")) return coloursInCss(text);
  if (/\.tsx?$/.test(file)) return coloursInScript(text, file);
  throw new Error(`the colour scan doesn't read this kind of file: ${file}`);
}

describe("colour values outside the shared set", () => {
  it("reads the app's files, and only kinds of file it knows", () => {
    expect(uiFiles).toEqual(
      expect.arrayContaining(["main.tsx", "App.tsx", "styles.css"]),
    );
    expect(coreFiles).toContain("lib.rs");
    expect(
      uiFiles.filter((file) => !/\.(css|tsx?)$/.test(file)),
      "UI files the scan doesn't read",
    ).toEqual([]);
    expect(
      coreFiles.filter((file) => !file.endsWith(".rs")),
      "core files the scan doesn't read",
    ).toEqual([]);
  });

  it.each(uiFiles)("are not in src/%s", (file) => {
    expect(coloursInUiFile(file)).toEqual([]);
  });

  it.each(coreFiles)("are not in src-tauri/src/%s", (file) => {
    expect(coloursInRust(read(CORE, file))).toEqual([]);
  });

  it("are not in index.html", () => {
    expect(coloursInText(read(UI, "../index.html"))).toEqual([]);
  });

  it.each(["tauri.conf.json", "tauri.dev.conf.json"])(
    "are not in src-tauri/%s",
    (file) => {
      const config: unknown = JSON.parse(read(CORE, `../${file}`));
      expect(coloursInConfig(config)).toEqual([]);
    },
  );
});

describe("names from the shared set", () => {
  const shared = new Set(
    declarations(read(UI, "theme/values.css")).map(
      (declaration) => declaration.property,
    ),
  );

  it.each(uiFiles)(
    "are all declared in theme/values.css, in src/%s",
    (file) => {
      const used = read(UI, file).match(/--e6-[\w-]+/g) ?? [];
      expect(used.filter((name) => !shared.has(name))).toEqual([]);
    },
  );
});
