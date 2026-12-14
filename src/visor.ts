// BD-010, "The face": the colours of a Visor face, from design §5.1 and the rules in design/art/visor/colours.json.
// Colours are worked out in OKLCH and brought into sRGB by lowering chroma, as §5.1 says; the maths is Björn
// Ottosson's OKLab, as CSS Color 4 gives it.

/** What an agent is doing, which picks the drawing on its visor. */
export type Mood = "resting" | "running" | "asking" | "blocked" | "finished";

/** The colour of each part of a face, as #rrggbb. */
export interface Parts {
  readonly head: string;
  readonly accessory: string;
  readonly shade: string;
  readonly visor: string;
  readonly visorEdge: string;
  readonly smallVisor: string;
}

interface Lch {
  readonly l: number;
  readonly c: number;
  readonly h: number;
}

type Rgb = readonly [number, number, number];

const toLinear = (value: number) =>
  value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
const fromLinear = (value: number) =>
  value <= 0.0031308 ? 12.92 * value : 1.055 * value ** (1 / 2.4) - 0.055;

/** Linear sRGB of an OKLCH colour; channels outside 0 to 1 are out of gamut. */
function linear({ l, c, h }: Lch): Rgb {
  const a = c * Math.cos((h * Math.PI) / 180);
  const b = c * Math.sin((h * Math.PI) / 180);
  const lms = [
    l + 0.3963377774 * a + 0.2158037573 * b,
    l - 0.1055613458 * a - 0.0638541728 * b,
    l - 0.0894841775 * a - 1.291485548 * b,
  ].map((value) => value ** 3) as unknown as Rgb;
  const [x, y, z] = lms;
  return [
    4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
    -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
    -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z,
  ];
}

const GAMUT_SLACK = 1e-6;
const inGamut = (rgb: Rgb) =>
  rgb.every((value) => value >= -GAMUT_SLACK && value <= 1 + GAMUT_SLACK);

/** An OKLCH colour as #rrggbb, with its chroma lowered until it fits in sRGB. */
function hex(colour: Lch): string {
  let rgb = linear(colour);
  if (!inGamut(rgb)) {
    let low = 0;
    let high = colour.c;
    for (let step = 0; step < 40; step += 1) {
      const middle = (low + high) / 2;
      if (inGamut(linear({ ...colour, c: middle }))) low = middle;
      else high = middle;
    }
    rgb = linear({ ...colour, c: low });
  }
  return `#${rgb
    .map((value) =>
      Math.round(Math.min(1, Math.max(0, fromLinear(value))) * 255)
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** The OKLCH of a #rrggbb colour. */
function lch(colour: string): Lch {
  const [r, g, b] = [1, 3, 5].map((at) =>
    toLinear(Number.parseInt(colour.slice(at, at + 2), 16) / 255),
  ) as unknown as Rgb;
  const [x, y, z] = [
    0.4122214708 * r + 0.5363026619 * g + 0.0514459929 * b,
    0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b,
    0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b,
  ].map(Math.cbrt) as unknown as Rgb;
  const l = 0.2104542553 * x + 0.793617785 * y - 0.0040720468 * z;
  const a = 1.9779984951 * x - 2.428592205 * y + 0.4505937099 * z;
  const bb = 0.0259040371 * x + 0.7827717662 * y - 0.808675766 * z;
  return {
    l,
    c: Math.hypot(a, bb),
    h: ((Math.atan2(bb, a) * 180) / Math.PI + 360) % 360,
  };
}

/** The hue of a look's colour, such as 250 for "hue-250". */
function hueOf(colour: string): number {
  const hue = /^hue-(\d+)$/.exec(colour)?.[1];
  if (hue === undefined) throw new Error(`not a look's colour: ${colour}`);
  return Number(hue);
}

/** colours.json, automatic_rule: the OKLCH of an automatic hue. */
function automatic(hue: number): Lch {
  if (hue >= 70 && hue <= 115) return { l: 0.8, c: 0.13, h: hue };
  return { l: hue >= 230 && hue <= 260 ? 0.66 : 0.72, c: 0.14, h: hue };
}

/** The head colour of a look's colour, such as "hue-250". */
export function headColour(colour: string): string {
  return hex(automatic(hueOf(colour)));
}

/** The part colours for a head colour (design §5.1, "Part colours"). */
export function partColours(head: string): Parts {
  const { l, c, h } = lch(head);
  return {
    head,
    accessory: hex({ l: Math.max(l - 0.16, 0.45), c: c * 0.95, h }),
    shade: hex({ l: l - 0.22, c, h }),
    visor: hex({ l: 0.975, c: c * 0.12, h }),
    visorEdge: hex({ l: 0.86, c: c * 0.35, h }),
    smallVisor: hex({ l: 0.94, c: c * 0.3, h }),
  };
}

/** colours.json, name_rule: a name drawn in a look's colour, in each appearance. */
export function nameColours(colour: string): {
  dark: string;
  light: string;
} {
  const { l, c, h } = automatic(hueOf(colour));
  return {
    dark: hex({ l: Math.max(l, 0.72), c, h }),
    light: hex({ l: Math.min(l, 0.48), c, h }),
  };
}
