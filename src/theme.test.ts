import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

describe("system appearance", () => {
  const css = read("./styles.css");
  const html = read("../index.html");

  it("lets the page follow the system's light or dark setting", () => {
    expect(css).toMatch(/color-scheme:\s*light dark;/);
    expect(html).toContain('<meta name="color-scheme" content="light dark" />');
  });

  it("draws with the system's own colours, so they change with the setting", () => {
    expect(css).toMatch(/background-color:\s*Canvas;/);
    expect(css).toMatch(/color:\s*CanvasText;/);
  });

  it("sets no fixed colours of its own", () => {
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(|oklch\(/i);
  });
});

describe("page", () => {
  it("is titled E6 Code", () => {
    expect(read("../index.html")).toContain("<title>E6 Code</title>");
  });
});
