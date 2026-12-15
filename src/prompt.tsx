import { type KeyboardEvent, useEffect, useId, useRef, useState } from "react";

import {
  type PlainCommand,
  type Prompt,
  type Refusal,
  send,
} from "./repositories.ts";

/** A button of an offer or message, and the command it sends. The last one is the primary. */
type Choice = readonly [label: string, command: PlainCommand];

interface Words {
  title: string;
  /** The explanation, in plain words. */
  lines: string[];
  /** Git's own message, shown as it came. */
  detail?: string;
  choices: Choice[];
}

const OK: Choice[] = [["OK", "leave_offer"]];
const cancelOr = (label: string, command: PlainCommand): Choice[] => [
  ["Cancel", "leave_offer"],
  [label, command],
];

const REFUSALS: Record<Refusal, string> = {
  bare: "It's a bare repository, which has no folder to work in.",
  mainBare:
    "It's a linked worktree of a bare repository, which has no folder to work in.",
  mainGone: "It's a linked worktree whose main repository is gone.",
  mainAtHomeOrDiskTop:
    "It's a linked worktree whose main repository is at your home folder or a disk's top folder, which E6 Code doesn't add.",
  mainUnrecorded:
    "It's a linked worktree of a repository whose git data is kept apart from its folder, and git doesn't record where that folder is.",
  gitDataAtHomeOrDiskTop:
    "It's inside git's own data, not a folder to work in.",
  gitDataWithoutFolder:
    "It's inside git's own data, and E6 Code can't find the folder that data belongs to.",
};

const TRY_AGAIN = "Check the folder, then try again.";

/** The words of each offer and message (design §4, screen 5's states, and §9; decision 0004 for the rest). */
function wordsOf(prompt: Prompt): Words {
  switch (prompt.kind) {
    case "offerInit":
      return {
        title: `${prompt.name} isn't a git repository`,
        lines: [
          "Worktrees, checkpoints and diffs need git. Initialize git sets up an empty repository in the folder, and your files stay as they are.",
        ],
        choices: cancelOr("Initialize git", "accept_offer"),
      };
    case "offerTop":
      return {
        title: `${prompt.name} is inside ${prompt.top}`,
        lines: [
          `E6 Code adds whole repositories. Add the repository's top folder, ${prompt.top}, instead.`,
        ],
        choices: cancelOr(`Add ${prompt.top}`, "accept_offer"),
      };
    case "offerMain":
      return {
        title: `${prompt.name} is a linked worktree of ${prompt.main}`,
        lines: [
          `E6 Code adds whole repositories. Add the main repository, ${prompt.main}, instead.`,
        ],
        choices: cancelOr(`Add ${prompt.main}`, "accept_offer"),
      };
    case "refused":
      return {
        title: `${prompt.name} can't be added`,
        lines: [REFUSALS[prompt.reason], "Choose another folder."],
        choices: OK,
      };
    case "homeOrDiskTop":
      return {
        title: `E6 Code doesn't add ${prompt.name}`,
        lines: [
          "E6 Code doesn't add your home folder or a disk's top folder. Choose a project folder inside it.",
        ],
        choices: OK,
      };
    case "already":
      return {
        title: `${prompt.name} is already in E6 Code`,
        lines: [],
        choices: cancelOr("Open it", "open_added"),
      };
    case "unreadable":
      return {
        title: `macOS denied access to ${prompt.name}`,
        lines: [
          "E6 Code can't read this folder. Allow access in System Settings, under Privacy & Security, or choose another folder.",
        ],
        choices: cancelOr("Choose another folder", "choose_another_folder"),
      };
    case "chooserDidntOpen":
      return {
        title: "The folder chooser didn't open",
        lines: ["macOS didn't open it, so nothing was added."],
        choices: cancelOr("Try again", "choose_another_folder"),
      };
    case "notAFolder":
      return { title: "Drop a folder, not a file", lines: [], choices: OK };
    case "severalFolders":
      return {
        title: "Drop one folder at a time",
        lines: ["E6 Code adds one repository at a time."],
        choices: OK,
      };
    case "noGit":
      return {
        title: "Git isn't installed",
        lines: [
          "E6 Code needs git to add a repository. To install it, run xcode-select --install in Terminal, then add the folder again.",
        ],
        choices: OK,
      };
    case "failed":
      return {
        title: `${prompt.name} couldn't be added`,
        lines: [TRY_AGAIN],
        detail: prompt.message,
        choices: OK,
      };
    case "initFailed":
      return {
        title: `Git couldn't be set up in ${prompt.name}`,
        lines: [`Nothing was added. ${TRY_AGAIN}`],
        detail: prompt.message,
        choices: OK,
      };
    case "notSaved":
      return {
        title: `${prompt.name} couldn't be added. Try again.`,
        lines: [],
        choices: OK,
      };
    case "gitSetUpNotAdded":
      return {
        title: `Git was set up in ${prompt.name}, but the repository wasn't added`,
        lines: [
          "Git's data stays in the folder. Add the folder again to add it.",
        ],
        choices: OK,
      };
  }
}

/** Plain Esc leaves the offer or message. An Esc that holds ⌘, ⌃ or ⌥ isn't a menu item's key, so it does nothing. */
function leaveOnEscape(event: KeyboardEvent) {
  if (event.key !== "Escape") return;
  if (event.metaKey || event.ctrlKey || event.altKey) return;
  event.preventDefault();
  send("leave_offer");
}

/**
 * An offer or message (BD-003). On first run it shows in the first run screen, as a group; with repositories present
 * it shows as a dialog over the window, and the app keeps the dock and the content out of reach meanwhile. Focus moves
 * to the primary button, the last one, each time the prompt's number changes, and goes back to where it was when the
 * prompt goes, if that element is still in the page. Given `focusAfter`, focus goes where that finds instead, as when
 * the prompt closed Settings.
 */
export function PromptView({
  prompt,
  serial,
  over,
  focusAfter,
}: {
  prompt: Prompt;
  /** The prompt's number, from the core's view. */
  serial: number;
  over: "firstRun" | "window";
  /** Where focus goes when the prompt goes, from the element that had focus as it showed. */
  focusAfter?: (before: Element | null) => HTMLElement | null;
}) {
  const words = wordsOf(prompt);
  const titleId = useId();
  const linesId = useId();
  const primary = useRef<HTMLButtonElement>(null);
  const shown = useRef<HTMLDivElement>(null);
  const [focusedBefore] = useState(() => document.activeElement);
  // The one given as the prompt showed: it reads where to go only once the prompt goes.
  const [findAfter] = useState(() => focusAfter);

  useEffect(
    () => () => {
      if (findAfter) findAfter(focusedBefore)?.focus();
      else if (
        focusedBefore instanceof HTMLElement &&
        focusedBefore.isConnected
      ) {
        focusedBefore.focus();
      }
    },
    [focusedBefore, findAfter],
  );
  // The core gives a prompt a new number each time it shows one, the same words again included, and keeps the number
  // in the views it sends while the prompt stays. So a message that comes again takes focus again, and focus the user
  // moved, as to "Choose folder…", stays there while the folder chooser opens and closes. On first run the prompt
  // shows under the card, so first run first scrolls only as far as needed to show all of it (screen 5).
  useEffect(() => {
    if (over === "firstRun")
      shown.current?.scrollIntoView({ block: "nearest" });
    primary.current?.focus();
  }, [serial, over]);

  const said = words.lines.length > 0 || words.detail !== undefined;
  const body = (
    <div
      ref={shown}
      className={over === "window" ? "dialog" : "inline-prompt"}
      role={over === "window" ? "dialog" : "group"}
      aria-modal={over === "window" ? true : undefined}
      aria-labelledby={titleId}
      aria-describedby={said ? linesId : undefined}
      // A click on its words gives it focus, not the page's body, so Esc still leaves. Tab doesn't stop on it.
      tabIndex={-1}
      onKeyDown={(event) => leaveOnEscape(event)}
    >
      <h2 className="prompt-title" id={titleId}>
        {words.title}
      </h2>
      {said && (
        <div className="prompt-lines" id={linesId}>
          {words.detail !== undefined && (
            <p className="prompt-detail">{words.detail}</p>
          )}
          {words.lines.map((line) => (
            <p key={line}>{line}</p>
          ))}
        </div>
      )}
      <div className="prompt-choices">
        {words.choices.map(([label, command], index) => {
          const last = index === words.choices.length - 1;
          return (
            <button
              key={label}
              type="button"
              className={last ? "button button-primary" : "button"}
              ref={last ? primary : undefined}
              onClick={() => send(command)}
            >
              {label}
            </button>
          );
        })}
      </div>
    </div>
  );

  return over === "window" ? <div className="dialog-layer">{body}</div> : body;
}
