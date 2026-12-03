// pictureOr: a picture that does not come, or comes as a stub, gives its place to its stand-in; art stays.
// smallPictureAt: no picture where the address has none, only a stub, or one the browser cannot read.
// With `stubs: true` (the tab's round) a stub stays too: only a failure gives way.
import { expect, test, vi } from "vitest";
import { pictureOr, smallPictureAt } from "./art";
import { el } from "./dom";

/** A picture in a box, as it comes with `width` × `width` pixels, or fails where `width` is null. */
function came(width: number | null, stubs = false): HTMLElement {
  const box = el("div");
  const shown = pictureOr(el("img", { src: "x.png" }), () => el("span", { className: "stand-in" }), { stubs });
  box.append(shown);
  if (width === null) shown.dispatchEvent(new Event("error"));
  else {
    Object.defineProperties(shown, { naturalWidth: { value: width }, naturalHeight: { value: width } });
    shown.dispatchEvent(new Event("load"));
  }
  return box;
}

test("a picture that fails or is a stub gives way to its stand-in; art stays", () => {
  expect([came(null), came(1), came(64)].map((box) => box.firstElementChild!.tagName)).toEqual(["SPAN", "SPAN", "IMG"]);
});

test("with stubs kept, only a picture that fails gives way", () => {
  expect([came(null, true), came(1, true), came(64, true)].map((box) => box.firstElementChild!.tagName)).toEqual(["SPAN", "IMG", "IMG"]);
});

test("the picture at an address is made small; one that cannot be read, or a stub, is none", async () => {
  const decode = vi.fn(async () => undefined);
  const made = new Blob(["small"]);
  const drawn = vi.fn();
  Object.assign(HTMLImageElement.prototype, { decode });
  Object.assign(HTMLCanvasElement.prototype, { getContext: () => ({ drawImage: drawn }), toBlob: (done: (blob: Blob) => void) => done(made) });
  const sized = (width: number, height: number) => {
    Object.defineProperties(HTMLImageElement.prototype, { naturalWidth: { value: width, configurable: true }, naturalHeight: { value: height, configurable: true } });
  };
  sized(1024, 2048);
  expect(await smallPictureAt("/a.avif")).toBe(made);
  expect(drawn.mock.calls[0].slice(1)).toEqual([0, 0, 256, 512]);
  sized(1, 1);
  expect(await smallPictureAt("/stub.png")).toBeNull();
  sized(64, 64);
  decode.mockRejectedValueOnce(new Error("EncodingError"));
  expect(await smallPictureAt("/none.png")).toBeNull();
});
