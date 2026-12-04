// Finds colour values written in the app's files, for the test that keeps every colour in the shared set
// (BD-002, criterion 2). The app never imports this file.
import ts from "typescript";

import { declarations, NAMED_COLOURS } from "./css.ts";

// CSS Color Module Level 4's system colours.
const SYSTEM_COLOURS = `AccentColor AccentColorText ActiveText ButtonBorder ButtonFace ButtonText Canvas CanvasText Field
  FieldText GrayText Highlight HighlightText LinkText Mark MarkText SelectedItem SelectedItemText VisitedText`;
// The old system colours that browsers still accept. Words such as Background, Menu and Window are plain words in
// text and property names, so they count as colours only in a style sheet's values.
const OLD_SYSTEM_COLOURS = `ActiveBorder ActiveCaption AppWorkspace Background ButtonHighlight ButtonShadow CaptionText
  InactiveBorder InactiveCaption InactiveCaptionText InfoBackground InfoText Menu MenuText Scrollbar ThreeDDarkShadow
  ThreeDFace ThreeDHighlight ThreeDLightShadow ThreeDShadow Window WindowFrame WindowText`;
const lowerWords = (words: string) => words.toLowerCase().split(/\s+/);

// The words that CSS reads as a colour, in lower case: the named colours, transparent, currentcolor, the system
// colours, and WebKit's own colours. Any word starting with -apple-system- counts too.
const COLOUR_WORDS: ReadonlySet<string> = new Set([
  ...NAMED_COLOURS,
  "transparent",
  "currentcolor",
  ...lowerWords(SYSTEM_COLOURS),
  "-webkit-focus-ring-color",
  "-webkit-link",
  "-webkit-activelink",
  "-webkit-text",
]);
const CSS_COLOUR_WORDS: ReadonlySet<string> = new Set([
  ...COLOUR_WORDS,
  ...lowerWords(OLD_SYSTEM_COLOURS),
]);

// A hex colour has 3, 4, 6 or 8 digits and isn't part of a longer name.
const HEX = String.raw`#(?:[\da-fA-F]{8}|[\da-fA-F]{6}|[\da-fA-F]{3,4})(?![\w-])`;
// The colour functions, as CSS writes them, in lower case. Text matching ignores case; Rust matching doesn't.
const FUNCTION = String.raw`(?<![\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix|light-dark|device-cmyk|contrast-color)\s*\(`;
// A whole CSS name, with its hyphens, so --e6-repository-olive-fill is one name and not "olive".
const WORD = String.raw`[a-z_-][\w-]*`;

/** The colour values in a piece of text, in the order written: hex colours, colour functions and colour words. */
export function coloursInText(
  text: string,
  words: ReadonlySet<string> = COLOUR_WORDS,
): string[] {
  const found: string[] = [];
  for (const match of text.matchAll(
    new RegExp(`(${HEX})|(${FUNCTION})|(${WORD})`, "gi"),
  )) {
    const [whole, hex, colourFunction] = match;
    const lower = whole.toLowerCase();
    if (
      hex !== undefined ||
      colourFunction !== undefined ||
      words.has(lower) ||
      lower.startsWith("-apple-system-")
    ) {
      found.push(whole);
    }
  }
  return found;
}

/** The colour values in a style sheet's declarations. Selectors and comments draw no colour, so they aren't read. */
export function coloursInCss(css: string): string[] {
  return declarations(css).flatMap((declaration) =>
    coloursInText(declaration.value, CSS_COLOUR_WORDS),
  );
}

/**
 * The colour values in TypeScript: in its strings, template literals and JSX text, including JSX attributes.
 * Comments and names draw no colour, so they aren't read.
 */
export function coloursInScript(source: string, fileName: string): string[] {
  const file = ts.createSourceFile(
    fileName,
    source,
    ts.ScriptTarget.Latest,
    false,
    fileName.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS,
  );
  const found: string[] = [];
  const visit = (node: ts.Node): void => {
    if (
      ts.isStringLiteralLike(node) ||
      ts.isTemplateLiteralToken(node) ||
      ts.isJsxText(node)
    ) {
      found.push(...coloursInText(node.text));
    }
    ts.forEachChild(node, visit);
  };
  visit(file);
  return found;
}

/**
 * The colour values in Rust source: hex colours and colour functions anywhere in it, a Color made from numbers, and
 * any NSColor. Colour words aren't looked for, as Rust's own text, such as the Window menu's title, uses them too.
 */
export function coloursInRust(source: string): string[] {
  const pattern = new RegExp(
    `${HEX}|${FUNCTION}|\\bColor\\s*\\(\\s*\\d+|\\bNSColor\\b`,
    "g",
  );
  return [...source.matchAll(pattern)].map(([whole]) => whole);
}

/** The colour values in parsed settings: every key that names a colour, and the colours in every string value. */
export function coloursInConfig(value: unknown): string[] {
  if (typeof value === "string") return coloursInText(value);
  if (Array.isArray(value)) return value.flatMap(coloursInConfig);
  if (value !== null && typeof value === "object") {
    return Object.entries(value).flatMap(([key, item]) => [
      ...(/colou?r/i.test(key) ? [key] : []),
      ...coloursInConfig(item),
    ]);
  }
  return [];
}
