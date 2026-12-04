import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  coloursInConfig,
  coloursInCss,
  coloursInRust,
  coloursInScript,
  coloursInText,
} from "./colours.ts";
import { declarations } from "./css.ts";

describe("finding colour values in a style sheet", () => {
  it.each([
    ["a hex colour", "a { color: #121318 }", ["#121318"]],
    ["a short hex colour with alpha", "a { color: #fffa }", ["#fffa"]],
    [
      "a colour function",
      "a { box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3) }",
      ["rgba("],
    ],
    [
      "a colour mix and the colour in it",
      "a { color: color-mix(in srgb, var(--e6-iris), white) }",
      ["color-mix(", "white"],
    ],
    ["a named colour, in any case", "a { border: 1px solid Red }", ["Red"]],
    ["a system colour", "a { background: Canvas }", ["Canvas"]],
    [
      "an old system colour",
      "a { background: ButtonShadow }",
      ["ButtonShadow"],
    ],
    ["transparent", "a { background: transparent }", ["transparent"]],
    ["currentcolor", "a { fill: currentColor }", ["currentColor"]],
    [
      "one of WebKit's own colours",
      "a { color: -apple-system-label; outline-color: -webkit-focus-ring-color }",
      ["-apple-system-label", "-webkit-focus-ring-color"],
    ],
    [
      "a colour in a nested rule",
      "@media (min-width: 1px) { a { & b { color: navy } } }",
      ["navy"],
    ],
    [
      "a colour given as a fallback",
      "a { color: var(--e6-text-primary, #000) }",
      ["#000"],
    ],
  ])("finds %s", (_what, css, found) => {
    expect(coloursInCss(css)).toEqual(found);
  });

  it("finds nothing in selectors and comments, which draw no colour", () => {
    expect(
      coloursInCss("/* #ffffff red */ a.red, #fade { margin: 0 }"),
    ).toEqual([]);
  });

  it("finds nothing in the shared set's names, even those holding a colour's name, such as olive", () => {
    const names = declarations(
      readFileSync(new URL("../theme/values.css", import.meta.url), "utf8"),
    )
      .map((declaration) => declaration.property)
      .filter((property) => property.startsWith("--e6-"));
    expect(names).toContain("--e6-repository-olive-fill");
    const uses = names.map((name) => `  x: var(${name});`).join("\n");
    expect(coloursInCss(`a {\n${uses}\n}`)).toEqual([]);
  });
});

describe("finding colour values in TypeScript", () => {
  it.each([
    ["a string", 'const c = "#121318";', ["#121318"]],
    [
      "a piece of a template literal",
      "const c = `1px solid ${width} red`;",
      ["red"],
    ],
    [
      "a value in a style object",
      'const s = { background: "rgb(0 0 0)" };',
      ["rgb("],
    ],
    ["a JSX attribute", 'const e = <div color="red" />;', ["red"]],
    ["JSX text", "const e = <p>Canvas</p>;", ["Canvas"]],
  ])("finds %s", (_what, source, found) => {
    expect(coloursInScript(source, "example.tsx")).toEqual(found);
  });

  it("finds nothing in comments, names or the app's own strings", () => {
    const source = `// #ffffff white
      const red = 1;
      const white = red;
      const query = "(prefers-color-scheme: dark)";
      const name = <h1 className="dock-foot">E6 Code</h1>;`;
    expect(coloursInScript(source, "example.tsx")).toEqual([]);
  });
});

describe("finding colour values in Rust", () => {
  it.each([
    [
      "a colour made from numbers",
      "let c = Color(18, 19, 24, 255);",
      ["Color(18"],
    ],
    ["a hex colour in a string", 'let c = "#121318";', ["#121318"]],
    ["an AppKit colour", "let c = NSColor::systemRedColor();", ["NSColor"]],
    [
      "a colour function in a script",
      `eval("document.body.style.color = 'rgb(1 2 3)'");`,
      ["rgb("],
    ],
  ])("finds %s", (_what, source, found) => {
    expect(coloursInRust(source)).toEqual(found);
  });

  it("finds nothing in attributes, raw strings or menu titles", () => {
    const source = `#![allow(unused)]
      #[cfg(test)]
      let title = "Window";
      let text = r#"E6 Code"#;
      let colour = Color(red, green, blue, 255);`;
    expect(coloursInRust(source)).toEqual([]);
  });
});

describe("finding colour values in the app's settings", () => {
  it("finds a key that names a colour, whatever its value", () => {
    expect(
      coloursInConfig({
        app: { windows: [{ backgroundColor: [18, 19, 24, 255] }] },
      }),
    ).toEqual(["backgroundColor"]);
  });

  it("finds a colour in a string value", () => {
    expect(
      coloursInConfig({ app: { windows: [{ backgroundColor: "#121318" }] } }),
    ).toEqual(["backgroundColor", "#121318"]);
  });

  it("finds nothing in settings that draw no colour", () => {
    expect(
      coloursInConfig({
        productName: "E6 Code",
        app: { windows: [{ title: "E6 Code", width: 1280, visible: false }] },
      }),
    ).toEqual([]);
  });
});

describe("finding colour values in a page", () => {
  it("finds colours anywhere in the text", () => {
    expect(
      coloursInText(
        '<meta name="theme-color" content="#121318" /><body style="background: white">',
      ),
    ).toEqual(["#121318", "white"]);
  });
});
