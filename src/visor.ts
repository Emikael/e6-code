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

type Matrix = readonly [Rgb, Rgb, Rgb];

const times = (matrix: Matrix, [x, y, z]: Rgb): Rgb =>
  matrix.map(([a, b, c]) => a * x + b * y + c * z) as unknown as Rgb;

// CSS Color 4's matrices, through CIE XYZ (D65). They give every value of §5.1's part colour table exactly; the
// shorter linear-sRGB-to-LMS matrices are 1/255 off on two of them.
const SRGB_TO_XYZ: Matrix = [
  [506752 / 1228815, 87881 / 245763, 12673 / 70218],
  [87098 / 409605, 175762 / 245763, 12673 / 175545],
  [7918 / 409605, 87881 / 737289, 1001167 / 1053270],
];
const XYZ_TO_SRGB: Matrix = [
  [12831 / 3959, -329 / 214, -1974 / 3959],
  [-851781 / 878810, 1648619 / 878810, 36519 / 878810],
  [705 / 12673, -2585 / 12673, 705 / 667],
];
const XYZ_TO_LMS: Matrix = [
  [0.819022437996703, 0.3619062600528904, -0.1288737815209879],
  [0.0329836539323885, 0.9292868615863434, 0.0361446663506424],
  [0.0481771893596242, 0.2642395317527308, 0.6335478284694309],
];
const LMS_TO_XYZ: Matrix = [
  [1.2268798758459243, -0.5578149944602171, 0.2813910456659647],
  [-0.0405757452148008, 1.112286803280317, -0.0717110580655164],
  [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816],
];
const LMS_TO_OKLAB: Matrix = [
  [0.210454268309314, 0.7936177747023054, -0.0040720430116193],
  [1.9779985324311684, -2.4285922420485799, 0.450593709617411],
  [0.0259040424655478, 0.7827717124575296, -0.8086757549230774],
];
const OKLAB_TO_LMS: Matrix = [
  [1, 0.3963377773761749, 0.2158037573099136],
  [1, -0.1055613458156586, -0.0638541728258133],
  [1, -0.0894841775298119, -1.2914855480194092],
];

/** Linear sRGB of an OKLCH colour; channels outside 0 to 1 are out of gamut. */
function linear({ l, c, h }: Lch): Rgb {
  const lab: Rgb = [
    l,
    c * Math.cos((h * Math.PI) / 180),
    c * Math.sin((h * Math.PI) / 180),
  ];
  const lms = times(OKLAB_TO_LMS, lab).map(
    (value) => value ** 3,
  ) as unknown as Rgb;
  return times(XYZ_TO_SRGB, times(LMS_TO_XYZ, lms));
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

/** A channel after the sRGB transfer curve, applied to a negative value's size with its sign kept. */
const encoded = (value: number) =>
  Math.sign(value) * fromLinear(Math.abs(value));

const PART_SLACK = 0.0005;
const PART_STEP = 0.002;

/** A part's colour as #rrggbb (design §5.1, "Part colours"): chroma lowered in steps of 0.002 until it fits. */
function partHex({ l, c, h }: Lch): string {
  let chroma = c;
  let rgb = linear({ l, c: chroma, h }).map(encoded);
  const fits = (channels: number[]) =>
    channels.every((value) => value >= -PART_SLACK && value <= 1 + PART_SLACK);
  while (!fits(rgb) && chroma > 0) {
    chroma = Math.max(chroma - PART_STEP, 0);
    rgb = linear({ l, c: chroma, h }).map(encoded);
  }
  return `#${rgb
    .map((value) =>
      Math.min(255, Math.max(0, Math.round(value * 255)))
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

/** The OKLCH of a #rrggbb colour. */
function lch(colour: string): Lch {
  const rgb = [1, 3, 5].map((at) =>
    toLinear(Number.parseInt(colour.slice(at, at + 2), 16) / 255),
  ) as unknown as Rgb;
  const lms = times(XYZ_TO_LMS, times(SRGB_TO_XYZ, rgb)).map(
    Math.cbrt,
  ) as unknown as Rgb;
  const [l, a, b] = times(LMS_TO_OKLAB, lms);
  return {
    l,
    c: Math.hypot(a, b),
    h: ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360,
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
    accessory: partHex({ l: Math.max(l - 0.16, 0.45), c: c * 0.95, h }),
    shade: partHex({ l: Math.max(l - 0.22, 0.3), c: Math.min(c, 0.14), h }),
    visor: partHex({ l: 0.975, c: c * 0.12, h }),
    visorEdge: partHex({ l: 0.86, c: c * 0.35, h }),
    smallVisor: partHex({ l: 0.94, c: c * 0.3, h }),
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
