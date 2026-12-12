import { expect, test } from "vitest";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { Slot } from "../api/generated/Slot";
import { added, changed, counts, deleted, entryLine, entryName, moved, numbered, slotAbout, withIds, type TextEntry } from "./entries";

const entry = (name: string, change: Partial<Omit<TextEntry, "kind">> = {}): TextEntry => ({ id: 0, name, on: true, role: "system", order: 0, kind: "text", text: "", depth: null, ...change });
const slotEntry = (name: string, slot: Slot): PromptEntry => ({ id: 0, name, on: true, role: "system", order: 0, kind: "slot", slot });
const names = (entries: PromptEntry[]) => entries.map((one) => one.name);
const main: PromptEntry = { id: 0, name: "Main", on: true, role: "system", order: 0, kind: "special", special: "main", text: "", card_may_replace: true };
const list = [main, slotEntry("Card", "description"), entry("Style"), entry("Tone", { on: false })];

test("the new entries of a save take the IDs the server gave them, in their order; the others keep theirs", () => {
  const sent = [entry("Main", { id: 4 }), entry("Weather", { id: -1 }), entry("Rain", { id: -2 })];
  const saved = [entry("Main", { id: 4 }), entry("Weather", { id: 7 }), entry("Rain", { id: 8 })];
  // Moved while the save was on its way.
  const now = [entry("Rain", { id: -2 }), entry("Main", { id: 4 }), entry("Weather", { id: -1 })];
  expect(withIds(now, sent, saved).map((one) => one.id)).toEqual([8, 4, 7]);
  expect(withIds(now, [entry("Main", { id: 4 })], [entry("Main", { id: 4 })]).map((one) => one.id)).toEqual([-2, 4, -1]);
});

test("a new entry goes out as ID 0; one added after the save went out never takes the ID of one deleted meanwhile", () => {
  const first = added([entry("Main", { id: 4 })], "E1");
  expect(numbered(first)[1].id).toBe(0);
  const now = added(deleted(first, 1), "E2");
  const saved = [entry("Main", { id: 4 }), entry("E1", { id: 7 })];
  const ids = withIds(now, first, saved).map((one) => one.id);
  expect(ids[0]).toBe(4);
  expect(ids[1]).toBeLessThan(0);
});

test("an entry moves to either end, and a move past an end changes nothing", () => {
  expect(names(moved(list, 3, 0))).toEqual(["Tone", "Main", "Card", "Style"]);
  expect(names(moved(list, 0, 3))).toEqual(["Card", "Style", "Tone", "Main"]);
  expect(moved(list, 0, -1)).toBe(list);
  expect(moved(list, 3, 4)).toBe(list);
});

test("a new entry comes after the chosen one, or last, switched on and said by System in its place", () => {
  expect(names(added(list, "New entry", 1))).toEqual(["Main", "Card", "New entry", "Style", "Tone"]);
  const last = added(list, "New entry").at(-1)!;
  expect(last).toMatchObject({ name: "New entry", on: true, role: "system", depth: null, kind: "text" });
});

test("a text entry is deleted; a special or a slot entry stays", () => {
  expect(names(deleted(list, 2))).toEqual(["Main", "Card", "Tone"]);
  expect(deleted(list, 0)).toBe(list);
  expect(deleted(list, 1)).toBe(list);
});

test("each entry's order is its place when saved, and the panel counts the ones on", () => {
  expect(numbered(moved(list, 3, 0)).map((one) => [one.name, one.order])).toEqual([["Tone", 0], ["Main", 1], ["Card", 2], ["Style", 3]]);
  expect(counts(list)).toEqual({ on: 3, all: 4 });
});

test("an entry's grey line says who says it and where, a slot where its words come from", () => {
  expect(entryLine(list[0])).toBe("System · card may replace");
  expect(entryLine(list[1])).toBe("From the card");
  expect(entryLine(entry("Nudge", { role: "user", depth: 4 }))).toBe("You · 4 messages back");
  expect(entryLine(entry("Nudge", { role: "assistant", depth: 1 }))).toBe("AI · 1 message back");
  expect(entryLine(list[2])).toBe("System · in its place");
  expect(slotAbout("description")).toBe("The card's description, as written on its page.");
  expect(slotAbout("chat")).toBe("The chat's messages, the latest last.");
});

test("an entry's name: a slot's and a special entry's in the user's language, whatever the file named them", () => {
  expect(entryName(slotEntry("", "description"))).toBe("Description");
  expect(entryName(slotEntry("Char Personality", "personality"))).toBe("Personality");
  expect(entryName(slotEntry("", "examples"))).toBe("Dialogue examples");
  expect(entryName(list[0])).toBe("Instructions for the AI");
  expect(entryName(list[2])).toBe("Style");
});

test("a text change applies to a text entry and leaves a slot as it is; a common change cannot carry a kind's fields", () => {
  const entries = [entry("Style"), slotEntry("Card", "description")];
  const change = { kind: "text", text: "x", depth: 2 } as const;
  expect(changed(entries, 0, change)[0]).toEqual(entry("Style", { text: "x", depth: 2 }));
  expect(changed(entries, 1, change)[1]).toEqual(entries[1]);
  // @ts-expect-error a change without `kind` names no kind's field: it would be dropped without a trace.
  changed(entries, 0, { on: true, text: "x", depth: 2 });
});
