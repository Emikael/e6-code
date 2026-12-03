import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

// The 148 named colours of CSS Color Module Level 4. System colours such as Canvas aren't among them.
const NAMED_COLOURS = new Set(
  `aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood
  cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray
  darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen
  darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue
  firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew
  hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan
  lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue lightslategray
  lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine mediumblue
  mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise mediumvioletred
  midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid
  palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple
  rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue
  slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow
  yellowgreen`.split(/\s+/),
);

/**
 * The values of every declaration in a style sheet, at any nesting level, comments removed: "Canvas" for
 * `background-color: Canvas;`. The sheet is cut at each brace and semicolon outside quoted text and brackets. A piece
 * that ends where a block opens is a selector or an at-rule; any other piece with a colon is a declaration.
 */
function declarationValues(css: string): string[] {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const quoted = `"[^"]*"|'[^']*'`;
  const bracketed = `\\((?:${quoted}|[^)"'])*\\)`;
  const pieces = new RegExp(
    `((?:${quoted}|${bracketed}|[^{};"'(])*)([{};]|$)`,
    "g",
  );
  return [...code.matchAll(pieces)].flatMap(([, piece = "", end]) => {
    const colon = piece.indexOf(":");
    return end === "{" || colon === -1 ? [] : [piece.slice(colon + 1).trim()];
  });
}

describe("system appearance", () => {
  const css = read("./styles.css");
  const html = read("../index.html");

  it("lets the page follow the system's light or dark setting", () => {
    expect(css).toMatch(/color-scheme:\s*light dark;/);
    expect(html).toContain('<meta name="color-scheme" content="light dark" />');
  });

  it("draws with the system's own colours, so they change with the setting", () => {
    expect(css).toMatch(/background-color:\s*Canvas;/);
    expect(css).toMatch(/color:\s*CanvasText;/);
  });

  it("sets no fixed colours of its own", () => {
    const values = declarationValues(css);
    expect(values).toContain("Canvas");
    for (const value of values) {
      expect(value).not.toMatch(
        /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix)\(/i,
      );
      const named = (value.toLowerCase().match(/[a-z]+/g) ?? []).filter(
        (word) => NAMED_COLOURS.has(word),
      );
      expect(named, `named colour in "${value}"`).toEqual([]);
    }
  });

  it("reads the declaration values, not the selectors or comments, for the check above", () => {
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
  ])(
    "reads quoted text whole, with its escapes and any comment marks inside it: %s",
    (sheet, values) => {
      expect(declarationValues(sheet)).toEqual(values);
    },
  );

  it.each([
    ["an unclosed comment", "a { color: CanvasText } /* red"],
    ["unclosed quoted text", 'a { content: "red }'],
    ["a line break in quoted text", 'a { content: "a\nred" }'],
    ["an unclosed bracket", "a { background: url(red }"],
    ["a closing bracket without its opening one", "a { color: red) }"],
    ["an unclosed block", "a { color: red"],
    [
      "a closing brace without its block",
      "a { color: Canvas } } b { color: red }",
    ],
    // \72 is an escaped "r", so this reads "color: red".
    ["an escape outside quoted text", String.raw`a { color: \72 ed }`],
    ["text that isn't a declaration", "a { red }"],
  ])(
    "refuses a sheet with %s, instead of skipping part of it",
    (_what, sheet) => {
      expect(() => declarationValues(sheet)).toThrow();
    },
  );
});

describe("page", () => {
  it("is titled E6 Code", () => {
    expect(read("../index.html")).toContain("<title>E6 Code</title>");
  });
});
