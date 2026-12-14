// BD-009: the coding tools as the page sees them, the core's commands for them, and opening Settings at a tool's row.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";

/** The five tools, in the order Settings shows them (src-tauri/src/coding_tools/mod.rs, `Tool`). */
export const TOOLS = [
  { id: "claudeCode", name: "Claude Code" },
  { id: "codex", name: "Codex" },
  { id: "gemini", name: "Gemini" },
  { id: "grok", name: "Grok" },
  { id: "openCode", name: "OpenCode" },
] as const;

export type Tool = (typeof TOOLS)[number]["id"];

/** The tools E6 Code starts in this phase, and so the only ones with Sign in (`Runs` in the core). */
export type Runs = "claudeCode" | "codex";

/** What a row shows (src-tauri/src/coding_tools/view.rs, `Shown`). */
export type Shown =
  | "checking"
  | "ready"
  | "signedOut"
  | "found"
  | "changeable"
  | "cantRunYet"
  | "notFound";

const SHOWN: ReadonlySet<string> = new Set<Shown>([
  "checking",
  "ready",
  "signedOut",
  "found",
  "changeable",
  "cantRunYet",
  "notFound",
]);

/** One row as the core sends it: never a program's location. */
export interface ToolRow {
  readonly tool: Tool;
  readonly state: Shown;
  readonly version: string | null;
}

/** The event the core sends with the rows after each change in a look (src-tauri/src/coding_tools/app.rs). */
const ROWS_EVENT = "coding-tools";

/** The menu item "Settings…", ⌘, and `openSettingsAt` send this event to the page (src-tauri/src/menu.rs). */
export const OPEN_SETTINGS_EVENT = "e6-open-settings";

/** Each row before the core has answered: checking. */
export const CHECKING: readonly ToolRow[] = TOOLS.map(({ id }) => ({
  tool: id,
  state: "checking",
  version: null,
}));

export const isTool = (value: unknown): value is Tool =>
  TOOLS.some(({ id }) => id === value);

/** The five rows the core sent, or null when they aren't five rows of the known tools in order. */
export function readRows(value: unknown): readonly ToolRow[] | null {
  if (!Array.isArray(value) || value.length !== TOOLS.length) return null;
  const read: ToolRow[] = [];
  for (const [index, row] of (value as unknown[]).entries()) {
    if (typeof row !== "object" || row === null) return null;
    const { tool, state, version } = row as Record<string, unknown>;
    const expected = TOOLS[index]?.id;
    if (expected === undefined || tool !== expected) return null;
    if (typeof state !== "string" || !SHOWN.has(state)) return null;
    if (version !== null && typeof version !== "string") return null;
    read.push({ tool: expected, state: state as Shown, version });
  }
  return read;
}

const send = (command: string, args?: Record<string, unknown>) => {
  invoke(command, args).catch((error: unknown) => {
    console.error(`Could not ${command.replaceAll("_", " ")}.`, error);
  });
};

/** The rows while Settings is open, and what Check again does. */
export interface CodingTools {
  readonly rows: readonly ToolRow[];
  /** The core gave no rows: none of them is being checked. */
  readonly unanswered: boolean;
  readonly checkAgain: () => void;
}

/**
 * The rows while Settings is open. The page listens for the core's rows before it asks, so no look is missed, and
 * drops the answer to its ask once a look has told it newer rows. Asking is what starts the look as Settings opens.
 * When the core gives no rows, Check again asks for them again.
 */
export function useCodingTools(): CodingTools {
  const [rows, setRows] = useState<readonly ToolRow[]>(CHECKING);
  const [unanswered, setUnanswered] = useState(false);
  const [asks, setAsks] = useState(0);

  useEffect(() => {
    let stopped = false;
    let told = false;
    let stopListening: UnlistenFn | undefined;
    const report = (error: unknown) => {
      console.error("Could not show the coding tools.", error);
    };
    const take = (value: unknown) => {
      const read = readRows(value);
      if (read === null)
        throw new Error("The core sent rows the page can't read.");
      setRows(read);
      setUnanswered(false);
    };

    listen<unknown>(ROWS_EVENT, (event) => {
      if (stopped) return;
      told = true;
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
        return invoke<unknown>("coding_tools").then((answer) => {
          if (!stopped && !told) take(answer);
        });
      })
      .catch((error: unknown) => {
        report(error);
        if (!stopped && !told) setUnanswered(true);
      });

    return () => {
      stopped = true;
      stopListening?.();
    };
  }, [asks]);

  const checkAgain = () => {
    if (unanswered) {
      setUnanswered(false);
      setAsks((count) => count + 1);
    } else send("check_tools_again");
  };

  return { rows, unanswered, checkAgain };
}

/** Opens the tool's own page in the default browser. */
export const getTool = (tool: Tool) => send("get_tool", { tool });

/** Opens a Terminal window that runs the tool's own sign-in. */
export const signIn = (tool: Runs) => send("sign_in_tool", { tool });

/** Opens Settings at one tool's row, which is then in view and has keyboard focus. */
export function openSettingsAt(tool: Tool) {
  window.dispatchEvent(
    new CustomEvent(OPEN_SETTINGS_EVENT, { detail: { tool } }),
  );
}

/** The tool a request to open Settings names, if it names one this page knows. */
export function toolAsked(event: Event): Tool | null {
  if (!(event instanceof CustomEvent)) return null;
  const detail: unknown = event.detail;
  if (typeof detail !== "object" || detail === null) return null;
  const { tool } = detail as Record<string, unknown>;
  return isTool(tool) ? tool : null;
}
