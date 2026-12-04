// Reads style sheets for the tests. The app never imports this file.

// The 148 named colours of CSS Color Module Level 4. System colours such as Canvas aren't among them.
export const NAMED_COLOURS = new Set(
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

/** One declaration of a style sheet, with the blocks it sits in. */
export interface Declaration {
  /**
   * The selector or at-rule that opens each block around the declaration, outermost first, with each run of white
   * space folded to one space: `["@media (prefers-reduced-motion: reduce)", "::view-transition-old(root)"]`.
   */
  blocks: string[];
  /** The property's name, or the name of an at-rule that ends at a semicolon, with its @: "color", "@import". */
  property: string;
  /** The text after the colon, or after the at-rule's name: "Canvas" for `background-color: Canvas;`. */
  value: string;
}

/** The values of every declaration in a style sheet, at any nesting level. See declarations. */
export function declarationValues(css: string): string[] {
  return declarations(css).map((declaration) => declaration.value);
}

/**
 * Every declaration in a style sheet, at any nesting level, in the order written.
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
export function declarations(css: string): Declaration[] {
  const found: Declaration[] = [];
  const closers: string[] = [];
  const blocks: string[] = [];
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
    const around = [...blocks];
    if (opensBlock) {
      blocks.push(text.replace(/\s+/g, " "));
    } else if (text.startsWith("@")) {
      const name = /^@[\w-]*/.exec(text)?.[0] ?? "@";
      const value = text.slice(name.length).trim();
      found.push({ blocks: around, property: name, value });
    } else if (text !== "") {
      if (colon === -1) refuse(`"${text}" isn't a declaration`, at);
      const property = piece.slice(0, colon).trim();
      const value = piece.slice(colon + 1).trim();
      found.push({ blocks: around, property, value });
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
    } else if (char === "}") {
      if (blocks.length === 0) refuse("a closing brace without its block", at);
      endPiece(at, false);
      blocks.pop();
    } else if (char === ";") {
      endPiece(at, false);
    } else {
      if (char === ":" && colon === -1) colon = piece.length;
      piece += char;
    }
  }
  if (closers.length > 0) refuse("an unclosed bracket", css.length);
  if (blocks.length > 0) refuse("an unclosed block", css.length);
  endPiece(css.length, false);
  return found;
}
