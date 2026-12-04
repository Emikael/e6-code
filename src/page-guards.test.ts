// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";

import { installPageGuards } from "./page-guards.ts";
import { declarations } from "./test-support/css.ts";

// BD-002 "A Mac app, not a web page". Under jsdom, Vite rewrites new URL(…, import.meta.url) to a web address, so
// paths are built from this file's.
const HERE = dirname(fileURLToPath(import.meta.url));
const read = (file: string) => readFileSync(join(HERE, file), "utf8");

let removeGuards: (() => void) | undefined;
afterEach(() => {
  removeGuards?.();
  removeGuards = undefined;
  document.body.replaceChildren();
});

/** Sends a cancelable event of this type to the target, and says whether the page stopped its default action. */
function dispatch(target: EventTarget, type: string): boolean {
  const event = new Event(type, { bubbles: true, cancelable: true });
  target.dispatchEvent(event);
  return event.defaultPrevented;
}

function element(html: string): Element {
  document.body.insertAdjacentHTML("beforeend", html);
  const added = document.body.lastElementChild;
  if (!added) throw new Error("nothing was added");
  return added;
}

describe("the page guards in a release build", () => {
  it("show no web page menu on right-click", () => {
    removeGuards = installPageGuards(window, { release: true });
    expect(dispatch(element("<div>E6 Code</div>"), "contextmenu")).toBe(true);
    expect(dispatch(document.body, "contextmenu")).toBe(true);
  });

  it("keep the text menu (Cut, Copy, Paste) in a field you can type in", () => {
    removeGuards = installPageGuards(window, { release: true });
    expect(dispatch(element("<input />"), "contextmenu")).toBe(false);
    expect(dispatch(element("<textarea></textarea>"), "contextmenu")).toBe(
      false,
    );
    const editable = element('<div contenteditable="true"><b>x</b></div>');
    expect(
      dispatch(editable.firstElementChild ?? editable, "contextmenu"),
    ).toBe(false);
  });

  it("never let a dropped file or link replace the page", () => {
    removeGuards = installPageGuards(window, { release: true });
    const target = element("<div></div>");
    expect(dispatch(target, "dragover")).toBe(true);
    expect(dispatch(target, "drop")).toBe(true);
  });

  it("can be removed", () => {
    installPageGuards(window, { release: true })();
    expect(dispatch(element("<div></div>"), "contextmenu")).toBe(false);
    expect(dispatch(document.body, "drop")).toBe(false);
  });
});

describe("the page guards in a development build", () => {
  it("keep the web page menu, which holds Inspect Element", () => {
    removeGuards = installPageGuards(window, { release: false });
    expect(dispatch(element("<div></div>"), "contextmenu")).toBe(false);
  });

  it("still never let a drop replace the page", () => {
    removeGuards = installPageGuards(window, { release: false });
    expect(dispatch(document.body, "drop")).toBe(true);
  });
});

describe("the page's start", () => {
  it("installs the guards before the app draws, for a release build when Vite builds for production", () => {
    const main = read("main.tsx");
    const install = main.indexOf(
      "installPageGuards(window, { release: import.meta.env.PROD });",
    );
    expect(install).toBeGreaterThan(-1);
    expect(install).toBeLessThan(main.indexOf("createRoot("));
  });
});

describe("the page's styles", () => {
  const sheet = declarations(read("styles.css"));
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

  it("never scroll or bounce the page as a whole", () => {
    expect(rule("html, body")).toMatchObject({
      overflow: "hidden",
      "overscroll-behavior": "none",
    });
  });

  it("make interface text unselectable, with the arrow pointer over it", () => {
    expect(rule(":root")).toMatchObject({
      "-webkit-user-select": "none",
      "user-select": "none",
      cursor: "default",
    });
  });

  it("keep images from being dragged out of the window", () => {
    expect(rule("img")).toMatchObject({ "-webkit-user-drag": "none" });
  });
});
