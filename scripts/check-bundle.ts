// Checks a built app bundle (BD-002, criterion 3): its icon file is byte for byte the art's tauri-icons/icon.icns,
// and neither the bundle nor the page it embeds holds a font file. Its notices file is byte for byte the repository's
// src-tauri/THIRD-PARTY-NOTICES.txt (BD-008, criterion 7).
// Usage: node scripts/check-bundle.ts "target/release/bundle/macos/E6 Code.app" dist

import { findBundleProblems, findNoticesProblems } from "./bundle-check.ts";

const [app, dist] = process.argv.slice(2);
if (app === undefined || dist === undefined) {
  console.error(
    'Usage: node scripts/check-bundle.ts "<path to E6 Code.app>" <path to dist>',
  );
  process.exit(2);
}

const problems = [
  ...findBundleProblems({
    app,
    dist,
    icon: new URL("../assets/tauri-icons/icon.icns", import.meta.url),
  }),
  ...findNoticesProblems({
    app,
    notices: new URL("../src-tauri/THIRD-PARTY-NOTICES.txt", import.meta.url),
  }),
];
for (const problem of problems) console.error(problem);
console.log(`Bundle checked: ${app}, ${problems.length} problems`);
if (problems.length > 0) process.exit(1);
