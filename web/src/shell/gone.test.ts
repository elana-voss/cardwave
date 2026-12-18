// What counts as a page gone for the arrows: a card or chat answered 404, or answered with `trashed` set, and a prompt
// answered 404; a live one, another failure and a page of no card, chat or prompt count as there.
import { expect, test, vi } from "vitest";
import { ApiError, getCard, getChat, getPrompt } from "../api/client";
import { pageGone } from "./gone";

vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), getCard: vi.fn(), getChat: vi.fn(), getPrompt: vi.fn() }));

test("a trashed card or chat answered with trashed set, or a prompt answered 404, is gone; a live one and a failure are not", async () => {
  vi.mocked(getCard).mockResolvedValue({ card: { trashed: true } } as never);
  expect(await pageGone("#/library/5")).toBe(true);
  vi.mocked(getCard).mockResolvedValue({ card: { trashed: false } } as never);
  expect(await pageGone("#/library/5")).toBe(false);
  vi.mocked(getChat).mockResolvedValue({ chat: { trashed: true } } as never);
  expect(await pageGone("#/chats/7")).toBe(true);
  vi.mocked(getChat).mockRejectedValue(new ApiError(404, "not_found"));
  expect(await pageGone("#/chats/7")).toBe(true);
  vi.mocked(getChat).mockRejectedValue(new Error("down"));
  expect(await pageGone("#/chats/7")).toBe(false);
  vi.mocked(getPrompt).mockRejectedValue(new ApiError(404, "not_found"));
  expect(await pageGone("#/library/prompts/3")).toBe(true);
  expect(await pageGone("#/library/prompts/3/2")).toBe(true);
  vi.mocked(getPrompt).mockResolvedValue({} as never);
  expect(await pageGone("#/library/prompts/3")).toBe(false);
  expect(await pageGone("#/library/prompts/default")).toBe(false);
  expect(await pageGone("#/settings")).toBe(false);
});
