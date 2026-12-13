import { existsSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

import {
  checkLicence,
  findViolations,
  parseLicenceReport,
  type LicenceReport,
} from "./licence-policy.ts";

const allowedForShipping = [
  "MIT",
  "MIT-0",
  "Apache-2.0",
  "Apache-2.0 WITH LLVM-exception",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "ISC",
  "0BSD",
  "Unlicense",
  "CC0-1.0",
  "Zlib",
  "BlueOak-1.0.0",
  "Python-2.0",
  "Unicode-3.0",
  "MPL-2.0",
];

const deniedEverywhere = [
  "AGPL-3.0-only",
  "AGPL-3.0-or-later",
  "SSPL-1.0",
  "PolyForm-Noncommercial-1.0.0",
  "PolyForm-Small-Business-1.0.0",
  "CC-BY-NC-4.0",
  "CC-BY-NC-SA-4.0",
  "BUSL-1.1",
  "Elastic-2.0",
  "LicenseRef-Commons-Clause",
];

const deniedForShipping = [
  ...deniedEverywhere,
  "GPL-2.0-only",
  "GPL-3.0-only",
  "GPL-3.0-or-later",
  "LGPL-2.1-or-later",
  "LGPL-3.0-only",
  "EUPL-1.2",
  "OSL-3.0",
  "CC-BY-ND-4.0",
  "JSON",
  "GPL-2.0-only WITH Classpath-exception-2.0",
];

// Missing, unparsable and custom licences are never let through without a ruling.
const unknownLicences = [
  undefined,
  "",
  "Unknown",
  "UNLICENSED",
  "SEE LICENSE IN LICENSE.md",
  "LicenseRef-Our-Own-Terms",
];

describe("licences of shipped packages", () => {
  it.each(allowedForShipping)("allows %s", (licence) => {
    expect(checkLicence(licence, "shipped").allowed).toBe(true);
  });

  it.each(deniedForShipping)("denies %s", (licence) => {
    expect(checkLicence(licence, "shipped").allowed).toBe(false);
  });

  it.each(unknownLicences)("denies %j until it is ruled", (licence) => {
    expect(checkLicence(licence, "shipped").allowed).toBe(false);
  });

  it.each(["OFL-1.1", "CC-BY-4.0"])(
    "asks for a ruling on %s, which is allowed only for some kinds of package",
    (licence) => {
      const verdict = checkLicence(licence, "shipped");
      expect(verdict.allowed).toBe(false);
      expect(verdict.reason).toContain("ruling");
    },
  );

  it("allows a choice when one side is allowed", () => {
    expect(checkLicence("MIT OR GPL-3.0-only", "shipped").allowed).toBe(true);
    expect(
      checkLicence("GPL-3.0-only OR AGPL-3.0-only", "shipped").allowed,
    ).toBe(false);
  });

  it("allows a combination only when every part is allowed", () => {
    expect(checkLicence("MIT AND Zlib", "shipped").allowed).toBe(true);
    expect(checkLicence("MIT AND GPL-3.0-only", "shipped").allowed).toBe(false);
    expect(
      checkLicence("(MIT OR GPL-3.0-only) AND BSD-3-Clause", "shipped").allowed,
    ).toBe(true);
  });

  it("says which licence was denied", () => {
    expect(checkLicence("MIT AND GPL-3.0-only", "shipped").reason).toContain(
      "GPL-3.0-only",
    );
  });
});

describe("licences of dev-only packages", () => {
  it.each([
    "MIT",
    "GPL-3.0-only",
    "LGPL-2.1-or-later",
    "CC-BY-3.0",
    "CC-BY-4.0",
    "MPL-2.0",
    "EUPL-1.2",
    "JSON",
  ])("allows %s", (licence) => {
    expect(checkLicence(licence, "dev-only").allowed).toBe(true);
  });

  it.each(deniedEverywhere)("denies %s", (licence) => {
    expect(checkLicence(licence, "dev-only").allowed).toBe(false);
  });

  it.each(unknownLicences)("denies %j until it is ruled", (licence) => {
    expect(checkLicence(licence, "dev-only").allowed).toBe(false);
  });
});

describe("a licence report", () => {
  const report: LicenceReport = {
    MIT: [{ name: "fine-package", versions: ["1.0.0"], license: "MIT" }],
    "GPL-3.0-only": [
      {
        name: "sample-gpl",
        versions: ["0.1.0", "0.2.0"],
        license: "GPL-3.0-only",
      },
    ],
  };

  it("lists each package whose licence is denied, with the reason", () => {
    expect(findViolations(report, "shipped")).toEqual([
      {
        name: "sample-gpl",
        versions: ["0.1.0", "0.2.0"],
        license: "GPL-3.0-only",
        use: "shipped",
        reason: expect.stringContaining("GPL-3.0-only"),
      },
    ]);
  });

  it("lists nothing when every licence is allowed for that use", () => {
    expect(findViolations(report, "dev-only")).toEqual([]);
  });
});

/**
 * Splits deny.toml into its tables, with comments and blank lines removed. Keys before the first table header are under
 * "". Enough TOML for this one file: a table header or a key on each line, and an array of strings that may span lines.
 */
function readTables(text: string): Map<string, string[]> {
  const top: string[] = [];
  const tables = new Map([["", top]]);
  let lines = top;
  for (const raw of text.split("\n")) {
    const line = raw.replace(/#.*/, "").trim();
    if (line === "") continue;
    const table = /^\[\[?\s*([^\]]+?)\s*\]\]?$/.exec(line)?.[1];
    if (table !== undefined) {
      lines = [];
      tables.set(table, lines);
    } else {
      lines.push(line);
    }
  }
  return tables;
}

describe("the Rust licence policy in deny.toml", () => {
  const tables = readTables(
    readFileSync(new URL("../deny.toml", import.meta.url), "utf8"),
  );
  const licenses = (tables.get("licenses") ?? []).join("\n");
  const keys = (lines: string[] = []) =>
    lines.flatMap((line) => /^([\w-]+)\s*=/.exec(line)?.[1] ?? []);

  it("has only the licence, advisory and source settings, with nothing that adds exceptions or narrows the platforms", () => {
    expect([...tables.keys()]).toEqual([
      "",
      "licenses",
      "licenses.private",
      "advisories",
      "sources",
    ]);
    expect(tables.get("")).toEqual([]);
    expect(keys(tables.get("licenses")).sort()).toEqual([
      "allow",
      "confidence-threshold",
      "include-build",
      "include-dev",
      "unused-allowed-license",
    ]);
  });

  it("has no file beside it that adds exceptions, which cargo-deny would read too", () => {
    for (const file of [
      "deny.exceptions.toml",
      ".deny.exceptions.toml",
      ".cargo/deny.exceptions.toml",
    ]) {
      expect(existsSync(new URL(`../${file}`, import.meta.url)), file).toBe(
        false,
      );
    }
  });

  it("allows for crates exactly the licences the rules allow for shipped packages", () => {
    const list = /^allow\s*=\s*\[([^\]]*)\]/m.exec(licenses)?.[1] ?? "";
    const allowed = [...list.matchAll(/"([^"]*)"/g)].map((match) => match[1]);
    expect(allowed.sort()).toEqual([...allowedForShipping].sort());
  });

  it("counts every crate as shipped, build and dev dependencies included", () => {
    expect(licenses).toMatch(/^include-dev\s*=\s*true$/m);
    expect(licenses).toMatch(/^include-build\s*=\s*true$/m);
  });

  it("reads licence texts with at least 93% confidence", () => {
    const threshold = /^confidence-threshold\s*=\s*([\d.]+)$/m.exec(
      licenses,
    )?.[1];
    expect(Number(threshold)).toBeGreaterThanOrEqual(0.93);
  });

  it("skips only crates that set publish = false, and no registry", () => {
    expect(tables.get("licenses.private")).toEqual(["ignore = true"]);
  });

  it("fails on any advisory found and ignores none, not even unused ones", () => {
    // An advisory let through would go in ignore, with a reason. There is none today.
    expect(tables.get("advisories")).toEqual([
      "ignore = []",
      'unused-ignored-advisory = "deny"',
    ]);
  });

  it("takes crates from crates.io only, and denies any other registry or git source", () => {
    expect(tables.get("sources")).toEqual([
      'unknown-registry = "deny"',
      'unknown-git = "deny"',
      'allow-registry = ["https://github.com/rust-lang/crates.io-index"]',
      "allow-git = []",
    ]);
  });
});

describe("the advisory and source checks", () => {
  const read = (path: string) =>
    readFileSync(new URL(path, import.meta.url), "utf8");

  it("check the crates with cargo-deny and the shipped npm packages with pnpm audit", () => {
    const scripts = (
      JSON.parse(read("../package.json")) as {
        scripts: Record<string, string>;
      }
    ).scripts;
    expect(scripts["check:advisories"]).toBe(
      "cargo deny --locked check advisories sources && pnpm audit --prod",
    );
  });

  // Each step starts on a line of its own, indented, with "- name:".
  const workflow = read("../.github/workflows/ci.yml");
  const steps = workflow.split(/\n(?=[ \t]+- name: )/);
  const advisories = steps.findIndex((step) =>
    step.includes("pnpm check:advisories"),
  );

  it("run in CI, right after the tests", () => {
    const test = steps.findIndex((step) => /run: pnpm test\n/.test(step));
    expect(test).toBeGreaterThan(-1);
    expect(advisories).toBe(test + 1);
  });

  it("run in CI as a step that can fail the build", () => {
    // Only a name and the command: no condition, no "|| true", no continue-on-error.
    const lines = (steps[advisories] ?? "")
      .split("\n")
      .map((line) => line.trim())
      .filter((line) => line !== "" && !line.startsWith("#"));
    expect(lines).toEqual([
      "- name: Check dependencies for advisories and sources",
      "run: pnpm check:advisories",
    ]);
    expect(workflow).not.toMatch(/continue-on-error/);
  });

  it("have no list of advisories to ignore", () => {
    // pnpm reads auditConfig from pnpm-workspace.yaml, or from the pnpm field of package.json.
    expect(read("../pnpm-workspace.yaml")).not.toMatch(
      /auditConfig|ignoreGhsas|ignoreCves/,
    );
    const manifest = JSON.parse(read("../package.json")) as {
      pnpm?: object;
    };
    expect(JSON.stringify(manifest.pnpm ?? {})).not.toMatch(
      /auditConfig|ignoreGhsas|ignoreCves/,
    );
    // deny.toml's ignore list under [advisories] is pinned empty in the policy tests above.
  });
});

describe("reading the output of pnpm licenses list", () => {
  it("reads the packages grouped by licence", () => {
    const output = JSON.stringify({
      MIT: [{ name: "react", versions: ["19.3.1"], license: "MIT" }],
    });
    expect(parseLicenceReport(output)).toEqual({
      MIT: [{ name: "react", versions: ["19.3.1"], license: "MIT" }],
    });
  });

  it.each(["", "  \n", "{}", "[]", "null", "not json"])(
    "refuses %j, so an empty or broken listing can't pass the check",
    (output) => {
      expect(() => parseLicenceReport(output)).toThrow();
    },
  );
});
