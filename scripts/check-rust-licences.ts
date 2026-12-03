// Checks every Rust crate's licence against the policy in deny.toml, offline, with cargo-deny.
// Usage: node scripts/check-rust-licences.ts [--manifest-path <Cargo.toml>] [--metadata-path <file>]
// Without options it checks this repository. --metadata-path reads a saved `cargo metadata` output instead of running
// cargo metadata, as cargo-deny's option of the same name does.
//
// deny.toml lets cargo-deny skip crates that set publish = false, which is how E6 Code's own crates are marked
// (docs/clean-room-rules.md). cargo-deny skips such a crate wherever it comes from, so this script fails when one
// outside the workspace would be skipped.

import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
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

const metadata = readMetadata();
if (metadata.packages.length === 0 || metadata.workspace_members.length === 0) {
  throw new Error("cargo metadata listed no crates, so none could be checked");
}
const members = new Set(metadata.workspace_members);
const skippedOutside = metadata.packages.filter(
  (crate) => !members.has(crate.id) && crate.publish?.length === 0,
);
for (const crate of skippedOutside) {
  console.error(
    `crate ${crate.name}@${crate.version} in ${crate.manifest_path} sets publish = false but is not part of this ` +
      "workspace, so cargo-deny would skip its licence",
  );
}
console.log(
  `Rust licences: ${metadata.packages.length} crates listed, ${skippedOutside.length} skipped outside the workspace`,
);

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

if (skippedOutside.length > 0) process.exit(1);
process.exit(deny.status ?? 1);
