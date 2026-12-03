import { describe, expect, it } from "vitest";

import { findPublishable } from "./publishing.ts";

const privateProject = { name: "e6-code", path: "/repo", private: true };
const unpublishedCrate = {
  name: "e6-code",
  manifest_path: "/repo/src-tauri/Cargo.toml",
  publish: [] as string[],
};

describe("finding packages that could be published", () => {
  it("finds none when every npm package is private and every crate sets publish = false", () => {
    expect(findPublishable([privateProject], [unpublishedCrate])).toEqual([]);
  });

  it("reports an npm package that isn't marked private", () => {
    const problems = findPublishable(
      [privateProject, { name: "ui-kit", path: "/repo/packages/ui-kit" }],
      [unpublishedCrate],
    );
    expect(problems).toHaveLength(1);
    expect(problems[0]).toContain("/repo/packages/ui-kit");
  });

  it("reports an npm package marked private: false", () => {
    expect(
      findPublishable(
        [{ ...privateProject, private: false }],
        [unpublishedCrate],
      ),
    ).toHaveLength(1);
  });

  it("reports a crate without publish = false", () => {
    const problems = findPublishable(
      [privateProject],
      [
        unpublishedCrate,
        {
          name: "core",
          manifest_path: "/repo/crates/core/Cargo.toml",
          publish: null,
        },
      ],
    );
    expect(problems).toHaveLength(1);
    expect(problems[0]).toContain("/repo/crates/core/Cargo.toml");
  });

  it("reports a crate that may be published to a named registry", () => {
    expect(
      findPublishable(
        [privateProject],
        [{ ...unpublishedCrate, publish: ["our-registry"] }],
      ),
    ).toHaveLength(1);
  });

  it("reports a problem when either list is empty, because the listing must have failed", () => {
    expect(findPublishable([], [unpublishedCrate])).toHaveLength(1);
    expect(findPublishable([privateProject], [])).toHaveLength(1);
  });
});
