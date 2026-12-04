import { useSyncExternalStore } from "react";

import loopOnDark from "../assets/loop/loop-mark-on-dark.svg";
import loopOnLight from "../assets/loop/loop-mark.svg";

/** From this window width up, in points, the full dock shows; below it the dock is narrow (BD-002, narrow windows). */
export const FULL_DOCK_FROM = 1120;

type DockWidth = "full" | "narrow";

const dockWidth = (): DockWidth =>
  window.innerWidth < FULL_DOCK_FROM ? "narrow" : "full";

function followResize(changed: () => void): () => void {
  window.addEventListener("resize", changed);
  return () => window.removeEventListener("resize", changed);
}

/** What the foot says in the narrow dock, where the Loop stands alone: its VoiceOver label and its tooltip. */
const NARROW_FOOT = { role: "img", "aria-label": "E6 Code", title: "E6 Code" };

/**
 * The app shell (BD-002): the dock, a navigation region, then the content, the main region, which stays empty in
 * this slice. Behind them one Iris glow, which VoiceOver skips. The dock's foot holds the Loop and "E6 Code"; in the
 * narrow dock the Loop stands alone and carries the name. Both of the art's Loops are in the page, and the style sheet
 * shows the one for the current appearance.
 */
export function App() {
  const dock = useSyncExternalStore(followResize, dockWidth);
  const narrow = dock === "narrow";

  return (
    <div className="shell" data-dock={dock}>
      <div className="glow" aria-hidden="true" />
      <nav className="dock">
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
      <main className="content" />
    </div>
  );
}
