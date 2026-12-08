import { invoke } from "@tauri-apps/api/core";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App.tsx";
import { installPageGuards } from "./page-guards.ts";
import { crossfadeSpaces } from "./space-crossfade.ts";
import { followTheme } from "./theme/appearance.ts";
import "./theme/values.css";
import "./styles.css";

// A Mac app, not a web page: a release build shows no web page menu, and nothing dropped replaces the page.
installPageGuards(window, { release: import.meta.env.PROD });

// Sets the appearance before React draws, from the core's marks, then follows the choice and macOS while the app runs.
const theme = followTheme({
  root: document.documentElement,
  events: window,
  media: (query) => window.matchMedia(query),
  crossfade:
    "startViewTransition" in document
      ? (update) => document.startViewTransition(update)
      : undefined,
  save: (choice) => invoke("choose_theme", { choice }),
});

// A switch of space crossfades the content column the same way (BD-004).
const crossfade = crossfadeSpaces({
  root: document.documentElement,
  media: (query) => window.matchMedia(query),
  start:
    "startViewTransition" in document
      ? (update) => document.startViewTransition(update)
      : undefined,
});

const container = document.getElementById("root");
if (!container) throw new Error("index.html has no element with id root.");

createRoot(container).render(
  <StrictMode>
    <App theme={theme} crossfade={crossfade} />
  </StrictMode>,
);
