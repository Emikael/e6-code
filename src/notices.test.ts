import { existsSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

// BD-003, "Changes to earlier slices": the first slice to draw an icon adds Phosphor with its licence notice, and the
// licence policy ships the notices of what ships. The notice is the installed package's own licence text, and the app
// bundle carries it in its resources.
const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

describe("the third-party notices", () => {
  it("hold Phosphor's licence, as the installed package has it", () => {
    const manifest = JSON.parse(
      read("../node_modules/@phosphor-icons/react/package.json"),
    ) as { name: string; version: string };
    const notices = read("../src-tauri/THIRD-PARTY-NOTICES.txt");
    expect(notices).toContain(`${manifest.name} ${manifest.version}`);
    expect(notices).toContain(
      read("../node_modules/@phosphor-icons/react/LICENSE").trim(),
    );
  });

  it("ship in the app bundle's resources", () => {
    const config = JSON.parse(read("../src-tauri/tauri.conf.json")) as {
      bundle: { resources?: unknown };
    };
    expect(config.bundle.resources).toEqual({
      "THIRD-PARTY-NOTICES.txt": "THIRD-PARTY-NOTICES.txt",
    });
  });

  // BD-005, "Shared pieces": this slice merged second, so it ships BD-003's notice and no second copy of the licence.
  it("are the only copy of Phosphor's licence the app ships", () => {
    expect(existsSync(new URL("../public/licences", import.meta.url))).toBe(
      false,
    );
  });
});
