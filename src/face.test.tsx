// @vitest-environment jsdom
// BD-010, "The face" and criterion 20: a look's face drawn from the art in design/art/visor/, with the part colours and
// placement of design §5.1. The expectations are read from the art itself: parts are drawn on the circle head, and each
// shape file holds the neutral face at its own head's place, which checks the placement table.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Face } from "./face.tsx";
import { headColour, type Mood, nameColours, partColours } from "./visor.ts";

afterEach(cleanup);

// jsdom has its own URL, which node:fs doesn't take, so the art is found by path.
const ART = join(fileURLToPath(import.meta.url), "../../docs/design/art/visor");

/** The drawn top-level elements of an art file, without its definitions. */
function art(file: string): Element[] {
  const text = readFileSync(join(ART, file), "utf8");
  const svg = new DOMParser().parseFromString(text, "image/svg+xml");
  return [...svg.documentElement.children].filter(
    (part) => part.tagName !== "defs",
  );
}

/** Where the visor is in a file's parts: the rect with an edge. */
const visorAt = (parts: Element[]) =>
  parts.findIndex(
    (part) => part.tagName === "rect" && part.hasAttribute("stroke"),
  );
const headAt = (parts: Element[]) =>
  parts.findIndex((part) => part.tagName === "g");

/** An accessory file's accessory: what it draws before the head. */
function accessoryOf(name: string): Element[] {
  const parts = art(`accessories/${name}.svg`);
  return parts.slice(0, headAt(parts));
}
/** A shape file's head: the head, its highlight and shade, and the visor. */
function headOf(shape: string): Element[] {
  const parts = art(`shapes/${shape}.svg`);
  return parts.slice(headAt(parts), visorAt(parts) + 1);
}
/** A face or mood file's face: what it draws after the visor. */
function faceOf(file: string): Element[] {
  const parts = art(file);
  return parts.slice(visorAt(parts) + 1);
}
/** A clip shape of a shape file: "h" for the head, "s" for the visor. */
function clipOf(shape: string, kind: "h" | "s"): Element {
  const text = readFileSync(join(ART, `shapes/${shape}.svg`), "utf8");
  const svg = new DOMParser().parseFromString(text, "image/svg+xml");
  const found = svg.querySelector(`clipPath[id^="${kind}"] > *`);
  if (found === null)
    throw new Error(`shapes/${shape}.svg has no ${kind} clip`);
  return found;
}

const round = (value: number) => String(Math.round(value * 1000) / 1000);

/** How a leaf element draws, moved down by `dy`, with its colours left out: colours are checked on their own. */
function drawn(leaf: Element, dy: number): string {
  const attributes = [...leaf.attributes]
    .filter(({ name }) => name !== "fill" && name !== "stroke")
    .map(({ name, value }) => {
      if (name === "cy" || name === "y")
        return `${name}=${round(Number(value) + dy)}`;
      if (name === "d")
        return `d=${value.replace(
          /(-?[\d.]+),(-?[\d.]+)/g,
          (_, x: string, y: string) =>
            `${round(Number(x))},${round(Number(y) + dy)}`,
        )}`;
      return `${name}=${value.replace(/-?\d+(\.\d+)?/g, (number) => round(Number(number)))}`;
    })
    .sort();
  return [leaf.tagName, ...attributes].join(" ");
}

/** The leaves of art parts, as they draw `dy` lower. */
const leaves = (parts: Element[], dy = 0): string[] =>
  parts.flatMap((part) =>
    part.children.length === 0
      ? [drawn(part, dy)]
      : [...part.querySelectorAll("*")]
          .filter((leaf) => leaf.children.length === 0)
          .map((leaf) => drawn(leaf, dy)),
  );

/** How far a drawn element's groups move it down. */
function shiftOf(element: Element): number {
  let dy = 0;
  for (
    let at = element.parentElement;
    at !== null && at.tagName !== "svg";
    at = at.parentElement
  ) {
    const move = /^translate\(0[ ,]+(-?[\d.]+)\)$/.exec(
      at.getAttribute("transform") ?? "",
    );
    if (move) dy += Number(move[1]);
  }
  return dy;
}

/** Every leaf a face draws, in order, outside its definitions. */
const drawnLeaves = (svg: Element) =>
  [...svg.querySelectorAll("*")].filter(
    (leaf) => leaf.children.length === 0 && leaf.closest("defs") === null,
  );
const drawing = (svg: Element) =>
  drawnLeaves(svg).map((leaf) => drawn(leaf, shiftOf(leaf)));

/** The colour an element is filled with, its own or its group's. */
function fillOf(element: Element): string | null {
  for (let at: Element | null = element; at !== null; at = at.parentElement) {
    const fill = at.getAttribute("fill");
    if (fill !== null) return fill;
  }
  return null;
}
/** The drawn leaf that draws as `expected` does. */
function leafLike(svg: Element, expected: string): Element {
  const found = drawnLeaves(svg).find(
    (leaf) => drawn(leaf, shiftOf(leaf)) === expected,
  );
  expect(found, `nothing draws as ${expected}`).toBeDefined();
  return found as Element;
}

// Design §5.1, "Visor looks", and the placement table.
const LOOKS = [
  {
    character: 1,
    head: "tile",
    accessory: "antenna",
    face: "neutral",
    colour: "hue-250",
    hex: "#4697e4",
  },
  {
    character: 2,
    head: "circle",
    accessory: "ears",
    face: "attentive",
    colour: "hue-325",
    hex: "#d084d5",
  },
  {
    character: 3,
    head: "hex",
    accessory: "tuft",
    face: "curious",
    colour: "hue-50",
    hex: "#e9884d",
  },
  {
    character: 4,
    head: "shield",
    accessory: "earmuffs",
    face: "shy",
    colour: "hue-130",
    hex: "#87b651",
  },
  {
    character: 5,
    head: "bubble",
    accessory: null,
    face: "excited",
    colour: "hue-175",
    hex: "#00c0a0",
  },
  {
    character: 6,
    head: "arch",
    accessory: "ears",
    face: "surprised",
    colour: "hue-85",
    hex: "#e4b750",
  },
  {
    character: 7,
    head: "oct",
    accessory: "earmuffs",
    face: "proud",
    colour: "hue-215",
    hex: "#00b8d6",
  },
  {
    character: 8,
    head: "pill",
    accessory: "antenna",
    face: "excited",
    colour: "hue-15",
    hex: "#ef7d88",
  },
] as const;
const PLACES: Record<string, { visor: number; top: number }> = {
  tile: { visor: 53, top: 20 },
  circle: { visor: 54, top: 19 },
  hex: { visor: 54, top: 20 },
  shield: { visor: 50, top: 20 },
  bubble: { visor: 52, top: 20 },
  arch: { visor: 58, top: 21 },
  oct: { visor: 54, top: 19 },
  pill: { visor: 54, top: 27 },
};
type Row = (typeof LOOKS)[number];
const lookOf = (row: Row) => ({ character: row.character, colour: row.colour });
const placeOf = (row: Row) => {
  const place = PLACES[row.head];
  if (place === undefined) throw new Error(`no place for ${row.head}`);
  // Design §5.1: earmuffs move with the face, by the visor centre; the other accessories by the head's top.
  const face = place.visor - 54;
  const top = place.top - 19;
  return { face, top, accessory: row.accessory === "earmuffs" ? face : top };
};

function face(row: Row, size = 30, mood?: Mood): SVGSVGElement {
  const { container } = render(
    <Face look={lookOf(row)} size={size} mood={mood} />,
  );
  const svg = container.querySelector("svg");
  if (svg === null) throw new Error("no face drawn");
  return svg;
}

/** What the full face of a look draws, with `faceParts` on its visor. */
function expectedFull(row: Row, faceParts: string[]): string[] {
  const place = placeOf(row);
  return [
    ...(row.accessory === null
      ? []
      : leaves(accessoryOf(row.accessory), place.accessory)),
    ...leaves(headOf(row.head)),
    ...faceParts,
  ];
}

/** Each channel of two #rrggbb colours, side by side. */
describe("the part colours (design §5.1)", () => {
  it.each(LOOKS)(
    "gives $colour the head colour of the looks table, $hex",
    ({ colour, hex }) => {
      expect(headColour(colour)).toBe(hex);
    },
  );

  // Design §5.1, "Part colours": every result for the 8 automatic hues and the 7 presets, exactly.
  it.each([
    ["#4697e4", "#1266ab", "#015593", "#f1f8fe", "#b9d4f1", "#ddedff"],
    ["#d084d5", "#9a569f", "#89428f", "#fdf3fd", "#e2c7e3", "#fae2fb"],
    ["#e9884d", "#b0591d", "#9b4804", "#fef5ef", "#edc8b5", "#ffe5d7"],
    ["#87b651", "#5a8321", "#497102", "#f3f9ed", "#c6d8b6", "#e2f1d4"],
    ["#00c0a0", "#038871", "#027560", "#ecfbf6", "#b1dccf", "#d0f5e9"],
    ["#e4b750", "#ae851b", "#9a7403", "#fcf6eb", "#dfcfb0", "#f7eace"],
    ["#00b8d6", "#018399", "#056f82", "#ecfafd", "#b1d9e3", "#cff2fb"],
    ["#ef7d88", "#b54f5b", "#a33949", "#fef4f4", "#f0c5c7", "#ffe4e5"],
    ["#5e636f", "#515560", "#292e38", "#f6f7f8", "#cfd1d6", "#e9ebef"],
    ["#c3704f", "#8c4324", "#7b2f0b", "#fef4f1", "#e9c9bd", "#fee5dc"],
    ["#77954d", "#4b6521", "#3a5403", "#f4f9f0", "#cad6bd", "#e5f0d9"],
    ["#2b9191", "#046262", "#024d4d", "#eff9f9", "#bad8d7", "#d7f1f1"],
    ["#4479a9", "#275984", "#013a64", "#f1f8fe", "#c1d4e6", "#ddedfe"],
    ["#954e87", "#7a396e", "#520d48", "#fdf3fb", "#e3c7dc", "#fbe3f5"],
    ["#c49548", "#906616", "#7c5500", "#fcf6ed", "#dfceb5", "#f8e9d3"],
  ])(
    "gives the %s head the parts of the table",
    (head, accessory, shade, visor, visorEdge, smallVisor) => {
      expect(partColours(head)).toEqual({
        head,
        accessory,
        shade,
        visor,
        visorEdge,
        smallVisor,
      });
    },
  );

  it("draws names in the name rule's colours, which are the 5b drawing's in dark", () => {
    expect(
      ["hue-250", "hue-325", "hue-50", "hue-130", "hue-175"].map(
        (colour) => nameColours(colour).dark,
      ),
    ).toEqual(["#59aaf8", "#d084d5", "#e9884d", "#87b651", "#00c0a0"]);
    expect(nameColours("hue-250").light).toBe("#0060a6");
  });
});

describe("the resting face (criterion 20)", () => {
  it.each(LOOKS)(
    "look $character shows its $head head, $accessory, $face face and $colour",
    (row) => {
      const svg = face(row);
      expect(svg.getAttribute("width")).toBe("30");
      expect(drawing(svg)).toEqual(
        expectedFull(
          row,
          leaves(faceOf(`faces/${row.face}.svg`), placeOf(row).face),
        ),
      );
      const parts = partColours(row.hex);
      const [head, highlight, shade, visor] = leaves(headOf(row.head));
      expect(fillOf(leafLike(svg, head ?? ""))).toBe(row.hex);
      expect(fillOf(leafLike(svg, highlight ?? ""))).toBe("#ffffff");
      expect(fillOf(leafLike(svg, shade ?? ""))).toBe(parts.shade);
      const drawnVisor = leafLike(svg, visor ?? "");
      expect(drawnVisor.getAttribute("fill")).toBe(parts.visor);
      expect(drawnVisor.getAttribute("stroke")).toBe(parts.visorEdge);
      if (row.accessory !== null) {
        const [first] = leaves(
          accessoryOf(row.accessory),
          placeOf(row).accessory,
        );
        expect(fillOf(leafLike(svg, first ?? ""))).toBe(parts.accessory);
      }
    },
  );

  // The placement table above is the design's; each shape file draws the neutral face at its head's place, so the art
  // confirms the face's row of the table for every head.
  it.each(Object.keys(PLACES))(
    "has the place shapes/%s.svg draws the neutral face at",
    (head) => {
      expect(leaves(faceOf(`shapes/${head}.svg`))).toEqual(
        leaves(faceOf("faces/neutral.svg"), (PLACES[head]?.visor ?? 0) - 54),
      );
    },
  );
});

// Look 6: the arch head, whose visor is 4 lower than the circle's and whose top is 2 lower, so the face and the parts
// that go with the top move by different amounts.
const ARCH = LOOKS[5];

describe("the other moods (criterion 20)", () => {
  it.each(["running", "blocked", "finished"] as const)(
    "%s replaces the face with the mood's drawing and keeps the head and accessory",
    (mood) => {
      expect(drawing(face(ARCH, 30, mood))).toEqual(
        expectedFull(
          ARCH,
          leaves(faceOf(`moods/${mood}.svg`), placeOf(ARCH).face),
        ),
      );
    },
  );

  it("asking replaces the face, and its badge dot moves with the top of the head", () => {
    const asking = faceOf("moods/asking.svg");
    const badge = asking.slice(-1);
    expect(badge[0]?.getAttribute("cy")).toBe("22");
    expect(drawing(face(ARCH, 30, "asking"))).toEqual(
      expectedFull(ARCH, [
        ...leaves(asking.slice(0, -1), placeOf(ARCH).face),
        ...leaves(badge, placeOf(ARCH).top),
      ]),
    );
  });

  it("running's scan line is in the head colour and clipped to the head's own visor, which doesn't move", () => {
    const svg = face(ARCH, 30, "running");
    const [scan] = faceOf("moods/running.svg").flatMap((part) =>
      part.tagName === "g" ? [...part.children] : [],
    );
    if (scan === undefined) throw new Error("running has no scan line");
    const line = leafLike(svg, drawn(scan, placeOf(ARCH).face));
    expect(line.getAttribute("fill")).toBe(ARCH.hex);
    const clipped = line.closest("[clip-path]");
    if (clipped === null) throw new Error("the scan line isn't clipped");
    expect(shiftOf(clipped)).toBe(0);
    expect(clipped.getAttribute("transform")).toBeNull();
    const id = /^url\(#(.+)\)$/.exec(
      clipped.getAttribute("clip-path") ?? "",
    )?.[1];
    const clip = [...svg.querySelectorAll("clipPath")].find(
      (path) => path.id === id,
    );
    expect(clip?.firstElementChild && drawn(clip.firstElementChild, 0)).toBe(
      drawn(clipOf("arch", "s"), 0),
    );
  });

  it("resting shows the look's own face, not the resting mood file's", () => {
    expect(drawing(face(ARCH, 30, "resting"))).toEqual(drawing(face(ARCH, 30)));
    expect(drawing(face(ARCH, 30))).toEqual(
      expectedFull(
        ARCH,
        leaves(faceOf("faces/surprised.svg"), placeOf(ARCH).face),
      ),
    );
  });
});

describe("the small variant (criterion 20)", () => {
  /** The small file's head, visor and eyes, with the antenna for the looks that have one. */
  function expectedSmall(row: Row): string[] {
    return [
      ...(row.accessory === "antenna"
        ? leaves(accessoryOf("antenna"), placeOf(row).top)
        : []),
      ...leaves(art(`small/${row.head}.svg`)),
    ];
  }

  it.each([16, 20, 24])(
    "shows at %i px, with the antenna kept and no other accessory, face or mood",
    (size) => {
      for (const row of LOOKS) {
        const svg = face(row, size, "asking");
        expect(svg.getAttribute("width")).toBe(String(size));
        expect(drawing(svg), `look ${row.character}`).toEqual(
          expectedSmall(row),
        );
        cleanup();
      }
    },
  );

  it("draws the small head in its colour with the small visor fill", () => {
    const row = LOOKS[6];
    const svg = face(row, 20);
    const [head, visor] = leaves(art(`small/${row.head}.svg`));
    expect(fillOf(leafLike(svg, head ?? ""))).toBe(row.hex);
    expect(fillOf(leafLike(svg, visor ?? ""))).toBe(
      partColours(row.hex).smallVisor,
    );
  });

  it("draws the full face from 26 px", () => {
    expect(drawing(face(LOOKS[0], 26))).toEqual(
      expectedFull(
        LOOKS[0],
        leaves(faceOf("faces/neutral.svg"), placeOf(LOOKS[0]).face),
      ),
    );
  });
});

describe("faces side by side", () => {
  it("share no id, and each face's clips are its own", () => {
    const { container } = render(
      <>
        <Face look={lookOf(LOOKS[0])} size={30} />
        <Face look={lookOf(LOOKS[0])} size={30} mood="running" />
        <Face look={lookOf(LOOKS[3])} size={52} />
      </>,
    );
    const ids = [...container.querySelectorAll("[id]")].map(
      (element) => element.id,
    );
    expect(ids.length).toBeGreaterThan(0);
    expect(new Set(ids).size).toBe(ids.length);
    for (const svg of container.querySelectorAll("svg")) {
      for (const user of svg.querySelectorAll("[clip-path]")) {
        const id =
          /^url\(#(.+)\)$/.exec(user.getAttribute("clip-path") ?? "")?.[1] ??
          "";
        expect(svg.querySelector(`clipPath[id="${id}"]`), id).not.toBeNull();
      }
    }
  });
});
