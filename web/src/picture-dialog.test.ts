// `savePicture`: the saved file's ending is that of the picture's type, asked of the server by HEAD; without a type the server names it.
import { afterEach, expect, test, vi } from "vitest";
import { savePicture } from "./picture-dialog";

const saved: (string | null)[] = [];
afterEach(() => {
  vi.restoreAllMocks();
  saved.length = 0;
});

/** Answers the HEAD with `type` (or a failure) and records the `download` name of each link clicked. */
function answer(type: string | null) {
  vi.stubGlobal("fetch", async () => (type === null ? new Response(null, { status: 500 }) : new Response(null, { headers: { "Content-Type": type } })));
  vi.spyOn(HTMLAnchorElement.prototype, "click").mockImplementation(function (this: HTMLAnchorElement) {
    saved.push(this.getAttribute("download"));
  });
}

test("a picture is saved under the ending of its type, and under the server's name where the type is not known", async () => {
  for (const [type, name] of [["image/jpeg", "picture-7.jpg"], ["image/webp", "picture-7.webp"], ["image/png", "picture-7.png"], ["application/octet-stream", ""], [null, ""]] as const) {
    answer(type);
    await savePicture(7);
    expect(saved.pop()).toBe(name);
  }
});
