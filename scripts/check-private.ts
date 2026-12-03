// Checks that no npm package or Rust crate in this repository can be published.
// Usage: node scripts/check-private.ts

import { execFileSync } from "node:child_process";

import {
  findPublishable,
  type CargoPackage,
  type NpmProject,
} from "./publishing.ts";

function runJson<T>(command: string, args: string[]): T {
  return JSON.parse(execFileSync(command, args, { encoding: "utf8" })) as T;
}

const npm = runJson<NpmProject[]>("pnpm", [
  "ls",
  "--recursive",
  "--depth",
  "-1",
  "--json",
]);
const cargo = runJson<{ packages: CargoPackage[] }>("cargo", [
  "metadata",
  "--no-deps",
  "--format-version",
  "1",
  "--locked",
  "--offline",
]).packages;

const problems = findPublishable(npm, cargo);
for (const problem of problems) console.error(problem);
console.log(
  `Not published: ${npm.length} npm packages and ${cargo.length} crates checked, ${problems.length} problems`,
);
if (problems.length > 0) process.exit(1);
