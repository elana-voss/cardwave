// The choices of the card page's field "Prompt" and the chat's (choices.ts).
import { describe, expect, it } from "vitest";
import type { PromptPreset } from "../api/generated/PromptPreset";
import { cardChoices, chatChoice, chatChoices, chatValue, promptShown } from "./choices";

const preset = (id: number | null, name: string): PromptPreset => ({ id, name, entries: [], entries_on: 0, cards: 0 }) as unknown as PromptPreset;
const prompts = [preset(null, ""), preset(1, "Terse"), preset(2, "Story")];
const labels = (choices: { label: string }[]) => choices.map((one) => one.label);

describe("prompt choices", () => {
  it("offer the card Default, then each prompt, and under a rule the given one's Open, not Default's", () => {
    expect(cardChoices(prompts, null).map((one) => one.value)).toEqual(["default", "1", "2"]);
    const given = cardChoices(prompts, 2);
    expect(given.map((one) => one.value)).toEqual(["default", "1", "2", "open"]);
    expect(given[3]).toMatchObject({ label: "Open “Story”", apart: true });
  });

  it("offer a chat its card's prompt first and not again, then Default where it is not the card's", () => {
    expect(labels(chatChoices(prompts, 1))).toEqual(["Terse (the card's)", "Default", "Story"]);
    // No second Default where the card's is Default.
    expect(labels(chatChoices(prompts, null))).toEqual(["Default (the card's)", "Terse", "Story"]);
    // A chat of several characters: each its own, or Default for all.
    expect(labels(chatChoices(prompts, undefined))).toEqual(["Each character's own", "Default", "Terse", "Story"]);
    // The others under a rule.
    expect(chatChoices(prompts, 1).map((one) => one.apart)).toEqual([undefined, true, undefined]);
  });

  it("offer the chat's own choice also where it is its card's prompt, so the field shows it", () => {
    expect(labels(chatChoices(prompts, 1, "1"))).toEqual(["Terse (the card's)", "Default", "Terse", "Story"]);
    expect(labels(chatChoices(prompts, null, "default"))).toEqual(["Default (the card's)", "Default", "Terse", "Story"]);
  });

  it("show the chat's choice by its value, Default chosen too, and the field only with a prompt besides Default", () => {
    expect([chatValue({ kind: "card" }), chatValue({ kind: "preset", id: 2 }), chatValue({ kind: "default" })]).toEqual(["card", "2", "default"]);
    expect(["card", "2", "default"].map(chatChoice)).toEqual([{ kind: "card" }, { kind: "preset", id: 2 }, { kind: "default" }]);
    expect(promptShown(prompts.slice(0, 1), false)).toBe(false);
    expect(promptShown(prompts.slice(0, 1), true)).toBe(true);
    expect(promptShown(prompts, false)).toBe(true);
  });
});
