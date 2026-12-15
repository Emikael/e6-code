import { ArrowSquareOutIcon } from "@phosphor-icons/react/ArrowSquareOut";
import { CheckIcon } from "@phosphor-icons/react/Check";
import { CircleNotchIcon } from "@phosphor-icons/react/CircleNotch";
import { ClockIcon } from "@phosphor-icons/react/Clock";
import { InfoIcon } from "@phosphor-icons/react/Info";
import { MinusCircleIcon } from "@phosphor-icons/react/MinusCircle";
import { WarningIcon } from "@phosphor-icons/react/Warning";
import {
  type ReactNode,
  type RefObject,
  useEffect,
  useId,
  useState,
} from "react";

import {
  getTool,
  type Shown,
  signIn,
  TOOLS,
  type Tool,
  useCodingTools,
} from "../coding-tools.ts";

/** How long a row with no result yet waits before it reads "Checking…" (BD-009). */
const CHECKING_DELAY_MS = 500;

/** Each state's chip: its words, its icon and its tone (design §4, "Settings › Coding tools"). */
const CHIPS: Record<
  Shown,
  { readonly words: string; readonly icon: ReactNode; readonly tone: string }
> = {
  checking: {
    words: "Checking…",
    icon: <CircleNotchIcon aria-hidden="true" size={14} />,
    tone: "neutral",
  },
  ready: {
    words: "Ready",
    icon: <CheckIcon aria-hidden="true" size={14} />,
    tone: "ok",
  },
  signedOut: {
    words: "Signed out",
    icon: <WarningIcon aria-hidden="true" size={14} />,
    tone: "warn",
  },
  found: {
    words: "Found",
    icon: <InfoIcon aria-hidden="true" size={14} />,
    tone: "neutral",
  },
  changeable: {
    words: "Found",
    icon: <InfoIcon aria-hidden="true" size={14} />,
    tone: "neutral",
  },
  cantRunYet: {
    words: "Found · can't run yet",
    icon: <ClockIcon aria-hidden="true" size={14} />,
    tone: "neutral",
  },
  notFound: {
    words: "Not found",
    icon: <MinusCircleIcon aria-hidden="true" size={14} />,
    tone: "neutral",
  },
};

/** The line under the name, for the states that have one (decision 0011). */
const LINES: Partial<Record<Shown, string>> = {
  signedOut: "E6 Code doesn't use keys set in a Terminal.",
  found: "E6 Code can't tell if you're signed in. Agents can still use it.",
  changeable:
    "E6 Code won't run it: another account on this Mac can change it.",
};

/** The states in which the tool answered E6 Code's questions, so a version it gave can show. */
const ANSWERED: ReadonlySet<Shown> = new Set<Shown>([
  "ready",
  "signedOut",
  "found",
]);

const NAMES: Record<Tool, string> = Object.fromEntries(
  TOOLS.map(({ id, name }) => [id, name]),
) as Record<Tool, string>;

/**
 * Settings › Coding tools (BD-009): five rows, then Check again. Each row's parts are in the order a screen reader
 * reads them, the name, the chip, the version and the line, then its action; the style sheet draws the version after
 * the name. A row with no result yet shows no chip for half a second, then "Checking…"; a row that had a result reads
 * "Checking…" at once when a look clears it. When the core gave no rows, none reads "Checking…", and Check again asks
 * for them again.
 */
export function CodingToolsSection({
  sectionRef,
}: {
  readonly sectionRef: RefObject<HTMLElement | null>;
}) {
  const { rows, unanswered, checkAgain } = useCodingTools();
  const titleId = useId();
  const [waited, setWaited] = useState(false);
  // The tools that have shown a result while Settings is open, kept as the rows change, as React's derived state is.
  const [hadResult, setHadResult] = useState<ReadonlySet<Tool>>(new Set());
  const newResults = rows.filter(
    ({ tool, state }) => state !== "checking" && !hadResult.has(tool),
  );
  if (newResults.length > 0)
    setHadResult(
      new Set([...hadResult, ...newResults.map(({ tool }) => tool)]),
    );

  useEffect(() => {
    const timer = setTimeout(() => setWaited(true), CHECKING_DELAY_MS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <section
      ref={sectionRef}
      className="glass-card settings-card"
      aria-labelledby={titleId}
    >
      <h2 id={titleId} className="settings-card-title" tabIndex={-1}>
        Coding tools
      </h2>
      <ul className="tool-rows">
        {rows.map(({ tool, state, version }) => {
          const name = NAMES[tool];
          const chip = CHIPS[state];
          const showsChip =
            state !== "checking" ||
            (!unanswered && (waited || hadResult.has(tool)));
          const line = LINES[state];
          return (
            <li key={tool} className="tool-row" data-tool={tool} tabIndex={-1}>
              <span className="tool-name">{name}</span>
              {showsChip && (
                <span className="tool-chip" data-tone={chip.tone}>
                  {chip.icon}
                  {chip.words}
                </span>
              )}
              {version !== null && ANSWERED.has(state) && (
                <span className="tool-version">{version}</span>
              )}
              {line && <span className="tool-line">{line}</span>}
              {state === "signedOut" &&
                (tool === "claudeCode" || tool === "codex") && (
                  <button
                    type="button"
                    className="tool-button"
                    aria-label={`Sign in to ${name}`}
                    onClick={() => signIn(tool)}
                  >
                    Sign in
                  </button>
                )}
              {state === "notFound" && (
                <button
                  type="button"
                  className="tool-button"
                  aria-label={`Get ${name}, opens in your browser`}
                  onClick={() => getTool(tool)}
                >
                  Get {name}
                  <ArrowSquareOutIcon aria-hidden="true" size={14} />
                </button>
              )}
            </li>
          );
        })}
      </ul>
      <button
        type="button"
        className="tool-button check-again"
        onClick={checkAgain}
      >
        Check again
      </button>
    </section>
  );
}
