import { spawnSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { findBundleProblems, findNoticesProblems } from "./bundle-check.ts";

// BD-002, criterion 3: the built bundle's icon file is byte for byte the art's tauri-icons/icon.icns, and the bundle
// holds no font file. These tests build small stand-ins for the bundle in a temporary folder.
const ART_ICON = new URL("../assets/tauri-icons/icon.icns", import.meta.url);
const art = readFileSync(ART_ICON);

let root: string;
let app: string;
let dist: string;

beforeEach(() => {
  root = mkdtempSync(join(tmpdir(), "e6-bundle-check-"));
  app = join(root, "E6 Code.app");
  dist = join(root, "dist");
  mkdirSync(dist);
});

afterEach(() => {
  rmSync(root, { recursive: true, force: true });
});

function put(path: string, content: string | Buffer) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

const plist = (iconFile: string | null) =>
  `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>e6-code</string>
${iconFile === null ? "" : `  <key>CFBundleIconFile</key>\n  <string>${iconFile}</string>\n`}</dict>
</plist>
`;

/** A bundle like the one Tauri builds: the plist names icon.icns, and Resources holds the art's icon. */
function goodBundle() {
  put(join(app, "Contents/Info.plist"), plist("icon.icns"));
  put(join(app, "Contents/MacOS/e6-code"), "binary");
  put(join(app, "Contents/Resources/icon.icns"), art);
  put(join(dist, "index.html"), "<!doctype html>");
  put(join(dist, "assets/loop-mark-0a1b2c3d.svg"), "<svg/>");
}

describe("the bundle check", () => {
  it("finds nothing wrong in a bundle whose icon is the art's and that holds no font", () => {
    goodBundle();
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([]);
  });

  it("finds an icon that isn't the art's, byte for byte", () => {
    goodBundle();
    put(
      join(app, "Contents/Resources/icon.icns"),
      Buffer.concat([art, Buffer.from([0])]),
    );
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([
      "Contents/Resources/icon.icns isn't byte for byte the art's icon",
    ]);
  });

  it("reads the icon's name from Info.plist, with or without its extension", () => {
    goodBundle();
    put(join(app, "Contents/Info.plist"), plist("AppIcon"));
    put(
      join(app, "Contents/Resources/AppIcon.icns"),
      Buffer.from("not the art"),
    );
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([
      "Contents/Resources/AppIcon.icns isn't byte for byte the art's icon",
    ]);
  });

  it("finds a bundle whose Info.plist names no icon, or names one that isn't there", () => {
    goodBundle();
    put(join(app, "Contents/Info.plist"), plist(null));
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([
      "Contents/Info.plist names no icon file (CFBundleIconFile)",
    ]);
    put(join(app, "Contents/Info.plist"), plist("missing.icns"));
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([
      "Contents/Resources/missing.icns, the icon Info.plist names, isn't in the bundle",
    ]);
  });

  it("finds every font file, in the bundle and in the page it embeds, whatever the case of its extension", () => {
    goodBundle();
    put(join(app, "Contents/Resources/fonts/Inter.TTF"), "font");
    put(join(app, "Contents/Resources/a.otf"), "font");
    put(join(dist, "assets/b.woff"), "font");
    put(join(dist, "assets/c.woff2"), "font");
    put(join(dist, "d.ttc"), "font");
    put(join(dist, "e.dfont"), "font");
    expect(findBundleProblems({ app, dist, icon: ART_ICON })).toEqual([
      "font file in the bundle: Contents/Resources/a.otf",
      "font file in the bundle: Contents/Resources/fonts/Inter.TTF",
      "font file in the page the bundle embeds: assets/b.woff",
      "font file in the page the bundle embeds: assets/c.woff2",
      "font file in the page the bundle embeds: d.ttc",
      "font file in the page the bundle embeds: e.dfont",
    ]);
  });

  it("refuses a bundle or page folder that isn't there", () => {
    expect(() =>
      findBundleProblems({ app, dist: join(root, "nowhere"), icon: ART_ICON }),
    ).toThrow();
    expect(() =>
      findBundleProblems({
        app: join(root, "nowhere.app"),
        dist,
        icon: ART_ICON,
      }),
    ).toThrow();
  });
});

describe("the notices in the built app (BD-008, criterion 7)", () => {
  const NOTICES = new URL(
    "../src-tauri/THIRD-PARTY-NOTICES.txt",
    import.meta.url,
  );
  const repository = readFileSync(NOTICES);
  const inApp = () => join(app, "Contents/Resources/THIRD-PARTY-NOTICES.txt");

  it("finds nothing wrong when the app's notices file is the repository's, byte for byte", () => {
    goodBundle();
    put(inApp(), repository);
    expect(findNoticesProblems({ app, notices: NOTICES })).toEqual([]);
  });

  it("finds an app whose notices file differs from the repository's, even by one byte at the end", () => {
    goodBundle();
    put(inApp(), Buffer.concat([repository, Buffer.from("\n")]));
    expect(findNoticesProblems({ app, notices: NOTICES })).toEqual([
      "Contents/Resources/THIRD-PARTY-NOTICES.txt isn't byte for byte the repository's src-tauri/THIRD-PARTY-NOTICES.txt",
    ]);
  });

  it("finds an app with no notices file", () => {
    goodBundle();
    expect(findNoticesProblems({ app, notices: NOTICES })).toEqual([
      "Contents/Resources/THIRD-PARTY-NOTICES.txt, the notices file, isn't in the bundle",
    ]);
  });

  // It starts the command twice; on a busy Mac that took up to 6.9 s, past vitest's 5 s (ENG-447). This limit leaves
  // room for a busier one.
  it("is part of the bundle check command, which fails on an app whose notices file differs", () => {
    const check = (): { status: number | null; stderr: string } =>
      spawnSync(
        process.execPath,
        [join(import.meta.dirname, "check-bundle.ts"), app, dist],
        { encoding: "utf8" },
      );
    goodBundle();
    put(inApp(), repository);
    const good = check();
    expect(good.status, good.stderr).toBe(0);

    put(inApp(), Buffer.from("E6 Code includes nothing.\n"));
    const changed = check();
    expect(changed.status).toBe(1);
    expect(changed.stderr).toContain(
      "Contents/Resources/THIRD-PARTY-NOTICES.txt isn't byte for byte the repository's src-tauri/THIRD-PARTY-NOTICES.txt",
    );
  }, 30_000);
});

describe("the app's build", () => {
  const read = (path: string) =>
    readFileSync(new URL(path, import.meta.url), "utf8");

  it("bundles the art's icon files", () => {
    const config = JSON.parse(read("../src-tauri/tauri.conf.json")) as {
      bundle: { icon: unknown };
    };
    expect(config.bundle.icon).toEqual([
      "../assets/tauri-icons/icon.icns",
      "../assets/tauri-icons/icon.png",
    ]);
  });

  it("checks the bundle in CI, right after building it", () => {
    // Each step starts on a line of its own, indented, with "- name:". Blank lines between steps stay in the step above.
    const steps = read("../.github/workflows/ci.yml").split(
      /\n(?=[ \t]+- name: )/,
    );
    const build = steps.findIndex((step) => step.includes("run: pnpm bundle"));
    expect(build).toBeGreaterThan(-1);
    expect(steps[build + 1]).toContain(
      `run: node scripts/check-bundle.ts "target/release/bundle/macos/E6 Code.app" dist`,
    );
  });
});
