// Writes or checks src-tauri/THIRD-PARTY-NOTICES.txt from the resolved dependencies, offline (BD-008).
// Usage: node scripts/notices.ts [--check] [--root <repository>] [--file <notices file>]
// Without --check it writes the file. With --check it writes nothing and exits 1 when the file isn't what it would
// write, naming the packages. docs/decisions/0009-third-party-notices.md explains the choices.
//
// What ships:
// - The crates `cargo tree` lists for the build that `pnpm bundle` makes: the Apple-silicon macOS target, the bundle's
//   features, normal dependencies only and no proc-macros. E6 Code's own crates are left out.
// - The Rust standard library, from the toolchain rust-toolchain.toml pins.
// - The production npm packages, every CC-BY-4.0 npm package, and the page's build tool, which writes code of its own
//   into the built page.

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import parseSpdx from "spdx-expression-parse";

import { isMain } from "./is-main.ts";

const TARGET = "aarch64-apple-darwin";
const BUNDLE_FEATURES = "tauri/custom-protocol";
/** Vite builds the page with Rolldown, whose own helpers end up in it. */
const PAGE_BUILD_TOOL = "rolldown";
const CRATES_IO = new Set([
  "registry+https://github.com/rust-lang/crates.io-index",
  "sparse+https://index.crates.io/",
]);

const RULE = "=".repeat(80);
const FIRST_LINES =
  "E6 Code includes the third-party software below. Each part keeps its own licence, whose text follows its name.\n" +
  "Parts with the same licence text are named together above one copy of it.\n";
const FIX = "Run `pnpm notices` to write it again.";
const DECISION = "docs/decisions/0009-third-party-notices.md";
/**
 * The licences of the standard library's parts whose texts the pinned toolchain doesn't ship, as decision 0009 accepts
 * them. The entry goes without these texts; any other licence without a text stops the command.
 */
const STD_WITHOUT_TEXT = [
  "BSL-1.0",
  "LGPL-2.1-or-later",
  "MPL-2.0",
  "Unlicense",
  "Zlib",
];

/** Licence files, in any case and with any suffix. */
const LICENCE_FILE = /licen[cs]e|^(copying|unlicense)/i;
/** Copyright and NOTICE files, kept beside the licence files. */
const OTHER_FILE = /^(copyright|notice)/i;

type Kind = "Rust crate" | "Rust toolchain" | "npm package";
const KIND_ORDER: Kind[] = ["Rust crate", "Rust toolchain", "npm package"];
const ENTRY_LINE = /^(.+) (\S+), (Rust crate|Rust toolchain|npm package)$/;

interface Package {
  name: string;
  version: string;
  kind: Kind;
}

interface Text {
  /** The file's name in its package, or where a standard text comes from. */
  label: string;
  bytes: Buffer;
}

interface Entry extends Package {
  licence: string;
  /** The lines under the entry's first line, indented. */
  lines: string[];
  texts: Text[];
  /** The package carries no licence file, and the entry holds a standard text. */
  standard: boolean;
}

/** A failure the message explains; anything else is a bug and shows its stack. */
class NoticesError extends Error {}

const firstLine = (p: Package) => `${p.name} ${p.version}, ${p.kind}`;

function run(root: string, command: string, args: string[]): string {
  try {
    return execFileSync(command, args, {
      cwd: root,
      encoding: "utf8",
      maxBuffer: 512 * 1024 * 1024,
      stdio: ["ignore", "pipe", "pipe"],
      env: {
        ...process.env,
        CARGO_NET_OFFLINE: "true",
        npm_config_update_notifier: "false",
      },
    });
  } catch (error) {
    const stderr = (error as { stderr?: unknown }).stderr;
    throw new NoticesError(
      `\`${command} ${args.join(" ")}\` failed:\n${typeof stderr === "string" ? stderr : String(error)}`,
    );
  }
}

/** The licence, copyright and NOTICE files at the top of a package's folder, sorted by name. Hidden files are left out. */
function licenceFiles(folder: string): Text[] {
  return readdirSync(folder, { withFileTypes: true })
    .filter(
      (file) =>
        file.isFile() &&
        !file.name.startsWith(".") &&
        (LICENCE_FILE.test(file.name) || OTHER_FILE.test(file.name)),
    )
    .map((file) => file.name)
    .sort()
    .map((name) => ({ label: name, bytes: readFileSync(join(folder, name)) }));
}

const SHORTHAND_HOSTS: Record<string, string> = {
  github: "github.com",
  gitlab: "gitlab.com",
  bitbucket: "bitbucket.org",
};

/** A manifest's repository as a link, or undefined when it isn't one. npm's "owner/repo" means GitHub. */
function repositoryLink(repository: string): string | undefined {
  const shorthand = /^(?:(github|gitlab|bitbucket):)?([\w.-]+\/[\w.-]+)$/.exec(
    repository,
  );
  if (shorthand) {
    return `https://${SHORTHAND_HOSTS[shorthand[1] ?? "github"]}/${shorthand[2]}`;
  }
  const link = repository
    .replace(/^git\+/, "")
    .replace(/^git:\/\//, "https://")
    .replace(/^ssh:\/\/git@/, "https://");
  return /^https?:\/\/\S+$/.test(link) ? link : undefined;
}

const hasId = (expression: string, id: string) =>
  new RegExp(`(^|[\\s(])${id.replace(/[.+]/g, "\\$&")}([\\s)]|$)`).test(
    expression,
  );

/** The licence E6 Code takes a package with no licence file under: a single licence as it is, else MIT where offered. */
function sideOf(
  entry: string,
  expression: string,
): { id: string; or: boolean } {
  let parsed: parseSpdx.Info;
  try {
    parsed = parseSpdx(expression);
  } catch {
    throw new NoticesError(
      `${entry} carries no licence file, and its licence "${expression}" isn't an SPDX expression this script can read.`,
    );
  }
  const plain = (node: parseSpdx.Info): string[] | undefined => {
    if ("license" in node) {
      return node.plus === true || node.exception !== undefined
        ? undefined
        : [node.license];
    }
    const left = plain(node.left);
    const right = plain(node.right);
    return node.conjunction === "or" && left && right
      ? [...left, ...right]
      : undefined;
  };
  const sides = plain(parsed);
  if (sides?.length === 1 && sides[0] !== undefined) {
    return { id: sides[0], or: false };
  }
  if (sides?.includes("MIT")) return { id: "MIT", or: true };
  throw new NoticesError(
    `${entry} carries no licence file, and this script can't pick a side of "${expression}": it takes a single ` +
      `licence as it is, or MIT where "A OR B" offers it. A new rule needs a decision (${DECISION}).`,
  );
}

const require = createRequire(import.meta.url);

/** The standard text of a licence, from the spdx-license-list copy that E6 Code's lockfile pins. */
function standardText(entry: string, id: string): Text {
  const folder = dirname(require.resolve("spdx-license-list/package.json"));
  const { version } = JSON.parse(
    readFileSync(join(folder, "package.json"), "utf8"),
  ) as { version: string };
  const file = join(folder, "licenses", `${id}.json`);
  if (!existsSync(file)) {
    throw new NoticesError(
      `${entry} carries no licence file, and spdx-license-list ${version} has no standard text of ${id}.`,
    );
  }
  const { licenseText } = JSON.parse(readFileSync(file, "utf8")) as {
    licenseText: string;
  };
  return {
    label: `${id}, the standard text from spdx-license-list ${version}`,
    bytes: Buffer.from(licenseText, "utf8"),
  };
}

interface CargoPackage {
  id: string;
  name: string;
  version: string;
  license: string | null;
  repository: string | null;
  authors: string[];
  manifest_path: string;
  source: string | null;
}

/** "name version" of each crate cargo tree lists for the bundle's build, E6 Code's own included. */
function listedCrates(root: string): Set<string> {
  const listed = new Set<string>();
  const tree = run(root, "cargo", [
    "tree",
    "--frozen",
    "-p",
    "e6-code",
    "--target",
    TARGET,
    "--features",
    BUNDLE_FEATURES,
    "-e",
    "normal,no-proc-macro",
    "--prefix",
    "none",
    "-f",
    "{p}",
  ]);
  for (const line of tree.split("\n")) {
    if (line === "") continue;
    // "name vX.Y.Z", then the source for a crate not from a registry, then (*) when listed before.
    const match = /^(\S+) v(\S+)(?: \(.+\))?$/.exec(
      line.replace(/ \(\*\)$/, ""),
    );
    if (match === null) {
      throw new NoticesError(
        `cargo tree printed a line this script can't read: ${line}`,
      );
    }
    listed.add(`${match[1]} ${match[2]}`);
  }
  return listed;
}

function crates(root: string): Entry[] {
  const listed = listedCrates(root);
  const metadata = JSON.parse(
    run(root, "cargo", [
      "metadata",
      "--format-version",
      "1",
      "--frozen",
      "--filter-platform",
      TARGET,
    ]),
  ) as { packages: CargoPackage[]; workspace_members: string[] };
  const own = new Set(metadata.workspace_members);
  const found = new Map<string, CargoPackage>();
  for (const pkg of metadata.packages) {
    const key = `${pkg.name} ${pkg.version}`;
    if (!listed.has(key)) continue;
    if (found.has(key)) {
      throw new NoticesError(
        `cargo metadata lists ${key} twice, from two sources.`,
      );
    }
    found.set(key, pkg);
  }

  const entries: Entry[] = [];
  for (const key of listed) {
    const pkg = found.get(key);
    if (pkg === undefined) {
      throw new NoticesError(`cargo metadata doesn't list ${key}.`);
    }
    if (own.has(pkg.id)) continue;
    entries.push(crateEntry(pkg));
  }
  return entries;
}

function crateEntry(pkg: CargoPackage): Entry {
  const it: Package = {
    name: pkg.name,
    version: pkg.version,
    kind: "Rust crate",
  };
  if (pkg.license === null) {
    throw new NoticesError(
      `${firstLine(it)} declares no licence in its manifest.`,
    );
  }
  const registryPage =
    pkg.source !== null && CRATES_IO.has(pkg.source)
      ? `https://crates.io/crates/${pkg.name}/${pkg.version}`
      : undefined;
  const source =
    (pkg.repository === null ? undefined : repositoryLink(pkg.repository)) ??
    registryPage;
  if (source === undefined) {
    throw new NoticesError(
      `${firstLine(it)} names no repository and isn't from crates.io.`,
    );
  }
  const lines = [`  Licence: ${pkg.license}`, `  Source: ${source}`];
  if (hasId(pkg.license, "MPL-2.0")) {
    lines.push(
      `  Source code of this version, as MPL-2.0 asks: ${registryPage ?? source}`,
    );
  }

  const files = licenceFiles(dirname(pkg.manifest_path));
  if (files.some((file) => LICENCE_FILE.test(file.label))) {
    return {
      ...it,
      licence: pkg.license,
      lines,
      texts: files,
      standard: false,
    };
  }
  const { id, or } = sideOf(firstLine(it), pkg.license);
  lines.push(
    `  The crate carries no licence file. E6 Code takes it under ${id}${or ? `, one side of "${pkg.license}"` : ""}.`,
    pkg.authors.length === 0
      ? "  Holders: its manifest lists no authors."
      : `  Holders, the authors its manifest lists: ${pkg.authors.join("; ")}`,
  );
  return {
    ...it,
    licence: pkg.license,
    lines,
    texts: [standardText(firstLine(it), id), ...files],
    standard: true,
  };
}

function standardLibrary(root: string): Entry {
  const channel = /^\s*channel\s*=\s*"([^"]+)"/m.exec(
    readFileSync(join(root, "rust-toolchain.toml"), "utf8"),
  )?.[1];
  if (channel === undefined) {
    throw new NoticesError("rust-toolchain.toml pins no channel.");
  }
  const rustc = run(root, "rustc", ["--version"]).trim();
  if (!rustc.startsWith(`rustc ${channel} `)) {
    throw new NoticesError(
      `rust-toolchain.toml pins ${channel}, but rustc is "${rustc}". The standard library's entry comes from the ` +
        "pinned toolchain.",
    );
  }
  const docs = join(
    run(root, "rustc", ["--print", "sysroot"]).trim(),
    "share",
    "doc",
    "rust",
  );
  const copyright = "COPYRIGHT-library.html";
  if (!existsSync(join(docs, copyright))) {
    throw new NoticesError(
      `The toolchain ${channel} has no share/doc/rust/${copyright}.`,
    );
  }
  const html = readFileSync(join(docs, copyright));
  // The licences of the library's parts, from the file's "License:" lines. The toolchain ships most of their texts in
  // licenses/. Some lines write "A/B" for A OR B.
  const ids = new Set<string>();
  for (const [, expression = ""] of html
    .toString("utf8")
    .matchAll(/<b>License:<\/b>([^<]*)<\/p>/g)) {
    for (const id of expression.split(/[\s()/]+/)) {
      if (id !== "" && !["OR", "AND", "WITH"].includes(id)) ids.add(id);
    }
  }
  const hasText = (id: string) =>
    existsSync(join(docs, "licenses", `${id}.txt`));
  const unlisted = [...ids]
    .filter((id) => !hasText(id) && !STD_WITHOUT_TEXT.includes(id))
    .sort();
  if (unlisted.length > 0) {
    throw new NoticesError(
      `The toolchain ${channel} ships no text in share/doc/rust/licenses/ for ${unlisted.join(", ")}, which ` +
        `${copyright} names. ${DECISION} accepts only these without a text: ${STD_WITHOUT_TEXT.join(", ")}.`,
    );
  }
  const licences = [...ids]
    .filter(hasText)
    .map((id) => `licenses/${id}.txt`)
    .sort()
    .map((path) => ({ label: path, bytes: readFileSync(join(docs, path)) }));
  return {
    name: "Rust standard library",
    version: channel,
    kind: "Rust toolchain",
    licence: "",
    lines: [
      `  Licence: for each part, as ${copyright} below gives it`,
      `  Source: https://github.com/rust-lang/rust/tree/${channel}`,
    ],
    texts: [{ label: copyright, bytes: html }, ...licences],
    standard: false,
  };
}

interface PnpmPackage {
  name: string;
  version: string;
  path: string | undefined;
  license: string;
}

function pnpmList(root: string, scope: "--prod" | "--dev"): PnpmPackage[] {
  const report = JSON.parse(
    run(root, "pnpm", ["licenses", "list", "--json", scope]),
  ) as Record<
    string,
    { name: string; versions: string[]; paths: string[]; license?: string }[]
  >;
  return Object.values(report)
    .flat()
    .flatMap((pkg) =>
      pkg.versions.map((version, i) => ({
        name: pkg.name,
        version,
        path: pkg.paths[i],
        license: pkg.license ?? "",
      })),
    );
}

function npmPackages(root: string): Entry[] {
  const dev = pnpmList(root, "--dev").filter(
    (pkg) => pkg.name === PAGE_BUILD_TOOL || hasId(pkg.license, "CC-BY-4.0"),
  );
  if (!dev.some((pkg) => pkg.name === PAGE_BUILD_TOOL)) {
    throw new NoticesError(
      `${PAGE_BUILD_TOOL}, the page's build tool, isn't among the dev packages. A page built another way needs a ` +
        `decision on its notice (${DECISION}).`,
    );
  }
  const entries = new Map<string, Entry>();
  for (const pkg of [...pnpmList(root, "--prod"), ...dev]) {
    const it: Package = {
      name: pkg.name,
      version: pkg.version,
      kind: "npm package",
    };
    if (entries.has(firstLine(it))) continue;
    entries.set(firstLine(it), npmEntry(it, pkg));
  }
  return [...entries.values()];
}

function npmEntry(it: Package, pkg: PnpmPackage): Entry {
  if (pkg.path === undefined) {
    throw new NoticesError(`pnpm gives no folder for ${firstLine(it)}.`);
  }
  const manifest = JSON.parse(
    readFileSync(join(pkg.path, "package.json"), "utf8"),
  ) as { license?: unknown; repository?: unknown };
  const licence =
    typeof manifest.license === "string" ? manifest.license : pkg.license;
  const repository =
    typeof manifest.repository === "object" && manifest.repository !== null
      ? (manifest.repository as { url?: unknown }).url
      : manifest.repository;
  const registryPage = `https://www.npmjs.com/package/${pkg.name}/v/${pkg.version}`;
  const source =
    (typeof repository === "string" ? repositoryLink(repository) : undefined) ??
    registryPage;
  const lines = [`  Licence: ${licence}`, `  Source: ${source}`];
  if (hasId(licence, "MPL-2.0")) {
    lines.push(
      `  Source code of this version, as MPL-2.0 asks: ${registryPage}`,
    );
  }
  const texts = licenceFiles(pkg.path);
  if (!texts.some((file) => LICENCE_FILE.test(file.label))) {
    throw new NoticesError(
      `${firstLine(it)} carries no licence file. Only crates have a rule for that (${DECISION}).`,
    );
  }
  return { ...it, licence, lines, texts, standard: false };
}

/** Code-unit order: the same on every machine, whatever its locale. */
const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

const order = (a: Entry, b: Entry) =>
  KIND_ORDER.indexOf(a.kind) - KIND_ORDER.indexOf(b.kind) ||
  compare(a.name, b.name) ||
  compare(a.version, b.version);

interface Section {
  start: number;
  end: number;
  entries: string[];
}

/** The file's bytes, and where each section starts and ends. Entries with the same texts share a section. */
function render(entries: Entry[]): { bytes: Buffer; sections: Section[] } {
  const groups = new Map<string, { texts: Text[]; entries: Entry[] }>();
  for (const entry of [...entries].sort(order)) {
    const key = JSON.stringify(
      entry.texts.map((text) => [text.label, text.bytes.toString("base64")]),
    );
    const group = groups.get(key) ?? { texts: entry.texts, entries: [] };
    group.entries.push(entry);
    groups.set(key, group);
  }

  const parts: Buffer[] = [];
  let length = 0;
  const add = (part: Buffer | string) => {
    const bytes = typeof part === "string" ? Buffer.from(part) : part;
    parts.push(bytes);
    length += bytes.length;
  };
  add(FIRST_LINES);
  const sections: Section[] = [];
  for (const group of groups.values()) {
    const start = length;
    add(`\n${RULE}\n`);
    for (const entry of group.entries) {
      add(`${firstLine(entry)}\n${entry.lines.map((l) => `${l}\n`).join("")}`);
    }
    add("\n");
    for (const text of group.texts) {
      add(`--- ${text.label} ---\n`);
      add(text.bytes);
      if (text.bytes.at(-1) !== 0x0a) add("\n");
    }
    sections.push({
      start,
      end: length,
      entries: group.entries.map(firstLine),
    });
  }
  return { bytes: Buffer.concat(parts), sections };
}

/** The packages a notices file names, by their first lines. */
function namedIn(file: Buffer): Map<string, Package> {
  const named = new Map<string, Package>();
  for (const part of file.toString("utf8").split(`\n${RULE}\n`).slice(1)) {
    for (const line of part.slice(0, part.indexOf("\n\n")).split("\n")) {
      const match = ENTRY_LINE.exec(line);
      if (match?.[1] && match[2] && match[3]) {
        named.set(line, {
          name: match[1],
          version: match[2],
          kind: match[3] as Kind,
        });
      }
    }
  }
  return named;
}

const several = (names: string[]) =>
  names.length <= 3
    ? names.join("; ")
    : `${names.slice(0, 3).join("; ")} and ${names.length - 3} more`;

/** How the file differs from what this script writes, one line each. */
function differences(
  file: Buffer,
  written: { bytes: Buffer; sections: Section[] },
): string[] {
  const before = namedIn(file);
  const after = namedIn(written.bytes);
  const sameName = (a: Package, b: Package) =>
    a.name === b.name && a.kind === b.kind;
  const lines: string[] = [];
  for (const [line, pkg] of after) {
    if (before.has(line)) continue;
    const old = [...before.values()].find(
      (o) => sameName(o, pkg) && !after.has(firstLine(o)),
    );
    lines.push(
      old === undefined
        ? `ships, but has no entry: ${line}`
        : `version changed: ${pkg.name} ${old.version} -> ${pkg.version}, ${pkg.kind}`,
    );
  }
  for (const [line, pkg] of before) {
    const changed = [...after.values()].some(
      (n) => sameName(n, pkg) && !before.has(firstLine(n)),
    );
    if (!after.has(line) && !changed) {
      lines.push(`no longer ships, but has an entry: ${line}`);
    }
  }
  if (lines.length > 0) return lines;

  let at = 0;
  while (at < file.length && file[at] === written.bytes[at]) at += 1;
  const section =
    written.sections.find((s) => at < s.end) ?? written.sections.at(-1);
  return section === undefined || at < section.start
    ? ["its first lines differ (edited by hand?)"]
    : [`its entry differs (edited by hand?): ${several(section.entries)}`];
}

function main(args: string[]): number {
  const { values } = parseArgs({
    args,
    options: {
      check: { type: "boolean", default: false },
      root: { type: "string" },
      file: { type: "string" },
    },
  });
  const root = resolve(
    values.root ?? fileURLToPath(new URL("..", import.meta.url)),
  );
  const file = resolve(
    values.file ?? join(root, "src-tauri", "THIRD-PARTY-NOTICES.txt"),
  );
  const shown = relative(root, file);

  const entries = [
    ...crates(root),
    standardLibrary(root),
    ...npmPackages(root),
  ];
  const written = render(entries);
  const count = (keep: (e: Entry) => boolean) => entries.filter(keep).length;
  const summary =
    `${entries.length} entries: ${count((e) => e.kind === "Rust crate")} crates, the Rust standard library, ` +
    `${count((e) => e.kind === "npm package")} npm packages; ${count((e) => e.standard)} with no licence file of ` +
    `their own; ${count((e) => hasId(e.licence, "MPL-2.0"))} under MPL-2.0`;

  if (!values.check) {
    writeFileSync(file, written.bytes);
    console.log(`Wrote ${shown}, ${summary}.`);
    return 0;
  }
  if (!existsSync(file)) {
    console.error(`${shown} is missing. ${FIX}`);
    return 1;
  }
  const committed = readFileSync(file);
  if (committed.equals(written.bytes)) {
    console.log(`${shown} is up to date, ${summary}.`);
    return 0;
  }
  console.error(`${shown} isn't what \`pnpm notices\` writes:`);
  for (const line of differences(committed, written)) {
    console.error(`  ${line}`);
  }
  console.error(FIX);
  return 1;
}

/**
 * Runs the command with these arguments, as `node scripts/notices.ts` does: it prints what it did or why it stopped,
 * and returns the exit code. The tests call it in their own process, which saves starting Node for each run.
 */
export function notices(args: string[]): number {
  try {
    return main(args);
  } catch (error) {
    if (!(error instanceof NoticesError)) throw error;
    console.error(error.message);
    return 1;
  }
}

if (isMain(import.meta, process.argv[1]))
  process.exitCode = notices(process.argv.slice(2));
