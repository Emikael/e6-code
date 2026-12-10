// A stand-in for the core, for the tests of the page's repositories (BD-003). The app never imports this file.

import { act } from "@testing-library/react";
import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";

/**
 * A repository in the dock, as the core sends it, with whether its folder was there when last checked (BD-006), and
 * its branch and remote as last read, or null (BD-007).
 */
export interface Listed {
  path: string;
  name: string;
  colour: string;
  folder: "found" | "missing" | "refused";
  branch: string | null;
  remote: string | null;
}

/** What the core sends the page: the repositories, adding one, and the revision of this view. */
export interface View {
  revision: number;
  repositories: Listed[];
  open: number | null;
  busy: { name: string; step: "adding" | "settingUp" } | null;
  prompt: ({ kind: string } & Record<string, string>) | null;
  /** The number of the prompt that shows: a new one each time the core shows a prompt. */
  promptSerial: number;
  choosing: boolean;
  /**
   * The last repository removed, with its number, new for each removal (BD-006). The core always sends it: when a test
   * leaves it out, the stand-in sends none.
   */
  removed?: { serial: number; name: string } | null;
}

/** A view with no repository, nothing being added and nothing to say, changed by `parts`. */
export function view(parts: Partial<View> = {}): View {
  return {
    revision: 1,
    repositories: [],
    open: null,
    busy: null,
    prompt: null,
    promptSerial: 0,
    choosing: false,
    removed: null,
    ...parts,
  };
}

/**
 * A repository named after its folder, in the user's home folder unless `path` says otherwise, whose branch and remote
 * the core hasn't read.
 */
export function listed(
  name: string,
  colour = "ocean",
  path = `/Users/someone/${name}`,
): Listed {
  return { path, name, colour, folder: "found", branch: null, remote: null };
}

/** A view as the core sends it, with every field. */
const asSent = (shown: View): View => ({ removed: null, ...shown });

/** A command the page sent to the core, with its arguments. */
export interface Sent {
  command: string;
  args: unknown;
}

/** The commands that keep the page up to date with the core: they aren't the user's. */
const UPDATES = new Set(["repositories"]);

/**
 * Stands in for the core: the window is "main", events go between the page and the test, and the core answers the
 * page's first ask for the repositories with `first`, which can be a promise the test settles later. With "never" it
 * doesn't answer, and with "refuse" it answers with an error. Every other command is recorded.
 */
export function fakeCore(first: View | Promise<View> | "never" | "refuse") {
  const sent: Sent[] = [];
  mockWindows("main");
  mockIPC(
    (command, args) => {
      if (command === "repositories") {
        if (first === "refuse") throw new Error("the core gave no view");
        if (first === "never") return new Promise(() => {});
        return Promise.resolve(first).then(asSent);
      }
      // Settings asks for the menu's shortcuts; these tests don't look at them.
      if (command === "shortcuts") return [];
      if (!UPDATES.has(command)) sent.push({ command, args });
      return null;
    },
    { shouldMockEvents: true },
  );
  return {
    sent,
    /** The names of the commands sent, in order. */
    commands: () => sent.map((each) => each.command),
    /** The core shows a change, as it does after each one. */
    show: (shown: View) =>
      act(async () => {
        await emit("repositories", asSent(shown));
      }),
    /**
     * The core sends the page to a place of the open repository, as the Repository menu's items and ⌘1 to ⌘5 make it
     * (BD-004), by the name in src-tauri/src/menu.rs.
     */
    goTo: (place: string) =>
      act(async () => {
        await emit("place", place);
      }),
    /**
     * Things dropped on the window from Finder, at a place from the web view's top left in the page's pixels, which is
     * how macOS gives it at any screen scale.
     */
    drop: (paths: string[], position: { x: number; y: number }) =>
      act(async () => {
        await emit("tauri://drag-drop", { paths, position });
      }),
  };
}

/** Lets the page's promises settle, so any command it was going to send has been sent. */
export const settle = () =>
  act(() => new Promise<void>((done) => setTimeout(done, 0)));

export { clearMocks };
