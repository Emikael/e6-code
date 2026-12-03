// The npm side of the licence policy in docs/clean-room-rules.md ("Dependency licences").
// It fails closed: a licence it can't read, or one the rules don't list, is denied until the maintainer rules on it.

import parseSpdx from "spdx-expression-parse";

export type Use = "shipped" | "dev-only";

export interface Verdict {
  allowed: boolean;
  reason: string;
}

/** One entry of `pnpm licenses list --json`, which groups packages by licence. */
export interface LicencedPackage {
  name: string;
  versions: string[];
  license?: string;
}

export type LicenceReport = Record<string, LicencedPackage[]>;

export interface Violation {
  name: string;
  versions: string[];
  license: string;
  use: Use;
  reason: string;
}

type SpdxNode = ReturnType<typeof parseSpdx>;

// Allowed for shipped packages. MPL-2.0 is allowed only unmodified: patching, vendoring or forking an MPL package
// needs a ruling first.
const SHIPPED_ALLOWED = new Set([
  "MIT",
  "MIT-0",
  "Apache-2.0",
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
]);

const SHIPPED_ALLOWED_EXCEPTIONS: Record<string, string[]> = {
  "Apache-2.0": ["LLVM-exception"],
};

// Allowed for shipped packages of one kind only. The check can't tell the kind of a package, so these need a ruling.
const SHIPPED_ONLY_FOR: Record<string, string> = {
  "OFL-1.1": "fonts",
  "CC-BY-4.0": "npm data packages",
};

// Denied even for dev-only packages, matched by SPDX id prefix.
const DEV_ONLY_DENIED_PREFIXES = [
  "AGPL-",
  "SSPL-",
  "PolyForm-",
  "CC-BY-NC-",
  "BUSL-",
  "Elastic-",
];

function isCustom(licence: string): boolean {
  return (
    licence.startsWith("LicenseRef-") || licence.startsWith("DocumentRef-")
  );
}

function checkSingle(
  node: { license: string; exception?: string },
  use: Use,
): Verdict {
  const { license, exception } = node;
  const name = exception ? `${license} WITH ${exception}` : license;

  if (isCustom(license)) {
    return {
      allowed: false,
      reason: `${name} is a custom licence and needs a ruling`,
    };
  }

  if (use === "dev-only") {
    const denied = DEV_ONLY_DENIED_PREFIXES.some((prefix) =>
      license.startsWith(prefix),
    );
    return denied
      ? {
          allowed: false,
          reason: `${name} is denied, even for dev-only packages`,
        }
      : { allowed: true, reason: `${name} is allowed for dev-only packages` };
  }

  const onlyFor = SHIPPED_ONLY_FOR[license];
  if (onlyFor && !exception) {
    return {
      allowed: false,
      reason: `${name} is allowed only for ${onlyFor}; this package needs a ruling`,
    };
  }
  if (!SHIPPED_ALLOWED.has(license)) {
    return {
      allowed: false,
      reason: `${name} is not allowed for shipped packages`,
    };
  }
  if (
    exception &&
    !(SHIPPED_ALLOWED_EXCEPTIONS[license] ?? []).includes(exception)
  ) {
    return {
      allowed: false,
      reason: `${name} has an exception that needs a ruling`,
    };
  }
  return { allowed: true, reason: `${name} is allowed` };
}

function checkNode(node: SpdxNode, use: Use): Verdict {
  if ("license" in node) return checkSingle(node, use);

  const left = checkNode(node.left, use);
  const right = checkNode(node.right, use);
  if (node.conjunction === "or") {
    if (left.allowed) return left;
    if (right.allowed) return right;
  } else if (left.allowed && right.allowed) {
    return { allowed: true, reason: `${left.reason}; ${right.reason}` };
  }
  return {
    allowed: false,
    reason: [left, right]
      .filter((side) => !side.allowed)
      .map((side) => side.reason)
      .join("; "),
  };
}

/** Checks one SPDX licence expression against the policy for its use. */
export function checkLicence(
  expression: string | undefined,
  use: Use,
): Verdict {
  if (!expression)
    return {
      allowed: false,
      reason: "no licence is declared; it needs a ruling",
    };
  let tree: SpdxNode;
  try {
    tree = parseSpdx(expression);
  } catch {
    return {
      allowed: false,
      reason: `"${expression}" is not an SPDX licence expression; it needs a ruling`,
    };
  }
  return checkNode(tree, use);
}

/** Lists the packages in a `pnpm licenses list --json` report whose licence the policy denies for that use. */
export function findViolations(report: LicenceReport, use: Use): Violation[] {
  return Object.entries(report).flatMap(([groupLicence, packages]) =>
    packages.flatMap((pkg) => {
      const license = pkg.license ?? groupLicence;
      const verdict = checkLicence(license, use);
      return verdict.allowed
        ? []
        : [
            {
              name: pkg.name,
              versions: pkg.versions,
              license,
              use,
              reason: verdict.reason,
            },
          ];
    }),
  );
}

/**
 * Reads `pnpm licenses list --json` output. Throws on output that isn't a report or lists no packages, so a failed or
 * empty listing can't pass the check.
 */
export function parseLicenceReport(output: string): LicenceReport {
  const report: unknown = JSON.parse(output);
  if (typeof report !== "object" || report === null || Array.isArray(report)) {
    throw new Error("pnpm licenses list did not print a licence report");
  }
  const groups = Object.values(report);
  if (groups.length === 0 || !groups.every(Array.isArray)) {
    throw new Error("pnpm licenses list listed no packages");
  }
  return report as LicenceReport;
}
