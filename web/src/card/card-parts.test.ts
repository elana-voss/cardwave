// A part of the card's page is drawn anew only when its key changed, the focus going to the control of the same name.
import { expect, test } from "vitest";
import { part } from "./card-parts";

test("a part keeps its nodes while its key is the same, and gives the focus to the new control of the same name", () => {
  let key = "a";
  const holder = document.createElement("div");
  document.body.append(holder);
  const button = () => Object.assign(document.createElement("button"), { textContent: "Go" });
  const shown = part(() => key, () => [button()]);
  holder.append(...shown.nodes);
  const first = holder.querySelector("button")!;
  first.focus();
  shown.update();
  expect(holder.querySelector("button")).toBe(first);
  key = "b";
  shown.update();
  const next = holder.querySelector("button")!;
  expect([next === first, document.activeElement === next, holder.childNodes.length]).toEqual([false, true, 1]);
  holder.remove();
});
