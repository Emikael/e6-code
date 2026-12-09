// The five places of a repository's space (BD-004), and the core's word to go to one: the Repository menu's items and
// ⌘1 to ⌘5 send the page a place by its name (src-tauri/src/menu.rs, Place).
import { listen } from "@tauri-apps/api/event";

/** The places in the order of the dock, the tabs and ⌘1 to ⌘5, each by the core's name for it and the user's. */
export const PLACES = [
  { id: "overview", name: "Overview" },
  { id: "pull-requests", name: "Pull requests" },
  { id: "code", name: "Code" },
  { id: "agents-at-work", name: "Agents at work" },
  { id: "branches", name: "Branches" },
] as const;

export type Place = (typeof PLACES)[number]["id"];

/** The place a repository opens on, each time it opens (BD-004). */
export const FIRST_PLACE: Place = "overview";

/** The event the core sends a place with (src-tauri/src/dock.rs, PLACE_EVENT). */
const PLACE_EVENT = "place";

const isPlace = (value: unknown): value is Place =>
  PLACES.some((place) => place.id === value);

/**
 * Calls `goTo` with each place the core sends the page to, until the function it returns is called. A place the page
 * doesn't know is logged and left.
 */
export function listenForPlaces(goTo: (place: Place) => void): () => void {
  let stopped = false;
  let stopListening: (() => void) | undefined;
  listen<unknown>(PLACE_EVENT, ({ payload }) => {
    if (isPlace(payload)) goTo(payload);
    else
      console.error("The core named a place the page doesn't know.", payload);
  })
    .then((stop) => {
      if (stopped) stop();
      else stopListening = stop;
    })
    .catch((error: unknown) => {
      console.error("Could not hear the Repository menu's places.", error);
    });
  return () => {
    stopped = true;
    stopListening?.();
  };
}
