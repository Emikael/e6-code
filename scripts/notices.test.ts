import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { format } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { notices } from "./notices.ts";

// BD-008: the notices file. These tests run scripts/notices.ts on a made-up project in a temporary folder. Stand-ins for
// cargo, rustc and pnpm, first on PATH, print the project's saved answers and record how they were called.
const script = join(import.meta.dirname, "notices.ts");

// On a Mac slowed down about eight times (scripts/tests-under-load.ts --paused=0.9), a test here took up to 10 s, and one
// that runs the command in a process of its own up to 23 s: each run starts the stand-ins, and a busy Mac is slow to start
// a program. This limit leaves more than twice that (ENG-447).
vi.setConfig({ testTimeout: 60_000 });

const RULE = "=".repeat(80);
const ENTRY = /^(.+) (\S+), (Rust crate|npm package|Rust toolchain)$/;

interface Crate {
  name: string;
  version: string;
  license: string | null;
  repository?: string;
  authors?: string[];
  /** Files in the crate's folder, by name. */
  files?: Record<string, string>;
  /** One of E6 Code's own crates, a workspace member. */
  own?: boolean;
  /** False for a crate cargo metadata knows but cargo tree doesn't list, such as a build-only crate. */
  shipped?: boolean;
}

interface NpmPackage {
  name: string;
  version: string;
  license: string;
  /** Fields of its package.json besides name, version and license. */
  manifest?: Record<string, unknown>;
  files?: Record<string, string>;
}

interface Project {
  crates: Crate[];
  prod: NpmPackage[];
  dev: NpmPackage[];
  channel: string;
  rustcVersion: string;
  /** Files under the toolchain's share/doc/rust folder, by path. */
  toolchainDocs: Record<string, string>;
}

const APACHE = "Apache License\nVersion 2.0, January 2004\n\nSample terms.\n";

function sampleProject(): Project {
  return {
    channel: "1.100.1",
    rustcVersion: "rustc 1.100.1 (0123abcd4 2026-11-01)",
    crates: [
      { name: "e6-code", version: "0.1.0", license: null, own: true },
      {
        name: "alpha",
        version: "1.0.0",
        license: "MIT OR Apache-2.0",
        repository: "https://github.com/example/alpha",
        authors: ["Alpha Author <alpha@example.org>"],
        files: {
          "LICENSE-APACHE": APACHE,
          "LICENSE-MIT": "Copyright (c) Alpha's authors\n\nMIT sample.\n",
          "README.md": "Alpha's readme\n",
        },
      },
      {
        name: "beta",
        version: "2.0.0",
        license: "MIT",
        files: {
          "LICENSE.txt": "Copyright Beta\n\n\n",
          NOTICE: "Beta's notice\n",
          COPYING: "  Beta's copying terms\r\nÅngström ©\r\n",
          ".license_template": "// Copyright {year}\n",
        },
      },
      {
        name: "gamma",
        version: "0.3.0",
        license: "MPL-2.0",
        repository: "https://example.org/gamma.git",
        files: { LICENSE: "MPL sample text" },
      },
      {
        name: "nofile",
        version: "1.0.0",
        license: "Zlib OR Apache-2.0 OR MIT",
        repository: "https://github.com/example/nofile",
        authors: ["Ann Author <ann@example.org>", "Bo Author"],
      },
      {
        name: "bsdonly",
        version: "0.1.0",
        license: "BSD-3-Clause",
        repository: "https://github.com/example/bsdonly",
        authors: [],
      },
      {
        name: "buildonly",
        version: "1.0.0",
        license: "MIT",
        files: { LICENSE: "Copyright Build-only\n" },
        shipped: false,
      },
    ],
    prod: [
      {
        name: "@scope/ui",
        version: "1.2.3",
        license: "MIT",
        manifest: { repository: "scope/ui" },
        files: { LICENSE: "Copyright UI's authors\n" },
      },
      {
        name: "api",
        version: "2.0.0",
        license: "Apache-2.0 OR MIT",
        manifest: {
          repository: {
            type: "git",
            url: "git+https://github.com/example/api.git",
          },
        },
        files: {
          "LICENSE-APACHE-2.0": APACHE,
          "LICENSE-MIT": "Copyright API\n",
        },
      },
    ],
    dev: [
      {
        name: "data-pack",
        version: "1.0.0",
        license: "CC-BY-4.0",
        files: { LICENSE: "Attribution 4.0 International sample\n" },
      },
      {
        name: "rolldown",
        version: "1.3.4",
        license: "MIT",
        manifest: {
          repository: {
            type: "git",
            url: "git+https://github.com/rolldown/rolldown.git",
            directory: "packages/rolldown",
          },
        },
        files: {
          LICENSE: "Copyright Rolldown's authors\n",
          "THIRD-PARTY-LICENSE": "Rollup's licence\n",
        },
      },
      {
        name: "devtool",
        version: "3.0.0",
        license: "MIT",
        files: { LICENSE: "Copyright Devtool\n" },
      },
    ],
    toolchainDocs: {
      "COPYRIGHT-library.html":
        "<html><body>\n<p><b>License:</b> MIT OR Apache-2.0</p>\n" +
        "<p><b>License:</b> Apache-2.0 WITH LLVM-exception</p>\n</body></html>\n",
      "licenses/MIT.txt": "MIT, as the toolchain ships it\n",
      "licenses/Apache-2.0.txt": APACHE,
      "licenses/LLVM-exception.txt": "LLVM exceptions\n",
      "licenses/GPL-2.0-only.txt": "GPL, which the library doesn't use\n",
    },
  };
}

function put(path: string, content: string) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

function putFiles(folder: string, files: Record<string, string> = {}) {
  for (const [name, content] of Object.entries(files)) {
    put(join(folder, name), content);
  }
}

/** Writes the project, its saved tool answers and the stand-ins under root. */
function writeProject(root: string, project: Project) {
  put(
    join(root, "rust-toolchain.toml"),
    `[toolchain]\nchannel = "${project.channel}"\nprofile = "minimal"\n`,
  );
  const answers = join(root, "answers");
  const crateId = (crate: Crate) =>
    crate.own
      ? `path+file://${root}/src-tauri#${crate.name}@${crate.version}`
      : `registry+https://github.com/rust-lang/crates.io-index#${crate.name}@${crate.version}`;
  const crateFolder = (crate: Crate) =>
    crate.own
      ? join(root, "src-tauri")
      : join(root, "registry", `${crate.name}-${crate.version}`);

  const tree: string[] = [];
  for (const crate of project.crates) {
    put(
      join(crateFolder(crate), "Cargo.toml"),
      `[package]\nname = "${crate.name}"\n`,
    );
    putFiles(crateFolder(crate), crate.files);
    if (crate.shipped === false) continue;
    tree.push(
      crate.own
        ? `${crate.name} v${crate.version} (${crateFolder(crate)})`
        : `${crate.name} v${crate.version}`,
    );
  }
  // cargo tree marks a crate it has already listed with (*).
  const repeated = project.crates.find(
    (crate) => !crate.own && crate.shipped !== false,
  );
  if (repeated) tree.push(`${repeated.name} v${repeated.version} (*)`);
  put(join(answers, "tree.txt"), `${tree.join("\n")}\n`);
  put(
    join(answers, "metadata.json"),
    JSON.stringify({
      packages: project.crates.map((crate) => ({
        id: crateId(crate),
        name: crate.name,
        version: crate.version,
        license: crate.license,
        license_file: null,
        repository: crate.repository ?? null,
        authors: crate.authors ?? [],
        manifest_path: join(crateFolder(crate), "Cargo.toml"),
        publish: crate.own ? [] : null,
        source: crate.own
          ? null
          : "registry+https://github.com/rust-lang/crates.io-index",
      })),
      workspace_members: project.crates.filter((c) => c.own).map(crateId),
      workspace_root: root,
    }),
  );

  for (const [scope, packages] of [
    ["prod", project.prod],
    ["dev", project.dev],
  ] as const) {
    const report: Record<string, object[]> = {};
    for (const pkg of packages) {
      const folder = join(root, "node_modules", ".pnpm", pkg.name, pkg.version);
      put(
        join(folder, "package.json"),
        JSON.stringify({
          name: pkg.name,
          version: pkg.version,
          license: pkg.license,
          ...pkg.manifest,
        }),
      );
      putFiles(folder, pkg.files);
      (report[pkg.license] ??= []).push({
        name: pkg.name,
        versions: [pkg.version],
        paths: [folder],
        license: pkg.license,
      });
    }
    put(join(answers, `${scope}.json`), JSON.stringify(report));
  }

  const sysroot = join(root, "toolchain");
  putFiles(join(sysroot, "share", "doc", "rust"), project.toolchainDocs);
  put(join(answers, "rustc-version.txt"), `${project.rustcVersion}\n`);
  put(join(answers, "sysroot.txt"), `${sysroot}\n`);

  const bin = join(root, "bin");
  const standIn = (name: string, cases: string[]) => {
    put(
      join(bin, name),
      [
        "#!/bin/sh",
        `printf '%s\\n' "${name} $*" >> '${answers}/calls.txt'`,
        'case "$*" in',
        ...cases,
        '  *) echo "unexpected call: $*" >&2; exit 2 ;;',
        "esac",
        "",
      ].join("\n"),
    );
    chmodSync(join(bin, name), 0o755);
  };
  standIn("cargo", [
    `  tree*) cat '${answers}/tree.txt' ;;`,
    `  metadata*) cat '${answers}/metadata.json' ;;`,
  ]);
  standIn("rustc", [
    `  --version) cat '${answers}/rustc-version.txt' ;;`,
    `  "--print sysroot") cat '${answers}/sysroot.txt' ;;`,
  ]);
  standIn("pnpm", [
    `  "licenses list --json --prod") cat '${answers}/prod.json' ;;`,
    `  "licenses list --json --dev") cat '${answers}/dev.json' ;;`,
  ]);
}

let root: string;
let project: Project;
const madeRoots: string[] = [];

function newRoot(): string {
  const made = mkdtempSync(join(tmpdir(), "e6-notices-"));
  madeRoots.push(made);
  return made;
}

beforeEach(() => {
  root = newRoot();
  project = sampleProject();
});

afterEach(() => {
  for (const made of madeRoots.splice(0)) {
    rmSync(made, { recursive: true, force: true });
  }
});

const noticesPath = (at = root) =>
  join(at, "src-tauri", "THIRD-PARTY-NOTICES.txt");

/**
 * Writes the project under a root, then runs the notices command on it. The command runs in this process, with what it
 * prints caught, since starting Node for each run is most of a test's time; `asProcess` runs it as `pnpm notices` does.
 */
function runAt(at: string, args: string[], { asProcess = false } = {}) {
  writeProject(at, project);
  const PATH = `${join(at, "bin")}${delimiter}${process.env.PATH ?? ""}`;
  if (asProcess) {
    const result = spawnSync(
      process.execPath,
      [script, "--root", at, ...args],
      { encoding: "utf8", env: { ...process.env, PATH } },
    );
    return {
      status: result.status,
      stdout: result.stdout,
      stderr: result.stderr,
    };
  }
  const stdout: string[] = [];
  const stderr: string[] = [];
  const log = vi.spyOn(console, "log").mockImplementation((...line) => {
    stdout.push(`${format(...line)}\n`);
  });
  const error = vi.spyOn(console, "error").mockImplementation((...line) => {
    stderr.push(`${format(...line)}\n`);
  });
  const pathBefore = process.env.PATH;
  process.env.PATH = PATH;
  try {
    const status = notices(["--root", at, ...args]);
    return { status, stdout: stdout.join(""), stderr: stderr.join("") };
  } finally {
    log.mockRestore();
    error.mockRestore();
    if (pathBefore === undefined) delete process.env.PATH;
    else process.env.PATH = pathBefore;
  }
}

const run = (...args: string[]) => runAt(root, args);

/** Runs the command to write the notices file and returns its text. */
function generate(at = root, options = {}): string {
  const result = runAt(at, [], options);
  expect(result.status, result.stderr).toBe(0);
  return readFileSync(noticesPath(at), "utf8");
}

/** Each entry's first line, such as "alpha 1.0.0, Rust crate", in the order the file gives them. */
function entries(text: string): string[] {
  return text
    .split(`\n${RULE}\n`)
    .slice(1)
    .flatMap((section) =>
      section
        .slice(0, section.indexOf("\n\n"))
        .split("\n")
        .filter((line) => ENTRY.test(line)),
    );
}

/** The section that names the entry: its header lines, and the licence texts below them. */
function sectionOf(text: string, entry: string) {
  const section = text
    .split(`\n${RULE}\n`)
    .slice(1)
    .find((part) =>
      part.slice(0, part.indexOf("\n\n")).split("\n").includes(entry),
    );
  if (section === undefined) throw new Error(`no entry "${entry}"`);
  const end = section.indexOf("\n\n");
  return { header: section.slice(0, end + 1), body: section.slice(end + 2) };
}

/** The header lines of one package in its section: its first line and the indented lines under it. */
function headerOf(text: string, entry: string): string[] {
  const lines = sectionOf(text, entry).header.split("\n");
  const start = lines.indexOf(entry);
  const end = lines.findIndex((line, i) => i > start && !line.startsWith("  "));
  return lines.slice(start, end);
}

describe("which packages the notices name (criterion 1)", () => {
  it("has one entry for each shipped crate, production npm package, CC-BY-4.0 package, the page's build tool and the Rust standard library", () => {
    expect(entries(generate()).sort()).toEqual(
      [
        "@scope/ui 1.2.3, npm package",
        "alpha 1.0.0, Rust crate",
        "api 2.0.0, npm package",
        "beta 2.0.0, Rust crate",
        "bsdonly 0.1.0, Rust crate",
        "data-pack 1.0.0, npm package",
        "gamma 0.3.0, Rust crate",
        "nofile 1.0.0, Rust crate",
        "rolldown 1.3.4, npm package",
        "Rust standard library 1.100.1, Rust toolchain",
      ].sort(),
    );
  });

  it("leaves out E6 Code's own crates, crates cargo tree doesn't list and other dev-only packages", () => {
    const text = generate();
    expect(text).not.toContain("e6-code 0.1.0");
    expect(text).not.toContain("buildonly");
    expect(text).not.toContain("Copyright Build-only");
    expect(text).not.toContain("devtool");
  });

  it("asks cargo for the app's normal, non-macro dependencies, for the Apple-silicon macOS build with the bundle's features", () => {
    generate();
    const calls = readFileSync(join(root, "answers", "calls.txt"), "utf8");
    const tree = calls
      .split("\n")
      .find((call) => call.startsWith("cargo tree"));
    expect(tree).toBeDefined();
    const args = tree!.split(" ");
    expect(args).toEqual(
      expect.arrayContaining([
        "-p",
        "e6-code",
        "--target",
        "aarch64-apple-darwin",
        "--features",
        "tauri/custom-protocol",
        "-e",
        "normal,no-proc-macro",
      ]),
    );
  });

  it("starts with the line that says E6 Code includes third-party software, each part under its own licence", () => {
    expect(generate().split("\n")[0]).toBe(
      "E6 Code includes the third-party software below. Each part keeps its own licence, whose text follows its name.",
    );
  });
});

describe("each entry's licence texts and source (criterion 2)", () => {
  // Each package's licence and NOTICE files, by name, as the made-up project ships them.
  const shipped: Record<string, string[]> = {
    "alpha 1.0.0, Rust crate": ["LICENSE-APACHE", "LICENSE-MIT"],
    "beta 2.0.0, Rust crate": ["COPYING", "LICENSE.txt", "NOTICE"],
    "gamma 0.3.0, Rust crate": ["LICENSE"],
    "@scope/ui 1.2.3, npm package": ["LICENSE"],
    "api 2.0.0, npm package": ["LICENSE-APACHE-2.0", "LICENSE-MIT"],
    "data-pack 1.0.0, npm package": ["LICENSE"],
    "rolldown 1.3.4, npm package": ["LICENSE", "THIRD-PARTY-LICENSE"],
  };

  function filesOf(entry: string): Record<string, string> {
    const match = ENTRY.exec(entry);
    const all = [...project.crates, ...project.prod, ...project.dev];
    const pkg = all.find(
      (p) => p.name === match?.[1] && p.version === match[2],
    );
    return pkg?.files ?? {};
  }

  it("holds every licence and NOTICE file each package ships, byte for byte, under the file's name", () => {
    const text = generate();
    for (const [entry, names] of Object.entries(shipped)) {
      const { body } = sectionOf(text, entry);
      const files = filesOf(entry);
      for (const name of names) {
        expect(body, `${entry}: ${name}`).toContain(
          `--- ${name} ---\n${files[name]}`,
        );
      }
    }
  });

  it("keeps every byte: line endings, letters beyond ASCII, leading spaces and blank lines at the end", () => {
    generate();
    const bytes = readFileSync(noticesPath());
    expect(
      bytes.includes(Buffer.from("  Beta's copying terms\r\nÅngström ©\r\n")),
    ).toBe(true);
    expect(bytes.includes(Buffer.from("Copyright Beta\n\n\n"))).toBe(true);
  });

  it("leaves out files that aren't licence or NOTICE files, and hidden files", () => {
    const text = generate();
    expect(text).not.toContain("Alpha's readme");
    expect(text).not.toContain("README.md");
    expect(text).not.toContain("Copyright {year}");
    expect(text).not.toContain(".license_template");
  });

  it("says each package's licence as its manifest declares it", () => {
    const text = generate();
    expect(headerOf(text, "alpha 1.0.0, Rust crate")).toContain(
      "  Licence: MIT OR Apache-2.0",
    );
    expect(headerOf(text, "api 2.0.0, npm package")).toContain(
      "  Licence: Apache-2.0 OR MIT",
    );
    expect(headerOf(text, "data-pack 1.0.0, npm package")).toContain(
      "  Licence: CC-BY-4.0",
    );
  });

  it("names where the source can be found: the repository the manifest names, else the registry page", () => {
    const text = generate();
    const source = (entry: string) =>
      headerOf(text, entry).find((line) => line.startsWith("  Source: "));
    expect(source("alpha 1.0.0, Rust crate")).toBe(
      "  Source: https://github.com/example/alpha",
    );
    expect(source("beta 2.0.0, Rust crate")).toBe(
      "  Source: https://crates.io/crates/beta/2.0.0",
    );
    expect(source("@scope/ui 1.2.3, npm package")).toBe(
      "  Source: https://github.com/scope/ui",
    );
    expect(source("api 2.0.0, npm package")).toBe(
      "  Source: https://github.com/example/api.git",
    );
    expect(source("data-pack 1.0.0, npm package")).toBe(
      "  Source: https://www.npmjs.com/package/data-pack/v/1.0.0",
    );
  });

  it("names where an MPL-2.0 package's source code can be obtained, as that licence asks", () => {
    const text = generate();
    expect(headerOf(text, "gamma 0.3.0, Rust crate")).toContain(
      "  Source code of this version, as MPL-2.0 asks: https://crates.io/crates/gamma/0.3.0",
    );
    expect(headerOf(text, "alpha 1.0.0, Rust crate").join("\n")).not.toContain(
      "MPL-2.0",
    );
  });

  it("prints identical licence files once, with every package that uses them named above them", () => {
    const alpha = project.crates.find((c) => c.name === "alpha");
    project.crates.push({
      name: "twin",
      version: "0.9.0",
      license: "MIT OR Apache-2.0",
      files: { ...alpha?.files },
    });
    const text = generate();
    expect(sectionOf(text, "twin 0.9.0, Rust crate")).toEqual(
      sectionOf(text, "alpha 1.0.0, Rust crate"),
    );
    expect(text.split("Copyright (c) Alpha's authors").length - 1).toBe(1);
  });
});

describe("a shipped crate with no licence file (criterion 3)", () => {
  // The standard texts come from the spdx-license-list copy that E6 Code's lockfile pins.
  const spdx = join(
    import.meta.dirname,
    "..",
    "node_modules",
    "spdx-license-list",
  );
  const spdxVersion = (
    JSON.parse(readFileSync(join(spdx, "package.json"), "utf8")) as {
      version: string;
    }
  ).version;
  const standard = (id: string) => {
    const { licenseText } = JSON.parse(
      readFileSync(join(spdx, "licenses", `${id}.json`), "utf8"),
    ) as { licenseText: string };
    return `--- ${id}, the standard text from spdx-license-list ${spdxVersion} ---\n${licenseText}${licenseText.endsWith("\n") ? "" : "\n"}`;
  };

  it("holds the standard text of the licence E6 Code takes it under, and no other text or copyright line", () => {
    const text = generate();
    expect(sectionOf(text, "nofile 1.0.0, Rust crate").body).toBe(
      standard("MIT"),
    );
    expect(sectionOf(text, "bsdonly 0.1.0, Rust crate").body).toBe(
      standard("BSD-3-Clause"),
    );
  });

  it("says the crate carries no licence file, and names the licence it takes, the side it took for A OR B", () => {
    const text = generate();
    expect(headerOf(text, "nofile 1.0.0, Rust crate")).toContain(
      '  The crate carries no licence file. E6 Code takes it under MIT, one side of "Zlib OR Apache-2.0 OR MIT".',
    );
    expect(headerOf(text, "bsdonly 0.1.0, Rust crate")).toContain(
      "  The crate carries no licence file. E6 Code takes it under BSD-3-Clause.",
    );
  });

  it("names the authors its manifest lists as the holders, or says it lists none", () => {
    const text = generate();
    expect(headerOf(text, "nofile 1.0.0, Rust crate")).toContain(
      "  Holders, the authors its manifest lists: Ann Author <ann@example.org>; Bo Author",
    );
    expect(headerOf(text, "bsdonly 0.1.0, Rust crate")).toContain(
      "  Holders: its manifest lists no authors.",
    );
  });

  it("only says so for crates with no licence file", () => {
    const text = generate();
    for (const entry of ["alpha 1.0.0, Rust crate", "beta 2.0.0, Rust crate"]) {
      expect(headerOf(text, entry).join("\n")).not.toMatch(
        /no licence file|Holders/,
      );
    }
  });

  it.each([
    ["Apache-2.0 OR BSD-3-Clause", "a side MIT isn't one of"],
    ["MIT/Apache-2.0", "an expression that isn't SPDX"],
    ["MIT AND Zlib", "AND"],
    ["Apache-2.0 WITH LLVM-exception", "an exception"],
  ])("stops, naming the crate, when it can't take %s (%s)", (license) => {
    project.crates.push({
      name: "oddone",
      version: "1.0.0",
      license,
      repository: "https://github.com/example/oddone",
    });
    const result = run();
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("oddone 1.0.0");
    expect(result.stderr).toContain(license);
    expect(() => readFileSync(noticesPath())).toThrow();
  });
});

describe("the Rust standard library's entry (criterion 4)", () => {
  const STD = "Rust standard library 1.100.1, Rust toolchain";

  it("holds the library's copyright file and the licence texts it names, from the pinned toolchain", () => {
    const text = generate();
    const docs = project.toolchainDocs;
    const { body } = sectionOf(text, STD);
    expect(body).toBe(
      [
        "COPYRIGHT-library.html",
        "licenses/Apache-2.0.txt",
        "licenses/LLVM-exception.txt",
        "licenses/MIT.txt",
      ]
        .map((path) => `--- ${path} ---\n${docs[path]}`)
        .join(""),
    );
  });

  it('reads "A/B" in the copyright file as A OR B, and takes both texts', () => {
    project.toolchainDocs["COPYRIGHT-library.html"] =
      "<html><body>\n<p><b>License:</b> MIT/Apache-2.0</p>\n</body></html>\n";
    const docs = project.toolchainDocs;
    expect(sectionOf(generate(), STD).body).toBe(
      ["COPYRIGHT-library.html", "licenses/Apache-2.0.txt", "licenses/MIT.txt"]
        .map((path) => `--- ${path} ---\n${docs[path]}`)
        .join(""),
    );
  });

  it("leaves out the texts decision 0009 accepts the toolchain lacks: BSL-1.0, LGPL-2.1-or-later, MPL-2.0, Unlicense and Zlib", () => {
    project.toolchainDocs["COPYRIGHT-library.html"] =
      "<html><body>\n" +
      [
        "Apache-2.0 OR BSL-1.0",
        "MIT OR Apache-2.0 OR LGPL-2.1-or-later",
        "MPL-2.0",
        "Unlicense OR MIT",
        "Zlib",
      ]
        .map((licence) => `<p><b>License:</b> ${licence}</p>\n`)
        .join("") +
      "</body></html>\n";
    const docs = project.toolchainDocs;
    expect(sectionOf(generate(), STD).body).toBe(
      ["COPYRIGHT-library.html", "licenses/Apache-2.0.txt", "licenses/MIT.txt"]
        .map((path) => `--- ${path} ---\n${docs[path]}`)
        .join(""),
    );
  });

  it("stops, naming the licence and decision 0009, when the toolchain has no text for a licence 0009 doesn't list", () => {
    project.toolchainDocs["COPYRIGHT-library.html"] =
      "<html><body>\n<p><b>License:</b> MIT OR Apache-2.0</p>\n" +
      "<p><b>License:</b> EPL-2.0</p>\n</body></html>\n";
    const result = run();
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("EPL-2.0");
    expect(result.stderr).toContain(
      "docs/decisions/0009-third-party-notices.md",
    );
    expect(() => readFileSync(noticesPath())).toThrow();
  });

  it("names the toolchain's version and where its source can be found", () => {
    expect(headerOf(generate(), STD)).toEqual([
      STD,
      "  Licence: for each part, as COPYRIGHT-library.html below gives it",
      "  Source: https://github.com/rust-lang/rust/tree/1.100.1",
    ]);
  });

  it("stops when rustc isn't the toolchain rust-toolchain.toml pins", () => {
    project.rustcVersion = "rustc 1.99.0 (89abcdef0 2026-08-01)";
    const result = run();
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("1.100.1");
    expect(result.stderr).toContain("rustc 1.99.0");
    expect(() => readFileSync(noticesPath())).toThrow();
  });

  it("stops when the toolchain has no copyright file for the library", () => {
    delete project.toolchainDocs["COPYRIGHT-library.html"];
    const result = run();
    expect(result.status).not.toBe(0);
    expect(result.stderr).toContain("COPYRIGHT-library.html");
    expect(() => readFileSync(noticesPath())).toThrow();
  });
});

describe("the same file every time (criterion 5)", () => {
  it("writes the same bytes when run twice", () => {
    const first = generate();
    expect(generate(root, { asProcess: true })).toBe(first);
  });

  it("writes the same bytes from another folder, whatever order the tools list the packages in", () => {
    const first = generate();
    project.crates.reverse();
    project.prod.reverse();
    project.dev.reverse();
    expect(generate(newRoot())).toBe(first);
  });

  it("holds no path of the machine it ran on", () => {
    const text = generate();
    expect(text).not.toContain(root);
    expect(text).not.toContain(tmpdir());
  });

  it("gives the entries in a fixed order: crates, the Rust toolchain, then npm packages, each by name", () => {
    expect(entries(generate())).toEqual([
      "alpha 1.0.0, Rust crate",
      "beta 2.0.0, Rust crate",
      "bsdonly 0.1.0, Rust crate",
      "gamma 0.3.0, Rust crate",
      "nofile 1.0.0, Rust crate",
      "Rust standard library 1.100.1, Rust toolchain",
      "@scope/ui 1.2.3, npm package",
      "api 2.0.0, npm package",
      "data-pack 1.0.0, npm package",
      "rolldown 1.3.4, npm package",
    ]);
  });

  it("asks cargo to stay offline and to keep the lockfile as it is", () => {
    generate();
    const calls = readFileSync(join(root, "answers", "calls.txt"), "utf8")
      .trimEnd()
      .split("\n");
    const cargo = calls.filter((call) => call.startsWith("cargo "));
    expect(cargo.length).toBeGreaterThan(0);
    for (const call of cargo) expect(call.split(" ")).toContain("--frozen");
  });
});

describe("the check (criterion 6)", () => {
  const FIX = "pnpm notices";

  /** Writes the file, changes the project or the file, then runs the check. */
  function checkAfter(change: () => void) {
    generate();
    change();
    const before = readFileSync(noticesPath());
    const result = run("--check");
    expect(readFileSync(noticesPath())).toEqual(before);
    return result;
  }

  function editFile(from: string, to: string) {
    const text = readFileSync(noticesPath(), "utf8");
    expect(text).toContain(from);
    writeFileSync(noticesPath(), text.replace(from, to));
  }

  it("passes when the file is what the command writes", () => {
    const result = checkAfter(() => {});
    expect(result.status, result.stderr).toBe(0);
  });

  it("fails, naming the crate and the command, when a shipped crate is added", () => {
    const result = checkAfter(() => {
      project.crates.push({
        name: "delta",
        version: "1.0.0",
        license: "MIT",
        files: { LICENSE: "Copyright Delta\n" },
      });
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("delta 1.0.0");
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the package and the command, when a production npm package is added", () => {
    const result = checkAfter(() => {
      project.prod.push({
        name: "newpkg",
        version: "0.1.0",
        license: "ISC",
        files: { LICENSE: "ISC sample\n" },
      });
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("newpkg 0.1.0");
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the crate and the command, when a shipped crate is removed", () => {
    const result = checkAfter(() => {
      project.crates = project.crates.filter((c) => c.name !== "gamma");
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("gamma 0.3.0");
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the crate, both versions and the command, when a version changes", () => {
    const result = checkAfter(() => {
      const beta = project.crates.find((c) => c.name === "beta");
      if (beta) beta.version = "2.1.0";
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toMatch(/beta\b.*2\.0\.0.*2\.1\.0/);
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the package and the command, when a licence text is edited by hand", () => {
    const result = checkAfter(() => {
      editFile("MPL sample text", "MPL sample texts");
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("gamma 0.3.0");
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the package and the command, when an entry's own lines are edited by hand", () => {
    const result = checkAfter(() => {
      editFile(
        "  Source: https://github.com/example/alpha\n",
        "  Source: https://example.org/alpha\n",
      );
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("alpha 1.0.0");
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the command, when the first lines are edited by hand", () => {
    const result = checkAfter(() => {
      editFile("E6 Code includes", "E6 Code bundles");
    });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain(FIX);
  });

  it("fails, naming the command, when the file is missing", () => {
    generate();
    rmSync(noticesPath());
    const result = runAt(root, ["--check"], { asProcess: true });
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("THIRD-PARTY-NOTICES.txt");
    expect(result.stderr).toContain(FIX);
    expect(() => readFileSync(noticesPath())).toThrow();
  });
});
