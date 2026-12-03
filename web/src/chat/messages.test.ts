// Who a reply is by, by name (`replierName`): its character, else in a chat without one "AI"; what a reply shows
// (`written`); a message's menu stays open as the list is drawn anew (`drawMessages`); a reply that did not end
// whole says so under it (ending.ts); a message's "Quote" takes the words selected in it, else all it shows, and a
// sent quote stands above its message's words (quote.ts).
import { expect, test, vi } from "vitest";
import type { Quote } from "../api/generated/Quote";
import type { ChatView } from "../api/generated/ChatView";
import type { MessageView } from "../api/generated/MessageView";
import { wording } from "../language/language";
import { drawMessages, replierName, written } from "./messages";
import { message } from "./message-fixtures";
import { quotedText } from "./quote";
import { newScreen } from "./screen";

// A quote waiting is kept with the field's unsaved text; no call leaves the test.
vi.mock("../unsaved", () => ({ keep: () => {}, forget: () => {}, kept: async () => null }));

test("a reply in a chat without a character is by the AI, not its model", () => {
  const view = (model: string | null, ...names: string[]) => ({ model, characters: names.map((name, at) => ({ id: at + 1, name })) }) as unknown as ChatView;
  const reply = (model: string | null, speaker_id: number | null = null) => ({ model, speaker_id }) as MessageView;
  expect(replierName(view("Chat model"), reply("Reply model"))).toBe("AI");
  expect(replierName(view(null), undefined)).toBe("AI");
  expect(replierName(view("Chat model", "Isolde", "Bram"), reply("Reply model", 2))).toBe("Bram");
  expect(replierName(view("Chat model", "Isolde", "Bram"), undefined)).toBe("Isolde");
});

test("an assistant's reply keeps an empty line between its paragraphs when it is copied", () => {
  const plain = { model: null, characters: [] } as unknown as ChatView;
  const shown = document.createElement("div");
  shown.append(...written(plain, { content: "One\n\n- two\n- three", complete: true } as MessageView));
  expect(shown.textContent).toBe("One\n\ntwothree");
});

test("a message's menu stays open as the list is drawn anew, as an event of the server has it", () => {
  const s = newScreen(1);
  const line = (id: number, role: MessageView["role"]) => message(id, { role });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, "user"), line(2, "assistant")] } as unknown as ChatView;
  document.body.append(s.list);
  drawMessages(s);
  const options = () => [...s.list.querySelectorAll<HTMLButtonElement>(`[data-id="2"] button`)].filter((button) => button.ariaLabel === wording("messages-message-options"));
  options()[0].click();
  drawMessages(s);
  expect(options().map((button) => button.ariaExpanded)).toEqual(["true"]);
  s.list.remove();
});

test("a message's menu drawn anew keeps the line the user went down to", () => {
  const s = newScreen(1);
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [message(1, { role: "user" }), message(2, { role: "assistant" })] } as unknown as ChatView;
  document.body.append(s.list);
  drawMessages(s);
  const options = () => [...s.list.querySelectorAll<HTMLButtonElement>(`[data-id="2"] button`)].find((button) => button.ariaLabel === wording("messages-message-options"))!;
  options().click();
  const lines = () => [...options().parentElement!.querySelectorAll<HTMLButtonElement>('[role="menu"] button')];
  lines().at(-1)!.focus();
  const held = document.activeElement!.textContent;
  expect(held).not.toBe(lines()[0].textContent);
  drawMessages(s);
  expect(document.activeElement!.textContent).toBe(held);
  s.list.remove();
});

test("a reply cut off at the model's limit says so under it, also with a picture after it", () => {
  const s = newScreen(1);
  const line = (id: number, ending: MessageView["ending"], picture = false) => message(id, { ending, picture });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, "whole"), line(2, "cut_off"), line(3, "whole", true)] } as unknown as ChatView;
  drawMessages(s);
  const lines = [...s.list.querySelectorAll(".msg")].map((shown) => shown.querySelector(".reply-ending")?.textContent ?? null);
  expect(lines).toEqual([null, "The reply reached the model's length limit.", null]);
});

test("\"Quote\" follows Edit message and takes the words selected in the message, else all it shows", () => {
  const s = newScreen(1);
  const line = (id: number, role: MessageView["role"], content: string) => message(id, { role, content });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, "user", "Hi"), line(2, "assistant", "The **tide** turns at noon.")] } as unknown as ChatView;
  document.body.append(s.list);
  const pick = (selected: boolean) => {
    drawMessages(s);
    const shown = s.list.querySelector('[data-id="2"]')!;
    const options = [...shown.querySelectorAll<HTMLButtonElement>("button")].find((button) => button.ariaLabel === wording("messages-message-options"))!;
    const text = shown.querySelector(".bubble .text")!;
    const selection = window.getSelection()!;
    selection.removeAllRanges();
    if (selected) {
      const range = document.createRange();
      range.selectNodeContents(text.querySelector("strong") ?? text);
      selection.addRange(range);
    }
    options.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    selection.removeAllRanges();
    options.click();
    const lines = [...shown.querySelectorAll<HTMLElement>("[role=menuitem]")].map((line) => line.textContent?.trim() ?? "");
    const at = lines.findIndex((line) => line.startsWith(wording("messages-quote")));
    expect(lines[at - 1]).toContain(wording("messages-edit-message"));
    shown.querySelectorAll<HTMLElement>("[role=menuitem]")[at].click();
  };
  pick(true);
  expect(s.quote).toEqual({ words: "tide", from: 2, name: "AI" });
  pick(false);
  expect(s.quote).toEqual({ words: "The tide turns at noon.", from: 2, name: "AI" });
  s.list.remove();
});

test("a sent quote stands above its words, named only where it is not from the message before, and Copy takes it first", () => {
  const s = newScreen(1);
  const quote = (from: number): Quote => ({ words: "Line 1", from, name: "Isolde" });
  const line = (id: number, role: MessageView["role"], q: Quote | null) => message(id, { role, quote: q });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, "assistant", null), line(2, "user", quote(1)), line(3, "assistant", null), line(4, "user", quote(1))] } as unknown as ChatView;
  drawMessages(s);
  const shown = [...s.list.querySelectorAll(".msg")].map((node) => node.querySelector(".bubble > .msg-quote + .text") ? node.querySelector(".msg-quote")!.textContent : null);
  expect(shown).toEqual([null, "Line 1", null, "Isolde Line 1"]);
  expect(quotedText("Why?", quote(1))).toBe("> Isolde: Line 1\n\nWhy?");
  expect(quotedText("", quote(1))).toBe("> Isolde: Line 1");
});

test("a quote sent with an attachment and no words shows, and a message of attachments alone offers no Quote", () => {
  const s = newScreen(1);
  const file = { id: 7, name: "cats.txt", picture: false };
  const line = (id: number, q: Quote | null) => message(id, { role: "user", content: "", attachments: [file], quote: q });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, null), line(2, { words: "Line 1", from: 1, name: "Isolde" })] } as unknown as ChatView;
  document.body.append(s.list);
  drawMessages(s);
  expect(s.list.querySelector('[data-id="2"] .msg-quote')?.textContent).toBe("Line 1");
  const shown = s.list.querySelector('[data-id="1"]')!;
  [...shown.querySelectorAll<HTMLButtonElement>("button")].find((button) => button.ariaLabel === wording("messages-message-options"))!.click();
  const lines = [...shown.querySelectorAll<HTMLElement>("[role=menuitem]")].map((line) => line.textContent?.trim() ?? "");
  expect(lines.some((line) => line.startsWith(wording("messages-quote")))).toBe(false);
  s.list.remove();
});

test("the words selected as a message's menu opened are quoted also after the list was drawn anew under the menu", () => {
  const s = newScreen(1);
  const line = (id: number, content: string) => message(id, { content });
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [line(1, "Hi"), line(2, "The **tide** turns at noon.")] } as unknown as ChatView;
  document.body.append(s.list);
  drawMessages(s);
  const options = () => [...s.list.querySelectorAll<HTMLButtonElement>('[data-id="2"] button')].find((button) => button.ariaLabel === wording("messages-message-options"))!;
  const selection = window.getSelection()!;
  const range = document.createRange();
  range.selectNodeContents(s.list.querySelector('[data-id="2"] .bubble .text strong')!);
  selection.removeAllRanges();
  selection.addRange(range);
  options().dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
  selection.removeAllRanges();
  options().click();
  drawMessages(s);
  const lines = [...s.list.querySelectorAll<HTMLElement>('[data-id="2"] [role=menuitem]')];
  lines.find((line) => line.textContent?.trim().startsWith(wording("messages-quote")))!.click();
  expect(s.quote?.words).toBe("tide");
  s.list.remove();
});

test("a message after the branch point has no Quote in its menu", () => {
  const s = newScreen(1);
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [message(1, { content: "One" }), message(2, { content: "Two" }), message(3, { content: "Three" })] } as unknown as ChatView;
  s.branchAt = 1;
  document.body.append(s.list);
  drawMessages(s);
  const quotes = (id: number) => [...s.list.querySelectorAll<HTMLElement>(`[data-id="${id}"] [role=menuitem]`)].some((line) => line.textContent?.trim().startsWith(wording("messages-quote")));
  expect([quotes(1), quotes(2), quotes(3)]).toEqual([true, false, false]);
  s.list.remove();
});

test("a menu opened by a click alone quotes the words selected then, not those caught at an earlier opening", () => {
  const s = newScreen(1);
  s.view = { chat: { id: 1, trashed: false }, model: null, characters: [], messages: [message(1, { content: "Hi" }), message(2, { content: "The **tide** turns at noon." })] } as unknown as ChatView;
  document.body.append(s.list);
  drawMessages(s);
  const options = () => [...s.list.querySelectorAll<HTMLButtonElement>('[data-id="2"] button')].find((button) => button.ariaLabel === wording("messages-message-options"))!;
  const selection = window.getSelection()!;
  const range = document.createRange();
  range.selectNodeContents(s.list.querySelector('[data-id="2"] .bubble .text strong')!);
  selection.removeAllRanges();
  selection.addRange(range);
  options().dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
  options().click();
  selection.removeAllRanges();
  // Closed, then opened by a click with no press or key before it.
  options().click();
  options().click();
  const lines = [...s.list.querySelectorAll<HTMLElement>('[data-id="2"] [role=menuitem]')];
  lines.find((line) => line.textContent?.trim().startsWith(wording("messages-quote")))!.click();
  expect(s.quote?.words).toBe("The tide turns at noon.");
  s.list.remove();
});
