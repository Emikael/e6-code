import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

// BD-008's "Offline" rule on this repository's pnpm config: a `pnpm` script never installs packages on its own.
// The project here is made up, with this repository's pnpm-workspace.yaml copied in. Its one dependency is a local
// folder, so the test needs no registry and no store.
const repo = join(import.meta.dirname, "..");
const SLOW = 60_000;
const CLOSED = "http://127.0.0.1:9";

let project: string;

/**
 * pnpm with the user's environment, minus the settings pnpm and npm pass on to what they run: under `pnpm test`,
 * pnpm sets `pnpm_config_verify_deps_before_run=false` for its children, and that would beat the config under test.
 * Every proxy points at a closed port, so a registry request fails instead of downloading.
 */
function pnpm(...args: string[]) {
  const env = Object.fromEntries(
    Object.entries(process.env).filter(
      ([name]) => !/^(npm_|pnpm_config_|no_proxy$)/i.test(name),
    ),
  );
  for (const name of ["http_proxy", "https_proxy", "all_proxy"]) {
    env[name] = CLOSED;
    env[name.toUpperCase()] = CLOSED;
  }
  env.pnpm_config_store_dir = join(project, "store");
  env.pnpm_config_update_notifier = "false";
  return spawnSync("pnpm", args, {
    cwd: project,
    env,
    encoding: "utf8",
    timeout: SLOW,
  });
}

/** The project's package.json: one script, which leaves a file behind when it runs. */
const manifest = {
  name: "fixture",
  private: true,
  scripts: { mark: `node -e "require('node:fs').writeFileSync('ran', '')"` },
};

const writeJson = (path: string, value: unknown) =>
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);

beforeEach(() => {
  project = mkdtempSync(join(tmpdir(), "e6-pnpm-config-"));
  const config = join(repo, "pnpm-workspace.yaml");
  if (existsSync(config)) {
    copyFileSync(config, join(project, "pnpm-workspace.yaml"));
  }
  writeJson(join(project, "package.json"), manifest);
  mkdirSync(join(project, "local"));
  writeJson(join(project, "local", "package.json"), {
    name: "local",
    version: "1.0.0",
  });
  const install = pnpm("install", "--offline");
  if (install.status !== 0) {
    throw new Error(`pnpm install failed:\n${install.stdout}${install.stderr}`);
  }
}, SLOW);

afterEach(() => {
  rmSync(project, { recursive: true, force: true });
});

describe("a pnpm script in this repository (BD-008, offline)", () => {
  it(
    "stops with pnpm's error, and installs nothing, when package.json has changed since the last install",
    () => {
      const lockfile = readFileSync(join(project, "pnpm-lock.yaml"));
      writeJson(join(project, "package.json"), {
        ...manifest,
        dependencies: { local: "link:./local" },
      });

      const result = pnpm("run", "mark");

      expect(result.status).not.toBe(0);
      expect(result.stdout + result.stderr).toContain(
        "ERR_PNPM_VERIFY_DEPS_BEFORE_RUN",
      );
      expect(existsSync(join(project, "ran"))).toBe(false);
      expect(existsSync(join(project, "node_modules", "local"))).toBe(false);
      expect(readFileSync(join(project, "pnpm-lock.yaml"))).toEqual(lockfile);
    },
    SLOW,
  );

  it(
    "runs the script as before when node_modules is up to date",
    () => {
      const result = pnpm("run", "mark");

      expect(result.status, result.stdout + result.stderr).toBe(0);
      expect(existsSync(join(project, "ran"))).toBe(true);
    },
    SLOW,
  );
});

it(
  "pnpm format fixes the included command list that cargo fmt skips",
  () => {
    const { scripts } = JSON.parse(
      readFileSync(join(repo, "package.json"), "utf8"),
    );
    writeJson(join(project, "package.json"), { ...manifest, scripts });
    writeFileSync(
      join(project, "Cargo.toml"),
      '[package]\nname = "fixture"\nversion = "0.1.0"\nedition = "2024"\n[lib]\npath = "src-tauri/lib.rs"\n',
    );
    mkdirSync(join(project, "src-tauri"));
    writeFileSync(
      join(project, "src-tauri/lib.rs"),
      'include!("commands.rs");\n',
    );
    const list = join(project, "src-tauri/commands.rs");
    writeFileSync(list, "const   COMMANDS:&[&str]=&[];\n");

    const result = pnpm("format");
    expect(result.status, result.stdout + result.stderr).toBe(0);
    expect(readFileSync(list, "utf8")).toBe("const COMMANDS: &[&str] = &[];\n");
  },
  SLOW,
);
