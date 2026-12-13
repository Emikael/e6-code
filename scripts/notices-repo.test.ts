import { execFileSync, spawnSync } from "node:child_process";
import {
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";

// BD-008 on E6 Code itself: the notices command run on this repository, its lockfiles and its pinned toolchain.
// scripts/notices.test.ts tests the same rules on a made-up project.
const repo = join(import.meta.dirname, "..");
const RULE = "=".repeat(80);
const ENTRY = /^(.+) (\S+), (Rust crate|npm package|Rust toolchain)$/;
// Time limits. On a Mac slowed down to about an eighth of its speed (ENG-447), the tests that run cargo, pnpm or rustc
// took up to 48 s, and those that write the whole notices file, or clone the repository, up to 222 s. Each limit is
// more than twice that, as that work is slow by nature; deleting the clone afterwards gets the longer one.
const TOOLS = 120_000;
const SLOW = 600_000;
vi.setConfig({ testTimeout: TOOLS });

interface Section {
  /** Each package's lines: its first line, then the indented lines under it. */
  packages: string[][];
  body: string;
}

function sections(text: string): Section[] {
  return text
    .split(`\n${RULE}\n`)
    .slice(1)
    .map((part) => {
      const end = part.indexOf("\n\n");
      const packages: string[][] = [];
      for (const line of part.slice(0, end).split("\n")) {
        if (line.startsWith("  ")) packages.at(-1)?.push(line);
        else packages.push([line]);
      }
      return { packages, body: part.slice(end + 2) };
    });
}

const entries = (text: string) =>
  sections(text).flatMap((s) => s.packages.map(([first]) => first ?? ""));

function runNotices(
  args: string[],
  {
    cwd = repo,
    env = process.env,
  }: { cwd?: string; env?: NodeJS.ProcessEnv } = {},
) {
  return spawnSync(
    process.execPath,
    [join(cwd, "scripts", "notices.ts"), ...args],
    { cwd, env, encoding: "utf8", timeout: SLOW },
  );
}

let scratch: string;
let text: string;
let bytes: Buffer;

beforeAll(() => {
  scratch = mkdtempSync(join(tmpdir(), "e6-notices-repo-"));
  const result = runNotices(["--file", join(scratch, "notices.txt")]);
  if (result.status !== 0) {
    throw new Error(`the notices command failed:\n${result.stderr}`);
  }
  bytes = readFileSync(join(scratch, "notices.txt"));
  text = bytes.toString("utf8");
}, SLOW);

afterAll(() => {
  rmSync(scratch, { recursive: true, force: true });
}, SLOW);

function section(entry: string): Section {
  const found = sections(text).find((s) =>
    s.packages.some(([first]) => first === entry),
  );
  if (found === undefined) throw new Error(`no entry "${entry}"`);
  return found;
}

const header = (entry: string) =>
  section(entry).packages.find(([first]) => first === entry) ?? [];

/** The entries of one kind, as "name version". */
const entriesOf = (kind: string) =>
  entries(text)
    .map((entry) => ENTRY.exec(entry))
    .filter((match) => match?.[3] === kind)
    .map((match) => `${match?.[1]} ${match?.[2]}`);

const json = <T>(path: string) => JSON.parse(readFileSync(path, "utf8")) as T;

interface Metadata {
  packages: {
    id: string;
    name: string;
    version: string;
    authors: string[];
    manifest_path: string;
  }[];
}

// cargo metadata and pnpm's licence list each run once per file, the first time a test asks: they take seconds.
let metadataRead: Metadata | undefined;
const metadata = () =>
  (metadataRead ??= JSON.parse(
    execFileSync(
      "cargo",
      [
        "metadata",
        "--format-version",
        "1",
        "--frozen",
        "--filter-platform",
        "aarch64-apple-darwin",
      ],
      { cwd: repo, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    ),
  ) as Metadata);

type NpmPackage = { name: string; versions: string[]; paths: string[] };

interface NpmReport {
  [licence: string]: NpmPackage[];
}

const npmReports = new Map<"--prod" | "--dev", NpmPackage[]>();
function npmReport(scope: "--prod" | "--dev") {
  let packages = npmReports.get(scope);
  if (packages === undefined) {
    packages = Object.values(
      JSON.parse(
        execFileSync("pnpm", ["licenses", "list", "--json", scope], {
          cwd: repo,
          encoding: "utf8",
          maxBuffer: 64 * 1024 * 1024,
        }),
      ) as NpmReport,
    ).flat();
    npmReports.set(scope, packages);
  }
  return packages;
}

const isLicenceFile = (name: string) =>
  !name.startsWith(".") &&
  /licen[cs]e|^(copying|unlicense|notice|copyright)/i.test(name);

describe("E6 Code's notices: which packages (criterion 1)", () => {
  it("names each crate cargo lists for the bundle's build, normal dependencies only, once each", () => {
    const listed = execFileSync(
      "cargo",
      [
        "tree",
        "--frozen",
        "-p",
        "e6-code",
        "--target",
        "aarch64-apple-darwin",
        "--features",
        "tauri/custom-protocol",
        "-e",
        "normal,no-proc-macro",
        "--prefix",
        "none",
        "-f",
        "{p}",
      ],
      { cwd: repo, encoding: "utf8" },
    )
      .split("\n")
      .map((line) => /^(\S+) v(\S+)/.exec(line))
      .filter((match) => match !== null && match[1] !== "e6-code")
      .map((match) => `${match?.[1]} ${match?.[2]}`);
    const crates = entriesOf("Rust crate");
    expect(new Set(crates).size).toBe(crates.length);
    expect(crates.sort()).toEqual([...new Set(listed)].sort());
  });

  it("names the crates the app links, and no crate used only to build it", () => {
    const crates = entriesOf("Rust crate").map((c) => c.split(" ")[0]);
    for (const name of [
      "tauri",
      "objc2",
      "block2",
      "libc",
      "serde_json",
      "option-ext",
      "alloc-stdlib",
      "dispatch2",
      "objc2-app-kit",
    ]) {
      expect(crates).toContain(name);
    }
    for (const name of [
      "e6-code",
      "tauri-build",
      "tauri-codegen",
      "tauri-macros",
      "serde_derive",
      "proc-macro2",
      "quote",
      "syn",
      "selectors",
      "cssparser",
      "html5ever",
    ]) {
      expect(crates).not.toContain(name);
    }
  });

  it("names each production npm package, each CC-BY-4.0 package and the page's build tool, once each", () => {
    const prod = npmReport("--prod").flatMap((p) =>
      p.versions.map((v) => `${p.name} ${v}`),
    );
    expect(prod).toEqual(
      expect.arrayContaining([
        expect.stringMatching(/^@phosphor-icons\/react /),
        expect.stringMatching(/^react /),
        expect.stringMatching(/^react-dom /),
        expect.stringMatching(/^scheduler /),
        expect.stringMatching(/^@tauri-apps\/api /),
      ]),
    );
    const npm = entriesOf("npm package");
    expect(new Set(npm).size).toBe(npm.length);
    expect(npm.map((p) => p.split(" ")[0]).sort()).toEqual(
      [...prod.map((p) => p.split(" ")[0]), "caniuse-lite", "rolldown"].sort(),
    );
    for (const p of prod) expect(npm).toContain(p);
  });

  it("names no other dev-only package", () => {
    const npm = entriesOf("npm package").map((p) => p.split(" ")[0]);
    for (const name of [
      "vite",
      "vitest",
      "typescript",
      "prettier",
      "eslint",
      "jsdom",
      "@tauri-apps/cli",
      "spdx-license-list",
      "spdx-expression-parse",
    ]) {
      expect(npm).not.toContain(name);
    }
  });
});

describe("E6 Code's notices: licence texts and sources (criterion 2)", () => {
  it("holds every licence and NOTICE file each shipped crate carries, byte for byte", () => {
    const crates = new Set(entriesOf("Rust crate"));
    const folders = metadata()
      .packages.filter((p) => crates.has(`${p.name} ${p.version}`))
      .map((p) => dirname(p.manifest_path));
    expect(folders.length).toBe(crates.size);
    let found = 0;
    for (const folder of folders) {
      for (const name of readdirSync(folder).filter(isLicenceFile)) {
        if (!statSync(join(folder, name)).isFile()) continue;
        const block = Buffer.concat([
          Buffer.from(`--- ${name} ---\n`),
          readFileSync(join(folder, name)),
        ]);
        expect(bytes.includes(block), `${folder}: ${name}`).toBe(true);
        found += 1;
      }
    }
    expect(found).toBeGreaterThan(crates.size);
  });

  it("holds every licence and NOTICE file each named npm package carries, byte for byte", () => {
    const named = new Set(entriesOf("npm package"));
    const paths = [...npmReport("--prod"), ...npmReport("--dev")].flatMap((p) =>
      p.versions.flatMap((v, i) =>
        named.has(`${p.name} ${v}`) && p.paths[i] ? [p.paths[i]] : [],
      ),
    );
    expect(new Set(paths).size).toBe(named.size);
    for (const folder of new Set(paths)) {
      const files = readdirSync(folder).filter(isLicenceFile);
      expect(files.length, folder).toBeGreaterThan(0);
      for (const name of files) {
        const block = Buffer.concat([
          Buffer.from(`--- ${name} ---\n`),
          readFileSync(join(folder, name)),
        ]);
        expect(bytes.includes(block), `${folder}: ${name}`).toBe(true);
      }
    }
  });

  it("says where each package's source can be found", () => {
    for (const entry of entries(text)) {
      expect(
        header(entry).some((line) => /^ {2}Source: https:\/\/\S+$/.test(line)),
        entry,
      ).toBe(true);
    }
  });

  it("names where the MPL-2.0 crate option-ext's source code can be obtained", () => {
    const [entry] = entries(text).filter((e) => e.startsWith("option-ext "));
    expect(entry).toBeDefined();
    const version = ENTRY.exec(entry ?? "")?.[2];
    expect(header(entry ?? "")).toContain(
      `  Source code of this version, as MPL-2.0 asks: https://crates.io/crates/option-ext/${version}`,
    );
  });
});

describe("E6 Code's notices: crates with no licence file (criterion 3)", () => {
  const withoutFile = () =>
    entries(text).filter((entry) =>
      header(entry).some((line) =>
        line.startsWith("  The crate carries no licence file."),
      ),
    );

  it("are the twelve crates that ship none", () => {
    expect(withoutFile().map((e) => e.split(" ")[0])).toEqual([
      "alloc-stdlib",
      "block2",
      "dispatch2",
      "objc2",
      "objc2-app-kit",
      "objc2-core-foundation",
      "objc2-encode",
      "objc2-exception-helper",
      "objc2-foundation",
      "objc2-quartz-core",
      "objc2-uniform-type-identifiers",
      "objc2-web-kit",
    ]);
  });

  it("each hold one standard text and name the side taken, and their authors or none", () => {
    const authors = new Map(
      metadata().packages.map((p) => [`${p.name} ${p.version}`, p.authors]),
    );
    for (const entry of withoutFile()) {
      const match = ENTRY.exec(entry);
      const listed = authors.get(`${match?.[1]} ${match?.[2]}`) ?? [];
      expect(header(entry), entry).toContain(
        listed.length === 0
          ? "  Holders: its manifest lists no authors."
          : `  Holders, the authors its manifest lists: ${listed.join("; ")}`,
      );
      expect(section(entry).body, entry).toMatch(
        /^--- (MIT|BSD-3-Clause), the standard text from spdx-license-list \S+ ---\n[^]*$/,
      );
      expect(section(entry).body.split("\n--- ").length, entry).toBe(1);
    }
    const dispatch = withoutFile().find((e) => e.startsWith("dispatch2 "));
    expect(header(dispatch ?? "")).toContain(
      '  The crate carries no licence file. E6 Code takes it under MIT, one side of "Zlib OR Apache-2.0 OR MIT".',
    );
    const alloc = withoutFile().find((e) => e.startsWith("alloc-stdlib "));
    expect(header(alloc ?? "")).toContain(
      "  The crate carries no licence file. E6 Code takes it under BSD-3-Clause.",
    );
  });
});

describe("E6 Code's notices: the Rust standard library (criterion 4)", () => {
  it("holds the pinned toolchain's copyright file for the library, byte for byte", () => {
    const channel = /^channel\s*=\s*"([^"]+)"/m.exec(
      readFileSync(join(repo, "rust-toolchain.toml"), "utf8"),
    )?.[1];
    const entry = `Rust standard library ${channel}, Rust toolchain`;
    expect(entries(text)).toContain(entry);
    const sysroot = execFileSync("rustc", ["--print", "sysroot"], {
      cwd: repo,
      encoding: "utf8",
    }).trim();
    const docs = join(sysroot, "share", "doc", "rust");
    const { body } = section(entry);
    for (const path of [
      "COPYRIGHT-library.html",
      "licenses/MIT.txt",
      "licenses/Apache-2.0.txt",
    ]) {
      expect(body, path).toContain(
        `--- ${path} ---\n${readFileSync(join(docs, path), "utf8")}`,
      );
    }
  });
});

describe("E6 Code's notices: the same file every time (criterion 5)", () => {
  it(
    "writes the same bytes again, and no path of this machine",
    () => {
      const again = join(scratch, "again.txt");
      expect(runNotices(["--file", again]).status).toBe(0);
      expect(readFileSync(again).equals(bytes)).toBe(true);
      expect(text).not.toContain(repo);
      expect(text).not.toContain(homedir());
    },
    SLOW,
  );

  it(
    "writes the committed file's bytes from a fresh clone, with no network",
    () => {
      const clone = join(scratch, "clone");
      execFileSync("git", ["clone", "--quiet", "--no-hardlinks", repo, clone]);
      const dead = "http://127.0.0.1:9";
      const offline = {
        ...process.env,
        HTTP_PROXY: dead,
        HTTPS_PROXY: dead,
        ALL_PROXY: dead,
        http_proxy: dead,
        https_proxy: dead,
        all_proxy: dead,
        CARGO_NET_OFFLINE: "true",
        npm_config_offline: "true",
      };
      const store = /storeDir"?:\s*"?([^"\n]+)/
        .exec(
          readFileSync(join(repo, "node_modules", ".modules.yaml"), "utf8"),
        )?.[1]
        ?.replace(/\/v\d+$/, "");
      expect(store).toBeDefined();
      execFileSync(
        "pnpm",
        [
          "install",
          "--frozen-lockfile",
          "--offline",
          "--ignore-scripts",
          "--store-dir",
          store ?? "",
        ],
        { cwd: clone, env: offline, stdio: "pipe" },
      );
      const out = join(scratch, "from-clone.txt");
      const result = runNotices(["--file", out], { cwd: clone, env: offline });
      expect(result.status, result.stderr).toBe(0);
      const committed = readFileSync(
        join(clone, "src-tauri", "THIRD-PARTY-NOTICES.txt"),
      );
      expect(readFileSync(out).equals(committed)).toBe(true);
    },
    SLOW,
  );
});

describe("E6 Code's notices: the check (criterion 6)", () => {
  it(
    "passes on this branch",
    () => {
      const result = runNotices(["--check"]);
      expect(result.status, result.stderr).toBe(0);
    },
    SLOW,
  );

  it("runs as `pnpm check:notices`, which `pnpm check` runs, and `pnpm notices` writes the file", () => {
    const { scripts } = json<{ scripts: Record<string, string> }>(
      join(repo, "package.json"),
    );
    expect(scripts.notices).toBe("node scripts/notices.ts");
    expect(scripts["check:notices"]).toBe("node scripts/notices.ts --check");
    expect(scripts.check?.split(" && ")).toContain("pnpm check:notices");
  });
});
