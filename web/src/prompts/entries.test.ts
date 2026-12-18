import { expect, test } from "vitest";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { Slot } from "../api/generated/Slot";
import { changed, counts, deleted, entryLine, entryName, moved, slotAbout, type TextEntry } from "./entries";

const entry = (name: string, change: Partial<Omit<TextEntry, "kind">> = {}): TextEntry => ({ id: 0, name, on: true, role: "system", order: 0, kind: "text", text: "", depth: null, ...change });
const slotEntry = (name: string, slot: Slot): PromptEntry => ({ id: 0, name, on: true, role: "system", order: 0, kind: "slot", slot });
const names = (entries: PromptEntry[]) => entries.map((one) => one.name);
const main: PromptEntry = { id: 0, name: "Main", on: true, role: "system", order: 0, kind: "special", special: "main", text: "", card_may_replace: true };
const list = [main, slotEntry("Card", "description"), entry("Style"), entry("Tone", { on: false })];

test("an entry moves to either end, and a move past an end changes nothing", () => {
  expect(names(moved(list, 3, 0))).toEqual(["Tone", "Main", "Card", "Style"]);
  expect(names(moved(list, 0, 3))).toEqual(["Card", "Style", "Tone", "Main"]);
  expect(moved(list, 0, -1)).toBe(list);
  expect(moved(list, 3, 4)).toBe(list);
});

test("a text entry is deleted; a special or a slot entry stays", () => {
  expect(names(deleted(list, 2))).toEqual(["Main", "Card", "Tone"]);
  expect(deleted(list, 0)).toBe(list);
  expect(deleted(list, 1)).toBe(list);
});

test("the panel counts the ones on", () => {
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

test("a change goes to the entry of its ID: a text entry takes it, a slot stays as it is; a common change cannot carry a kind's fields", () => {
  const entries = [entry("Style", { id: 5 }), { ...slotEntry("Card", "description"), id: 2 }];
  const change = { kind: "text", text: "x", depth: 2 } as const;
  expect(changed(entries, 5, change)).toEqual([entry("Style", { id: 5, text: "x", depth: 2 }), entries[1]]);
  expect(changed(entries, 2, change)[1]).toEqual(entries[1]);
  // @ts-expect-error a change without `kind` names no kind's field: it would be dropped without a trace.
  changed(entries, 5, { on: true, text: "x", depth: 2 });
});
