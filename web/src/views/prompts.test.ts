// The Prompts list (./prompts.ts) on a stand-in `listPrompts` and `getSettings`: a line's words, the search, the
// import's refusals, the two settings' switches, and the list read anew on the event `prompt`.
import { expect, test, vi } from "vitest";
import type { PromptPreset } from "../api/generated/PromptPreset";
import { promptAddress, refusalWords } from "../prompts/prompt-actions";
import { matches, promptLine, promptsView } from "./prompts";

const fake = vi.hoisted(() => ({ settings: vi.fn(), list: vi.fn() }));
vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), getSettings: fake.settings, listPrompts: fake.list }));

const entry = (name: string, text: string) => ({ id: 0, name, on: true, role: "system" as const, order: 0, kind: "text" as const, text, depth: null });
const preset = (change: Partial<PromptPreset>): PromptPreset => ({ id: 3, name: "Noir", entries: [entry("Style", "Short sentences."), entry("Tone", "")], entries_on: 1, cards: 2, ...change });

test("a prompt's line says its entries on and its cards; Default's what it is", () => {
  expect(promptLine(preset({}))).toBe("1 of 2 entries on · used by 2 cards");
  expect(promptLine(preset({ cards: 1 }))).toBe("1 of 2 entries on · used by 1 card");
  expect(promptLine(preset({ cards: 0 }))).toBe("1 of 2 entries on · used by no card");
  expect(promptLine(preset({ id: null, name: "" }))).toBe("The card's own texts in their usual order · every card without a prompt goes by it");
});

test("the search finds a prompt by its name, Default's word, or an entry's name or text, whatever the case", () => {
  expect(matches(preset({}), "noi")).toBe(true);
  expect(matches(preset({}), "SHORT")).toBe(true);
  expect(matches(preset({}), "tone")).toBe(true);
  expect(matches(preset({ id: null, name: "" }), "default")).toBe(true);
  expect(matches(preset({}), "sea")).toBe(false);
});

test("each refused file says why, and Default's address is its word", () => {
  expect(refusalWords("text_completion")).toBe("This is a text completion preset; only chat completion presets have entries.");
  expect(refusalWords("not_a_preset")).toBe("Not a SillyTavern preset");
  expect(refusalWords("broken")).toBe("The file could not be read");
  expect(promptAddress(null)).toBe("#/library/prompts/default");
});

test("the two switches over the list say why when the settings cannot be read, and the latest reading alone is shown", async () => {
  fake.list.mockResolvedValue([preset({ id: null, name: "" }), preset({})]);
  fake.settings.mockRejectedValue(new Error("offline"));
  const view = promptsView();
  await vi.waitFor(() => expect(view.node.querySelector(".preset-switches [role=alert]")).not.toBeNull());
  // A reading answered after a newer one is not shown.
  let release!: (settings: object) => void;
  const late = new Promise<object>((done) => (release = done));
  fake.settings.mockReturnValueOnce(late).mockResolvedValueOnce({ prefer_card_prompt: true, prefer_card_instructions: true });
  view.onConnected!();
  await vi.waitFor(() => expect(fake.settings).toHaveBeenCalledTimes(2));
  view.onConnected!();
  const [first] = view.node.querySelectorAll<HTMLInputElement>(".preset-switches input");
  await vi.waitFor(() => expect(first!.checked).toBe(true));
  release({ prefer_card_prompt: false, prefer_card_instructions: false });
  await new Promise((done) => setTimeout(done));
  expect(first!.checked).toBe(true);
});

test("another window's change of a prompt, or of a card or the Trash (its cards), is read on its event", async () => {
  fake.settings.mockResolvedValue({ prefer_card_prompt: true, prefer_card_instructions: true });
  fake.list.mockResolvedValue([preset({ id: null, name: "" }), preset({})]);
  const view = promptsView();
  await vi.waitFor(() => expect(view.node.textContent).toContain("Noir"));
  fake.list.mockResolvedValue([preset({ id: null, name: "" }), preset({ name: "Pulp" })]);
  view.onEvent?.({ type: "prompt", id: 3 });
  await vi.waitFor(() => expect(view.node.textContent).toContain("Pulp"));
  fake.list.mockResolvedValue([preset({ id: null, name: "" }), preset({ name: "Pulp", cards: 3 })]);
  view.onEvent?.({ type: "card", id: 5 });
  await vi.waitFor(() => expect(view.node.textContent).toContain("used by 3 cards"));
  fake.list.mockResolvedValue([preset({ id: null, name: "" }), preset({ name: "Pulp", cards: 1 })]);
  view.onEvent?.({ type: "trash" });
  await vi.waitFor(() => expect(view.node.textContent).toContain("used by 1 card"));
});
