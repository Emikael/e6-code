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
 * The values of every declaration in a style sheet, at any nesting level: "Canvas" for `background-color: Canvas;`.
 * Reads the sheet one character at a time. Comments are dropped. Quoted text, with its escapes, and text in brackets
 * are kept whole. The rest is cut at each brace and semicolon. A piece that ends where a block opens is a selector or
 * an at-rule. Any other piece that starts with @ is an at-rule that ends at a semicolon, such as @import or @layer, and
 * the text after its name is read as a value, so it is checked too. Any other piece is a declaration, and its value is
 * what follows its first colon outside quoted text and brackets. So that no part of the sheet goes unchecked, it
 * throws on text it can't read this way: an unclosed comment, quote, bracket or block, a line break (line feed,
 * carriage return or form feed) in quoted text, a closing bracket or brace without its opening one, an escape outside
 * quoted text, a url( whose address isn't quoted, as CSS reads comment marks and quotes there as part of the address,
 * a custom property (--name:) whose value holds a block, which CSS reads as a declaration and not as a selector, or a
 * piece that isn't a declaration.
 */
function declarationValues(css: string): string[] {
  const values: string[] = [];
  const closers: string[] = [];
  let blocks = 0;
  let piece = "";
  let colon = -1;
  // After url(, CSS reads the address by its own rules unless CSS white space and then a quote come first.
  const quotedAddress = /[ \t\n\r\f]*["']/y;

  function refuse(what: string, at: number): never {
    throw new Error(`can't read the style sheet at character ${at}: ${what}`);
  }
  function endPiece(at: number, opensBlock: boolean): void {
    if (
      opensBlock &&
      colon !== -1 &&
      piece.slice(0, colon).trim().startsWith("--")
    ) {
      refuse(`"${piece.trim()}" is a custom property holding a block`, at);
    }
    const text = piece.trim();
    if (!opensBlock && text.startsWith("@")) {
      values.push(text.replace(/^@[\w-]*/, "").trim());
    } else if (!opensBlock && text !== "") {
      if (colon === -1) refuse(`"${text}" isn't a declaration`, at);
      values.push(piece.slice(colon + 1).trim());
    }
    piece = "";
    colon = -1;
  }

  for (let at = 0; at < css.length; at++) {
    const char = css.charAt(at);
    if (css.startsWith("/*", at)) {
      const end = css.indexOf("*/", at + 2);
      if (end === -1) refuse("an unclosed comment", at);
      piece += " ";
      at = end + 1;
    } else if (char === '"' || char === "'") {
      let end = at + 1;
      for (; css.charAt(end) !== char; end++) {
        if (end >= css.length) refuse("unclosed quoted text", at);
        if (/[\n\r\f]/.test(css.charAt(end)))
          refuse("a line break in quoted text", end);
        if (css.charAt(end) === "\\") end++;
      }
      piece += css.slice(at, end + 1);
      at = end;
    } else if (char === "\\") {
      refuse("an escape outside quoted text", at);
    } else if (char === "(" || char === "[") {
      quotedAddress.lastIndex = at + 1;
      if (char === "(" && /url$/i.test(piece) && !quotedAddress.test(css)) {
        refuse("a url( whose address isn't quoted", at);
      }
      closers.push(char === "(" ? ")" : "]");
      piece += char;
    } else if (char === ")" || char === "]") {
      if (closers.pop() !== char)
        refuse(`a "${char}" without its opening one`, at);
      piece += char;
    } else if (closers.length > 0) {
      piece += char;
    } else if (char === "{") {
      endPiece(at, true);
      blocks += 1;
    } else if (char === "}") {
      if (blocks === 0) refuse("a closing brace without its block", at);
      endPiece(at, false);
      blocks -= 1;
    } else if (char === ";") {
      endPiece(at, false);
    } else {
      if (char === ":" && colon === -1) colon = piece.length;
      piece += char;
    }
  }
  if (closers.length > 0) refuse("an unclosed bracket", css.length);
  if (blocks > 0) refuse("an unclosed block", css.length);
  endPiece(css.length, false);
  return values;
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

describe("page", () => {
  it("is titled E6 Code", () => {
    expect(read("../index.html")).toContain("<title>E6 Code</title>");
  });
});
