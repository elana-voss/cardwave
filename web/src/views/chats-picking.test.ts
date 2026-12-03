// Picking several chats (../library/picking.ts), through the list of chats: what is picked over all that was found, and the change
// made to it. The server is a stand-in (`listChats`, `changeChat`).
import { beforeEach, expect, test, vi } from "vitest";
import { changeChat, listChats } from "../api/client";
import type { ChatSummary } from "../api/generated/ChatSummary";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { useLanguage } from "../language/language";
import { chatsView } from "./chats";
import { picks } from "../library/picking";

vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), listChats: vi.fn(), changeChat: vi.fn(), listCards: vi.fn(async () => []) }));

/** A chat of the list, with what its row shows. */
const chat = (id: number, state: Partial<ChatSummary> = {}) =>
  ({ id, title: `Talk ${id}`, names: [], cards: [], archived: false, favorite: false, unread: false, writing: false, excerpt: "", updated_at: 1, ...state }) as ChatSummary;

let view: ReturnType<typeof chatsView>;
const button = (name: string) => [...view.node.querySelectorAll<HTMLButtonElement>(".pbar button")].find((one) => one.textContent === name)!;
const boxes = () => [...view.node.querySelectorAll<HTMLInputElement>(".pick")];
const box = (id: number) => view.node.querySelector<HTMLInputElement>(`[data-key="${id}"] .pick`);
const head = () => view.node.querySelector("h1")!.textContent;
const notice = () => document.querySelector("#toast span")?.textContent;
/** The list read anew, holding `chats`, as another window's change has it. */
async function changed(...chats: ChatSummary[]): Promise<void> {
  vi.mocked(listChats).mockResolvedValue(chats);
  view.onEvent!({ type: "chat" } as ServerEvent);
  await vi.waitFor(() => expect(view.node.querySelectorAll("[data-key]").length).toBe(chats.length));
}

beforeEach(() => {
  useLanguage("en");
  vi.mocked(changeChat).mockReset();
});

/** The list of `chats`, being picked. */
async function picking(...chats: ChatSummary[]): Promise<void> {
  vi.mocked(listChats).mockResolvedValue(chats);
  view = chatsView(() => null);
  document.body.replaceChildren(view.node, Object.assign(document.createElement("div"), { id: "toast" }));
  await vi.waitFor(() => expect(view.node.querySelectorAll("[data-key]").length).toBe(chats.length));
  button("Select").click();
}

test("a range is ticked over all that was found, from the one ticked last, and where that is gone only the one clicked", () => {
  const picked = picks();
  const of = (...ids: number[]) => ids.filter(picked.has);
  picked.found([9, 4, 7, 2, 5]);
  picked.tick(2);
  picked.tick(4, true);
  expect(of(9, 4, 7, 2, 5)).toEqual([4, 7, 2]);
  picked.tick(7);
  expect(of(9, 4, 7, 2, 5)).toEqual([4, 2]);
  picked.found([9, 4, 2, 5]);
  picked.tick(5);
  picked.found([9, 4, 2]);
  picked.tick(9, true);
  expect([of(9, 4, 7, 2, 5), picked.all()]).toEqual([[9, 4, 2], true]);
  // One found again, unticked meanwhile, begins no range.
  picked.none();
  picked.tick(9);
  picked.found([4, 7, 2]);
  picked.found([9, 4, 7, 2]);
  picked.tick(2, true);
  expect(of(9, 4, 7, 2, 5)).toEqual([2]);
  // Nor does one that was changed and is still found.
  picked.drop([2]);
  picked.tick(4, true);
  expect(of(9, 4, 7, 2, 5)).toEqual([4]);
  picked.none();
  picked.tick(2, true);
  expect(of(9, 4, 7, 2, 5)).toEqual([2]);
});

test("Select all takes every chat, those not drawn too, and the head says how many; then Select none", async () => {
  await picking(...Array.from({ length: 24 }, (_, at) => chat(at + 1)));
  // More chats are found than are drawn.
  vi.mocked(listChats).mockResolvedValue(Array.from({ length: 60 }, (_, at) => chat(at + 1)));
  view.onEvent!({ type: "chat" } as ServerEvent);
  await vi.waitFor(() => expect(box(1)!.closest("li")!.getAttribute("aria-setsize")).toBe("60"));
  expect(boxes().length).toBeLessThan(60);
  expect([head(), button("Archive").getAttribute("aria-disabled")]).toEqual(["Select chats", "true"]);
  button("Select all").click();
  expect([head(), boxes().every((one) => one.checked), button("Archive").getAttribute("aria-disabled")]).toEqual(["60 selected", true, null]);
  button("Select none").click();
  expect([head(), boxes().some((one) => one.checked)]).toEqual(["Select chats", false]);
});

test("a list read anew keeps the picks still found and the focus on the same chat's box, else on the head's first button", async () => {
  await picking(chat(1), chat(2), chat(3));
  expect(document.activeElement).toBe(box(1));
  box(1)!.click();
  box(2)!.click();
  box(2)!.focus();
  const before = box(2);
  await changed(chat(2), chat(3));
  expect([head(), box(2)!.checked, box(2) === before, document.activeElement === box(2)]).toEqual(["1 selected", true, false, true]);
  await changed(chat(3));
  expect(head()).toBe("Select chats");
  expect(document.activeElement).toBe(button("Select all"));
});

test("an Escape pressed while the list is in a tab out of view neither ends picking nor is taken", async () => {
  await picking(chat(1));
  box(1)!.click();
  view.node.remove();
  const press = () => {
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    document.body.dispatchEvent(event);
    return event.defaultPrevented;
  };
  expect([press(), head()]).toEqual([false, "1 selected"]);
  document.body.append(view.node);
  expect([press(), head()]).toEqual([true, "Chats"]);
});

test("Archive changes only the picked chats not archived yet, reads the list once, and its Undo puts back those alone", async () => {
  await picking(chat(1), chat(2, { archived: true }), chat(3), chat(4));
  for (const id of [1, 2, 3]) box(id)!.click();
  const read = vi.mocked(listChats).mock.calls.length;
  // Each change is heard, as the server tells it.
  vi.mocked(changeChat).mockImplementation(async () => {
    view.onEvent!({ type: "chat" } as ServerEvent);
    return {} as never;
  });
  button("Archive").click();
  await vi.waitFor(() => expect(notice()).toBe("2 chats archived."));
  expect(vi.mocked(changeChat).mock.calls).toEqual([[1, { archived: true }], [3, { archived: true }]]);
  expect([vi.mocked(listChats).mock.calls.length - read, head(), boxes().length]).toEqual([1, "Chats", 0]);
  expect(document.activeElement).toBe(button("Select"));
  document.querySelector<HTMLButtonElement>("#toast button")!.click();
  await vi.waitFor(() => expect(vi.mocked(listChats).mock.calls.length - read).toBe(2));
  expect(vi.mocked(changeChat).mock.calls.slice(2)).toEqual([[1, { archived: false }], [3, { archived: false }]]);
});

test("a chat that fails stays picked with the reason shown, and those done are told with their Undo", async () => {
  await picking(chat(1), chat(2), chat(3));
  for (const id of [1, 2, 3]) box(id)!.click();
  vi.mocked(changeChat).mockImplementation(async (id) => {
    if (id === 2) throw new Error("the disk is full");
    return {} as never;
  });
  vi.mocked(listChats).mockResolvedValue([chat(2)]);
  button("Move to Trash").click();
  await vi.waitFor(() => expect(notice()).toBe("2 chats moved to the Trash."));
  await vi.waitFor(() => expect(view.node.textContent).toContain("The disk is full"));
  expect([head(), box(2)!.checked, vi.mocked(changeChat).mock.calls.map(([id]) => id)]).toEqual(["1 selected", true, [1, 2, 3]]);
});
