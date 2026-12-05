import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { type MouseEvent, useSyncExternalStore } from "react";

import loopOnDark from "../assets/loop/loop-mark-on-dark.svg";
import loopOnLight from "../assets/loop/loop-mark.svg";
import { DockList } from "./dock-list.tsx";
import { FirstRun } from "./first-run.tsx";
import { PromptView } from "./prompt.tsx";
import { useRepositories } from "./repositories.ts";

/** From this window width up, in points, the full dock shows; below it the dock is narrow (BD-002, narrow windows). */
export const FULL_DOCK_FROM = 1120;

type DockWidth = "full" | "narrow";

const dockWidth = (): DockWidth =>
  window.innerWidth < FULL_DOCK_FROM ? "narrow" : "full";

function followResize(changed: () => void): () => void {
  window.addEventListener("resize", changed);
  return () => window.removeEventListener("resize", changed);
}

/**
 * Pressing a drag strip moves the window, as pressing a title bar does. The second press of a double-click asks the
 * core to do what macOS's setting for a double-click on a title bar says. Other mouse buttons do nothing.
 */
function onDragStripPress(event: MouseEvent) {
  if (event.button !== 0) return;
  const move =
    event.detail === 2
      ? invoke("title_bar_double_click")
      : getCurrentWindow().startDragging();
  move.catch((error: unknown) => {
    console.error("Could not move the window.", error);
  });
}

/** What the foot says in the narrow dock, where the Loop stands alone: its VoiceOver label and its tooltip. */
const NARROW_FOOT = { role: "img", "aria-label": "E6 Code", title: "E6 Code" };

/**
 * What the content says when the page couldn't get the repositories from the core: what happened, then what to do
 * (design §9). VoiceOver reads it out as it shows.
 */
function CouldNotShow() {
  return (
    <div className="could-not-show" role="alert">
      <h1 className="could-not-show-title">
        E6 Code couldn't show your repositories
      </h1>
      <p className="could-not-show-line">Quit E6 Code and open it again.</p>
    </div>
  );
}

/**
 * The app shell (BD-002): the dock, a navigation region, then the content, the main region. Behind them one Iris
 * glow, and over them the drag strips: the dock's top 56 px and the window's top 28 px. VoiceOver skips the glow and
 * the strips. The strips sit outside the dock and the content, so they still move the window while a dialog shows.
 * The dock's foot holds the Loop and "E6 Code"; in the narrow dock the Loop stands alone and carries the name. Both of
 * the art's Loops are in the page, and the style sheet shows the one for the current appearance.
 *
 * BD-003 fills it from the core's repositories once the core answers: the dock lists them above the foot, and while
 * there is none the content shows first run, whose hero glow takes the shell's place. With repositories present an
 * offer or message shows as a dialog, and the dock and the content are out of reach until it goes. The content stays
 * empty with a repository open; BD-004 fills it. When the page can't get the repositories, the content says so.
 */
export function App() {
  const dock = useSyncExternalStore(followResize, dockWidth);
  const narrow = dock === "narrow";
  const answer = useRepositories();
  const shown = typeof answer === "string" ? null : answer;
  const firstRun = shown?.repositories.length === 0;
  const dialog = shown && !firstRun ? shown.prompt : null;

  return (
    <div className="shell" data-dock={dock}>
      {!firstRun && <div className="glow" aria-hidden="true" />}
      <nav className="dock" inert={dialog !== null}>
        {shown && (
          <DockList
            repositories={shown.repositories}
            open={shown.open}
            busy={shown.busy}
            narrow={narrow}
          />
        )}
        <div className="dock-foot" {...(narrow ? NARROW_FOOT : {})}>
          <img
            className="loop loop-on-light"
            src={loopOnLight}
            alt=""
            draggable={false}
          />
          <img
            className="loop loop-on-dark"
            src={loopOnDark}
            alt=""
            draggable={false}
          />
          {!narrow && <span className="dock-name">E6 Code</span>}
        </div>
      </nav>
      <div
        className="drag-strip drag-strip-dock"
        aria-hidden="true"
        onMouseDown={onDragStripPress}
      />
      <main className="content" inert={dialog !== null}>
        {shown && firstRun && (
          <FirstRun prompt={shown.prompt} promptSerial={shown.promptSerial} />
        )}
        {answer === "failed" && <CouldNotShow />}
      </main>
      {shown && dialog && (
        <PromptView prompt={dialog} serial={shown.promptSerial} over="window" />
      )}
      <div
        className="drag-strip drag-strip-top"
        aria-hidden="true"
        onMouseDown={onDragStripPress}
      />
    </div>
  );
}
