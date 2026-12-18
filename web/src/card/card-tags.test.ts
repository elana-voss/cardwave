// What the card's tag list shows of many tags: five, the rest behind "+N more", which expands them and collapses again.
import { expect, test } from "vitest";
import { newCard } from "./card-page";
import { tagList } from "./card-tags";

const card = () => newCard(1, { node: document.createElement("section"), body: document.createElement("div"), crumb: document.createElement("span"), notice: document.createElement("div") });
const shown = (list: HTMLElement) => [...list.querySelectorAll<HTMLElement>(".tag-item")].filter((item) => !item.hidden).length;
const toggle = (list: HTMLElement) => list.querySelector<HTMLButtonElement>(".tag-more")!;

test("more than six tags: five shown, '+N more' expands them, 'Show fewer' collapses them; Add tag expands", async () => {
  const list = tagList(card(), ["a", "b", "c", "d", "e", "f", "g", "h"], "side-tags").node;
  expect([shown(list), toggle(list).hidden, toggle(list).textContent]).toEqual([5, false, "+3 more"]);
  toggle(list).click();
  expect([shown(list), toggle(list).textContent, toggle(list).ariaExpanded]).toEqual([8, "Show fewer", "true"]);
  toggle(list).click();
  expect([shown(list), toggle(list).ariaExpanded]).toEqual([5, "false"]);
  list.querySelector<HTMLButtonElement>(".tag-add")!.click();
  expect(shown(list)).toBe(9);
});

test("six tags or fewer: all shown, no '+N more'", () => {
  const list = tagList(card(), ["a", "b", "c", "d", "e", "f"], "side-tags").node;
  expect([shown(list), toggle(list).hidden]).toEqual([6, true]);
});
