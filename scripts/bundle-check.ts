// Checks a built app bundle against BD-002, criterion 3, and BD-008, criterion 7. Used by scripts/check-bundle.ts.

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, relative } from "node:path";

/** Font file extensions: TrueType, OpenType, web fonts, collections and Mac resource-fork fonts. */
const FONT_EXTENSIONS = new Set([
  ".ttf",
  ".otf",
  ".woff",
  ".woff2",
  ".ttc",
  ".otc",
  ".dfont",
]);

export interface BundleParts {
  /** The .app folder that `pnpm bundle` builds. */
  app: string;
  /** The page the bundle embeds: Vite's output folder, which Tauri builds into the app's binary. */
  dist: string;
  /** The art's icon, which the bundle's icon file must equal byte for byte. */
  icon: string | URL;
}

/** Every file under a folder, as paths relative to it, sorted. Throws if the folder isn't there. */
function filesUnder(folder: string): string[] {
  if (!statSync(folder).isDirectory())
    throw new Error(`${folder} isn't a folder`);
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(folder, join(entry.parentPath, entry.name)))
    .sort();
}

const isFont = (file: string) =>
  FONT_EXTENSIONS.has(extname(file).toLowerCase());

/** The problems found, one sentence each, or none. */
export function findBundleProblems({ app, dist, icon }: BundleParts): string[] {
  const problems: string[] = [];
  const bundleFiles = filesUnder(app);
  const pageFiles = filesUnder(dist);

  const plist = readFileSync(join(app, "Contents/Info.plist"), "utf8");
  const iconName =
    /<key>CFBundleIconFile<\/key>\s*<string>([^<]+)<\/string>/.exec(plist)?.[1];
  if (iconName === undefined) {
    problems.push("Contents/Info.plist names no icon file (CFBundleIconFile)");
  } else {
    const iconFile = `Contents/Resources/${extname(iconName) === "" ? `${iconName}.icns` : iconName}`;
    if (!existsSync(join(app, iconFile))) {
      problems.push(
        `${iconFile}, the icon Info.plist names, isn't in the bundle`,
      );
    } else if (!readFileSync(join(app, iconFile)).equals(readFileSync(icon))) {
      problems.push(`${iconFile} isn't byte for byte the art's icon`);
    }
  }

  for (const file of bundleFiles.filter(isFont)) {
    problems.push(`font file in the bundle: ${file}`);
  }
  for (const file of pageFiles.filter(isFont)) {
    problems.push(`font file in the page the bundle embeds: ${file}`);
  }
  return problems;
}

/** Where the app holds the notices file, which tauri.conf.json's bundle resources copy from src-tauri. */
const NOTICES_IN_APP = "Contents/Resources/THIRD-PARTY-NOTICES.txt";

/** The problems with the app's notices file, which must be the repository's byte for byte (BD-008), or none. */
export function findNoticesProblems({
  app,
  notices,
}: {
  app: string;
  /** The repository's src-tauri/THIRD-PARTY-NOTICES.txt. */
  notices: string | URL;
}): string[] {
  const inApp = join(app, NOTICES_IN_APP);
  if (!existsSync(inApp)) {
    return [`${NOTICES_IN_APP}, the notices file, isn't in the bundle`];
  }
  return readFileSync(inApp).equals(readFileSync(notices))
    ? []
    : [
        `${NOTICES_IN_APP} isn't byte for byte the repository's src-tauri/THIRD-PARTY-NOTICES.txt`,
      ];
}
