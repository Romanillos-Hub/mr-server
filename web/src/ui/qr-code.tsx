import type * as React from "react";
import { qrDrawing } from "../lib/qr";
import { cn } from "./cn";

/**
 * A QR code as inline SVG (no `<img>`, no inline style: the security policy
 * stays as it is). Always dark on light, in either theme: many cameras do not
 * read an inverted code.
 */
function QrCode({
  value,
  label,
  className,
  ...props
}: Omit<React.ComponentProps<"svg">, "children"> & {
  /** What the code holds, exactly. */
  value: string;
  /** Accessible name of the image. */
  label: string;
}) {
  const { size, path } = qrDrawing(value);
  return (
    <svg
      data-slot="qr-code"
      data-theme="light"
      role="img"
      aria-label={label}
      viewBox={`0 0 ${size} ${size}`}
      shapeRendering="crispEdges"
      className={cn("aspect-square w-full max-w-64 rounded-md border bg-surface text-text", className)}
      {...props}
    >
      <path d={path} fill="currentColor" />
    </svg>
  );
}

export { QrCode };
