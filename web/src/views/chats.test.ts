// What the list of chats decides alone: a chat's activity heard (../chat/activity.ts) puts its row's mark right in
// place, the row the same element, so a menu or the focus in the list stays, and the chats are not read anew. The
// server is a stand-in (`listChats`).
import { expect, test, vi } from "vitest";
import { listChats } from "../api/client";
import type { ChatSummary } from "../api/generated/ChatSummary";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { activityHeard } from "../chat/activity";
import { useLanguage } from "../language/language";
import { chatsView } from "./chats";

vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), listChats: vi.fn(), listCards: vi.fn(async () => []) }));

/** A chat of the list, with what its row shows. */
const chat = (id: number, state: Partial<ChatSummary> = {}) =>
  ({ id, title: `Talk ${id}`, names: [], cards: [], archived: false, favorite: false, unread: false, writing: false, excerpt: "", updated_at: 1, ...state }) as ChatSummary;

test("a chat's activity heard sets its row's mark and words in place, the row not drawn anew, the chats not read anew", async () => {
  useLanguage("en");
  vi.mocked(listChats).mockResolvedValue([chat(1), chat(2, { writing: true })]);
  const view = chatsView(() => null);
  document.body.replaceChildren(view.node);
  const row = (id: number) => view.node.querySelector<HTMLElement>(`[data-key="${id}"]`);
  await vi.waitFor(() => expect(row(2)).not.toBeNull());
  const [first, second] = [row(1)!, row(2)!];
  const read = vi.mocked(listChats).mock.calls.length;
  // As main.ts tells them: the marks first, then the screen.
  const heard = (event: ServerEvent) => {
    activityHeard(event);
    view.onEvent!(event);
  };
  heard({ type: "activity", chat_id: 1, writing: false, unread: true });
  heard({ type: "activity", chat_id: 2, writing: false, unread: false });
  await new Promise((done) => setTimeout(done));
  expect(first.querySelector(".activity:not([hidden])")?.className).toBe("activity unread");
  expect([row(1) === first, row(2) === second, vi.mocked(listChats).mock.calls.length - read]).toEqual([true, true, 0]);
  expect([first.querySelector<HTMLElement>(".row-link")!.ariaLabel, second.querySelector(".activity:not([hidden])"), second.querySelector<HTMLElement>(".row-link")!.ariaLabel]).toEqual([
    "Talk 1, unread reply",
    null,
    null,
  ]);
  // The server heard again: what was heard of the chats is let go.
  activityHeard({ type: "hello", version: "1" } as ServerEvent);
});
