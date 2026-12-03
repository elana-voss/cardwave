// What a chat opened draws attached: the server's waiting attachments with what the user attached meanwhile; what
// the field keeps once its message is sent; the line under the message box while a reply is written; a waiting
// quote (quote.ts): its strip, Send with it, kept with the unsaved text. The server and the unsaved texts are
// faked: no call leaves the test.
import { expect, test, vi } from "vitest";
import type { ChatView } from "../api/generated/ChatView";
import type { MessageView } from "../api/generated/MessageView";
import { message } from "./message-fixtures";
import { wording } from "../language/language";
import { offReason } from "../off";
import { afterSending, composer, drawComposer, typed, withWaiting } from "./composer";
import { newScreen } from "./screen";

const sent = vi.hoisted(() => vi.fn());
vi.mock("../api/client", async (actual) => ({
  ...(await actual<typeof import("../api/client")>()),
  sendMessage: sent,
  generate: async () => ({ id: 3, parent_id: 2, role: "assistant", content: "Noon.", complete: true }),
  waitingAttachments: async () => [],
  getUnsaved: async () => null,
}));
// The unsaved texts, by field, as the server would keep them.
const unsaved = vi.hoisted(() => new Map<string, string>());
// Each text forgotten, by field: each is a call to the server.
const forgotten = vi.hoisted(() => [] as string[]);
vi.mock("../unsaved", () => ({
  keep: (field: string, text: string) => unsaved.set(field, text),
  forget: (field: string) => forgotten.push(field) && unsaved.delete(field),
  kept: async (field: string) => unsaved.get(field) ?? null,
}));

const line = (id: number, role: MessageView["role"], complete: boolean) => message(id, { role, complete });
const view = (...messages: MessageView[]) => ({ chat: { id: 1, trashed: false, turn_order: "list", replier_id: null }, model: null, characters: [], messages }) as unknown as ChatView;

test("what waits attached is kept beside what was attached before it came, each once", () => {
  const one = { id: 1, name: "cats.txt", picture: false };
  const two = { id: 2, name: "dogs.png", picture: true };
  expect(withWaiting([two], [one, two])).toEqual([one, two]);
  expect(withWaiting([], [one])).toEqual([one]);
});

test("words typed while the message was being sent stay in the field once it is sent", () => {
  expect(afterSending("Hello", "Hello")).toBe("");
  expect(afterSending("Hello and more", "Hello")).toBe("and more");
  expect(afterSending("Hello\nmore", "Hello")).toBe("more");
  // Changed meanwhile, the field is left as the user made it.
  expect(afterSending("Hi there", "Hello")).toBe("Hi there");
});

test("Enter while a reply is written sends nothing and says why under the message box, until the reply ends", () => {
  const s = newScreen(1);
  const c = composer(s);
  const reply = line(2, "assistant", false);
  s.view = view(line(1, "user", true), reply);
  drawComposer(s, c);
  expect(c.waitLine.hidden).toBe(true);
  // An empty field held nothing back, so the line stays away.
  s.input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
  expect(c.waitLine.hidden).toBe(true);
  s.input.value = "And then?";
  s.input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
  expect(sent).not.toHaveBeenCalled();
  expect(c.waitLine.hidden).toBe(false);
  expect(c.waitLine.textContent).toBe(wording("off-reply"));
  // Drawn anew while the reply goes on, the line stays; once it has ended, it goes.
  drawComposer(s, c);
  expect(c.waitLine.hidden).toBe(false);
  reply.complete = true;
  drawComposer(s, c);
  expect(c.waitLine.hidden).toBe(true);
});

test("a waiting quote shows in the strip, named where it is not from the newest message, and its × takes it away", () => {
  const s = newScreen(1);
  const c = composer(s);
  s.view = view(line(1, "assistant", true), line(2, "user", true), line(3, "assistant", true));
  drawComposer(s, c);
  expect(c.strip.hidden).toBe(true);
  s.quote = { words: "The tide turns at noon.", from: 3, name: "Isolde" };
  drawComposer(s, c);
  expect([c.strip.hidden, c.field.classList.contains("has-quote"), c.strip.textContent]).toEqual([false, true, "The tide turns at noon."]);
  s.quote = { words: "Hello.", from: 1, name: "Isolde" };
  drawComposer(s, c);
  expect(c.strip.textContent).toBe("Isolde Hello.");
  // The × follows the field in the tab order, and takes the quote away.
  const remove = c.strip.querySelector("button")!;
  expect(remove.ariaLabel).toBe(wording("composer-remove-the-quote"));
  expect([...c.field.querySelectorAll("textarea, button")].indexOf(remove)).toBeGreaterThan([...c.field.querySelectorAll("textarea, button")].indexOf(s.input));
  s.render = () => drawComposer(s, c);
  remove.click();
  expect([s.quote, c.strip.hidden, document.activeElement === s.input || !s.input.isConnected]).toEqual([null, true, true]);
});

test("Send is off with a quote and no words, says why, and sends a quote with words or with an attachment", async () => {
  sent.mockReset();
  sent.mockImplementation(async () => line(2, "user", true));
  const s = newScreen(1);
  const c = composer(s);
  s.view = view(line(1, "assistant", true));
  s.quote = { words: "Line 1", from: 1, name: "AI" };
  drawComposer(s, c);
  expect(offReason(c.primary)).toBe(wording("composer-write-a-message-to-go"));
  s.attached = [{ id: 7, name: "cats.txt", picture: false }];
  drawComposer(s, c);
  expect(offReason(c.primary)).toBe(null);
  s.attached = [];
  s.input.value = "Why noon?";
  drawComposer(s, c);
  expect(offReason(c.primary)).toBe(null);
  s.input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
  await vi.waitFor(() => expect(s.quote).toBe(null));
  expect(sent.mock.calls[0][1]).toEqual({ content: "Why noon?", attachments: [], quote: { words: "Line 1", from: 1 } });
});

test("a waiting quote is kept with the field's unsaved text, forgotten with it, and comes back with the chat", async () => {
  unsaved.clear();
  const s = newScreen(1);
  s.quote = { words: "Line 1", from: 1, name: "AI" };
  s.input.value = "Why?";
  typed(s);
  expect(JSON.parse(unsaved.get("chat.1.quote")!)).toEqual(s.quote);
  const again = newScreen(1);
  again.render = vi.fn();
  composer(again);
  await vi.waitFor(() => expect(again.quote).toEqual(s.quote));
  s.input.value = "";
  typed(s);
  expect(unsaved.has("chat.1.quote")).toBe(false);
});

test("typing without a quote forgets no quote, one call to the server per keystroke being too many", () => {
  forgotten.length = 0;
  const s = newScreen(2);
  for (const text of ["W", "Wh", "Why"]) {
    s.input.value = text;
    typed(s);
  }
  expect(forgotten.filter((field) => field === "chat.2.quote")).toEqual([]);
});

test("a waiting quote whose message is not on the branch the next message goes on is dropped", () => {
  unsaved.clear();
  const s = newScreen(1);
  const c = composer(s);
  s.view = view(line(1, "assistant", true), line(2, "user", true), line(3, "assistant", true));
  s.input.value = "Why?";
  // Branching off after message 1 leaves message 3 behind.
  s.quote = { words: "Line 3", from: 3, name: "AI" };
  typed(s);
  s.branchAt = 1;
  drawComposer(s, c);
  expect([s.quote, c.strip.hidden, unsaved.has("chat.1.quote")]).toEqual([null, true, false]);
  // A deleted message is on no branch.
  s.branchAt = null;
  s.quote = { words: "Line 9", from: 9, name: "AI" };
  drawComposer(s, c);
  expect(s.quote).toBe(null);
  // The message branched off after is on it.
  s.branchAt = 1;
  s.quote = { words: "Line 1", from: 1, name: "AI" };
  drawComposer(s, c);
  expect(s.quote?.from).toBe(1);
});
