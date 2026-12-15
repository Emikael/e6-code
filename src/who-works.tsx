import { ArrowSquareOutIcon } from "@phosphor-icons/react/ArrowSquareOut";
import { CheckIcon } from "@phosphor-icons/react/Check";
import {
  type CSSProperties,
  type KeyboardEvent,
  type ReactNode,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import {
  type AgentsView,
  type Look,
  type Member,
  type Start,
  startAgents,
} from "./agents.ts";
import {
  getTool,
  signIn,
  TOOLS,
  type Tool,
  type ToolRow,
} from "./coding-tools.ts";
import { Face } from "./face.tsx";
import { letterOf } from "./letter.ts";
import { nameColours } from "./visor.ts";

export const toolName = (tool: Tool) =>
  TOOLS.find(({ id }) => id === tool)?.name ?? tool;

/** A member's face on 5b, as the drawing has it (design §5.1). */
const FACE_SIZE = 30;

/** A name in its look's colour (colours.json, name_rule); the stylesheet picks the appearance's. */
export function nameStyle(look: Look): CSSProperties {
  const { dark, light } = nameColours(look.colour);
  return {
    "--who-name-dark": dark,
    "--who-name-light": light,
  } as CSSProperties;
}

/** How VoiceOver reads an agent: its name, role and coding tool, without the face. */
const spoken = ({ name, role, tool }: Member) =>
  [name, role, tool === null ? null : toolName(tool)]
    .filter((part) => part !== null && part !== "")
    .join(", ");

/** A tool in the words of 5b's chips (design §4): its name when it can run, else its name and what stops it. */
export function toolWords({ tool, state }: Pick<ToolRow, "tool" | "state">) {
  const name = toolName(tool);
  switch (state) {
    case "ready":
    case "found":
      return name;
    case "signedOut":
      return `${name} · sign in`;
    case "changeable":
      return `${name} · can't run`;
    case "cantRunYet":
      return `${name} · can't run yet`;
    case "notFound":
      return `${name} · not found`;
    case "checking":
      return `${name} · checking…`;
  }
}

/** One tool's chip in the tools row, in the design's words for 5b (design §4). */
function ToolChip({ row }: { readonly row: ToolRow }) {
  const words = toolWords(row);
  const plain = (
    <span className="tool-chip" data-tone="neutral">
      {words}
    </span>
  );
  switch (row.state) {
    case "ready":
    case "found":
      return (
        <span className="tool-chip" data-tone="ok">
          <CheckIcon aria-hidden="true" size={12} weight="bold" />
          {words}
        </span>
      );
    case "signedOut":
      return (
        <button
          type="button"
          className="tool-chip who-sign-in"
          data-tone="warn"
          onClick={() => {
            if (row.tool === "claudeCode" || row.tool === "codex")
              signIn(row.tool);
          }}
        >
          {words}
        </button>
      );
    default:
      return plain;
  }
}

/** One of the two options: a radio button with its title, its line and its agents. */
function Option({
  title,
  tag,
  line,
  members,
  checked,
  disabled,
  onChoose,
  onMove,
}: {
  readonly title: string;
  readonly tag?: string;
  readonly line: string;
  readonly members: readonly Member[];
  readonly checked: boolean;
  readonly disabled: boolean;
  readonly onChoose: () => void;
  readonly onMove: (event: KeyboardEvent<HTMLDivElement>) => void;
}): ReactNode {
  const id = useId();
  return (
    <div
      role="radio"
      className="who-option"
      aria-checked={checked}
      aria-disabled={disabled || undefined}
      aria-labelledby={`${id}-title`}
      aria-describedby={`${id}-line ${id}-agents`}
      tabIndex={checked ? 0 : -1}
      onClick={() => {
        if (!disabled) onChoose();
      }}
      onKeyDown={onMove}
    >
      <div className="who-option-head">
        <span id={`${id}-title`} className="who-option-title">
          {title}
        </span>
        {tag !== undefined && <span className="who-option-tag">{tag}</span>}
      </div>
      <p id={`${id}-line`} className="who-option-line">
        {line}
      </p>
      <span id={`${id}-agents`} className="visually-hidden">
        {members.map(spoken).join(". ")}
      </span>
      <ul className="who-members" aria-hidden="true">
        {members.map((member) => (
          <li key={member.name} className="who-member">
            <Face look={member.look} size={FACE_SIZE} />
            <span className="who-member-name" style={nameStyle(member.look)}>
              {member.name}
            </span>
            <span className="who-member-role">{member.role}</span>
            {member.tool !== null && (
              <span className="who-member-tool">{toolName(member.tool)}</span>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

/** Whether Return pressed on `target` is the page's own, rather than a control's or the dock's. */
function returnIsThePage(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return true;
  if (target.closest("nav, [role='dialog'], [role='alertdialog']"))
    return false;
  if (target.closest("[role='radio']")) return true;
  return !target.closest(
    "button, a, input, select, textarea, [role='button'], [role='link'], [role='menuitem'], [role='treeitem'], [role='tab']",
  );
}

/**
 * Screen 5b, "Who works for you?" (BD-010): the open repository's glyph and a chip with its name, the two options as one
 * group of radio buttons, the coding tools on this Mac, and the action button. Return starts from anywhere on the page,
 * except on another button or link, which it presses, and in the dock, which it leaves alone. A start sends one ask,
 * also after a double click or with Return held down; only a start that created nothing lets the next one go.
 */
export function WhoWorks({
  repository,
  added,
  view,
  choice,
  active,
  onChoose,
  onStarted,
}: {
  readonly repository: { readonly name: string; readonly colour: string };
  /** The repository was just added, rather than opened at a start or switched to. */
  readonly added: boolean;
  readonly view: AgentsView;
  readonly choice: Start;
  /** False while a dialog shows over the window: Return is the dialog's. */
  readonly active: boolean;
  readonly onChoose: (choice: Start) => void;
  readonly onStarted: () => void;
}) {
  const id = useId();
  const starting = useRef(false);
  const [pending, setPending] = useState(false);
  const nothing = view.offer.kind === "nothing";
  const off = nothing || view.offer.kind === "waiting";
  const group = useRef<HTMLDivElement>(null);

  const start = () => {
    if (off || starting.current) return;
    starting.current = true;
    setPending(true);
    void startAgents(choice).then((started) => {
      if (started === "created" || started === "alreadyChosen") {
        onStarted();
        return;
      }
      starting.current = false;
      setPending(false);
    });
  };
  const startNow = useRef(start);
  useLayoutEffect(() => {
    startNow.current = start;
  });

  useEffect(() => {
    if (!active) return;
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (
        event.key !== "Enter" ||
        event.repeat ||
        event.defaultPrevented ||
        event.metaKey ||
        event.ctrlKey ||
        event.altKey ||
        event.shiftKey ||
        !returnIsThePage(event.target)
      ) {
        return;
      }
      event.preventDefault();
      startNow.current();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [active]);

  /** The arrow keys move to the other option and choose it. */
  const move = (event: KeyboardEvent<HTMLDivElement>) => {
    if (
      !["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(
        event.key,
      ) ||
      event.metaKey ||
      event.ctrlKey ||
      event.altKey
    ) {
      return;
    }
    event.preventDefault();
    if (nothing) return;
    const next: Start = choice === "team" ? "one" : "team";
    onChoose(next);
    group.current
      ?.querySelectorAll<HTMLElement>('[role="radio"]')
      .item(next === "team" ? 0 : 1)
      .focus();
  };

  const firstAgent = view.one[0]?.name ?? "Builder";
  return (
    <div className="who">
      <div className="who-top">
        <span
          className="glyph who-glyph"
          data-colour={repository.colour}
          aria-hidden="true"
        >
          {letterOf(repository.name)}
        </span>
        {added ? (
          <p className="tool-chip who-chip" data-tone="ok">
            <CheckIcon aria-hidden="true" size={12} weight="bold" />
            {`${repository.name} is added`}
          </p>
        ) : (
          <p className="tool-chip who-chip" data-tone="neutral">
            {`${repository.name} opens after you choose`}
          </p>
        )}
        <h1 id={`${id}-title`} className="who-title">
          Who works for you?
        </h1>
        <p className="who-line">
          Start with a team or with one agent. You can add, change or remove
          agents at any time.
        </p>
      </div>
      <div
        role="radiogroup"
        className="who-options"
        aria-labelledby={`${id}-title`}
        aria-disabled={nothing || undefined}
        ref={group}
      >
        <Option
          title="Start with a developer team"
          tag="Ready-made"
          line="Five agents, one role each. Rename, remove or change any of them later in Settings."
          members={view.team}
          checked={choice === "team"}
          disabled={nothing}
          onChoose={() => onChoose("team")}
          onMove={move}
        />
        <Option
          title="Start with one agent"
          line="One agent takes every task. Add others when you need them."
          members={view.one}
          checked={choice === "one"}
          disabled={nothing}
          onChoose={() => onChoose("one")}
          onMove={move}
        />
      </div>
      <section className="who-tools" aria-labelledby={`${id}-tools`}>
        <h2 id={`${id}-tools`} className="who-tools-title">
          Coding tools on this Mac
        </h2>
        <ul className="who-tool-chips" aria-labelledby={`${id}-tools`}>
          {view.tools.map((row) => (
            <li key={row.tool}>
              <ToolChip row={row} />
            </li>
          ))}
        </ul>
        {nothing && (
          <div className="who-install">
            <p className="who-install-title">Install a coding tool</p>
            <button
              type="button"
              className="who-link"
              aria-label="Get Claude Code, opens in your browser"
              onClick={() => getTool("claudeCode")}
            >
              Get Claude Code
              <ArrowSquareOutIcon aria-hidden="true" size={14} />
            </button>
            <button
              type="button"
              className="who-link"
              aria-label="Get Codex, opens in your browser"
              onClick={() => getTool("codex")}
            >
              Get Codex
              <ArrowSquareOutIcon aria-hidden="true" size={14} />
            </button>
          </div>
        )}
      </section>
      <div className="who-action">
        <button
          type="button"
          className="button button-primary"
          disabled={off || pending}
          onClick={start}
        >
          {choice === "team"
            ? "Start with this team"
            : `Start with ${firstAgent}`}
          <kbd className="who-key" aria-hidden="true">
            ↵
          </kbd>
        </button>
      </div>
    </div>
  );
}
