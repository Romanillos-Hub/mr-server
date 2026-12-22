/**
 * The address a video's printed panel holds. A constant, never the host the
 * app is open on: a panel on a wall cannot be changed.
 */
export function qrAddress(code: string): string {
  return `https://api.romanillos.net/siempre-abierto/video/qr/${code}`;
}
