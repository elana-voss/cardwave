// A text's QR code as a picture, the only module naming the library `uqr` (tools/web_layers.py). Dark on white in every
// theme and look, with the quiet margin of four modules a phone's camera reads it by; its colours are no tokens for that.
import { encode } from "uqr";

const SVG = "http://www.w3.org/2000/svg";
const MARGIN = 4;
/** A module's width in px: an address of the home network has 33 modules with the margin, so its code is 165 px wide. */
const MODULE = 5;

/** The QR code of `text`, named `name`. */
export function qrCode(text: string, name: string): SVGSVGElement {
  const { size, data } = encode(text, { border: MARGIN, boostEcc: true });
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("class", "qr");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", name);
  svg.setAttribute("viewBox", `0 0 ${size} ${size}`);
  svg.setAttribute("width", String(size * MODULE));
  svg.setAttribute("height", String(size * MODULE));
  svg.setAttribute("shape-rendering", "crispEdges");
  const light = document.createElementNS(SVG, "rect");
  light.setAttribute("width", String(size));
  light.setAttribute("height", String(size));
  light.setAttribute("fill", "#fff");
  const dark = document.createElementNS(SVG, "path");
  dark.setAttribute("fill", "#000");
  dark.setAttribute("d", data.flatMap((row, y) => row.map((on, x) => (on ? `M${x} ${y}h1v1h-1z` : ""))).join(""));
  svg.append(light, dark);
  return svg;
}
