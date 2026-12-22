/**
 * Reading a drawn QR back with a decoder that shares no code with the encoder
 * (jsQR): the drawing's squares are painted onto pixels and scanned.
 */
import jsQR from "jsqr";

const PIXELS_PER_MODULE = 4;

/** `viewBox` and `d` of the drawn SVG; the path is made of `M x y h w v 1 h -w z` squares. */
export function readQrPath(viewBox: string, d: string): string | null {
  const size = Number(viewBox.split(" ")[2]);
  const width = size * PIXELS_PER_MODULE;
  const pixels = new Uint8ClampedArray(width * width * 4).fill(255);
  for (const [, x, y, run] of d.matchAll(/M(\d+) (\d+)h(\d+)v1h-\d+z/g)) {
    for (let row = Number(y) * PIXELS_PER_MODULE; row < (Number(y) + 1) * PIXELS_PER_MODULE; row++) {
      const from = row * width + Number(x) * PIXELS_PER_MODULE;
      for (let at = from; at < from + Number(run) * PIXELS_PER_MODULE; at++) {
        pixels.set([0, 0, 0, 255], at * 4);
      }
    }
  }
  return jsQR(pixels, width, width)?.data ?? null;
}

/** The QR an `<svg>` element shows. */
export function readQr(svg: Element): string | null {
  return readQrPath(svg.getAttribute("viewBox") ?? "", svg.querySelector("path")?.getAttribute("d") ?? "");
}
