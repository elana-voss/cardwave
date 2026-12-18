// A prompt's editor (./prompt.ts) on a stand-in server holding one prompt (`getPrompt`, `getSettings` and the entry
// calls by ID): an entry switched off, moved by Alt+↓ and a text entry added, each sent as its own call; a pressed
// switch keeps the focus; a moved entry's fields still change it; a name refused is put back; leaving with nothing
// changed sends nothing, a failed change and a typed depth are sent on leaving; Default read-only; another tab's
// address read while loading names none of its entries; a prompt not there says it is gone; an entry past the last
// shows the list; another window's change (the event `prompt`) is read, not while a change is on its way, the
// column kept while written in; a reading a save began during never puts the old entries back; Undo of a deletion;
// failed changes kept on top of a reading and sent on leaving, one of an entry deleted elsewhere let go and said;
// an event during a change read after it; the head's open menu kept through a reading; a card's or the Trash's event
// read for the head's cards; a prompt deleted elsewhere shown as gone and again when put back, another failed
// reading said until one is not; the focus kept on Said as through another window's change.
import { beforeEach, expect, test, vi } from "vitest";
import { addPromptEntry, ApiError, changePromptEntry, deletePromptEntry, getPrompt, getSettings, movePromptEntry, renamePrompt, restorePromptEntry } from "../api/client";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptPreset } from "../api/generated/PromptPreset";
import type { Settings } from "../api/generated/Settings";
import { useLanguage } from "../language/language";
import type { View } from "../dom";
import { promptView } from "./prompt";

vi.mock("../api/client", async (actual) => ({
  ...(await actual<typeof import("../api/client")>()),
  getPrompt: vi.fn(),
  getSettings: vi.fn(),
  renamePrompt: vi.fn(),
  changePromptEntry: vi.fn(),
  addPromptEntry: vi.fn(),
  deletePromptEntry: vi.fn(),
  restorePromptEntry: vi.fn(),
  movePromptEntry: vi.fn(),
}));

const common = { on: true, role: "system", order: 0 } as const;
const entries: PromptEntry[] = [
  { ...common, id: 1, name: "", kind: "special", special: "main", text: "", card_may_replace: true },
  { ...common, id: 2, name: "Card", kind: "slot", slot: "description" },
  { ...common, id: 3, name: "Style", kind: "text", text: "Short sentences.", depth: null },
];
const fresh = (): PromptPreset[] => [
  { id: null, name: "", entries, entries_on: 3, cards: 0 },
  { id: 3, name: "Noir", entries, entries_on: 3, cards: 2 },
];
/** The prompts as the stand-in server stores them. */
let stored = fresh();

/** The prompt `id` as stored, its entries changed by `edit`, each entry's order its place. */
function edited(id: number, edit: (list: PromptEntry[]) => PromptEntry[]): PromptPreset {
  const one = stored.find((preset) => preset.id === id)!;
  one.entries = edit(one.entries.slice()).map((entry, order) => ({ ...entry, order }));
  return structuredClone(one);
}
const placeOf = (list: PromptEntry[], entry: number) => list.findIndex((one) => one.id === entry);

beforeEach(() => {
  useLanguage("en");
  // The address names the entry shown: one test's left over would open the next at it.
  history.replaceState(null, "", "#/");
  stored = fresh();
  // As the client: a prompt not there is the server's 404.
  vi.mocked(getPrompt).mockReset().mockImplementation(async (id) => {
    const one = stored.find((preset) => preset.id === id);
    if (!one) throw new ApiError(404, "not_found");
    return structuredClone(one);
  });
  vi.mocked(getSettings).mockResolvedValue({ prefer_card_prompt: true, prefer_card_instructions: true } as Settings);
  vi.mocked(renamePrompt).mockReset().mockImplementation(async (id, name) => (stored.find((one) => one.id === id)!.name = name, edited(id, (list) => list)));
  vi.mocked(changePromptEntry).mockReset().mockImplementation(async (id, entry) => edited(id, (list) => list.map((one) => (one.id === entry.id ? entry : one))));
  vi.mocked(addPromptEntry).mockReset().mockImplementation(async (id, name, after) =>
    edited(id, (list) => {
      const made: PromptEntry = { ...common, id: Math.max(0, ...list.map((one) => one.id)) + 1, name, kind: "text", text: "", depth: null };
      list.splice(after === undefined ? list.length : placeOf(list, after) + 1, 0, made);
      return list;
    }),
  );
  vi.mocked(deletePromptEntry).mockReset().mockImplementation(async (id, entry) => edited(id, (list) => list.filter((one) => one.id !== entry)));
  vi.mocked(restorePromptEntry).mockReset().mockImplementation(async (id, entry, at) => edited(id, (list) => (list.splice(at, 0, entry), list)));
  vi.mocked(movePromptEntry).mockReset().mockImplementation(async (id, entry, to) =>
    edited(id, (list) => {
      const [one] = list.splice(placeOf(list, entry), 1);
      list.splice(to, 0, one);
      return list;
    }),
  );
});

/** Every entry call the page made, in its order. */
const sent = () =>
  Object.entries({ renamePrompt, changePromptEntry, addPromptEntry, deletePromptEntry, restorePromptEntry, movePromptEntry }).flatMap(([name, call]) =>
    vi.mocked(call as (...args: unknown[]) => unknown).mock.calls.map((args, at) => ({ name, args, order: vi.mocked(call as () => unknown).mock.invocationCallOrder[at] })),
  ).sort((a, b) => a.order - b.order);
/** The stored prompt's entries' names, each with whether it is on. */
const storedNames = () => stored[1].entries.map((one) => [one.name, one.on]);

async function opened(part: string, lines = 3): Promise<View> {
  const view = promptView(part);
  document.body.append(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(lines));
  return view;
}
const open = async (part: string) => (await opened(part)).node;
const settled = () => new Promise((done) => setTimeout(done, 0));
/** The name of the entry the list marks as shown. */
const current = (node: HTMLElement) => [...node.querySelectorAll<HTMLElement>(".entry-link")].find((one) => one.ariaCurrent === "true")?.querySelector(".entry-label")?.textContent;
const switches = (node: HTMLElement) => node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]");

test("an entry switched off, moved down by Alt+↓ and a new text entry are each sent as their own call by the entry's ID", async () => {
  document.body.replaceChildren();
  const node = await open("3");
  switches(node)[2].click();
  await vi.waitFor(() => expect(storedNames()).toEqual([["", true], ["Card", true], ["Style", false]]));
  node.querySelectorAll<HTMLElement>(".entry-line")[0].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }));
  await vi.waitFor(() => expect(storedNames().map((one) => one[0])).toEqual(["Card", "", "Style"]));
  [...node.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent === "New entry")!.click();
  await vi.waitFor(() => expect(storedNames().map((one) => one[0])).toEqual(["Card", "", "New entry", "Style"]));
  expect(sent().map((one) => [one.name, ...one.args.slice(1).map((arg) => (typeof arg === "object" ? (arg as PromptEntry).id : arg))])).toEqual([
    ["changePromptEntry", 3, undefined],
    ["movePromptEntry", 1, 1],
    ["addPromptEntry", "New entry", 1],
  ]);
  // The new entry is shown, its name being written.
  await vi.waitFor(() => expect(node.querySelectorAll(".entry-line").length).toBe(4));
  expect(current(node)).toBe("New entry");
  expect(node.querySelector(".entry-off .entry-label")?.textContent).toBe("Style");
});

test("a pressed entry switch keeps the focus, on the same entry's switch", async () => {
  document.body.replaceChildren();
  const node = await open("3");
  const toggle = node.querySelectorAll<HTMLInputElement>(".entry-line .switch")[1];
  toggle.focus();
  toggle.click();
  await vi.waitFor(() => expect(storedNames()[1]).toEqual(["Card", false]));
  await settled();
  expect(document.activeElement).toBe(node.querySelectorAll(".entry-line .switch")[1]);
});

test("the entry shown, moved by Alt+↓, keeps its fields: Said as changes it, not the entry now in its old place", async () => {
  document.body.replaceChildren();
  const node = await open("3");
  node.querySelectorAll<HTMLElement>(".entry-line")[0].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }));
  await vi.waitFor(() => expect(storedNames().map((one) => one[0])).toEqual(["Card", "", "Style"]));
  [...node.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent === "You")!.click();
  await vi.waitFor(() => expect(stored[1].entries.map((one) => one.role)).toEqual(["system", "user", "system"]));
});

test("a name the server refuses is put back", async () => {
  document.body.replaceChildren();
  const node = await open("3");
  vi.mocked(renamePrompt).mockRejectedValueOnce(new Error("The name is taken."));
  (node.querySelector(".here") as HTMLElement).click();
  const input = node.querySelector<HTMLTextAreaElement>("textarea.in-place")!;
  input.value = "Taken";
  input.dispatchEvent(new Event("blur"));
  await vi.waitFor(() => expect(vi.mocked(renamePrompt).mock.lastCall).toEqual([3, "Taken"]));
  await vi.waitFor(() => expect(node.querySelector(".here")?.textContent).toBe("Noir"));
});

test("the entry list's head names the entry column and has no \"On\" over the switches", async () => {
  document.body.replaceChildren();
  const node = await open("3");
  expect([...node.querySelectorAll(".entry-heads .meta")].map((one) => one.textContent)).toEqual(["Entry, in the order the AI reads them"]);
});

test("Default opens read-only: On and Off in words, no grip, no New entry, and Duplicate", async () => {
  document.body.replaceChildren();
  const node = await open("default");
  expect(node.querySelectorAll(".entry-line input[type=checkbox], .grip").length).toBe(0);
  expect([...node.querySelectorAll(".entry-line .meta")].map((one) => one.textContent)).toContain("On");
  expect(node.querySelector<HTMLButtonElement>(".prompt-entries button")?.hidden).toBe(true);
  expect(node.querySelector(".default-line")?.textContent).toContain("Duplicate");
  expect(sent()).toEqual([]);
});

test("leaving the editor with nothing changed sends nothing, so an older copy never overwrites a newer prompt", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  view.left?.();
  await settled();
  expect(sent()).toEqual([]);
});

test("a change whose save failed is sent again when the editor is left", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  vi.mocked(changePromptEntry).mockRejectedValueOnce(new Error("The server is gone."));
  switches(view.node)[2].click();
  await vi.waitFor(() => expect(view.node.textContent).toContain("The server is gone."));
  view.left?.();
  await vi.waitFor(() => expect(changePromptEntry).toHaveBeenCalledTimes(2));
  expect(storedNames()[2]).toEqual(["Style", false]);
});

test("a number of messages back typed and not yet left is sent as its entry's change when the editor is left", async () => {
  document.body.replaceChildren();
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = await opened("3");
  [...view.node.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent === "In the chat")!.click();
  await vi.waitFor(() => expect(stored[1].entries[2]).toMatchObject({ depth: 4 }));
  const back = view.node.querySelector<HTMLInputElement>(".fld-short input")!;
  back.value = "7";
  back.dispatchEvent(new Event("input", { bubbles: true }));
  view.left?.();
  await vi.waitFor(() => expect(stored[1].entries[2]).toMatchObject({ id: 3, depth: 7 }));
});

test("another prompt's entry shown in another tab while this one loads leaves this one at its list", async () => {
  history.replaceState(null, "", "#/library/prompts/3");
  const view = promptView("3");
  history.replaceState(null, "", "#/library/prompts/7/1");
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  expect(view.node.classList.contains("at-entry")).toBe(false);
});

test("a prompt not there, or an address naming none by a whole number, says the prompt no longer exists", async () => {
  for (const part of ["7", "abc", "3.5"]) {
    const view = promptView(part);
    await vi.waitFor(() => expect(view.node.textContent).toContain("This prompt no longer exists."));
  }
  expect(vi.mocked(getPrompt).mock.calls).toEqual([[7]]);
});

test("an address naming an entry past the last shows the list, when opened and when moved to", async () => {
  history.replaceState(null, "", "#/library/prompts/3/9");
  document.body.replaceChildren();
  const view = await opened("3");
  expect(view.node.classList.contains("at-entry")).toBe(false);
  history.replaceState(null, "", "#/library/prompts/3/1");
  view.moved?.();
  expect(view.node.classList.contains("at-entry")).toBe(true);
  history.replaceState(null, "", "#/library/prompts/3/3");
  view.moved?.();
  expect(view.node.classList.contains("at-entry")).toBe(false);
});

/** Another window renames "Style" "Tone", as the server stores it. */
const renamedElsewhere = () => void edited(3, (list) => list.map((one) => (one.id === 3 ? { ...one, name: "Tone" } : one)));
const told = (view: View) => view.onEvent?.({ type: "prompt", id: 3 });

test("another window's change is read on its event, and this window's change of another entry keeps it", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(storedNames()).toEqual([["", true], ["Card", false], ["Tone", true]]));
  expect(view.node.querySelector(".entry-off .entry-label")?.textContent).toBe("Description");
});

test("a card changed or trashed elsewhere reads the prompt anew, so its head's cards are as now", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  stored[1].cards = 3;
  view.onEvent?.({ type: "card", id: 5 });
  await vi.waitFor(() => expect(view.node.querySelector(".pbar")?.textContent).toContain("Used by 3 cards"));
  stored[1].cards = 1;
  view.onEvent?.({ type: "trash" });
  await vi.waitFor(() => expect(view.node.querySelector(".pbar")?.textContent).toContain("Used by 1 card"));
});

test("a prompt deleted elsewhere shows as gone with nothing to edit, and again when put back; another failed reading says why until one does not", async () => {
  document.body.replaceChildren();
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = await opened("3");
  const [deleted] = stored.splice(1, 1);
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("This prompt no longer exists."));
  expect(view.node.querySelector(".entry-line")).toBeNull();
  expect(view.node.querySelector(".pbar")?.textContent).toBe("");
  expect(view.node.querySelector(".entry-form input, .entry-form textarea, .entry-form button")).toBeNull();
  stored.push(deleted!);
  told(view);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  expect(view.node.textContent).not.toContain("This prompt no longer exists.");
  expect(view.node.querySelector(".pbar")?.textContent).toContain("Noir");
  expect(current(view.node)).toBe("Style");
  vi.mocked(getPrompt).mockRejectedValueOnce(new Error("The server is gone."));
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("The server is gone."));
  expect(view.node.textContent).not.toContain("This prompt no longer exists.");
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  expect(view.node.textContent).not.toContain("The server is gone.");
});

test("another window's event reads nothing while a change is on its way; its answer shows both changes", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  let answer!: () => void;
  vi.mocked(changePromptEntry).mockImplementationOnce((id, entry) => new Promise((done) => (answer = () => done(edited(id, (list) => list.map((one) => (one.id === entry.id ? entry : one)))))));
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(changePromptEntry).toHaveBeenCalledTimes(1));
  renamedElsewhere();
  told(view);
  await settled();
  expect(getPrompt).toHaveBeenCalledTimes(1);
  answer();
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  expect(view.node.querySelector(".entry-off .entry-label")?.textContent).toBe("Description");
});

test("another window's change of the entry shown, while its text is written, keeps the column until it is left", async () => {
  document.body.replaceChildren();
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = await opened("3");
  const name = view.node.querySelector<HTMLInputElement>(".entry-name input, .entry-name textarea")!;
  name.focus();
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(current(view.node)).toBe("Tone"));
  expect(document.activeElement).toBe(name);
  name.blur();
  await vi.waitFor(() => expect(view.node.querySelector<HTMLInputElement>(".entry-name input, .entry-name textarea")?.value).toBe("Tone"));
});

test("a reading begun before a save and answered after it never puts the old entries back", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  const answers: ((one: PromptPreset) => void)[] = [];
  const before = structuredClone(stored[1]);
  vi.mocked(getPrompt).mockImplementation(() => new Promise((done) => void answers.push(done)));
  told(view);
  switches(view.node)[2].click();
  await vi.waitFor(() => expect(storedNames()[2]).toEqual(["Style", false]));
  await settled();
  for (const answer of answers) answer(before);
  await settled();
  expect(view.node.querySelector(".entry-off .entry-label")?.textContent).toBe("Style");
});

/** Opens the prompt `id` at the entry `at` beside the notice's box, and deletes that entry from its menu. */
async function deleting(id: string, at: number, lines: number) {
  const toast = document.createElement("div");
  toast.id = "toast";
  document.body.replaceChildren(toast);
  history.replaceState(null, "", `#/library/prompts/${id}/${at}`);
  const view = await opened(id, lines);
  const named = (words: string) => [...document.querySelectorAll<HTMLElement>("button, [role=menuitem], li")].find((one) => one.ariaLabel === words || one.textContent === words)!;
  named("Entry menu").click();
  named("Delete entry").click();
  return { view, toast };
}

test("an entry deleted from its menu is said in the notice with Undo, which puts it back in its place and shows it", async () => {
  const { view, toast } = await deleting("3", 2, 3);
  await vi.waitFor(() => expect(vi.mocked(deletePromptEntry).mock.lastCall).toEqual([3, 3]));
  expect(storedNames().map((one) => one[0])).toEqual(["", "Card"]);
  expect(toast.textContent).toContain("Style");
  toast.querySelector("button")!.click();
  await vi.waitFor(() => expect(storedNames().map((one) => one[0])).toEqual(["", "Card", "Style"]));
  expect(vi.mocked(restorePromptEntry).mock.lastCall?.[2]).toBe(2);
  await vi.waitFor(() => expect(current(view.node)).toBe("Style"));
});

test("the only entry deleted from its menu is also said with Undo, which puts it back", async () => {
  stored.push({ id: 4, name: "Lone", entries: [entries[2]], entries_on: 1, cards: 0 });
  const { toast } = await deleting("4", 0, 1);
  await vi.waitFor(() => expect(stored[2].entries).toEqual([]));
  toast.querySelector("button")!.click();
  await vi.waitFor(() => expect(stored[2].entries.map((one) => one.name)).toEqual(["Style"]));
});

/** Whether each entry is on, as the list's switches show it. */
const ons = (node: HTMLElement) => [...switches(node)].map((one) => one.checked);

test("failed changes of two entries stay as made while another window's change is read, and both are sent on leaving", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  vi.mocked(changePromptEntry).mockRejectedValueOnce(new Error("The server is gone.")).mockRejectedValueOnce(new Error("The server is gone."));
  switches(view.node)[0].click();
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(changePromptEntry).toHaveBeenCalledTimes(2));
  await settled();
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  expect(ons(view.node)).toEqual([false, false, true]);
  view.left?.();
  await vi.waitFor(() => expect(storedNames()).toEqual([["", false], ["Card", false], ["Tone", true]]));
});

test("a failed change of an entry deleted elsewhere is let go when the prompt is read, saying so", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  vi.mocked(changePromptEntry).mockRejectedValueOnce(new Error("The server is gone."));
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(view.node.textContent).toContain("The server is gone."));
  await settled();
  edited(3, (list) => list.filter((one) => one.id !== 2));
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("This entry was deleted elsewhere"));
  expect(view.node.querySelectorAll(".entry-line").length).toBe(2);
  view.left?.();
  await settled();
  expect(changePromptEntry).toHaveBeenCalledTimes(1);
});

test("another window's event while a change is on its way is read after it, though the change's answer was made before", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  let answer!: () => void;
  vi.mocked(changePromptEntry).mockImplementationOnce((id, entry) => {
    const made = edited(id, (list) => list.map((one) => (one.id === entry.id ? entry : one)));
    return new Promise((done) => (answer = () => done(made)));
  });
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(changePromptEntry).toHaveBeenCalledTimes(1));
  renamedElsewhere();
  told(view);
  answer();
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  expect(ons(view.node)).toEqual([true, false, true]);
});

test("a name written into an entry deleted elsewhere meanwhile says it was deleted elsewhere", async () => {
  document.body.replaceChildren();
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = await opened("3");
  const name = view.node.querySelector<HTMLInputElement>(".entry-name input, .entry-name textarea")!;
  name.focus();
  edited(3, (list) => list.filter((one) => one.id !== 3));
  told(view);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(2));
  name.value = "Mood";
  name.blur();
  await vi.waitFor(() => expect(view.node.textContent).toContain("This entry was deleted elsewhere"));
  expect(changePromptEntry).not.toHaveBeenCalled();
});

test("a change the server answers as not there says the entry was deleted elsewhere, and is not sent again", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  vi.mocked(changePromptEntry).mockRejectedValueOnce(new ApiError(404, "not_found"));
  switches(view.node)[1].click();
  await vi.waitFor(() => expect(view.node.textContent).toContain("This entry was deleted elsewhere"));
  view.left?.();
  await settled();
  expect(changePromptEntry).toHaveBeenCalledTimes(1);
});

test("the head's open menu stays open when another window changes an entry", async () => {
  document.body.replaceChildren();
  const view = await opened("3");
  const more = [...view.node.querySelectorAll<HTMLButtonElement>(".pbar button")].find((one) => one.ariaLabel === "More")!;
  more.click();
  expect(more.ariaExpanded).toBe("true");
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(view.node.textContent).toContain("Tone"));
  expect(more.isConnected).toBe(true);
  expect(more.ariaExpanded).toBe("true");
});

test("another window's change of the entry shown, while Said as has the focus, draws the column anew with the focus kept on its choice", async () => {
  document.body.replaceChildren();
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = await opened("3");
  const user = () => [...view.node.querySelectorAll<HTMLButtonElement>(".seg button")].find((one) => one.textContent === "You")!;
  const before = user();
  before.focus();
  renamedElsewhere();
  told(view);
  await vi.waitFor(() => expect(view.node.querySelector<HTMLInputElement>(".entry-name input, .entry-name textarea")?.value).toBe("Tone"));
  expect(before.isConnected).toBe(false);
  expect(document.activeElement).toBe(user());
});
