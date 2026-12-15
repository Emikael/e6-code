// Where Settings opens: at its top, at one tool's row (BD-009), at a section, or at a new agent's row (BD-010).
import { isTool, OPEN_SETTINGS_EVENT, type Tool } from "../coding-tools.ts";

/** A section that Settings can be opened at. */
export type SectionAsked = "agents" | "codingTools";

/** A request to open Settings somewhere; each request is a new object, so a repeat moves there again. */
export type OpenAt =
  | { readonly tool: Tool }
  | { readonly section: SectionAsked }
  | { readonly newAgent: true };

const isSection = (value: unknown): value is SectionAsked =>
  value === "agents" || value === "codingTools";

/** Opens Settings at a section, or at a new agent's row; `openSettingsAt` opens it at a tool's row. */
export function openSettingsTo(at: OpenAt) {
  window.dispatchEvent(new CustomEvent(OPEN_SETTINGS_EVENT, { detail: at }));
}

/** Where a request to open Settings asks for, if it names a place this page knows; otherwise its top. */
export function askedAt(event: Event): OpenAt | null {
  if (!(event instanceof CustomEvent)) return null;
  const detail: unknown = event.detail;
  if (typeof detail !== "object" || detail === null) return null;
  const { tool, section, newAgent } = detail as Record<string, unknown>;
  if (isTool(tool)) return { tool };
  if (isSection(section)) return { section };
  if (newAgent === true) return { newAgent };
  return null;
}
