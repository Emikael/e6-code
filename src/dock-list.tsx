// Each icon's own entry, as in first-run.tsx.
import { FolderDashedIcon } from "@phosphor-icons/react/FolderDashed";
import { FolderLockIcon } from "@phosphor-icons/react/FolderLock";
import { PlusIcon } from "@phosphor-icons/react/Plus";
import {
  type KeyboardEvent,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";

import { letterOf } from "./letter.ts";
import { type Busy, type Listed, type Presence, send } from "./repositories.ts";

const ADD = "Add a repository";
const ADD_HELP = "A git repository on this Mac. Your repositories show here.";

/** The short progress line of a folder being added (decision 0004). */
const STEPS: Record<Busy["step"], string> = {
  adding: "Adding…",
  settingUp: "Setting up git…",
};

/** What an item says, and its icon, when its folder is gone or macOS refuses it (BD-006, decision 0006). */
const FOLDER_STATES: Record<
  Exclude<Presence, "found">,
  { words: string; Icon: typeof FolderDashedIcon }
> = {
  missing: { words: "Folder not found", Icon: FolderDashedIcon },
  refused: { words: "macOS denied access", Icon: FolderLockIcon },
};

const folderStateOf = (repository: Listed) =>
  repository.folder === "found" ? null : FOLDER_STATES[repository.folder];

/**
 * An item's tooltip: its name, and its folder's path when another repository has the same name. In the narrow dock it
 * also says when the folder is gone or refused.
 */
function tooltipOf(
  repository: Listed,
  repositories: Listed[],
  narrow: boolean,
): string {
  const shared = repositories.some(
    (other) => other !== repository && other.name === repository.name,
  );
  const lines = shared ? [repository.name, repository.path] : [repository.name];
  const state = folderStateOf(repository);
  if (narrow && state) lines.push(state.words);
  return lines.join("\n");
}

/**
 * Marks the list as scrolling while its items are taller than its room. Only then does the style sheet make it a scroll
 * view, which cuts off what lies outside it: while every item fits, the open item's glass shadow shows whole.
 */
function markScrolling(list: HTMLElement) {
  list.toggleAttribute("data-scrolls", list.scrollHeight > list.clientHeight);
}

/** Where Tab enters the list: the item moved to with the arrows, while the same repository stays open. */
interface TabStop {
  index: number;
  open: number | null;
}

/**
 * The dock above its foot (BD-003): the Repositories label, the list, and the Add card on first run or the Add row
 * under the items. In the narrow dock each item is its glyph alone, named by its label and tooltip, and the Add
 * control is its icon. The list is one Tab stop; ↑ and ↓ move in it and Return opens the focused repository. When
 * the first repository is added, first run goes, and with it Choose folder… if it had focus: focus then moves to the
 * open repository.
 *
 * BD-006: an item whose folder is gone or refused says so under its name, with an icon, or in the narrow dock in its
 * label and tooltip. A right-click asks the core for the item's menu. After each removal focus moves to the open
 * item, or to the Add control when none is left.
 */
export function DockList({
  repositories,
  open,
  busy,
  narrow,
  removal,
  onOpen,
}: {
  repositories: Listed[];
  open: number | null;
  busy: Busy | null;
  narrow: boolean;
  /** The number of the last removal, which is new for each one. */
  removal: number | null;
  /** Called as the user opens a repository, by a click or Return, the open one included. */
  onOpen: () => void;
}) {
  const statusId = useId();
  const openAt = (index: number) => {
    send("open_repository", { index });
    onOpen();
  };
  const list = useRef<HTMLUListElement>(null);
  const [moved, setMoved] = useState<TabStop | null>(null);
  const tabStop =
    moved !== null && moved.open === open && moved.index < repositories.length
      ? moved.index
      : (open ?? 0);
  const empty = repositories.length === 0;
  const wasEmpty = useRef(empty);

  useEffect(() => {
    const lost =
      document.activeElement === null ||
      document.activeElement === document.body;
    if (wasEmpty.current && !empty && lost) {
      list.current
        ?.querySelectorAll<HTMLButtonElement>("button.repository")
        .item(tabStop)
        ?.focus();
    }
    wasEmpty.current = empty;
  }, [empty, tabStop]);

  // After a removal, the Tab stop and focus move to the open item, or focus to the Add control with none left. The
  // removal the dock first shows was made before, and moves nothing.
  const removalBefore = useRef(removal);
  useEffect(() => {
    if (removal === removalBefore.current) return;
    removalBefore.current = removal;
    setMoved(null);
    const target =
      open === null
        ? list.current?.parentElement?.querySelector<HTMLElement>(
            ".add-card, .add-row",
          )
        : list.current
            ?.querySelectorAll<HTMLButtonElement>("button.repository")
            .item(open);
    target?.focus();
  }, [removal, open]);

  // The items' height is checked against the list's room after each change to the list, before it is drawn, and
  // again each time the room changes, as when the window is resized.
  useLayoutEffect(() => {
    if (list.current) markScrolling(list.current);
  });
  useEffect(() => {
    const element = list.current;
    if (!element) return;
    const observer = new ResizeObserver(() => markScrolling(element));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  function moveOrOpen(event: KeyboardEvent, index: number) {
    const modified = event.metaKey || event.ctrlKey || event.altKey;
    if (event.key === "Enter") {
      // Return opens. With ⌘, ⌃ or ⌥ held it does nothing, so the button's own click on Return is kept back too.
      event.preventDefault();
      if (!modified) openAt(index);
      return;
    }
    if (modified) return;
    const step =
      event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const to = Math.min(Math.max(index + step, 0), repositories.length - 1);
    setMoved({ index: to, open });
    const buttons =
      list.current?.querySelectorAll<HTMLButtonElement>("button.repository");
    buttons?.item(to).focus();
  }

  return (
    <>
      {!narrow && (
        <div className="dock-eyebrow" aria-hidden="true">
          Repositories
        </div>
      )}
      <ul className="repository-list" aria-label="Repositories" ref={list}>
        {repositories.map((repository, index) => {
          const state = folderStateOf(repository);
          const status = `${statusId}-${index}`;
          const name = (
            <span className="repository-name">{repository.name}</span>
          );
          return (
            <li key={repository.path}>
              <button
                type="button"
                className="repository"
                aria-current={index === open ? "page" : undefined}
                aria-label={
                  narrow
                    ? [repository.name, state?.words].filter(Boolean).join(", ")
                    : undefined
                }
                aria-describedby={!narrow && state ? status : undefined}
                title={tooltipOf(repository, repositories, narrow)}
                tabIndex={index === tabStop ? 0 : -1}
                onClick={() => openAt(index)}
                onKeyDown={(event) => moveOrOpen(event, index)}
                onContextMenu={(event) => {
                  event.preventDefault();
                  send("repository_menu", { index });
                }}
              >
                <span
                  className="glyph"
                  data-colour={repository.colour}
                  aria-hidden="true"
                >
                  {letterOf(repository.name)}
                </span>
                {!narrow &&
                  (state ? (
                    <span className="repository-words">
                      {name}
                      <span
                        className="repository-status"
                        id={status}
                        aria-hidden="true"
                      >
                        <state.Icon aria-hidden="true" size={12} />
                        {state.words}
                      </span>
                    </span>
                  ) : (
                    name
                  ))}
              </button>
            </li>
          );
        })}
        {busy && (
          <li className="repository repository-busy" title={busy.name}>
            <span className="glyph" aria-hidden="true">
              {letterOf(busy.name)}
            </span>
            <span
              className={narrow ? "busy-text visually-hidden" : "busy-text"}
            >
              <span className="busy-name">{busy.name}</span>
              <span className="busy-step">{STEPS[busy.step]}</span>
            </span>
          </li>
        )}
      </ul>
      <AddButton firstRun={empty} narrow={narrow} />
    </>
  );
}

/**
 * The Add control, which opens the folder chooser: on first run a card that says what to add, with repositories
 * present a row under them; in the narrow dock either is its icon alone, named by its label and tooltip.
 */
function AddButton({
  firstRun,
  narrow,
}: {
  firstRun: boolean;
  narrow: boolean;
}) {
  const titleId = useId();
  const helpId = useId();
  const kind = firstRun ? "add-card" : "add-row";
  const add = () => send("add_repository");

  if (narrow) {
    return (
      <button
        type="button"
        className={kind}
        aria-label={ADD}
        title={ADD}
        onClick={add}
      >
        <PlusIcon className="add-icon" aria-hidden="true" />
      </button>
    );
  }
  if (firstRun) {
    return (
      <button
        type="button"
        className={kind}
        aria-labelledby={titleId}
        aria-describedby={helpId}
        onClick={add}
      >
        <PlusIcon className="add-icon" aria-hidden="true" />
        <span className="add-card-words">
          <span className="add-card-title" id={titleId}>
            {ADD}
          </span>
          <span className="add-card-help" id={helpId}>
            {ADD_HELP}
          </span>
        </span>
      </button>
    );
  }
  return (
    <button type="button" className={kind} onClick={add}>
      <PlusIcon className="add-icon" aria-hidden="true" />
      <span className="add-row-label">{ADD}</span>
    </button>
  );
}
