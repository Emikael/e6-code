// What the core shows the page about repositories (BD-003), and the commands the page sends it. The core holds the
// list; the page draws the newest view it was sent and sends the user's choices back.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { flushSync } from "react-dom";

import type { SpaceCrossfade } from "./space-crossfade.ts";

/** Whether a repository's folder was there when the core last checked (BD-006): found, gone, or refused by macOS. */
export type Presence = "found" | "missing" | "refused";

/**
 * A repository in the dock: its folder, the folder's name, its colour's name in the shared set, whether its folder
 * was there, and its branch and remote as last read (BD-007). The branch is a short commit id for a detached checkout,
 * and null while the folder is away or its git information can't be read. The remote is already reduced to what
 * shows, "owner/name" or host and path, with no user name or token (decision 0008), and null when there is none.
 */
export interface Listed {
  path: string;
  name: string;
  colour: string;
  folder: Presence;
  branch: string | null;
  remote: string | null;
}

/** The last repository removed, with its number, new for each removal in a run of the app (BD-006). */
export interface Removed {
  serial: number;
  name: string;
}

/** Why a folder can't be added. */
export type Refusal =
  | "bare"
  | "mainBare"
  | "mainGone"
  | "mainAtHomeOrDiskTop"
  | "mainUnrecorded"
  | "gitDataAtHomeOrDiskTop"
  | "gitDataWithoutFolder";

/** An offer or a message about the folder being added. */
export type Prompt =
  | { kind: "offerInit"; name: string }
  | { kind: "offerTop"; name: string; top: string }
  | { kind: "offerMain"; name: string; main: string }
  | { kind: "refused"; name: string; reason: Refusal }
  | { kind: "homeOrDiskTop"; name: string }
  | { kind: "already"; name: string }
  | { kind: "unreadable"; name: string }
  | { kind: "chooserDidntOpen" }
  | { kind: "notAFolder" }
  | { kind: "severalFolders" }
  | { kind: "noGit" }
  | { kind: "failed"; name: string; message: string }
  | { kind: "initFailed"; name: string; message: string }
  | { kind: "notSaved"; name: string }
  | { kind: "gitSetUpNotAdded"; name: string };

/** A folder being added, shown as a dock item until it is added or a message replaces it. */
export interface Busy {
  name: string;
  step: "adding" | "settingUp";
}

/**
 * One view of the repositories, as the core sends it, but for whether the folder chooser is open, which only the core
 * uses. A later change has a higher revision.
 */
export interface Shown {
  revision: number;
  repositories: Listed[];
  open: number | null;
  busy: Busy | null;
  prompt: Prompt | null;
  /**
   * A new number each time the core shows a prompt, the same words again included. It stays while the prompt stays,
   * as when the folder chooser opens and closes, so the page moves focus to a prompt only when the number changes.
   */
  promptSerial: number;
  /**
   * The last removal. A removal changes which repository is open as the user's choice does; its new number tells the
   * two apart (decision 0006).
   */
  removed: Removed | null;
}

/** The commands the page sends the core, with what each takes. */
interface Commands {
  add_repository: undefined;
  choose_another_folder: undefined;
  /** The last drop landed on the drop zone. The core adds what macOS says was dropped: the page names no folder. */
  add_dropped: undefined;
  accept_offer: undefined;
  leave_offer: undefined;
  open_added: undefined;
  open_repository: { index: number };
  /** The dock item at `index` was right-clicked: the core checks the folders and opens its menu. */
  repository_menu: { index: number };
}

export type Command = keyof Commands;

/** A command sent with nothing more, as a button of an offer or message sends one. */
export type PlainCommand = {
  [C in Command]: Commands[C] extends undefined ? C : never;
}[Command];

/** Sends a command to the core. The core shows what changed through its next view; a failure is only logged. */
export function send<C extends Command>(
  command: C,
  ...args: Commands[C] extends undefined ? [] : [Commands[C]]
): void {
  invoke(command, args[0]).catch((error: unknown) => {
    console.error(`The core refused ${command}.`, error);
  });
}

/** Each prompt's fields besides its kind, all text. */
const PROMPT_FIELDS: Record<Prompt["kind"], readonly string[]> = {
  offerInit: ["name"],
  offerTop: ["name", "top"],
  offerMain: ["name", "main"],
  refused: ["name", "reason"],
  homeOrDiskTop: ["name"],
  already: ["name"],
  unreadable: ["name"],
  chooserDidntOpen: [],
  notAFolder: [],
  severalFolders: [],
  noGit: [],
  failed: ["name", "message"],
  initFailed: ["name", "message"],
  notSaved: ["name"],
  gitSetUpNotAdded: ["name"],
};

const REFUSALS: readonly string[] = [
  "bare",
  "mainBare",
  "mainGone",
  "mainAtHomeOrDiskTop",
  "mainUnrecorded",
  "gitDataAtHomeOrDiskTop",
  "gitDataWithoutFolder",
] satisfies Refusal[];

type Fields = Record<string, unknown>;

const isObject = (value: unknown): value is Fields =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const isIndex = (value: unknown): value is number =>
  Number.isSafeInteger(value) && (value as number) >= 0;

function wrong(what: string): never {
  throw new Error(`The core sent a view the page can't read: ${what}.`);
}

function text(fields: Fields, key: string): string {
  const value = fields[key];
  return typeof value === "string" ? value : wrong(`${key} isn't text`);
}

function textOrNull(fields: Fields, key: string): string | null {
  return fields[key] === null ? null : text(fields, key);
}

const PRESENCES: readonly string[] = [
  "found",
  "missing",
  "refused",
] satisfies Presence[];

function readListed(value: unknown): Listed {
  if (!isObject(value)) wrong("a repository isn't an object");
  const folder = text(value, "folder");
  if (!PRESENCES.includes(folder)) wrong(`folder ${folder}`);
  return {
    path: text(value, "path"),
    name: text(value, "name"),
    colour: text(value, "colour"),
    folder: folder as Presence,
    branch: textOrNull(value, "branch"),
    remote: textOrNull(value, "remote"),
  };
}

function readRemoved(value: unknown): Removed | null {
  if (value === null) return null;
  if (!isObject(value)) wrong("removed isn't an object");
  if (!isIndex(value.serial)) wrong("removed's serial");
  return { serial: value.serial, name: text(value, "name") };
}

function readBusy(value: unknown): Busy | null {
  if (value === null) return null;
  if (!isObject(value)) wrong("busy isn't an object");
  const step = text(value, "step");
  if (step !== "adding" && step !== "settingUp") wrong(`step ${step}`);
  return { name: text(value, "name"), step };
}

function readPrompt(value: unknown): Prompt | null {
  if (value === null) return null;
  if (!isObject(value)) wrong("prompt isn't an object");
  const kind = text(value, "kind");
  if (!Object.hasOwn(PROMPT_FIELDS, kind)) wrong(`prompt ${kind}`);
  const prompt: Fields = { kind };
  for (const key of PROMPT_FIELDS[kind as Prompt["kind"]]) {
    prompt[key] = text(value, key);
  }
  if (kind === "refused" && !REFUSALS.includes(text(value, "reason"))) {
    wrong(`reason ${text(value, "reason")}`);
  }
  // Every field the kind has is checked above.
  return prompt as unknown as Prompt;
}

/** Reads a view the core sent, and throws if it isn't one. */
export function readShown(value: unknown): Shown {
  if (!isObject(value)) wrong("the view isn't an object");
  const { revision, repositories, open, promptSerial } = value;
  if (!isIndex(revision)) wrong("revision");
  if (!Array.isArray(repositories)) wrong("repositories isn't a list");
  const listed = repositories.map(readListed);
  if (open !== null && !(isIndex(open) && open < listed.length)) wrong("open");
  if (!isIndex(promptSerial)) wrong("promptSerial");
  return {
    revision,
    repositories: listed,
    open,
    busy: readBusy(value.busy),
    prompt: readPrompt(value.prompt),
    promptSerial,
    removed: readRemoved(value.removed),
  };
}

/** What the page has of the repositories: no answer yet, the newest view, or the news that the first ask failed. */
export type Answer = "waiting" | "failed" | Shown;

/** The folder of the repository a view has open, or null. */
const openFolder = (view: Shown) =>
  view.open === null ? null : (view.repositories[view.open]?.path ?? null);

/** A switch of space (BD-004): a repository was open, and another one opens. */
function switchesSpace(before: Shown | null, after: Shown): boolean {
  const from = before && openFolder(before);
  const to = openFolder(after);
  return from !== null && to !== null && from !== to;
}

/**
 * The newest view of the repositories, "waiting" until the core first answers, or "failed" when the first ask got
 * no view the page can read. The page listens for changes before it asks for the current view, so no change is
 * missed, and keeps only a view newer than the last one it drew: a change can reach the page before the answer to its
 * first ask, and a change after a failed ask still shows.
 *
 * A view that switches spaces is drawn through `crossfade`, which should stay the same from one draw to the next. Its
 * update draws the newest view at once, for the view transition to take the new look as the update returns; views
 * that come while it waits are drawn with it. Without `crossfade` a switch is instant.
 */
export function useRepositories(crossfade?: SpaceCrossfade): Answer {
  const [answer, setAnswer] = useState<Answer>("waiting");

  useEffect(() => {
    let newest = -1;
    let stopped = false;
    let stopListening: (() => void) | undefined;
    /** The view last drawn, the newest one taken, and whether a switch waits for its crossfade. */
    let drawn: Shown | null = null;
    let latest: Shown | null = null;
    let waiting = false;
    const report = (error: unknown) => {
      console.error("Could not show the repositories.", error);
    };
    const draw = (view: Shown) => {
      drawn = view;
      setAnswer(view);
    };
    const take = (value: unknown) => {
      if (stopped) return;
      const view = readShown(value);
      if (view.revision <= newest) return;
      newest = view.revision;
      latest = view;
      if (waiting) return;
      if (crossfade === undefined || !switchesSpace(drawn, view)) {
        draw(view);
        return;
      }
      waiting = true;
      crossfade(() => {
        waiting = false;
        const next = latest;
        if (stopped || next === null) return;
        flushSync(() => {
          draw(next);
        });
      });
    };
    const failed = (error: unknown) => {
      report(error);
      if (!stopped && newest < 0) setAnswer("failed");
    };

    listen<unknown>("repositories", (event) => {
      try {
        take(event.payload);
      } catch (error) {
        report(error);
      }
    })
      .then((stop) => {
        if (stopped) {
          stop();
          return;
        }
        stopListening = stop;
        return invoke<unknown>("repositories").then(take);
      })
      .catch(failed);

    return () => {
      stopped = true;
      stopListening?.();
    };
  }, [crossfade]);

  return answer;
}
