// BD-010, "The face": an agent's Visor face, put together from the art in assets/visor/ (copied unchanged from
// design/art/visor/) with the part colours and placement of design §5.1.
//
// Every art file is drawn on lagoon, and its parts are placed for the circle head. A file has its clip shapes in
// <defs>, then the accessory, the head group, the head's highlight and shade, the visor, and last the face. The face
// takes the part colours of the look's colour in place of lagoon's, and moves to the look's own head.
import { createElement, type ReactNode, useId } from "react";

import type { Look } from "./agents.ts";
import { headColour, type Mood, partColours, type Parts } from "./visor.ts";

/** A drawn element of an art file: its tag, its attributes and what it holds. */
interface Part {
  readonly tag: string;
  readonly attributes: Readonly<Record<string, string>>;
  readonly children: readonly Part[];
}

const FILES = import.meta.glob<string>("../assets/visor/*/*.svg", {
  query: "?raw",
  import: "default",
  eager: true,
});

function partOf(element: Element): Part {
  return {
    tag: element.tagName,
    attributes: Object.fromEntries(
      [...element.attributes].map(({ name, value }) => [name, value]),
    ),
    children: [...element.children].map(partOf),
  };
}

interface File {
  /** The drawn parts, in order, without the definitions. */
  readonly parts: readonly Part[];
  /** The shape of each clip, by the first letter of its id: "h" the head, "s" the visor. */
  readonly clips: ReadonlyMap<string, Part>;
}

const read = new Map<string, File>();

/** An art file, such as "shapes/tile", read once. */
function file(name: string): File {
  const known = read.get(name);
  if (known !== undefined) return known;
  const text = FILES[`../assets/visor/${name}.svg`];
  if (text === undefined) throw new Error(`no Visor art ${name}`);
  const svg = new DOMParser().parseFromString(text, "image/svg+xml");
  const clips = new Map<string, Part>();
  for (const clip of svg.querySelectorAll("clipPath")) {
    const shape = clip.firstElementChild;
    if (shape !== null) clips.set(clip.id.slice(0, 1), partOf(shape));
  }
  const parsed = {
    parts: [...svg.documentElement.children]
      .filter((element) => element.tagName !== "defs")
      .map(partOf),
    clips,
  };
  read.set(name, parsed);
  return parsed;
}

/** Where the head group starts, and where the visor (the rect with an edge) is. */
const headAt = (parts: readonly Part[]) =>
  parts.findIndex((part) => part.tag === "g");
const visorAt = (parts: readonly Part[]) =>
  parts.findIndex((part) => part.tag === "rect" && "stroke" in part.attributes);

const accessoryOf = (name: string) => {
  const { parts } = file(`accessories/${name}`);
  return parts.slice(0, headAt(parts));
};
const headOf = (shape: string) => {
  const { parts } = file(`shapes/${shape}`);
  return parts.slice(headAt(parts), visorAt(parts) + 1);
};
const faceOf = (name: string) => {
  const { parts } = file(name);
  return parts.slice(visorAt(parts) + 1);
};

type Head =
  "tile" | "circle" | "hex" | "shield" | "bubble" | "arch" | "oct" | "pill";
type Accessory = "antenna" | "ears" | "tuft" | "earmuffs";

/** Design §5.1, "Visor looks": each character's head, accessory and resting face. */
const CHARACTERS: readonly {
  head: Head;
  accessory: Accessory | null;
  face: string;
}[] = [
  { head: "tile", accessory: "antenna", face: "neutral" },
  { head: "circle", accessory: "ears", face: "attentive" },
  { head: "hex", accessory: "tuft", face: "curious" },
  { head: "shield", accessory: "earmuffs", face: "shy" },
  { head: "bubble", accessory: null, face: "excited" },
  { head: "arch", accessory: "ears", face: "surprised" },
  { head: "oct", accessory: "earmuffs", face: "proud" },
  { head: "pill", accessory: "antenna", face: "excited" },
];

/** Design §5.1, placement: each head's visor centre and top. The parts are drawn for the circle's, 54 and 19. */
const PLACES: Readonly<Record<Head, { visor: number; top: number }>> = {
  tile: { visor: 53, top: 20 },
  circle: { visor: 54, top: 19 },
  hex: { visor: 54, top: 20 },
  shield: { visor: 50, top: 20 },
  bubble: { visor: 52, top: 20 },
  arch: { visor: 58, top: 21 },
  oct: { visor: 54, top: 19 },
  pill: { visor: 54, top: 27 },
};
const CIRCLE = PLACES.circle;

/** Design §6: from 16 to 24 px a face is the small variant. */
const SMALL_UP_TO = 24;

/** The lagoon colour of each part, as the art draws it, read from the art itself. */
function lagoon(): Parts {
  const head = headOf("circle");
  const visor = head.at(-1)?.attributes;
  const shade = head.at(1)?.children.at(-1)?.attributes.fill;
  const small = file("small/circle").parts;
  const colours = {
    head: head[0]?.attributes.fill,
    accessory: accessoryOf("antenna")[0]?.attributes.fill,
    shade,
    visor: visor?.fill,
    visorEdge: visor?.stroke,
    smallVisor: small[headAt(small) + 1]?.attributes.fill,
  };
  for (const [part, colour] of Object.entries(colours)) {
    if (colour === undefined) throw new Error(`no lagoon ${part} in the art`);
  }
  return colours as Parts;
}

/** The art with lagoon's part colours changed for `colours`, and its clips pointed at this face's own. */
function recolour(
  parts: readonly Part[],
  colours: Parts,
  clips: Readonly<Record<string, string>>,
): Part[] {
  const from = lagoon();
  const swap = new Map<string, string>(
    (Object.keys(from) as (keyof Parts)[]).map((part) => [
      from[part],
      colours[part],
    ]),
  );
  const change = (part: Part): Part => ({
    tag: part.tag,
    attributes: Object.fromEntries(
      Object.entries(part.attributes).map(([name, value]) => {
        if (name === "fill" || name === "stroke")
          return [name, swap.get(value) ?? value];
        if (name === "clip-path") {
          const kind = /^url\(#(\w)/.exec(value)?.[1] ?? "";
          return [name, `url(#${clips[kind] ?? ""})`];
        }
        return [name, value];
      }),
    ),
    children: part.children.map(change),
  });
  return parts.map(change);
}

const moved = (dy: number, children: readonly Part[]): Part =>
  dy === 0
    ? { tag: "g", attributes: {}, children }
    : { tag: "g", attributes: { transform: `translate(0 ${dy})` }, children };

/**
 * A face or mood moved onto a head whose visor is `dy` lower than the circle's. What sits above the circle's visor,
 * asking's badge dot, moves with the top by `dyTop`. A clipped group, running's scan line, keeps its clip in place,
 * so the line moves inside the head's own visor.
 */
function placeFace(face: readonly Part[], dy: number, dyTop: number): Part[] {
  const visorTop = Number(headOf("circle").at(-1)?.attributes.y);
  return face.map((part) => {
    if ("clip-path" in part.attributes)
      return {
        tag: "g",
        attributes: { "clip-path": part.attributes["clip-path"] ?? "" },
        children: [moved(dy, part.children)],
      };
    const above = Number(part.attributes.cy) < visorTop;
    return moved(above ? dyTop : dy, [part]);
  });
}

/** A face's parts and clips, before its colours and ids. */
function compose(
  look: Look,
  mood: Mood,
  small: boolean,
): { parts: Part[]; clips: Record<string, Part> } {
  const character = CHARACTERS[look.character - 1];
  if (character === undefined)
    throw new Error(`no look ${String(look.character)}`);
  const place = PLACES[character.head];
  const dyTop = place.top - CIRCLE.top;
  const antenna =
    character.accessory === "antenna" ? accessoryOf("antenna") : [];
  if (small)
    return {
      parts: [
        ...(antenna.length > 0 ? [moved(dyTop, antenna)] : []),
        ...file(`small/${character.head}`).parts,
      ],
      clips: {},
    };
  const accessory =
    character.accessory === null ? [] : accessoryOf(character.accessory);
  const dyVisor = place.visor - CIRCLE.visor;
  // Design §5.1: earmuffs move with the face; the other accessories with the head's top.
  const dyAccessory = character.accessory === "earmuffs" ? dyVisor : dyTop;
  const face =
    mood === "resting"
      ? faceOf(`faces/${character.face}`)
      : faceOf(`moods/${mood}`);
  const { clips } = file(`shapes/${character.head}`);
  const head = clips.get("h");
  const visor = clips.get("s");
  if (head === undefined || visor === undefined)
    throw new Error(`shapes/${character.head} has no clips`);
  return {
    parts: [
      ...(accessory.length > 0 ? [moved(dyAccessory, accessory)] : []),
      ...headOf(character.head),
      ...placeFace(face, dyVisor, dyTop),
    ],
    clips: { h: head, s: visor },
  };
}

/** React's name for an SVG attribute, such as fillOpacity for fill-opacity. */
const prop = (name: string) =>
  name.replace(/-(\w)/g, (_, letter: string) => letter.toUpperCase());

function draw(part: Part, key: number): ReactNode {
  const props: Record<string, unknown> = { key };
  for (const [name, value] of Object.entries(part.attributes))
    props[prop(name)] = value;
  return createElement(
    part.tag,
    props,
    ...part.children.map((child, at) => draw(child, at)),
  );
}

/** A look's face at `size` px, in `mood`. Below 25 px it is the small variant, which shows no mood. */
export function Face({
  look,
  mood = "resting",
  size,
}: {
  look: Look;
  mood?: Mood;
  size: number;
}) {
  const id = `visor-${useId().replace(/[^\w-]/g, "")}`;
  const { parts, clips } = compose(look, mood, size <= SMALL_UP_TO);
  const ids = Object.fromEntries(
    Object.keys(clips).map((kind) => [kind, `${id}-${kind}`]),
  );
  const colours = partColours(headColour(look.colour));
  return (
    <svg viewBox="0 0 100 100" width={size} height={size} aria-hidden="true">
      {Object.keys(clips).length > 0 && (
        <defs>
          {Object.entries(clips).map(([kind, shape]) => (
            <clipPath key={kind} id={ids[kind]}>
              {draw(shape, 0)}
            </clipPath>
          ))}
        </defs>
      )}
      {recolour(parts, colours, ids).map((part, at) => draw(part, at))}
    </svg>
  );
}
