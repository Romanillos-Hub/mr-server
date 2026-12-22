/** Reading the QR of a picture, with a decoder that shares no code with the one that draws it. */
import jsQR from "jsqr";
import { PNG } from "pngjs";

export function readQrImage(file: Buffer): string | null {
  const { data, width, height } = PNG.sync.read(file);
  return jsQR(new Uint8ClampedArray(data), width, height)?.data ?? null;
}
