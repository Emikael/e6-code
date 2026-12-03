// Writes the placeholder app icon: a plain, fully opaque grey square with no text or shapes.
// Usage: node scripts/make-placeholder-icon.ts <output.png>

import { writeFileSync } from "node:fs";
import { crc32, deflateSync } from "node:zlib";

const SIZE = 1024;
const GREY = [0x80, 0x80, 0x80, 0xff];

function chunk(type: string, data: Buffer): Buffer {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const typeAndData = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(crc32(typeAndData));
  return Buffer.concat([length, typeAndData, checksum]);
}

function placeholderPng(size: number): Buffer {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header[8] = 8; // bits per channel
  header[9] = 6; // RGBA
  // Bytes 10-12 stay 0: deflate compression, adaptive filtering, no interlace.

  const row = Buffer.alloc(1 + size * 4);
  for (let x = 0; x < size; x++) row.set(GREY, 1 + x * 4); // row[0] = 0: no filter
  const pixels = Buffer.concat(Array.from({ length: size }, () => row));

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(pixels, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const output = process.argv[2];
if (!output) {
  console.error("Usage: node scripts/make-placeholder-icon.ts <output.png>");
  process.exit(1);
}
writeFileSync(output, placeholderPng(SIZE));
