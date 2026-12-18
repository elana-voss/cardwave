// What entry-panel.ts decides, without a browser: the heads over the entry lines name the entry column, and the
// switches' column too where the screen gives it a word (the lorebook's "On"; the prompt's list has none).
import { expect, test } from "vitest";
import { entryPanel } from "./entry-panel";

const heads = (on?: string) => {
  const { panel } = entryPanel("area", { label: "Entries", add: "New", find: "Find", entry: "Entry", ...(on && { on }) }, { q: "" }, () => {}, () => {});
  return [...panel.querySelectorAll(".entry-heads .meta")].map((one) => one.textContent);
};

test("the heads are the entry's and, where the screen words it, the switches'", () => {
  expect(heads("On")).toEqual(["Entry", "On"]);
  expect(heads()).toEqual(["Entry"]);
});
