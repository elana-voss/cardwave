// A prompt's list of entries: Alt+↑/↓ moves an entry past the neighbour shown, not past one the search hides.
import { expect, test, vi } from "vitest";
import type { PromptEntry } from "../api/generated/PromptEntry";
import { entryList } from "./entry-list";
import type { PromptEditor } from "./prompt-editor";

const entry = (name: string, at: number) => ({ id: at + 10, name, on: true, role: "system", order: 0, kind: "text", text: "", depth: null }) as unknown as PromptEntry;

test("Alt+Down with the search hiding the next entry moves past the next one shown", async () => {
  const move = vi.fn();
  const e = { readOnly: false, at: 0, entries: ["Cat", "Dog", "Cow", "Pig"].map(entry), move, choose: vi.fn(), change: vi.fn() } as unknown as PromptEditor;
  const list = entryList(e, () => {});
  document.body.append(list.panel);
  list.drawLines();
  const find = list.panel.querySelector<HTMLInputElement>("input")!;
  find.value = "c";
  find.dispatchEvent(new Event("input", { bubbles: true }));
  await vi.waitFor(() => expect(list.panel.querySelectorAll(".entry-line")).toHaveLength(2));
  const [cat, cow] = [...list.panel.querySelectorAll<HTMLElement>(".entry-line")];
  const press = (line: HTMLElement, key: string) => line.dispatchEvent(new KeyboardEvent("keydown", { key, altKey: true, bubbles: true, cancelable: true }));
  press(cat!, "ArrowDown");
  expect(move).toHaveBeenLastCalledWith(10, 2);
  press(cow!, "ArrowUp");
  expect(move).toHaveBeenLastCalledWith(12, 0);
  move.mockClear();
  // No neighbour shown beyond the ends: nothing moves.
  press(cat!, "ArrowUp");
  press(cow!, "ArrowDown");
  expect(move).not.toHaveBeenCalled();
});
