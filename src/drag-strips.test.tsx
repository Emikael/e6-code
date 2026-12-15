// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";
import {
  clearMocks,
  fakeCore,
  listed,
  settle,
  view,
} from "./test-support/core.ts";
import { declarations } from "./test-support/css.ts";
import { clearMarks, testTheme } from "./test-support/theme.ts";

// BD-002 "Moving the window": dragging the top 56 px of the dock, or the top 28 px of the rest of the window, moves
// the window, and a double-click there does what macOS's setting for a double-click on a title bar says. Under jsdom,
// Vite rewrites new URL(…, import.meta.url) to a web address, so paths are built from this file's.
const HERE = dirname(fileURLToPath(import.meta.url));

/** The commands the page sent to the core, in order, but for those that keep it up to date with the core. */
let sent: () => string[] = () => [];

beforeEach(() => {
  sent = fakeCore(
    view({ repositories: [listed("factory-app")], open: 0 }),
  ).commands;
});

afterEach(() => {
  cleanup();
  clearMocks();
  clearMarks();
});

function strips() {
  const { container } = render(<App theme={testTheme()} />);
  const dock = container.querySelector(".drag-strip-dock");
  const top = container.querySelector(".drag-strip-top");
  if (!dock || !top) throw new Error("a drag strip is missing");
  return { container, dock, top };
}

describe("the drag strips", () => {
  it("are the dock's top and the window's top, outside the dock and the content, and VoiceOver skips them", () => {
    const { container, dock, top } = strips();
    expect(container.querySelectorAll(".drag-strip")).toHaveLength(2);
    for (const strip of [dock, top]) {
      expect(strip.parentElement).toBe(container.querySelector(".shell"));
      expect(strip.getAttribute("aria-hidden")).toBe("true");
    }
  });

  // A dialog makes the dock and the content unreachable (inert), but the window still moves.
  it("still move the window while a dialog shows", async () => {
    const commands = fakeCore(
      view({
        repositories: [listed("factory-app")],
        open: 0,
        prompt: { kind: "already", name: "factory-app" },
      }),
    ).commands;
    const { dock, top } = strips();
    await vi.waitFor(() => expect(screen.getByRole("dialog")).toBeDefined());
    for (const strip of [dock, top]) {
      expect(strip.closest("[inert]")).toBeNull();
    }
    fireEvent.mouseDown(dock, { button: 0, detail: 1 });
    await vi.waitFor(() =>
      expect(commands()).toEqual(["plugin:window|start_dragging"]),
    );
  });

  it.each(["dock", "top"] as const)(
    "move the window when the %s strip is pressed",
    async (which) => {
      const strip = strips()[which];
      fireEvent.mouseDown(strip, { button: 0, detail: 1 });
      await vi.waitFor(() =>
        expect(sent()).toEqual(["plugin:window|start_dragging"]),
      );
    },
  );

  it.each(["dock", "top"] as const)(
    "ask the core to do what macOS's setting says on a double-click on the %s strip",
    async (which) => {
      const strip = strips()[which];
      fireEvent.mouseDown(strip, { button: 0, detail: 2 });
      await vi.waitFor(() =>
        expect(sent()).toEqual(["title_bar_double_click"]),
      );
    },
  );

  it("leave the other mouse buttons alone", async () => {
    const { dock, top } = strips();
    fireEvent.mouseDown(dock, { button: 2, detail: 1 });
    fireEvent.mouseDown(top, { button: 1, detail: 1 });
    await settle();
    expect(sent()).toEqual([]);
  });
});

describe("the drag strips' styles", () => {
  const sheet = declarations(readFileSync(join(HERE, "styles.css"), "utf8"));
  const rule = (selector: string) =>
    Object.fromEntries(
      sheet
        .filter(
          (declaration) =>
            declaration.blocks.length === 1 &&
            declaration.blocks[0] === selector,
        )
        .map((declaration) => [declaration.property, declaration.value]),
    );

  it("lay each strip across the top of the window, the dock's only as wide as the dock in both its widths", () => {
    expect(rule(".drag-strip")).toMatchObject({
      position: "absolute",
      top: "0",
      left: "0",
      right: "0",
    });
    expect(rule(".shell")).toMatchObject({ position: "relative" });
    // The shell sets the dock's width for both widths, and the strip, the shell's child, reads it as the dock does.
    expect(rule(".drag-strip-dock")).toMatchObject({
      right: "auto",
      width: "var(--dock-width)",
    });
    expect(rule(".dock").width).toBe("var(--dock-width)");
    expect(rule('.shell[data-dock="narrow"] .drag-strip-dock')).toEqual({});
  });

  it("make the dock's strip 56 px high and the window's 28 px", () => {
    expect(rule(".drag-strip-dock")).toMatchObject({ height: "56px" });
    expect(rule(".drag-strip-top")).toMatchObject({ height: "28px" });
  });
});

describe("the main window's permissions", () => {
  // BD-003: the page also hears the core's changes to the repositories, and drops from Finder, which are events. The
  // core refuses a command of its own that no permission here allows. A new permission fails this list until it is
  // added. A new command doesn't: src-tauri/tests/config.rs checks that each command the core registers is allowed
  // here.
  it("let the page start moving the window, hear the core's events and send the app's commands, and nothing else", () => {
    const capability = JSON.parse(
      readFileSync(
        join(HERE, "../src-tauri/capabilities/main-window.json"),
        "utf8",
      ),
    ) as { permissions: unknown };
    expect(capability.permissions).toEqual([
      "core:window:allow-start-dragging",
      "core:event:allow-listen",
      "core:event:allow-unlisten",
      "allow-title-bar-double-click",
      "allow-repositories",
      "allow-add-repository",
      "allow-choose-another-folder",
      "allow-add-dropped",
      "allow-accept-offer",
      "allow-leave-offer",
      "allow-open-added",
      "allow-open-repository",
      "allow-repository-menu",
      "allow-choose-theme",
      "allow-shortcuts",
      "allow-coding-tools",
      "allow-check-tools-again",
      "allow-get-tool",
      "allow-sign-in-tool",
      "allow-agents",
      "allow-start-agents",
      "allow-rename-agent",
      "allow-set-agent-tool",
      "allow-add-agent",
      "allow-remove-agent",
    ]);
  });
});
