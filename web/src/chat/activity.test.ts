// What the activity marks decide, without a browser: which mark a chat's line has and when the chat in view hides
// it, what the rail's sum counts, and when the page tells the server a chat was seen. The server is a stand-in
// (`seeChat`); the window's visibility is set by `visible`. The chat in view is the module's own, so each test
// starts by showing a page that is no chat.
import { beforeEach, expect, test, vi } from "vitest";
import { seeChat } from "../api/client";
import type { ChatSummary } from "../api/generated/ChatSummary";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { el } from "../dom";
import { activityHeard, chatShown, lineMark, sumOf } from "./activity";

vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), seeChat: vi.fn(async () => {}) }));

/** A chat of the given id and state. */
const chat = (id: number, state: Partial<ChatSummary> = {}) => ({ id, unread: false, writing: false, archived: false, ...state }) as ChatSummary;
/** Sets whether the window is visible. */
const visible = (yes: boolean) => Object.defineProperty(document, "visibilityState", { configurable: true, get: () => (yes ? "visible" : "hidden") });

beforeEach(() => {
  visible(true);
  document.body.replaceChildren();
  chatShown("#/library");
  vi.mocked(seeChat).mockClear();
});

test("a line has the dots while its chat is written in, over its unread dot, the dot when unread, none otherwise; the link says which", () => {
  const link = el("a");
  const made = lineMark(link, chat(1, { unread: true, writing: true }), "Ada")!;
  expect([made.className, made.children.length, made.hidden, link.ariaLabel]).toEqual(["activity writing", 3, false, "Ada, writing a reply"]);
  const read = el("a");
  expect([lineMark(read, chat(2, { unread: true }), "Bo")!.className, read.ariaLabel]).toEqual(["activity unread", "Bo, unread reply"]);
  expect(lineMark(el("a"), chat(3), "Cy")).toBeNull();
});

test("the chat in view hides its line's mark and its words, and shows them again when another page is shown", () => {
  const link = el("a");
  document.body.append(link);
  const made = lineMark(link, chat(4, { unread: true }), "Ada")!;
  chatShown("#/chats/4");
  expect([made.hidden, link.ariaLabel]).toEqual([true, null]);
  chatShown("#/chats/5");
  expect([made.hidden, link.ariaLabel]).toEqual([false, "Ada, unread reply"]);
});

test("the rail's sum: the dots where any chat is written in, else the dot where any is unread; archived chats and the one in view count nowhere", () => {
  expect(sumOf([chat(1, { unread: true }), chat(2, { writing: true })])).toBe("writing");
  expect(sumOf([chat(1, { unread: true }), chat(2, { writing: true, archived: true })])).toBe("unread");
  expect(sumOf([chat(1, { unread: true, archived: true })])).toBeNull();
  chatShown("#/chats/1");
  expect(sumOf([chat(1, { unread: true, writing: true })])).toBeNull();
});

test("a chat shown, a reply ended in it and the window shown again tell the server it was seen, only while the window is visible", () => {
  chatShown("#/chats/7");
  expect(vi.mocked(seeChat).mock.calls).toEqual([[7]]);
  activityHeard({ type: "reply_ended", chat_id: 7 } as ServerEvent);
  activityHeard({ type: "reply_ended", chat_id: 8 } as ServerEvent);
  expect(vi.mocked(seeChat).mock.calls).toEqual([[7], [7]]);
  visible(false);
  activityHeard({ type: "reply_ended", chat_id: 7 } as ServerEvent);
  expect(seeChat).toHaveBeenCalledTimes(2);
  visible(true);
  document.dispatchEvent(new Event("visibilitychange"));
  expect(seeChat).toHaveBeenCalledTimes(3);
});

test("the chat in view is the one main.ts's screen shows at the address: with a part after its number too, not its coding task", () => {
  const inView = (address: string) => {
    chatShown(address);
    return sumOf([chat(12, { unread: true })]) === null;
  };
  expect(["#/chats/12", "#/chats/12/", "#/chats/12/x", "#/chats/12/tasks/3", "#/chats", "#/library/12"].map(inView)).toEqual([true, true, true, false, false, false]);
});

test("the chat in view is told seen again when the server is heard again after a drop", () => {
  chatShown("#/chats/7");
  activityHeard({ type: "hello", version: "1" } as ServerEvent);
  expect(vi.mocked(seeChat).mock.calls).toEqual([[7], [7]]);
});
