// `savePicture`: the picture is saved at once under the name the server gives it (its Content-Disposition), nothing asked first.
import { afterEach, expect, test, vi } from "vitest";
import { savePicture } from "./picture-dialog";

afterEach(() => vi.restoreAllMocks());

test("a picture is saved under the server's name without a request before it", () => {
  const asked = vi.fn();
  vi.stubGlobal("fetch", asked);
  const saved: [string | null, string | null][] = [];
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
    saved.push([this.getAttribute("href"), this.getAttribute("download")]);
  });
  savePicture(7);
  expect(saved).toEqual([["/api/messages/7/picture", ""]]);
  expect(asked).not.toHaveBeenCalled();
});
