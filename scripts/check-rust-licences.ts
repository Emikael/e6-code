// Checks every Rust crate's licence against the policy in deny.toml, offline, with cargo-deny.
// Usage: node scripts/check-rust-licences.ts [--manifest-path <Cargo.toml>] [--metadata-path <file>]
// Without options it checks this repository. --metadata-path reads a saved `cargo metadata` output instead of running
// cargo metadata, as cargo-deny's option of the same name does.
//
// deny.toml lets cargo-deny skip crates that set publish = false, which is how E6 Code's own crates are marked
// (docs/clean-room-rules.md). cargo-deny skips such a crate wherever it comes from, so this script fails when one would
// be skipped that the workspace manifest doesn't list in [workspace] members: a crate outside the workspace, or a path
// dependency inside the workspace folder, which cargo makes a member without it being listed.
//
// cargo-deny also reads licence exceptions from files other than deny.toml (see exceptionFiles below), so this script
// fails when it finds one where cargo-deny would read it, in the workspace folder or below.

import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import {
  dirname,
  isAbsolute,
  join,
  normalize,
  relative,
  resolve,
  sep,
} from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

/** The parts of `cargo metadata` output this check reads. `publish` is [] for publish = false and null when unset. */
interface CargoMetadata {
  packages: {
    id: string;
    name: string;
    version: string;
    manifest_path: string;
    publish: string[] | null;
  }[];
  workspace_members: string[];
  workspace_root: string;
}

const { values } = parseArgs({
  options: {
    "manifest-path": { type: "string" },
    "metadata-path": { type: "string" },
  },
});

const manifest = values["manifest-path"]
  ? ["--manifest-path", values["manifest-path"]]
  : [];
const savedMetadata = values["metadata-path"];

function readMetadata(): CargoMetadata {
  const json = savedMetadata
    ? readFileSync(savedMetadata, "utf8")
    : execFileSync(
        "cargo",
        [
          "metadata",
          "--format-version",
          "1",
          "--frozen",
          "--all-features",
          ...manifest,
        ],
        { encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
      );
  return JSON.parse(json) as CargoMetadata;
}

/**
 * The manifests of the crates the workspace manifest lists as its own: its own package, if it has one, and the crate in
 * each folder of `members` in its [workspace] table.
 *
 * Reads only one plain form of that list: a `[workspace]` table header, then one `members = [` with folder names in
 * quotes, on one line or several, up to `]`. It throws on any other form, such as a wildcard, an escape, a quoted key,
 * a `workspace` key outside the table, multi-line text or a table name it can't read, so a member can't be listed where
 * this reader doesn't look.
 */
function listedManifests(workspaceRoot: string): Set<string> {
  const path = join(workspaceRoot, "Cargo.toml");
  const text = readFileSync(path, "utf8");
  function refuse(why: string): never {
    throw new Error(
      `${path}: the check can't read the workspace's members: ${why}`,
    );
  }
  if (text.includes('"""') || text.includes("'''")) {
    refuse("the manifest has multi-line text");
  }

  let table = "";
  let workspaceTables = 0;
  let members: string[] | undefined;
  for (let start = 0; start < text.length;) {
    const newline = text.indexOf("\n", start);
    const end = newline === -1 ? text.length : newline;
    const line = text.slice(start, end).trim();
    let next = end + 1;

    if (line.startsWith("[")) {
      const name = /^\[\[?([^[\]]*)\]\]?\s*(?:#.*)?$/.exec(line)?.[1]?.trim();
      if (name === undefined) refuse(`it can't read the line "${line}"`);
      table = name;
      if (table.replace(/["'\s]/g, "") === "workspace") {
        if (table !== "workspace" || line.startsWith("[[")) {
          refuse(`it reads only [workspace], not "${line}"`);
        }
        workspaceTables += 1;
        if (workspaceTables > 1) refuse("it has two [workspace] tables");
      }
    } else if (table === "" && /^["']?workspace["']?\s*[.=]/.test(line)) {
      refuse(`it reads only a [workspace] table, not "${line}"`);
    } else if (
      table === "workspace" &&
      /^["']?members["']?\s*[.=]/.test(line)
    ) {
      if (!/^members\s*=\s*\[/.test(line)) {
        refuse(`it reads only members = [...], not "${line}"`);
      }
      if (members !== undefined) refuse("it lists members twice");
      members = [];
      const item = /\s+|#[^\n]*|,|"([^"\\\n]*)"|'([^'\n]*)'|\]/y;
      item.lastIndex = text.indexOf("[", start) + 1;
      for (;;) {
        const at = item.lastIndex;
        const match = item.exec(text);
        if (match === null) {
          refuse(`it can't read the list at "${text.slice(at, at + 20)}"`);
        }
        if (match[0] === "]") break;
        const folder = match[1] ?? match[2];
        if (folder === undefined) continue;
        if (folder === "" || /[*?[\]{}!\\]/.test(folder)) {
          refuse(`it reads only plain folder names, not "${folder}"`);
        }
        members.push(folder);
      }
      const after = /[ \t\r]*(?:#[^\n]*)?(?:\n|$)/y;
      after.lastIndex = item.lastIndex;
      if (!after.test(text)) refuse("there is more text after the list");
      next = after.lastIndex;
    }
    start = next;
  }

  return new Set([
    path,
    ...(members ?? []).map((folder) =>
      join(workspaceRoot, folder, "Cargo.toml"),
    ),
  ]);
}

const EXCEPTION_FILES = [
  "deny.exceptions.toml",
  ".deny.exceptions.toml",
  join(".cargo", "deny.exceptions.toml"),
];

/**
 * The files that would add licence exceptions to the policy. cargo-deny 0.22.2 reads them from the folder it starts in
 * (that of --manifest-path, else the current one) and from every folder above it, as tried with sample workspaces.
 * This looks in the start folder and, when that is inside the workspace folder, in each folder above it up to the
 * workspace folder. It doesn't look above the workspace folder.
 */
function exceptionFiles(start: string, workspaceRoot: string): string[] {
  const folders = [start];
  const path = relative(workspaceRoot, start);
  if (path !== "" && path.split(sep)[0] !== ".." && !isAbsolute(path)) {
    for (let folder = start; folder !== workspaceRoot;) {
      const above = dirname(folder);
      if (above === folder) break;
      folders.push(above);
      folder = above;
    }
  }
  return folders
    .flatMap((folder) => EXCEPTION_FILES.map((file) => join(folder, file)))
    .filter((file) => existsSync(file));
}

const metadata = readMetadata();
if (metadata.packages.length === 0 || metadata.workspace_members.length === 0) {
  throw new Error("cargo metadata listed no crates, so none could be checked");
}
const listed = listedManifests(metadata.workspace_root);
const skippedUnlisted = metadata.packages.filter(
  (crate) =>
    crate.publish?.length === 0 && !listed.has(normalize(crate.manifest_path)),
);
for (const crate of skippedUnlisted) {
  console.error(
    `crate ${crate.name}@${crate.version} in ${crate.manifest_path} sets publish = false but the workspace doesn't ` +
      "list it in [workspace] members, so cargo-deny would skip its licence",
  );
}
console.log(
  `Rust licences: ${metadata.packages.length} crates listed, ${skippedUnlisted.length} skipped that the workspace ` +
    "doesn't list",
);

const exceptions = exceptionFiles(
  resolve(values["manifest-path"] ? dirname(values["manifest-path"]) : "."),
  resolve(metadata.workspace_root),
);
for (const file of exceptions) {
  console.error(
    `${file} would add licence exceptions, which cargo-deny reads besides deny.toml; deny.toml must hold the whole ` +
      "policy",
  );
}

const policy = fileURLToPath(new URL("../deny.toml", import.meta.url));
const deny = spawnSync(
  "cargo",
  [
    "deny",
    ...manifest,
    ...(savedMetadata ? ["--metadata-path", savedMetadata] : []),
    "--frozen",
    "--config",
    policy,
    "check",
    "licenses",
  ],
  { stdio: "inherit" },
);
if (deny.error) throw deny.error;

if (skippedUnlisted.length > 0 || exceptions.length > 0) process.exit(1);
process.exit(deny.status ?? 1);
