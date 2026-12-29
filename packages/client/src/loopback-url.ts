const MAX_PORT   =   65535

/**
 * WebSocket address of a core running on this machine. It has no TLS because
 * the connection never leaves the loopback interface.
 *
 * @throws {RangeError} when `port` is not an integer from 1 to 65535.
 */
export function loopbackUrl(port: number): string {
  if (!Number.isInteger(port) || port < 1 || port > MAX_PORT) {
    throw new RangeError(
      `Port must be an integer from 1 to ${String(MAX_PORT)}, got ${String(port)}`,
    );
  }
  return `ws://127.0.0.1:${String(port)}`;
}
