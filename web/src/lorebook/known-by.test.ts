// What known-by.ts draws, without a browser: the field "Known by" of a lorebook entry, which takes only a
// library character's name, greys a name no character has, shows the tags it does not edit, names an excluding
// filter "Not known by", and in a card's own lorebook is there only where the entry has a filter already.
import { afterEach, describe, expect, test, vi } from "vitest";
import type { KnownBy } from "../api/generated/KnownBy";
import { knownBy, libraryNames } from "./known-by";

const cards = vi.hoisted(() => ({ list: vi.fn() }));
vi.mock("../api/client", () => ({ listCards: cards.list }));

afterEach(() => document.body.replaceChildren());

const filter = (of: Partial<KnownBy>): KnownBy => ({ names: [], tags: [], exclude: false, ...of });
const LIBRARY = ["Mara", "Tide", "Old Bren"];

function field(known: KnownBy, own = false, library: string[] | null = LIBRARY) {
  let told = 0;
  const node = knownBy(known, library, own, () => told++);
  if (node) document.body.append(node);
  const input = node?.querySelector("input");
  return {
    node,
    input: input!,
    told: () => told,
    pills: () => [...(node?.querySelectorAll(".key") ?? [])].map((pill) => pill.textContent ?? ""),
    offered: () => [...(node?.querySelectorAll('[role="option"]') ?? [])].map((line) => line.textContent ?? ""),
  };
}
const type = (input: HTMLInputElement, text: string) => {
  input.value = text;
  input.dispatchEvent(new Event("input"));
};
const press = (input: HTMLInputElement, key: string) => input.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));

describe("knownBy", () => {
  test("it is named Known by, with its hint, and offers the library's characters not yet in it", () => {
    const { node, input, offered } = field(filter({ names: ["Tide"] }));
    expect(node?.querySelector("label")?.textContent).toBe("Known by");
    expect(node?.textContent).toContain("Leave empty for everyone.");
    type(input, "r");
    expect(offered()).toEqual(["Mara", "Old Bren"]);
  });

  test("a character picked from the list is added, in the library's spelling; a name no character has is not", () => {
    const known = filter({});
    const { input, pills, told } = field(known);
    type(input, "mar");
    press(input, "ArrowDown");
    press(input, "Enter");
    expect(pills()).toEqual(["Mara"]);
    expect(known.names).toEqual(["Mara"]);
    expect(told()).toBe(1);
    type(input, "old bren");
    press(input, "Enter");
    expect(known.names).toEqual(["Mara", "Old Bren"]);
    type(input, "Nobody");
    press(input, "Enter");
    input.dispatchEvent(new Event("blur"));
    expect(known.names).toEqual(["Mara", "Old Bren"]);
    expect(told()).toBe(2);
  });

  test("a name no library character has is greyed, says so, and can be removed", () => {
    const known = filter({ names: ["Mara", "Ghost"] });
    const { node, pills, told } = field(known);
    const ghost = [...node!.querySelectorAll<HTMLElement>(".key")].find((pill) => pill.textContent === "Ghost")!;
    expect(ghost.classList.contains("gone")).toBe(true);
    expect(ghost.title).toBe("Not in your library");
    expect(node!.querySelector(".key")!.classList.contains("gone")).toBe(false);
    ghost.querySelector("button")!.click();
    expect(pills()).toEqual(["Mara"]);
    expect(known.names).toEqual(["Mara"]);
    expect(told()).toBe(1);
  });

  test("tags are shown, not edited, and an excluding filter is named Not known by", () => {
    const { node } = field(filter({ tags: ["sailor", "north"], exclude: true }));
    expect(node?.querySelector("label")?.textContent).toBe("Not known by");
    expect(node?.textContent).toContain("Also by tag: sailor, north");
  });

  test("in a card's own lorebook it is there only where the entry has a filter", () => {
    expect(field(filter({}), true).node).toBeNull();
    expect(field(filter({ tags: ["sailor"] }), true).node).not.toBeNull();
    expect(field(filter({ names: ["Mara"] }), true).node).not.toBeNull();
  });

  test("an excluding filter emptied is an including one, and named so before a name is picked again", () => {
    const known = filter({ names: ["Mara"], exclude: true });
    const { node, input } = field(known);
    node!.querySelector<HTMLButtonElement>(".key button")!.click();
    expect(known.exclude).toBe(false);
    expect(node!.querySelector("label")!.textContent).toBe("Known by");
    type(input, "tide");
    press(input, "Enter");
    expect(known).toEqual(filter({ names: ["Tide"] }));
  });

  test("of two names apart only in case, the one typed is taken", () => {
    const known = filter({});
    const { input } = field(known, false, ["MIRA", "Mira"]);
    type(input, "Mira");
    press(input, "Enter");
    expect(known.names).toEqual(["Mira"]);
  });

  test("a whole name typed and taken by Enter shuts the list of what was offered for it", () => {
    const known = filter({});
    const { input, offered } = field(known);
    type(input, "mara");
    expect(offered()).toEqual(["Mara"]);
    press(input, "Enter");
    expect(known.names).toEqual(["Mara"]);
    expect(input.value).toBe("");
    expect(offered()).toEqual([]);
  });

  test("a name the library lists cut at 64 signs is not greyed in a pill that begins with it", () => {
    const long = "B".repeat(70);
    const { node } = field(filter({ names: [long, `${"C".repeat(64)}x`] }), false, [long.slice(0, 64), "Abe"]);
    const pills = [...node!.querySelectorAll<HTMLElement>(".key")];
    expect(pills.map((pill) => pill.classList.contains("gone"))).toEqual([false, true]);
  });

  test("a name the library lists cut (64 signs) is not offered: it would match no character", () => {
    const long = "A".repeat(64);
    const { input, offered } = field(filter({}), false, [long, "Abe"]);
    type(input, "a");
    expect(offered()).toEqual(["Abe"]);
  });

  test("the library's names are the archived cards' too; where the list fails, no pill is greyed", async () => {
    cards.list.mockImplementation(async (query?: { show?: string }) => [{ names: query?.show === "archived" ? ["Old Bren"] : ["Mara"] }]);
    expect(await libraryNames()).toEqual(["Mara", "Old Bren"]);
    cards.list.mockRejectedValue(new Error("down"));
    expect(await libraryNames()).toBeNull();
    const { node } = field(filter({ names: ["Ghost"] }), false, null);
    expect(node!.querySelector(".key")!.classList.contains("gone")).toBe(false);
  });
});
