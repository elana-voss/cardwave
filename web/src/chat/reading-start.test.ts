// Where the line where the AI's reading begins stands (`readingStart`), and that it shows only while the side panel
// does (`placeReadingLine`); how it looks is the browser tests'.
import { expect, test } from "vitest";
import type { ChatView } from "../api/generated/ChatView";
import type { MessageView } from "../api/generated/MessageView";
import { placeReadingLine, readingStart } from "./reading-start";
import { newScreen } from "./screen";

const used = { used: 900, size: 1_000 } as MessageView["context"];
const message = (id: number, more: Partial<MessageView> = {}) => ({ id, context: null, history_start: null, ...more }) as MessageView;

test("the newest message with a prompt of its own names the start; a picture after it does not", () => {
  const chat = [message(1), message(2), message(3, { context: used, history_start: 2 }), message(4)];
  expect(readingStart(chat)).toBe(2);
  // A newer reply whose prompt held the whole chat: no line.
  expect(readingStart([...chat, message(5, { context: used })])).toBeNull();
  // Before the first reply, and where the named message is not in the list.
  expect(readingStart([message(1), message(2)])).toBeNull();
  expect(readingStart([message(3, { context: used, history_start: 2 })])).toBeNull();
});

test("the line stands over its message while the panel shows, and goes when it closes", () => {
  const s = newScreen(1);
  s.view = { messages: [message(1), message(2), message(3, { context: used, history_start: 2 })] } as ChatView;
  for (const { id } of s.view.messages) {
    const node = document.createElement("article");
    node.dataset.id = String(id);
    s.list.append(node);
  }
  const order = () => [...s.list.children].map((node) => (node as HTMLElement).dataset.id ?? node.className);
  placeReadingLine(s);
  expect(order()).toEqual(["1", "2", "3"]);
  s.panelShown = true;
  placeReadingLine(s);
  expect(order()).toEqual(["1", "reading-start", "2", "3"]);
  expect(s.list.querySelector(".reading-start")?.getAttribute("role")).toBe("note");
  expect(s.list.querySelector(".reading-start")?.textContent).toBe("Earlier messages are no longer sent to the AI");
  s.panelShown = false;
  placeReadingLine(s);
  expect(order()).toEqual(["1", "2", "3"]);
});
