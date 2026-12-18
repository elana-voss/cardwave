// Tested here: a plain box measures what is written against what it last showed (`plainBox`); a text kept unsaved that comes back into the field is told as typed (`InPlace.input`); a field showing a button to begin is a button (`InPlace.button`); the hint is a tooltip only while not written in (`InPlace.hint`).
import { expect, test, vi } from "vitest";
import { el } from "./dom";
import { inPlace, plainBox } from "./in-place";

vi.mock("./unsaved", () => ({ keep: vi.fn(), forget: vi.fn(), kept: vi.fn(async () => "Hello there") }));

test("a text that comes back unsaved is told as typed, so what waits on typing (New chat) is ready", async () => {
  const node = el("div");
  document.body.append(node);
  const input = vi.fn();
  const begin = inPlace(node, { label: "First message", value: () => "", show: () => [], commit: () => undefined, multiline: true, input, keep: () => "card.1.en.greeting" });
  begin();
  await vi.waitFor(() => expect(input).toHaveBeenCalledWith("Hello there"));
});

test("a field that shows a button to begin (Add tags) is a button to who cannot see it, and is none once it shows its text", () => {
  const node = el("div");
  let empty = true;
  const begin = inPlace(node, { label: "Tags", value: () => "", show: () => [empty ? "Add tags" : "one, two"], button: () => empty, commit: () => undefined });
  expect(node.getAttribute("role")).toBe("button");
  begin();
  empty = false;
  node.querySelector("input")?.dispatchEvent(new FocusEvent("blur"));
  expect(node.getAttribute("role")).toBeNull();
});

test("the hint (Click to edit) is the tooltip while the text is not written in, and none while it is", () => {
  const node = el("div");
  const begin = inPlace(node, { label: "Description", value: () => "", show: () => ["Tall."], hint: "Click to edit", commit: () => undefined, multiline: true });
  expect(node.title).toBe("Click to edit");
  begin();
  expect(node.title).toBe("");
  node.querySelector("textarea")?.dispatchEvent(new FocusEvent("blur"));
  expect(node.title).toBe("Click to edit");
});

test("pointed at while it cannot be written in (an AI change waiting), the text has no hint", () => {
  const node = el("div");
  inPlace(node, { label: "Description", value: () => "", show: () => ["Tall."], hint: "Click to edit", blocked: () => true, commit: () => undefined });
  node.dispatchEvent(new Event("pointerenter"));
  expect(node.title).toBe("");
});

test("a plain box left untouched saves nothing, even when its text changed elsewhere meanwhile, and shows the newest", () => {
  let value = "A";
  const commit = vi.fn();
  const left = vi.fn();
  const box = plainBox({ label: "Description", value: () => value, commit, left });
  document.body.append(box.node);
  box.field.focus();
  value = "B";
  box.redraw();
  expect(box.field.value).toBe("A");
  box.field.blur();
  expect(commit).not.toHaveBeenCalled();
  expect(box.field.value).toBe("B");
  expect(left).toHaveBeenCalledOnce();
  box.node.remove();
});

test("a plain box saves what was typed in it once, though it is left again before the save is read back", () => {
  const commit = vi.fn();
  const box = plainBox({ label: "Description", value: () => "A", commit });
  document.body.append(box.node);
  box.field.focus();
  box.field.value = "C";
  box.field.dispatchEvent(new Event("input"));
  box.field.blur();
  expect(commit).toHaveBeenCalledWith("C");
  box.field.focus();
  box.field.blur();
  expect(commit).toHaveBeenCalledOnce();
  expect(box.field.value).toBe("C");
  box.node.remove();
});

test("a plain box whose save failed keeps the words typed when it is drawn again, and leaving it again saves them", async () => {
  const commit = vi.fn().mockResolvedValueOnce(false).mockResolvedValue(true);
  const box = plainBox({ label: "Title", value: () => "A", commit });
  document.body.append(box.node);
  box.field.focus();
  box.field.value = "C";
  box.field.dispatchEvent(new Event("input"));
  box.field.blur();
  await new Promise((done) => setTimeout(done, 0));
  // The page is drawn again once the save is over, the text as saved being "A".
  box.redraw();
  expect(box.field.value).toBe("C");
  box.field.focus();
  box.field.blur();
  expect(commit.mock.calls).toEqual([["C"], ["C"]]);
  await new Promise((done) => setTimeout(done, 0));
  // Saved, it is the saved text that is shown.
  box.redraw();
  expect(box.field.value).toBe("A");
  box.node.remove();
});

test("a plain box drawn again while its save is under way shows the words committed, and the text as saved once it is over", async () => {
  let value = "A";
  let finish: (saved: boolean) => void = () => {};
  const commit = vi.fn(() => new Promise<boolean>((done) => (finish = done)));
  const box = plainBox({ label: "Title", value: () => value, commit });
  document.body.append(box.node);
  box.field.focus();
  box.field.value = "C";
  box.field.dispatchEvent(new Event("input"));
  box.field.blur();
  // A card read before the save shows its old title.
  box.redraw();
  expect(box.field.value).toBe("C");
  // Left again meanwhile, it does not save a second time.
  box.field.focus();
  box.field.blur();
  expect(commit).toHaveBeenCalledOnce();
  value = "C.";
  finish(true);
  await new Promise((done) => setTimeout(done, 0));
  expect(box.field.value).toBe("C.");
  box.node.remove();
});
