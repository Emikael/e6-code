import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const read = (path: string) =>
  readFileSync(new URL(path, import.meta.url), "utf8");

describe("page", () => {
  it("is titled E6 Code", () => {
    expect(read("../index.html")).toContain("<title>E6 Code</title>");
  });
});
