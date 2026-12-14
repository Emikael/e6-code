// Each icon comes from its own entry: the package's main types reach its icons through paths that the tests' type
// check (Node's rules) can't follow.
import { FolderOpenIcon } from "@phosphor-icons/react/FolderOpen";
import type { Event as CoreEvent } from "@tauri-apps/api/event";
import { type DragDropEvent, getCurrentWebview } from "@tauri-apps/api/webview";
import { type RefObject, useEffect, useRef, useSyncExternalStore } from "react";

import loopOnDark from "../assets/loop/loop-mark-on-dark.svg";
import loopOnLight from "../assets/loop/loop-mark.svg";
import { PromptView } from "./prompt.tsx";
import { type Prompt, send } from "./repositories.ts";

/**
 * Takes what is dropped from Finder on the drop zone, while first run shows. On macOS the web view gives a drop's place
 * from its top left in points, which are the page's CSS pixels at any screen scale, though the event's type calls the
 * place physical. So the place is compared with the zone as it comes, never divided by the scale. What is dropped
 * elsewhere is left alone. The page only says that the drop landed there: the core adds what macOS told it was dropped,
 * never a folder the page names.
 */
function useDropsOn(zone: RefObject<HTMLElement | null>) {
  useEffect(() => {
    let stopped = false;
    let stopListening: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((event: CoreEvent<DragDropEvent>) => {
        if (event.payload.type !== "drop") return;
        const at = event.payload.position;
        const box = zone.current?.getBoundingClientRect();
        if (!box) return;
        const inside =
          at.x >= box.left &&
          at.x <= box.right &&
          at.y >= box.top &&
          at.y <= box.bottom;
        if (inside) send("add_dropped");
      })
      .then((stop) => {
        if (stopped) stop();
        else stopListening = stop;
      })
      .catch((error: unknown) => {
        console.error("Could not take drops.", error);
      });
    return () => {
      stopped = true;
      stopListening?.();
    };
  }, [zone]);
}

/** Up to this window height, in points, first run shows the compact hero (screen 5, short windows). */
export const COMPACT_HERO_UP_TO = 600;

type Hero = "full" | "compact";

const heroFor = (): Hero =>
  window.innerHeight <= COMPACT_HERO_UP_TO ? "compact" : "full";

function followResize(changed: () => void): () => void {
  window.addEventListener("resize", changed);
  return () => window.removeEventListener("resize", changed);
}

/**
 * First run (BD-003, screen 5): shown while the app holds no repository. The Loop over its Iris glow, the title and
 * line, and one card for a local folder, with its drop zone, Choose folder… and its key. An offer or message about the
 * folder being added shows under the card. A window at most 600 px tall gets the compact hero, the Loop beside the
 * title, so the minimum size, 600 × 400, needs no scrolling; the switch follows each resize at once.
 */
export function FirstRun({
  prompt,
  promptSerial,
}: {
  prompt: Prompt | null;
  promptSerial: number;
}) {
  const zone = useRef<HTMLDivElement>(null);
  useDropsOn(zone);
  const hero = useSyncExternalStore(followResize, heroFor);

  return (
    <div className="first-run" data-hero={hero}>
      <div className="first-run-hero">
        <div className="hero-glow" aria-hidden="true" />
        <div className="first-run-head">
          <img
            className="hero-loop loop-on-light"
            src={loopOnLight}
            alt=""
            draggable={false}
          />
          <img
            className="hero-loop loop-on-dark"
            src={loopOnDark}
            alt=""
            draggable={false}
          />
          <h1 className="first-run-title">Bring your first repository</h1>
        </div>
        <p className="first-run-line">
          Agents work in your own folders. Nothing is pushed without you.
        </p>
        <section className="folder-card glass-card">
          <div className="folder-card-head">
            <h2 className="folder-card-title">
              <FolderOpenIcon className="folder-card-icon" aria-hidden="true" />
              Add a local folder
            </h2>
            <kbd className="keycap">⌘O</kbd>
          </div>
          <div className="drop-zone" ref={zone}>
            <span className="drop-zone-title">Drop a folder here</span>
            <span className="drop-zone-line">
              Any git repository on this Mac
            </span>
          </div>
          <div className="folder-card-actions">
            <button
              type="button"
              className="button button-primary"
              aria-keyshortcuts="Meta+O"
              onClick={() => send("add_repository")}
            >
              Choose folder…
            </button>
            <p className="folder-card-note">
              Not a git repository yet? E6 Code offers to set one up.
            </p>
          </div>
        </section>
        {prompt && (
          <PromptView prompt={prompt} serial={promptSerial} over="firstRun" />
        )}
      </div>
    </div>
  );
}
