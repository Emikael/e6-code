import { describe, expect, it } from "vitest";

import { declarations, declarationValues, NAMED_COLOURS } from "./css.ts";

describe("the style sheet reader", () => {
  it("reads the declaration values, not the selectors or comments, for the colour checks", () => {
    expect(NAMED_COLOURS.size).toBe(148);
    expect(
      declarationValues(
        "/* red */ a:hover { color: CanvasText; border: 1px solid white }",
      ),
    ).toEqual(["CanvasText", "1px solid white"]);
  });

  it("reads declarations at every nesting level, before and after a nested rule", () => {
    expect(
      declarationValues(
        "main { color: red; & p:hover { background: #ff0000; } border: 0 }",
      ),
    ).toEqual(["red", "#ff0000", "0"]);
    expect(
      declarationValues(
        "@media (min-width: 1px) { a { color: CanvasText } @supports (color: Canvas) { b { color: blue } } }",
      ),
    ).toEqual(["CanvasText", "blue"]);
  });

  it("reads an at-rule that ends at a semicolon, and checks its text like a value", () => {
    expect(
      declarationValues(
        '@layer base, app; @import url("./x.css"); a { color: CanvasText }',
      ),
    ).toEqual(["base, app", 'url("./x.css")', "CanvasText"]);
    expect(declarationValues("a { @apply red; }")).toEqual(["red"]);
  });

  it("keeps quoted text and brackets whole, so a colour inside url() stays in its value", () => {
    const image = `url("data:image/svg+xml;utf8,<svg fill='#ff0000'/>")`;
    expect(
      declarationValues(`a { background: ${image}; color: CanvasText }`),
    ).toEqual([image, "CanvasText"]);
  });

  it("does not end a bracket at a closing bracket inside quoted text", () => {
    const image = `url("data:image/svg+xml;utf8,<svg><text>a)b;c</text><rect fill='#ff0000'/></svg>")`;
    expect(
      declarationValues(`a { background: ${image}; color: CanvasText }`),
    ).toEqual([image, "CanvasText"]);
  });

  // String.raw keeps the backslash of \" in the sheets below.
  it.each([
    [`a { content: "/*"; color: red } /* end */`, ['"/*"', "red"]],
    [
      String.raw`a { background: #ff0000 url("a\"b") }`,
      [String.raw`#ff0000 url("a\"b")`],
    ],
    [String.raw`a { font: #ff0000 "a\"b" }`, [String.raw`#ff0000 "a\"b"`]],
    [`a { background: url( "/*" ); color: red }`, ['url( "/*" )', "red"]],
  ])(
    "reads quoted text whole, with its escapes and any comment marks inside it: %s",
    (sheet, values) => {
      expect(declarationValues(sheet)).toEqual(values);
    },
  );

  it.each([
    ["an unclosed comment", "a { color: CanvasText } /* red"],
    // No block, so only the quoted text is left open.
    ["unclosed quoted text", 'content: "red'],
    ["a line break in quoted text", 'a { content: "a\nred" }'],
    // CSS ends quoted text at a carriage return or form feed too, so the rest of the line is read as rules.
    [
      "a carriage return in quoted text",
      'a[x="\r] { } b { color: red } c[y="] { }',
    ],
    ["a form feed in quoted text", 'a[x="\f] { } b { color: red } c[y="] { }'],
    // In url( without a quote, CSS reads comment marks and quotes as part of the address, up to the next ")".
    [
      "comment marks in an unquoted url()",
      "a { background: url(/*); color: red; background: url(*/) }",
    ],
    [
      "a quote in an unquoted URL()",
      '@media URL(x") { } a { color: red } @media URL(") { }',
    ],
    // No block, so only the bracket is left open.
    ["an unclosed bracket", "width: calc(1px"],
    ["a closing bracket without its opening one", "a { color: red) }"],
    ["an unclosed block", "a { color: red"],
    [
      "a closing brace without its block",
      "a { color: Canvas } } b { color: red }",
    ],
    // \72 is an escaped "r", so this reads "color: red".
    ["an escape outside quoted text", String.raw`a { color: \72 ed }`],
    ["text that isn't a declaration", "a { red }"],
    // A custom property's value may hold a block, so CSS reads this as --x with the value "red { }".
    ["a custom property with a block in its value", "a { --x: red { } }"],
  ])(
    "refuses a sheet with %s, instead of skipping part of it",
    (_what, sheet) => {
      expect(() => declarationValues(sheet)).toThrow();
    },
  );
});

describe("the style sheet reader's declarations", () => {
  it("gives each declaration its property and the blocks around it, outermost first", () => {
    const sheet = `:root[data-appearance="dark"] { --e6-bg-base: #121318; }
      @media (prefers-reduced-motion: reduce) {
        ::view-transition-old(root) { animation: none }
      }
      a { color: red }`;
    expect(declarations(sheet)).toEqual([
      {
        blocks: [':root[data-appearance="dark"]'],
        property: "--e6-bg-base",
        value: "#121318",
      },
      {
        blocks: [
          "@media (prefers-reduced-motion: reduce)",
          "::view-transition-old(root)",
        ],
        property: "animation",
        value: "none",
      },
      { blocks: ["a"], property: "color", value: "red" },
    ]);
  });

  it("writes a block's selector with its white space folded to single spaces", () => {
    expect(declarations("html,\n  body  >  p { margin: 0 }")).toEqual([
      { blocks: ["html, body > p"], property: "margin", value: "0" },
    ]);
  });

  it("names an at-rule that ends at a semicolon by its name, and gives its text as the value", () => {
    expect(declarations("@layer base, app; a { @apply red; }")).toEqual([
      { blocks: [], property: "@layer", value: "base, app" },
      { blocks: ["a"], property: "@apply", value: "red" },
    ]);
  });
});
