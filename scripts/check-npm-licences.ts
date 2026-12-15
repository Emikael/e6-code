// Checks every npm dependency's licence against the policy, offline, from what `pnpm install` put on disk.
// Shipped packages ("dependencies") get the allow list; dev-only packages ("devDependencies") get the dev-only rules.
// Usage: node scripts/check-npm-licences.ts

import { execFileSync } from "node:child_process";

import { isMain } from "./is-main.ts";
import {
  findViolations,
  parseLicenceReport,
  type LicenceReport,
  type Use,
} from "./licence-policy.ts";

function readReport(use: Use): LicenceReport {
  const scope = use === "shipped" ? "--prod" : "--dev";
  const output = execFileSync("pnpm", ["licenses", "list", "--json", scope], {
    encoding: "utf8",
  });
  return parseLicenceReport(output);
}

/** Checks shipped and dev-only packages, printing each denied one, and returns the exit code: 1 if any was denied. */
export function checkNpmLicences(): number {
  let failed = false;
  for (const use of ["shipped", "dev-only"] as const) {
    const report = readReport(use);
    const count = Object.values(report).reduce(
      (total, packages) => total + packages.length,
      0,
    );
    const violations = findViolations(report, use);
    for (const violation of violations) {
      console.error(
        `${violation.name}@${violation.versions.join(", ")} (${use}): ${violation.reason}`,
      );
    }
    console.log(
      `npm licences, ${use}: ${count} packages checked, ${violations.length} denied`,
    );
    failed ||= violations.length > 0;
  }
  return failed ? 1 : 0;
}

if (isMain(import.meta, process.argv[1])) process.exitCode = checkNpmLicences();
