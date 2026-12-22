/**
 * A QR code as a drawing: one path over a square of `size` units, the quiet
 * zone included. The screen and both downloads are made from the same one, so
 * what is printed is what was seen.
 */
import { encode } from "uqr";

/** The white margin scanners need around the code, in modules (ISO 18004). */
const QUIET_ZONE = 4;
/** A downloaded image is at least this wide: enough to print on a panel. */
const PNG_WIDTH = 2048;

export interface QrDrawing {
  size: number;
  path: string;
}

/** Error correction "Q": still read with a quarter of it damaged, for codes that live outdoors. */
export function qrDrawing(value: string): QrDrawing {
  const { data, size } = encode(value, { ecc: "Q", border: QUIET_ZONE });
  let path = "";
  data.forEach((row, y) => {
    for (let x = 0; x < size; x++) {
      if (!row[x]) continue;
      let width = 1;
      while (row[x + width]) width++;
      path += `M${x} ${y}h${width}v1h-${width}z`;
      x += width;
    }
  });
  return { size, path };
}

/** A file of its own: black on white whatever the app's theme is. */
export function qrSvg(value: string): string {
  const { size, path } = qrDrawing(value);
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${size * 16}" height="${size * 16}" viewBox="0 0 ${size} ${size}" shape-rendering="crispEdges">`,
    `<rect width="${size}" height="${size}" fill="white"/>`,
    `<path d="${path}" fill="black"/>`,
    "</svg>",
  ].join("");
}

/**
 * The same as a PNG. Drawn square by square on a canvas, not by loading the
 * SVG as an image: the security policy does not allow images from `blob:`.
 */
export function qrPng(value: string): Promise<Blob> {
  const { size, path } = qrDrawing(value);
  const scale = Math.ceil(PNG_WIDTH / size);
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size * scale;
  const context = canvas.getContext("2d");
  if (!context) return Promise.reject(new Error("no 2d canvas"));
  context.fillStyle = "white";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.scale(scale, scale);
  context.fillStyle = "black";
  context.fill(new Path2D(path));
  return new Promise((resolve, reject) =>
    canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error("no image"))), "image/png"),
  );
}
