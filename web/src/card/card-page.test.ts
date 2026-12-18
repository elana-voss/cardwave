// What card-page.ts decides alone: a card read anew draws the page anew only when its shape changed, and not while
// something of it is in use, which it waits for (`show`).
import { expect, test, vi } from "vitest";
import { newCard, show } from "./card-page";

test("a card read anew updates the page in place, and draws it anew only when its shape changed and nothing is in use", async () => {
  const body = document.createElement("div");
  document.body.append(body);
  const c = newCard(1, { node: document.createElement("section"), body, crumb: document.createElement("span"), notice: document.createElement("div") });
  const draw = vi.fn();
  const update = vi.fn();
  c.draw = draw;
  c.update = update;
  c.render();
  expect(draw.mock.calls.length).toBe(1);
  // The same shape: the values are updated where they stand.
  show(c);
  expect([draw.mock.calls.length, update.mock.calls]).toEqual([1, [[true]]]);
  // Another shape while a field is written in: the values only, the texts left as they are, until it is left.
  body.innerHTML = "<textarea></textarea>";
  body.querySelector("textarea")!.focus();
  c.details = true;
  show(c);
  expect([draw.mock.calls.length, update.mock.calls[1]]).toEqual([1, [false]]);
  body.querySelector("textarea")!.blur();
  await new Promise((done) => setTimeout(done, 10));
  expect(draw.mock.calls.length).toBe(2);
  // Drawn, the shape is the page's: read again, it is updated.
  show(c);
  expect([draw.mock.calls.length, update.mock.calls.length]).toEqual([2, 3]);
  body.remove();
});

test("a new shape that leaves the texts' places as they are still shows the texts read anew while a field is written in", () => {
  const body = document.createElement("div");
  document.body.append(body);
  const c = newCard(1, { node: document.createElement("section"), body, crumb: document.createElement("span"), notice: document.createElement("div") });
  const update = vi.fn();
  c.draw = vi.fn();
  c.update = update;
  c.render();
  body.innerHTML = "<textarea></textarea>";
  body.querySelector("textarea")!.focus();
  // The card is read the first time: the page waits to be drawn anew, but the texts are shown as read.
  c.detail = { card: { trashed: false }, characters: [] } as never;
  show(c);
  expect([c.deferred, update.mock.calls]).toEqual([true, [[true]]]);
  body.remove();
});

test("a new shape read while a pointer is pressed waits for it to be released, so the click is not lost to a page drawn anew under it", async () => {
  const body = document.createElement("div");
  document.body.append(body);
  const c = newCard(1, { node: document.createElement("section"), body, crumb: document.createElement("span"), notice: document.createElement("div") });
  const draw = vi.fn();
  c.draw = draw;
  c.update = vi.fn();
  c.render();
  document.dispatchEvent(new Event("pointerdown", { bubbles: true }));
  c.details = true;
  show(c);
  await new Promise((done) => setTimeout(done, 10));
  expect([draw.mock.calls.length, c.deferred]).toEqual([1, true]);
  document.dispatchEvent(new Event("pointerup", { bubbles: true }));
  await vi.waitFor(() => expect(draw.mock.calls.length).toBe(2));
  body.remove();
});
