// What card-block.ts decides alone: a text read anew shows at once unless it is written in (`free`).
import { expect, test } from "vitest";
import { useLanguage } from "../language/language";
import { redrawTexts, textBlock, type CardPage } from "./card-block";

test("a text read anew shows though a box to tick in its block has the focus: only a field written in holds it", () => {
  useLanguage("en");
  let text = "old";
  const page = { card: () => null, save: async () => true, drafts: async () => ({}), attempt: async () => true, notice: document.createElement("div"), gone: new AbortController().signal, opened: new Set<string>() } as unknown as CardPage;
  const section = textBlock(page, { label: "Description", what: "a description", read: () => text, write: () => undefined });
  document.body.append(section);
  const body = section.querySelector<HTMLElement>(".tb-body")!;
  const tick = Object.assign(document.createElement("input"), { type: "checkbox" });
  body.append(tick);
  tick.focus();
  text = "new";
  redrawTexts(document.body);
  expect(body.textContent).toContain("new");
  section.remove();
});
