// What the search panel says when the server's search fails: the failure, never "Nothing found"; a message's place in a chat that comes late, and of two hits the later.
import { expect, test, vi } from "vitest";
import { el } from "../dom";

vi.mock("../api/client", () => ({
  cardThumbnailUrl: () => "",
  findAll: async () => {
    throw new Error("the server is not answering");
  },
  getVoice: async () => ({ voices: [], languages: [] }),
}));
vi.mock("../account", () => ({ account: async () => ({ local: true }), elsewhere: false }));

test("a search the server failed says so, not that nothing was found", async () => {
  const { searchButton } = await import("./search-panel");
  const place = searchButton("x");
  document.body.append(place);
  place.querySelector("button")!.click();
  const field = document.querySelector<HTMLInputElement>(".search-panel input, input")!;
  field.value = "zzzqq";
  field.dispatchEvent(new Event("input", { bubbles: true }));
  await vi.waitFor(() => expect(document.body.textContent).toContain("The server is not answering"));
  expect(document.body.textContent).not.toContain("Nothing found");
});

test("a message is shown in a chat that comes after seconds, and of two hits chosen in a row the later alone", async () => {
  vi.useFakeTimers();
  const { reveal } = await import("../reveal");
  const seen: string[] = [];
  Element.prototype.scrollIntoView = function (this: HTMLElement) {
    seen.push(this.dataset.id!);
  };
  const view = el("main", { id: "view" });
  document.body.append(view);
  location.hash = "#/chats/1";
  for (const id of [1, 2]) reveal("#/chats/1", (page) => page.querySelector(`.msg[data-id="${id}"]`), { within: ".msg" });
  vi.advanceTimersByTime(8000);
  for (const id of ["1", "2"]) {
    const message = el("article", { className: "msg" });
    message.dataset.id = id;
    view.append(message);
  }
  vi.advanceTimersByTime(1000);
  expect(seen).toEqual(["2"]);
  vi.useRealTimers();
});
