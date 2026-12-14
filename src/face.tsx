// BD-010, "The face": an agent's Visor face, drawn from the art in assets/visor/.
import type { Look } from "./agents.ts";
import type { Mood } from "./visor.ts";

/** A look's face at `size` px, in `mood`. */
export function Face({ size }: { look: Look; mood?: Mood; size: number }) {
  return (
    <svg viewBox="0 0 100 100" width={size} height={size} aria-hidden="true" />
  );
}
