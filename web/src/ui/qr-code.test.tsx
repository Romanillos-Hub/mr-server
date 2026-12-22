import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { qrSvg } from "../lib/qr";
import { readQr, readQrPath } from "../test/read-qr";
import { QrCode } from "./qr-code";

const value = "https://example.org/panels/a-code_with-Dashes_123";

test("an independent decoder reads the drawn code back, exactly", () => {
  render(<QrCode value={value} label="QR" />);
  expect(readQr(screen.getByRole("img", { name: "QR" }))).toBe(value);
});

test("it is dark on light in either theme", () => {
  render(<QrCode value={value} label="QR" />);
  expect(screen.getByRole("img")).toHaveAttribute("data-theme", "light");
});

test("the SVG to download holds the same code, black on white", () => {
  const svg = new DOMParser().parseFromString(qrSvg(value), "image/svg+xml").documentElement;
  expect(svg.querySelector("rect")?.getAttribute("fill")).toBe("white");
  expect(svg.querySelector("path")?.getAttribute("fill")).toBe("black");
  expect(
    readQrPath(svg.getAttribute("viewBox") ?? "", svg.querySelector("path")?.getAttribute("d") ?? ""),
  ).toBe(value);
});

test("the longest code a video may have still fits", () => {
  const long = `https://api.romanillos.net/siempre-abierto/video/qr/${"x".repeat(100)}`;
  render(<QrCode value={long} label="QR" />);
  expect(readQr(screen.getByRole("img"))).toBe(long);
});
