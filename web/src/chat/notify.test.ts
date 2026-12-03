// The system's notifications: one for a reply ready, one for a reply failed, one for a tool waiting, titled with the
// chat's name; one for a reply of pictures alone (ended without its message, gone from the chat, but `fresh`); the
// asking character named in a chat of several; none with the switch off, none while the window has the focus, none in
// a browser or a page's window.
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { getChat, getSettings } from "../api/client";
import { appWindow, desktop } from "../desktop";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { notifyHeard } from "./notify";

vi.mock("../api/client", () => ({ getSettings: vi.fn(), getChat: vi.fn() }));
vi.mock("../desktop", () => ({ appWindow: vi.fn(), desktop: vi.fn() }));

const ended = (error: unknown = null, message: unknown = { content: "Secret words of the reply" }, fresh = false) =>
  ({ type: "reply_ended", chat_id: 7, message_id: 9, message, error, fresh }) as unknown as ServerEvent;
const asks = (ask: unknown) => ({ type: "tool_asks", chat_id: 7, message_id: 9, ask }) as unknown as ServerEvent;

/** The words each notification shown said. */
const shown = () => vi.mocked(desktop).mock.calls.filter(([command]) => command === "notify").map(([, args]) => args);

beforeEach(() => {
  vi.mocked(appWindow).mockReturnValue(true);
  vi.mocked(desktop).mockResolvedValue(true);
  vi.mocked(getSettings).mockResolvedValue({ notifications: true } as never);
  vi.mocked(getChat).mockResolvedValue({ chat: { title: "" }, characters: [{ id: 1, name: "Mira" }], messages: [] } as never);
  vi.spyOn(document, "hasFocus").mockReturnValue(false);
});
afterEach(() => vi.resetAllMocks());

describe("a notification", () => {
  test("says a finished reply is ready, under the chat's name, without its words", async () => {
    await notifyHeard(ended());
    expect(shown()).toEqual([{ title: "Mira", body: "The reply is ready." }]);
  });

  test("says a reply failed", async () => {
    await notifyHeard(ended({ code: "provider", message: "no" }));
    expect(shown()).toEqual([{ title: "Mira", body: "The reply failed." }]);
  });

  test("says a tool waits for your permission, and nothing when it no longer does", async () => {
    await notifyHeard(asks({ tool: "web" }));
    await notifyHeard(asks(null));
    expect(shown()).toEqual([{ title: "Mira", body: "Mira asks your permission to use a tool." }]);
  });

  test("says nothing of a reply stopped before any text, nor of other events", async () => {
    await notifyHeard(ended(null, null));
    await notifyHeard({ type: "settings" } as unknown as ServerEvent);
    expect(shown()).toEqual([]);
  });

  test("says a reply of pictures alone is ready, which ends without its message, gone from the chat", async () => {
    await notifyHeard(ended(null, null, true));
    expect(shown()).toEqual([{ title: "Mira", body: "The reply is ready." }]);
  });

  test("names the character who asks in a chat of several, under the chat's first", async () => {
    const characters = [{ id: 2, name: "Tom" }, { id: 1, name: "Mira" }];
    vi.mocked(getChat).mockResolvedValue({ chat: { title: "" }, characters, messages: [{ id: 9, speaker_id: 2 }] } as never);
    await notifyHeard(asks({ tool: "web" }));
    expect(shown()).toEqual([{ title: "Mira", body: "Tom asks your permission to use a tool." }]);
  });

  test("shows none with the switch off", async () => {
    vi.mocked(getSettings).mockResolvedValue({ notifications: false } as never);
    await notifyHeard(ended());
    expect(shown()).toEqual([]);
  });

  test("shows none while the window has the focus, nor from a browser or a page's window", async () => {
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    await notifyHeard(ended());
    vi.spyOn(document, "hasFocus").mockReturnValue(false);
    vi.mocked(appWindow).mockReturnValue(false);
    await notifyHeard(ended());
    expect(shown()).toEqual([]);
  });

  test("is titled Cardwave where the chat cannot be read", async () => {
    vi.mocked(getChat).mockRejectedValue(new Error("gone"));
    await notifyHeard(ended());
    expect(shown()).toEqual([{ title: "Cardwave", body: "The reply is ready." }]);
  });
});
