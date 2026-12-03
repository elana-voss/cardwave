// Tested here: a card's picture in a list line stands as a plain grey box where the card has no art (`cover`); a line of the
// Character page's own comes first under the rule of its menu (`cardItems`).
import { expect, test } from "vitest";
import { el } from "../dom";
import { useLanguage } from "../language/language";
import type { CardSummary } from "../api/generated/CardSummary";
import { cardItems, cover } from "./library-actions";

test("a card without a picture shows a plain box in its list line, the size of a picture, not an empty gap", () => {
  const line = el("li");
  const shown = cover(7, "cover-sm");
  line.append(shown);
  shown.dispatchEvent(new Event("error"));
  expect(line.firstElementChild?.tagName).toBe("SPAN");
  expect(line.firstElementChild?.className).toBe("cover cover-sm cover-blank");
});

test("the Character page's own line is the first of the group under the rule, which it alone takes", () => {
  useLanguage("en");
  const run = async () => undefined;
  const own = { label: "Own", action: () => undefined };
  const items = cardItems({ id: 1, title: "A", archived: false } as CardSummary, run, run, () => undefined, undefined, [own]);
  expect(items.map((item) => [item.label, !!item.apart])).toEqual([
    ["Add a document", false],
    ["Own", true],
    ["Export as card file", false],
    ["Archive", false],
    ["Move to Trash", true],
  ]);
});
