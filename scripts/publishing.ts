// Finds npm packages and Rust crates in this repository that could be published.
// Every npm package must be private, and every crate must set publish = false (docs/clean-room-rules.md).

/** One entry of `pnpm ls -r --depth -1 --json`. */
export interface NpmProject {
  name?: string;
  path: string;
  private?: boolean;
}

/** One package of `cargo metadata --no-deps`. `publish` is [] for publish = false and null when unset. */
export interface CargoPackage {
  name: string;
  manifest_path: string;
  publish: string[] | null;
}

/** Returns one message per package that could be published. An empty listing is a problem too. */
export function findPublishable(
  npm: NpmProject[],
  cargo: CargoPackage[],
): string[] {
  const problems: string[] = [];
  if (npm.length === 0)
    problems.push("pnpm listed no npm packages, so none could be checked");
  if (cargo.length === 0)
    problems.push("cargo listed no crates, so none could be checked");

  for (const project of npm) {
    if (project.private !== true) {
      problems.push(
        `npm package ${project.name ?? "(no name)"} in ${project.path} is not marked "private": true`,
      );
    }
  }
  for (const crate of cargo) {
    if (crate.publish === null || crate.publish.length > 0) {
      problems.push(
        `crate ${crate.name} in ${crate.manifest_path} does not set publish = false`,
      );
    }
  }
  return problems;
}
