// The card's prompt the chat's field "Prompt" names as "(the card's)": read again when the characters change (a
// character joined, taken out) and when a prompt or the card changed in another window. The server is faked.
import { beforeEach, expect, test, vi } from "vitest";
import type { ChatView } from "../api/generated/ChatView";

const fake = vi.hoisted(() => ({ card: vi.fn(), names: vi.fn() }));
vi.mock("../api/client", async (actual) => ({
  ...(await actual<typeof import("../api/client")>()),
  cardPrompt: fake.card,
  promptNames: fake.names,
}));
import { onEvent } from "./events";
import { cardPromptNow, newScreen, setCast } from "./screen";

const viewOf = (...cards: number[]) => ({ chat: { id: 4 }, characters: cards.map((card_id) => ({ id: card_id * 10, card_id })) }) as unknown as ChatView;
const tick = () => new Promise((done) => setTimeout(done, 0));

beforeEach(() => {
  vi.clearAllMocks();
  fake.card.mockResolvedValue(3);
  fake.names.mockResolvedValue([{ id: 3, name: "Noir" }]);
});

test("the card's prompt is read when a character is taken out and the one left is alone, and dropped when two are there", async () => {
  const s = newScreen(4);
  s.cardPrompt = null;
  await setCast(s, viewOf(7));
  expect(fake.card).toHaveBeenCalledWith(7);
  expect(s.cardPrompt).toBe(3);
  await setCast(s, viewOf(7, 8));
  expect(s.cardPrompt).toBeNull();
});

test("a prompt renamed in another window has the chat's prompts and the card's read again", async () => {
  const s = newScreen(4);
  s.view = viewOf(7);
  s.render = vi.fn();
  onEvent(s, { type: "presets" });
  await tick();
  expect(s.prompts).toEqual([{ id: 3, name: "Noir" }]);
  expect(s.cardPrompt).toBe(3);
  expect(s.render).toHaveBeenCalled();
});

test("the chat's card given another prompt in another window is read again, another card's is not", async () => {
  const s = newScreen(4);
  s.view = viewOf(7);
  s.render = vi.fn();
  onEvent(s, { type: "card", id: 8 });
  await tick();
  expect(fake.card).not.toHaveBeenCalled();
  onEvent(s, { type: "card", id: 7 });
  await tick();
  expect(s.cardPrompt).toBe(3);
});

test("an older reading of the card's prompt answered after a newer one never replaces it", async () => {
  const s = newScreen(4);
  s.view = viewOf(7);
  let old!: (value: number) => void;
  fake.card.mockReturnValueOnce(new Promise<number>((done) => (old = done))).mockResolvedValueOnce(5);
  const first = cardPromptNow(s);
  await cardPromptNow(s);
  old(3);
  await first;
  expect(s.cardPrompt).toBe(5);
});
