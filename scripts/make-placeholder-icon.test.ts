import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, inflateSync } from "node:zlib";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const repo = join(import.meta.dirname, "..");
const script = join(repo, "scripts", "make-placeholder-icon.ts");

interface Image {
  width: number;
  height: number;
  channels: number;
  pixels: Buffer;
}

function paeth(left: number, up: number, upLeft: number): number {
  const estimate = left + up - upLeft;
  const toLeft = Math.abs(estimate - left);
  const toUp = Math.abs(estimate - up);
  const toUpLeft = Math.abs(estimate - upLeft);
  if (toLeft <= toUp && toLeft <= toUpLeft) return left;
  return toUp <= toUpLeft ? up : upLeft;
}

/**
 * Reads an 8-bit RGB or RGBA PNG without interlacing, following the PNG specification. It checks every chunk's CRC
 * and undoes each row's filter.
 */
function readPng(file: Buffer): Image {
  expect(file.subarray(0, 8)).toEqual(
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
  );
  let header: Buffer | undefined;
  const data: Buffer[] = [];
  for (let at = 8; at < file.length;) {
    const length = file.readUInt32BE(at);
    const typeAndData = file.subarray(at + 4, at + 8 + length);
    expect(file.readUInt32BE(at + 8 + length), "chunk CRC").toBe(
      crc32(typeAndData),
    );
    const type = typeAndData.toString("latin1", 0, 4);
    if (type === "IHDR") header = typeAndData.subarray(4);
    if (type === "IDAT") data.push(typeAndData.subarray(4));
    at += 12 + length;
  }
  if (!header) throw new Error("the PNG has no IHDR chunk");

  const width = header.readUInt32BE(0);
  const height = header.readUInt32BE(4);
  const [bitDepth, colourType, , , interlace] = header.subarray(8);
  expect({ bitDepth, interlace }).toEqual({ bitDepth: 8, interlace: 0 });
  const channels = colourType === 6 ? 4 : colourType === 2 ? 3 : 0;
  expect(channels, `colour type ${colourType}`).toBeGreaterThan(0);

  const stride = width * channels;
  const raw = inflateSync(Buffer.concat(data));
  expect(raw.length).toBe(height * (stride + 1));
  const pixels = Buffer.alloc(height * stride);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const value = raw[y * (stride + 1) + 1 + x] ?? 0;
      const left = x >= channels ? (pixels[y * stride + x - channels] ?? 0) : 0;
      const up = y > 0 ? (pixels[(y - 1) * stride + x] ?? 0) : 0;
      const upLeft =
        x >= channels && y > 0
          ? (pixels[(y - 1) * stride + x - channels] ?? 0)
          : 0;
      const predictions = [
        0,
        left,
        up,
        Math.floor((left + up) / 2),
        paeth(left, up, upLeft),
      ];
      const prediction = predictions[filter ?? -1];
      if (prediction === undefined) throw new Error(`filter type ${filter}`);
      pixels[y * stride + x] = (value + prediction) & 0xff;
    }
  }
  return { width, height, channels, pixels };
}

describe("the placeholder icon script", () => {
  let folder: string;
  let made: ReturnType<typeof spawnSync>;
  let icon: Buffer;

  beforeAll(() => {
    folder = mkdtempSync(join(tmpdir(), "placeholder-icon-"));
    const output = join(folder, "icon.png");
    made = spawnSync(process.execPath, [script, output], { encoding: "utf8" });
    icon = made.status === 0 ? readFileSync(output) : Buffer.alloc(0);
  });

  afterAll(() => {
    rmSync(folder, { recursive: true, force: true });
  });

  it("writes the file it is given", () => {
    expect(made.status, String(made.stderr)).toBe(0);
    expect(icon.length).toBeGreaterThan(0);
  });

  it("draws a 1024 × 1024 square of one opaque grey, with an alpha channel as Tauri's icon command asks", () => {
    const image = readPng(icon);
    expect(image).toMatchObject({ width: 1024, height: 1024, channels: 4 });
    const [red, green, blue, alpha] = image.pixels.subarray(0, 4);
    expect(red).toBe(green);
    expect(green).toBe(blue);
    expect(alpha).toBe(255);
    const first = image.pixels.subarray(0, 4);
    for (let at = 0; at < image.pixels.length; at += 4) {
      if (!image.pixels.subarray(at, at + 4).equals(first)) {
        throw new Error(`pixel ${at / 4} differs from the first pixel`);
      }
    }
  });

  it("made the committed placeholder icon", () => {
    expect(
      icon.equals(readFileSync(join(repo, "assets", "icon-placeholder.png"))),
    ).toBe(true);
  });

  it("refuses to run without exactly one output path", () => {
    for (const args of [[], ["a.png", "b.png"]]) {
      const result = spawnSync(process.execPath, [script, ...args], {
        encoding: "utf8",
        cwd: folder,
      });
      expect(result.status).toBe(2);
      expect(result.stderr).toContain("Give one output path");
    }
  });
});
