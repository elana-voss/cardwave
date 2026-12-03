// The one reading of the app's addresses: a chat, its coding task, and what neither is.
import { expect, test } from "vitest";
import { addressOf, chatOf, taskOf } from "./address";

test("a chat, its coding task and the other addresses", () => {
  expect([chatOf("#/chats/12"), chatOf("#/chats/12/x"), chatOf("#/chats/12/tasks/3"), chatOf("#/chats"), chatOf("#/library/12")]).toEqual([12, 12, null, null, null]);
  expect([taskOf("#/chats/12/tasks/3"), taskOf("#/chats/12/tasks/new"), taskOf("#/other/12/tasks/3")]).toEqual([{ chat: 12, task: 3 }, null, null]);
  expect([addressOf("#/settings/advanced").current, addressOf("#/").current, addressOf("#/other").current]).toEqual(["settings", "chats", "chats"]);
});
