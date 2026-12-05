// What the chat screen does with the model's thinking, a change of the personas and a memory pass that failed.
import { expect, test, vi } from "vitest";

const told: string[] = [];
vi.mock("../dom", async (original) => ({ ...(await original<object>()), announce: (text: string) => void told.push(text) }));
import { onEvent } from "./events";
import { newScreen } from "./screen";
import { failureWords } from "../language/errors";

test("thinking told before the reply is known waits for it", () => {
  const s = newScreen(4);
  onEvent(s, { type: "reply_thinking", chat_id: 4, message_id: 9, line: "She weighs the storm." });
  expect(s.thinking).toEqual({ id: 9, line: "She weighs the storm." });
});

test("a change of the personas has the chat read anew, as a persona's lorebooks are the chat's", () => {
  const s = newScreen(4);
  s.loading = Promise.resolve();
  onEvent(s, { type: "personas" });
  expect(s.held).toEqual([{ type: "personas" }]);
});

test("a memory pass that failed is told over the message field of its own chat alone", () => {
  const error = { code: "provider_refused", error: "401", details: { refusal: "key", whose: "model_server" } } as const;
  const other = newScreen(5);
  onEvent(other, { type: "memory_failed", chat_id: 4, error });
  expect(other.notice).toBeFalsy();
  const s = newScreen(4);
  onEvent(s, { type: "memory_failed", chat_id: 4, error });
  expect(s.notice).toBe(`The helper model could not keep this chat's memory. ${failureWords(error)}`);
});

const noticed = { code: "no_text", error: "empty", details: {} } as never;
const ended = (error?: unknown) =>
  ({ type: "reply_ended", chat_id: 4, message_id: 9, message: null, error, notices: [{ by: "faircopy", why: "nothing_to_change", error: null }] }) as never;

test("a reply with an error shows the error alone, its notices left out", () => {
  told.length = 0;
  const s = newScreen(4);
  onEvent(s, ended(noticed));
  expect(told).toEqual([]);
});

test("a reply that ends while the chat is read is told once, when the held event is applied", () => {
  told.length = 0;
  const s = newScreen(4);
  s.loading = Promise.resolve();
  onEvent(s, ended());
  expect(told).toEqual([]);
  s.loading = null;
  onEvent(s, s.held.splice(0)[0]);
  expect(told.length).toBe(1);
});
