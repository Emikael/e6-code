// Checks every Rust crate's licence against the policy in deny.toml, offline, with cargo-deny.
// Usage: node scripts/check-rust-licences.ts [--manifest-path <Cargo.toml>] [--metadata-path <file>]
// Without options it checks this repository. --metadata-path reads a saved `cargo metadata` output instead of running
// cargo metadata, as cargo-deny's option of the same name does.

import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const { values } = parseArgs({
  options: {
    "manifest-path": { type: "string" },
    "metadata-path": { type: "string" },
  },
});

const policy = fileURLToPath(new URL("../deny.toml", import.meta.url));
const crates = [
  ...(values["manifest-path"]
    ? ["--manifest-path", values["manifest-path"]]
    : []),
  ...(values["metadata-path"]
    ? ["--metadata-path", values["metadata-path"]]
    : []),
];

const deny = spawnSync(
  "cargo",
  ["deny", ...crates, "--frozen", "--config", policy, "check", "licenses"],
  { stdio: "inherit" },
);
if (deny.error) throw deny.error;
process.exit(deny.status ?? 1);
