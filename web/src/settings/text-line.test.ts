// What text-line.ts keeps: no reading a save came into, its own failure only while text is unsaved, and a field
// whose line ends are the browser's.
import { beforeEach, expect, test, vi } from "vitest";
import { changeSettings } from "../api/client";
import type { Settings } from "../api/generated/Settings";
import { textLine } from "./text-line";

vi.mock("../api/client", () => ({ changeSettings: vi.fn() }));

const held = (plain_prompt: string) => ({ plain_prompt }) as Settings;
const settled = () => new Promise((done) => setTimeout(done));

function line(text: string) {
  const notice = document.createElement("div");
  const made = textLine({ label: "Text", says: "" }, (settings) => settings.plain_prompt, (to) => ({ plain_prompt: to }), notice);
  made.reading()(held(text));
  return { ...made, notice, field: made.node.querySelector("textarea")! };
}

beforeEach(() => void vi.mocked(changeSettings).mockReset());

test("a reading begun while a save was on its way, which answers after it, leaves the text saved", async () => {
  const { field, save, reading } = line("old");
  vi.mocked(changeSettings).mockResolvedValue(held("new"));
  field.value = "new";
  save();
  await Promise.resolve();
  const take = reading();
  await settled();
  take(held("old"));
  expect(field.value).toBe("new");
});

test("why a text was not kept goes as the text is put back, and what else failed stays", async () => {
  const { field, save, notice } = line("old");
  notice.append("another failure");
  vi.mocked(changeSettings).mockRejectedValue(new Error("no"));
  field.value = "new";
  save();
  await settled();
  expect(notice.children.length).toBe(1);
  field.value = "old";
  save();
  await settled();
  expect(notice.textContent).toBe("another failure");
});

test("a text kept with CR LF is not taken as typed: it is read anew and not saved", async () => {
  const { field, save, reading } = line("a\r\nb");
  field.value = "a\nb"; // as a browser's field gives it back
  save();
  await settled();
  expect(changeSettings).not.toHaveBeenCalled();
  reading()(held("c"));
  expect(field.value).toBe("c");
});
