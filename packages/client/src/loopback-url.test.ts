import { describe, expect, it } from "vitest";

import { loopbackUrl } from "./index.ts";

describe("loopbackUrl", () => {
  it.each([1, 80, 7421, 65535])(
    "always points port %s at 127.0.0.1, without TLS",
    (port) => {
      expect(loopbackUrl(port)).toBe(`ws://127.0.0.1:${String(port)}`);
    },
  );

  it.each([0, -1, 65536, 80.5, Number.NaN, Number.POSITIVE_INFINITY])(
    "refuses port %s",
    (port) => {
      expect(() => loopbackUrl(port)).toThrow(RangeError);
    },
  );
});
