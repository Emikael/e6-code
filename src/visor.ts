// BD-010, "The face": the colours of a Visor face, from design §5.1.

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

/** The head colour of a look's colour, such as "hue-250". */
export function headColour(colour: string): string {
  return colour.slice(0, 0);
}

/** The part colours for a head colour. */
export function partColours(head: string): Parts {
  return {
    head,
    accessory: "",
    shade: "",
    visor: "",
    visorEdge: "",
    smallVisor: "",
  };
}

/** The colour of a name drawn in a look's colour, in each appearance. */
export function nameColours(colour: string): {
  dark: string;
  light: string;
} {
  return { dark: colour.slice(0, 0), light: colour.slice(0, 0) };
}
