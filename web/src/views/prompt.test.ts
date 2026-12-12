// A prompt's editor (./prompt.ts) on a stand-in server (`getPrompt`, `getSettings`, `changePrompt`): an entry switched
// off, moved by Alt+↓ and a text entry added, each saved with the order its place; a pressed switch keeps the focus;
// leaving with nothing changed saves nothing; Default read-only with Duplicate; another tab's address read while
// loading names none of its entries; a prompt not there (the client's 404) or an address naming none says it is gone;
// an entry past the last shows the list; a change made elsewhere is read as the tab shows again, but not while a
// change is unsaved, on its way or being written, and a reading a save began during never puts the old entries back.
import { beforeEach, expect, test, vi } from "vitest";
import { ApiError, changePrompt, getPrompt, getSettings } from "../api/client";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptPreset } from "../api/generated/PromptPreset";
import type { Settings } from "../api/generated/Settings";
import { useLanguage } from "../language/language";
import { promptView } from "./prompt";

vi.mock("../api/client", async (actual) => ({ ...(await actual<typeof import("../api/client")>()), getPrompt: vi.fn(), getSettings: vi.fn(), changePrompt: vi.fn() }));

const common = { id: 0, on: true, role: "system", order: 0 } as const;
const entries: PromptEntry[] = [
  { ...common, name: "", kind: "special", special: "main", text: "", card_may_replace: true },
  { ...common, name: "Card", kind: "slot", slot: "description" },
  { ...common, name: "Style", kind: "text", text: "Short sentences.", depth: null },
];
const presets: PromptPreset[] = [
  { id: null, name: "", entries, entries_on: 3, cards: 0 },
  { id: 3, name: "Noir", entries, entries_on: 3, cards: 2 },
];

beforeEach(() => {
  useLanguage("en");
  // The address names the entry shown: one test's left over would open the next at it.
  history.replaceState(null, "", "#/");
  // As the client: a prompt not there is the server's 404.
  vi.mocked(getPrompt).mockReset().mockImplementation(async (id) => {
    const one = presets.find((preset) => preset.id === id);
    if (!one) throw new ApiError(404, "not_found");
    return one;
  });
  vi.mocked(getSettings).mockResolvedValue({ prefer_card_prompt: true, prefer_card_instructions: true } as Settings);
  vi.mocked(changePrompt).mockReset().mockImplementation(async (id, name, saved) => ({ id, name, entries: saved, entries_on: 0, cards: 2 }));
});

async function open(part: string) {
  const view = promptView(part);
  document.body.replaceChildren(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  return view.node;
}
/** The names of the last save's entries, with each one's order and whether it is on. */
const lastSaved = () => vi.mocked(changePrompt).mock.lastCall![2].map((one) => [one.name, one.order, one.on]);

test("an entry switched off, moved down by Alt+↓ and a new text entry are each saved, each order its place", async () => {
  const node = await open("3");
  node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]")[2].click();
  await vi.waitFor(() => expect(lastSaved()).toEqual([["", 0, true], ["Card", 1, true], ["Style", 2, false]]));
  node.querySelectorAll<HTMLElement>(".entry-line")[0].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }));
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["Card", "", "Style"]));
  [...node.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent === "New entry")!.click();
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["Card", "", "New entry", "Style"]));
  expect(node.querySelector(".entry-off .entry-label")?.textContent).toBe("Style");
});

test("a pressed entry switch keeps the focus, on the same entry's switch", async () => {
  const node = await open("3");
  const toggle = node.querySelectorAll<HTMLInputElement>(".entry-line .switch")[1];
  toggle.focus();
  toggle.click();
  await vi.waitFor(() => expect(lastSaved()[1]).toEqual(["Card", 1, false]));
  expect(document.activeElement).toBe(node.querySelectorAll(".entry-line .switch")[1]);
});

test("the entry shown, moved by Alt+↓, keeps its fields: Said as changes it, not the entry now in its old place", async () => {
  const node = await open("3");
  node.querySelectorAll<HTMLElement>(".entry-line")[0].dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }));
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["Card", "", "Style"]));
  [...node.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent === "You")!.click();
  await vi.waitFor(() => expect(vi.mocked(changePrompt).mock.lastCall![2].map((one) => one.role)).toEqual(["system", "user", "system"]));
});

test("a name the server refuses is put back, so the saves after it go through", async () => {
  const node = await open("3");
  vi.mocked(changePrompt).mockRejectedValueOnce(new Error("The name is taken."));
  (node.querySelector(".here") as HTMLElement).click();
  const input = node.querySelector<HTMLInputElement>("input.in-place")!;
  input.value = "Taken";
  input.dispatchEvent(new Event("blur"));
  await vi.waitFor(() => expect(vi.mocked(changePrompt).mock.lastCall![1]).toBe("Taken"));
  await vi.waitFor(() => expect(node.querySelector(".here")?.textContent).toBe("Noir"));
  node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]")[2].click();
  await vi.waitFor(() => expect(vi.mocked(changePrompt).mock.lastCall![1]).toBe("Noir"));
});

test("Default opens read-only: On and Off in words, no grip, no New entry, and Duplicate", async () => {
  const node = await open("default");
  expect(node.querySelectorAll(".entry-line input[type=checkbox], .grip").length).toBe(0);
  expect([...node.querySelectorAll(".entry-line .meta")].map((one) => one.textContent)).toContain("On");
  expect(node.querySelector<HTMLButtonElement>(".prompt-entries button")?.hidden).toBe(true);
  expect(node.querySelector(".default-line")?.textContent).toContain("Duplicate");
  expect(changePrompt).not.toHaveBeenCalled();
});

test("leaving the editor with nothing changed sends no save, so an older copy never overwrites a newer prompt", async () => {
  const view = promptView("3");
  document.body.replaceChildren(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  view.left?.();
  await new Promise((done) => setTimeout(done, 0));
  expect(changePrompt).not.toHaveBeenCalled();
});

test("a change whose save failed is sent again when the editor is left", async () => {
  const view = promptView("3");
  document.body.replaceChildren(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  vi.mocked(changePrompt).mockRejectedValueOnce(new Error("The server is gone."));
  view.node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]")[2].click();
  await vi.waitFor(() => expect(view.node.textContent).toContain("The server is gone."));
  view.left?.();
  await vi.waitFor(() => expect(changePrompt).toHaveBeenCalledTimes(2));
  expect(lastSaved()[2]).toEqual(["Style", 2, false]);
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
  const view = promptView("3");
  document.body.replaceChildren(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  expect(view.node.classList.contains("at-entry")).toBe(false);
  history.replaceState(null, "", "#/library/prompts/3/1");
  view.moved?.();
  expect(view.node.classList.contains("at-entry")).toBe(true);
  history.replaceState(null, "", "#/library/prompts/3/3");
  view.moved?.();
  expect(view.node.classList.contains("at-entry")).toBe(false);
});

/** The tab hidden or shown again. */
const shown = (yes: boolean) => {
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => (yes ? "visible" : "hidden") });
  document.dispatchEvent(new Event("visibilitychange"));
};
/** The prompt as another device saved it: "Style" renamed "Tone". */
const renamed: PromptPreset = { ...presets[1], entries: entries.map((one) => (one.name === "Style" ? { ...one, name: "Tone" } : one)) };
const settled = () => new Promise((done) => setTimeout(done, 0));

test("a change saved elsewhere while the tab was hidden is read when it shows again, so this tab's next save keeps it", async () => {
  const node = await open("3");
  shown(false);
  // Another device renames "Style" meanwhile.
  // Every view a test left open reads too: not once.
  vi.mocked(getPrompt).mockResolvedValue(renamed);
  shown(true);
  await vi.waitFor(() => expect(node.textContent).toContain("Tone"));
  node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]")[1].click();
  await vi.waitFor(() => expect(lastSaved()).toEqual([["", 0, true], ["Card", 1, false], ["Tone", 2, true]]));
});

test("the tab shown again reads nothing while a change is unsaved, on its way or being written; idle, it reads", async () => {
  const node = await open("3");
  const switches = () => node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]");
  vi.mocked(getPrompt).mockResolvedValue(renamed);
  // Unsaved: its save failed.
  vi.mocked(changePrompt).mockRejectedValueOnce(new Error("The server is gone."));
  switches()[2].click();
  await vi.waitFor(() => expect(node.textContent).toContain("The server is gone."));
  shown(true);
  await settled();
  expect(node.textContent).not.toContain("Tone");
  // On its way: its save not yet answered.
  let answer!: () => void;
  vi.mocked(changePrompt).mockImplementationOnce((id, name, saved) => new Promise((done) => (answer = () => done({ id, name, entries: saved, entries_on: 0, cards: 2 }))));
  switches()[1].click();
  await vi.waitFor(() => expect(changePrompt).toHaveBeenCalledTimes(2));
  shown(true);
  await settled();
  expect(node.textContent).not.toContain("Tone");
  answer();
  await settled();
  // Being written: a text field has the focus.
  node.querySelector<HTMLInputElement>("input:not([type=checkbox])")!.focus();
  shown(true);
  await settled();
  expect(node.textContent).not.toContain("Tone");
  (document.activeElement as HTMLElement).blur();
  shown(true);
  await vi.waitFor(() => expect(node.textContent).toContain("Tone"));
});

test("a reading begun before a save and answered after it never puts the old entries back", async () => {
  const node = await open("3");
  // Every view a test left open reads too: each is answered.
  const answers: ((one: PromptPreset) => void)[] = [];
  vi.mocked(getPrompt).mockImplementation(() => new Promise((done) => void answers.push(done)));
  shown(true);
  node.querySelectorAll<HTMLInputElement>(".entry-line input[type=checkbox]")[2].click();
  await vi.waitFor(() => expect(lastSaved()[2]).toEqual(["Style", 2, false]));
  await settled();
  for (const answer of answers) answer(presets[1]);
  await settled();
  expect(node.querySelector(".entry-off .entry-label")?.textContent).toBe("Style");
});

test("an entry deleted from its menu is said in the notice with Undo, which puts it back in its place", async () => {
  const toast = document.createElement("div");
  toast.id = "toast";
  document.body.replaceChildren(toast);
  history.replaceState(null, "", "#/library/prompts/3/2");
  const view = promptView("3");
  document.body.append(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(3));
  const named = (words: string) => [...document.querySelectorAll<HTMLElement>("button, [role=menuitem], li")].find((one) => one.ariaLabel === words || one.textContent === words)!;
  named("Entry menu").click();
  named("Delete entry").click();
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["", "Card"]));
  expect(toast.textContent).toContain("Style");
  const undo = toast.querySelector("button");
  expect(undo).not.toBeNull();
  undo!.click();
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["", "Card", "Style"]));
});

test("the only entry deleted from its menu is also said with Undo, which puts it back", async () => {
  const toast = document.createElement("div");
  toast.id = "toast";
  document.body.replaceChildren(toast);
  presets.push({ id: 4, name: "Lone", entries: [entries[2]], entries_on: 1, cards: 0 });
  history.replaceState(null, "", "#/library/prompts/4/0");
  const view = promptView("4");
  document.body.append(view.node);
  await vi.waitFor(() => expect(view.node.querySelectorAll(".entry-line").length).toBe(1));
  const named = (words: string) => [...document.querySelectorAll<HTMLElement>("button, [role=menuitem], li")].find((one) => one.ariaLabel === words || one.textContent === words)!;
  named("Entry menu").click();
  named("Delete entry").click();
  await vi.waitFor(() => expect(lastSaved()).toEqual([]));
  const undo = toast.querySelector("button");
  expect(undo).not.toBeNull();
  undo!.click();
  await vi.waitFor(() => expect(lastSaved().map((one) => one[0])).toEqual(["Style"]));
  presets.pop();
});
