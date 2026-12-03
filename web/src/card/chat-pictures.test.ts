// What chat-pictures.ts decides without a browser: the filter's chats, how many pictures fit the row, and where the arrows go and what
// a picture's link does before another listener stops its click.
import { beforeAll, expect, test, vi } from "vitest";
import type { ChatPicture } from "../api/generated/ChatPicture";
import { isOff } from "../off";
import { chatChoices, fitting, ofChat, openPicture } from "./chat-pictures";

const made = (message_id: number, chat_id: number, chat_title: string): ChatPicture => ({ message_id, chat_id, chat_title, created_at: Date.now() - message_id, open_at: message_id });
const all = [made(1, 7, "Storm"), made(2, 8, ""), made(3, 7, "Storm")];

beforeAll(() => {
  HTMLDialogElement.prototype.showModal = vi.fn();
});

test("the filter offers every chat with pictures, the one with the newest first, and shows the one picked alone", () => {
  expect(chatChoices(all).map(({ value, label, sub }) => [value, label, sub])).toEqual([
    ["", "All chats", undefined],
    ["7", "Storm", "2"],
    ["8", "New chat", "1"],
  ]);
  expect(ofChat(all, "").length).toBe(3);
  expect(ofChat(all, "7").map((one) => one.message_id)).toEqual([1, 3]);
});

test("the row holds as many whole pictures of 88 px or more, 8 px apart, as its width lets it", () => {
  expect([fitting(567), fitting(568), fitting(300), fitting(40)]).toEqual([5, 6, 3, 1]);
});

test("the arrows and their keys go through the pictures given, the one at an end greyed", () => {
  const home = document.createElement("div");
  const box = openPicture(home, all, 0);
  const said = () => box.querySelector(".pic-step .meta")!.textContent;
  const [newer, older] = box.querySelectorAll<HTMLButtonElement>(".pic-step button");
  expect([said(), isOff(newer), isOff(older)]).toEqual(["1 of 3", true, false]);
  older.click();
  expect([said(), isOff(newer), box.querySelector(".pic-from a")!.getAttribute("href")]).toEqual(["2 of 3", false, "#/chats/8"]);
  const key = (name: string) => box.dispatchEvent(new KeyboardEvent("keydown", { key: name }));
  key("ArrowRight");
  key("ArrowRight");
  expect([said(), isOff(older)]).toEqual(["3 of 3", true]);
  key("ArrowLeft");
  expect(said()).toBe("2 of 3");
  expect(openPicture(home, [all[0]], 0).querySelector(".pic-step")).toBeNull();
});

test("the link to the chat closes the dialogs also where the click is one for a new tab, which tabs.ts stops on the document", () => {
  const home = document.body.appendChild(document.createElement("div"));
  const stop = (event: Event) => (event.preventDefault(), event.stopPropagation());
  document.addEventListener("click", stop, true);
  document.addEventListener("auxclick", stop, true);
  for (const event of [new MouseEvent("click", { bubbles: true, cancelable: true, ctrlKey: true }), new MouseEvent("auxclick", { bubbles: true, cancelable: true, button: 1 })]) {
    const left = vi.fn();
    const box = openPicture(home, all, 0, { left, closed: vi.fn() });
    const closes = (box.close = vi.fn());
    box.querySelector(".pic-from a")!.dispatchEvent(event);
    expect([closes, left].map((one) => one.mock.calls.length)).toEqual([1, 1]);
    box.dispatchEvent(new Event("close"));
  }
  document.removeEventListener("click", stop, true);
  document.removeEventListener("auxclick", stop, true);
});
