// Makes the app's stand-in icon until a designed one exists: a 1024 × 1024 PNG of one opaque grey, with an alpha
// channel because `pnpm tauri icon` asks for one. That command turns it into the files in src-tauri/icons/.
import { writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { crc32, deflateSync } from "node:zlib";

const SIDE = 1024;
const GREY_RGBA = [128, 128, 128, 255];
const PNG_SIGNATURE = Buffer.from([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
]);
const HOW_TO_RUN =
  "Give one output path, for example: node scripts/make-placeholder-icon.ts assets/icon-placeholder.png";

/** A PNG chunk: data length, type, data, then a CRC-32 of the type and data. */
function pngChunk(type: string, data: Buffer): Buffer {
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const framed = Buffer.alloc(body.length + 8);
  framed.writeUInt32BE(data.length, 0);
  body.copy(framed, 4);
  framed.writeUInt32BE(crc32(body), body.length + 4);
  return framed;
}

function placeholderIcon(): Buffer {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(SIDE, 0);
  header.writeUInt32BE(SIDE, 4);
  header.writeUInt8(8, 8); // bits per channel
  header.writeUInt8(6, 9); // colour type: red, green, blue and alpha
  // Bytes 10 to 12 stay 0: deflate compression, adaptive filtering, no interlacing.

  // Each row is one filter-type byte (0, no filter) followed by its pixels.
  const row = Buffer.alloc(1 + SIDE * GREY_RGBA.length);
  for (let pixel = 0; pixel < SIDE; pixel++) {
    row.set(GREY_RGBA, 1 + pixel * GREY_RGBA.length);
  }
  const image = Buffer.concat(Array.from({ length: SIDE }, () => row));

  return Buffer.concat([
    PNG_SIGNATURE,
    pngChunk("IHDR", header),
    pngChunk("IDAT", deflateSync(image, { level: 9 })),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

let output: string | undefined;
try {
  const { positionals } = parseArgs({ allowPositionals: true });
  if (positionals.length === 1) output = positionals[0];
} catch {
  // An option was given; none are known. Fall through to the message below.
}
if (output === undefined) {
  console.error(HOW_TO_RUN);
  process.exit(2);
}
writeFileSync(output, placeholderIcon());
console.log(`Wrote a ${SIDE} × ${SIDE} grey placeholder icon to ${output}`);
