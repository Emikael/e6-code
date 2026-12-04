import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App.tsx";
import { installPageGuards } from "./page-guards.ts";
import { followAppearance } from "./theme/appearance.ts";
import "./theme/values.css";
import "./styles.css";

// A Mac app, not a web page: a release build shows no web page menu, and nothing dropped replaces the page.
installPageGuards(window, { release: import.meta.env.PROD });

// Sets the appearance before React draws, then follows macOS while the app runs.
followAppearance(
  document.documentElement,
  (query) => window.matchMedia(query),
  "startViewTransition" in document
    ? (update) => document.startViewTransition(update)
    : undefined,
);

const container = document.getElementById("root");
if (!container) throw new Error("index.html has no element with id root.");

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
