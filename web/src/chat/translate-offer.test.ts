// The offer to translate a chat's card: the chat waits from the run's start; Stop or leaving keeps the card as it
// was, also before the run is under way and after its texts came; a card or chat event re-reads the offer; a late
// reading does not bring back an offer declined or kept. The server and the translation are faked.
import { beforeEach, expect, test, vi } from "vitest";
import type { TranslationOffer } from "../api/generated/TranslationOffer";
import { newScreen } from "./screen";
import { translateOffer } from "./translate-offer";

const fake = vi.hoisted(() => ({
  offer: vi.fn(),
  edit: vi.fn(),
  all: vi.fn(),
  keep: vi.fn(async () => ({})),
  decline: vi.fn(async () => {}),
  chat: vi.fn(),
  provider: vi.fn(),
}));
vi.mock("../api/client", async (actual) => ({
  ...(await actual<typeof import("../api/client")>()),
  translationOffer: fake.offer,
  getProvider: fake.provider,
  listLanguages: async () => [],
  getCardEdit: fake.edit,
  cardLorebooks: async () => [],
  keepTranslation: fake.keep,
  declineTranslation: fake.decline,
  getChat: fake.chat,
}));
vi.mock("../card/translate-texts", async (actual) => ({
  ...(await actual<typeof import("../card/translate-texts")>()),
  kept: () => ({}),
  translateAll: fake.all,
}));

const OFFER: TranslationOffer = { card_id: 7, from: "de", into: "en" };
/** A promise and what settles it. */
const later = <T>() => {
  let settle!: (value: T) => void;
  return { promise: new Promise<T>((done) => (settle = done)), settle };
};
const tick = () => new Promise((done) => setTimeout(done, 0));

beforeEach(() => {
  vi.clearAllMocks();
  fake.offer.mockResolvedValue(OFFER);
  fake.edit.mockResolvedValue({ version: 1, characters: [] });
  fake.all.mockResolvedValue(undefined);
  fake.chat.mockResolvedValue(null);
  fake.provider.mockResolvedValue({});
});

/** The offer read and shown, and its buttons by their place: Translate, Not now. */
async function shown() {
  const s = newScreen(1);
  const offer = translateOffer(s);
  // The chat's render draws the banner (views/chat.ts).
  s.render = () => offer.draw();
  await offer.read();
  const buttons = () => [...offer.node.querySelectorAll("button")];
  expect(offer.node.hidden).toBe(false);
  return { s, offer, buttons };
}

test("the chat waits from the start of the translation", async () => {
  const { s, buttons } = await shown();
  const run = later<void>();
  fake.all.mockReturnValue(run.promise);
  const seen: boolean[] = [];
  s.render = () => seen.push(s.translating);
  buttons()[0]!.click();
  await tick();
  expect(seen).toContain(true);
  run.settle();
});

test("leaving before the card is read keeps it as it was", async () => {
  const { offer, buttons } = await shown();
  const edit = later<object>();
  fake.edit.mockReturnValue(edit.promise);
  buttons()[0]!.click();
  offer.stop();
  edit.settle({ version: 1, characters: [] });
  await tick();
  expect(fake.all).not.toHaveBeenCalled();
  expect(fake.keep).not.toHaveBeenCalled();
});

test("Stop as the last text comes keeps the card as it was", async () => {
  const { offer, buttons } = await shown();
  const run = later<void>();
  fake.all.mockReturnValue(run.promise);
  buttons()[0]!.click();
  await tick();
  offer.node.querySelector("button")!.click();
  run.settle();
  await tick();
  expect(fake.keep).not.toHaveBeenCalled();
  expect(offer.node.hidden).toBe(false);
});

test("a card or chat event reads the offer again", async () => {
  const { offer } = await shown();
  fake.offer.mockResolvedValue(null);
  offer.onEvent({ type: "card", id: 8 });
  expect(fake.offer).toHaveBeenCalledTimes(1);
  offer.onEvent({ type: "card", id: 7 });
  await tick();
  expect(offer.node.hidden).toBe(true);
  fake.offer.mockResolvedValue(OFFER);
  offer.onEvent({ type: "chat", id: 1 });
  await tick();
  expect(fake.offer).toHaveBeenCalledTimes(3);
});

test("a reading answered late does not bring back an offer declined", async () => {
  const { offer, buttons } = await shown();
  const reading = later<TranslationOffer>();
  fake.offer.mockReturnValue(reading.promise);
  const read = offer.read();
  buttons()[1]!.click();
  await tick();
  expect(offer.node.hidden).toBe(true);
  reading.settle(OFFER);
  await read;
  expect(offer.node.hidden).toBe(true);
});

test("a reading that finds no offer, or fails, while the card is translated leaves the progress and Stop shown", async () => {
  const { offer, buttons } = await shown();
  const run = later<void>();
  fake.all.mockReturnValue(run.promise);
  buttons()[0]!.click();
  await tick();
  expect(offer.node.querySelectorAll("button")).toHaveLength(1);
  fake.offer.mockRejectedValue(new Error("offline"));
  offer.onEvent({ type: "chat", id: 1 });
  await tick();
  fake.offer.mockResolvedValue(null);
  offer.onEvent({ type: "chat", id: 1 });
  await tick();
  expect(offer.node.hidden).toBe(false);
  expect(offer.node.querySelectorAll("button")).toHaveLength(1);
  run.settle();
});

test("a chat that cannot be read after the translation was kept is no failure of the translation", async () => {
  const { s, offer, buttons } = await shown();
  fake.chat.mockRejectedValue(new Error("offline"));
  buttons()[0]!.click();
  await tick();
  expect(fake.keep).toHaveBeenCalled();
  expect(s.notice).toBeFalsy();
  expect(offer.node.hidden).toBe(true);
});

test("a reading begun before Translate and answered with no offer while the card is translated leaves the progress shown", async () => {
  const { offer, buttons } = await shown();
  const reading = later<TranslationOffer | null>();
  fake.offer.mockReturnValue(reading.promise);
  const read = offer.read();
  const run = later<void>();
  fake.all.mockReturnValue(run.promise);
  buttons()[0]!.click();
  await tick();
  reading.settle(null);
  await read;
  expect(offer.node.hidden).toBe(false);
  expect(offer.node.querySelectorAll("button")).toHaveLength(1);
  run.settle();
});

test("a model set in this page's own Settings is found at the next reading, no event sent to it", async () => {
  fake.provider.mockResolvedValue(null);
  const s = newScreen(1);
  const offer = translateOffer(s);
  s.render = () => offer.draw();
  await offer.read();
  expect(offer.node.hidden).toBe(true);
  fake.provider.mockResolvedValue({});
  await offer.read();
  expect(offer.node.hidden).toBe(false);
});
