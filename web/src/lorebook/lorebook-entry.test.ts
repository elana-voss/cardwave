// What lorebook-entry.ts decides alone, with another window changing the entry while its column is in use: a list of
// words is saved as the change made to it, onto the list as read at the save; an own save leaves another window's
// change to be shown; and the column is not drawn anew while a text's own tools are in use.
//
// `book` is an editor of one entry, whose server (`changeEntry`, `reload`) holds `served`; `elsewhere` changes it
// as another window would, the editor reading it anew without drawing the column, as views/lorebook.ts does then.
import { afterEach, expect, test, vi } from "vitest";
import { changeEntry } from "../api/client";
import type { EditEntry } from "../api/generated/EditEntry";
import type { EntryChange } from "../api/generated/EntryChange";
import { useLanguage } from "../language/language";
import { current, drawEntry, drawIfChanged, type Book } from "./lorebook-entry";

vi.mock("../api/client", () => ({ changeEntry: vi.fn(), getUnsaved: vi.fn(async () => null) }));

afterEach(() => document.body.replaceChildren());

const entry = (of: Partial<EditEntry>): EditEntry => ({
  reference: "lore.one",
  label: "One",
  name: "One",
  trigger: "keyword",
  keywords: [],
  content: "",
  enabled: true,
  at_depth: false,
  depth: 4,
  order: 100,
  secondary: ["old"],
  logic: "and_any",
  probability: 100,
  scan_depth: 0,
  case_sensitive: false,
  whole_words: false,
  known_by: { names: ["Ann"], tags: [], exclude: false },
  ...of,
});

function book(): { b: Book; elsewhere: (change: Partial<EditEntry>) => void } {
  useLanguage("en");
  let served = entry({});
  const read = () => ({ id: 1, entries: [structuredClone(served)], blank: entry({ reference: "" }) }) as never;
  vi.mocked(changeEntry).mockReset().mockImplementation(async (_of, _reference, change: EntryChange) => (served = { ...served, ...change } as EditEntry));
  const b = { of: { library: 1 }, base: "#/library/lorebooks/1", at: "lore.one", book: read(), characters: null, more: false, drawn: undefined, queue: Promise.resolve(), leaving: new AbortController(), proposed: new Map(), notice: document.createElement("div"), bar: document.createElement("div"), column: document.createElement("section") } as unknown as Book;
  b.reload = async () => void (b.book = read());
  b.attempt = async (step) => (await step(), true);
  document.body.append(b.column);
  const elsewhere = (change: Partial<EditEntry>) => {
    served = { ...served, ...change };
    b.book = read();
  };
  return { b, elsewhere };
}

const type = (field: HTMLInputElement, word: string) => {
  field.value = word;
  field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
};

test("a keyword or name added or taken away is saved onto the list as read at its save, another window's kept", async () => {
  const { b, elsewhere } = book();
  drawEntry(b);
  const [keywords, secondary, known] = b.column.querySelectorAll<HTMLInputElement>("input[id^=keys-]");
  keywords.focus();
  elsewhere({ keywords: ["dragon"], secondary: ["old", "moon"], known_by: { names: ["Ann", "Mira"], tags: [], exclude: false } });
  type(keywords, "castle");
  secondary.closest(".fld")!.querySelector<HTMLButtonElement>(".key-off")!.click();
  known.closest(".fld")!.querySelector<HTMLButtonElement>(".key-off")!.click();
  await b.queue;
  expect(vi.mocked(changeEntry).mock.calls.map(([, , change]) => change)).toEqual([{ keywords: ["dragon", "castle"] }, { secondary: ["moon"] }, { known_by: ["Mira"] }]);
});

/** The field of "Order", by its label. */
const order = (b: Book) => document.getElementById([...b.column.querySelectorAll("label")].find((label) => label.textContent === "Order")!.htmlFor) as HTMLInputElement;

test("an own save keeps what it saved, and another window's change meanwhile shows in place, the field written in kept", async () => {
  const { b, elsewhere } = book();
  drawEntry(b);
  const keywords = b.column.querySelector<HTMLInputElement>("input[id^=keys-]")!;
  keywords.focus();
  elsewhere({ order: 5 });
  const always = [...b.column.querySelectorAll("button")].find((button) => button.textContent === "Always")!;
  always.click();
  await drawIfChanged(b);
  expect([always.ariaPressed, current(b)?.trigger, order(b).value, document.activeElement === keywords]).toEqual(["true", "always", "5", true]);
});

test("a reread while a field is written in leaves the field, its words and its focus, the rest shown anew in place", async () => {
  const { b, elsewhere } = book();
  drawEntry(b);
  const keywords = b.column.querySelector<HTMLInputElement>("input[id^=keys-]")!;
  keywords.focus();
  keywords.value = "cas";
  elsewhere({ order: 5, keywords: ["dragon"] });
  await drawIfChanged(b);
  const pills = [...keywords.closest(".fld")!.querySelectorAll(".key")].map((pill) => pill.textContent);
  expect([keywords.isConnected, document.activeElement === keywords, keywords.value, order(b).value, pills]).toEqual([true, true, "cas", "5", ["dragon"]]);
});

test("a reread while the entry's menu is open leaves it open", async () => {
  const { b, elsewhere } = book();
  drawEntry(b);
  [...b.column.querySelectorAll("button")].find((button) => button.ariaLabel === "Entry menu")!.click();
  const open = b.column.querySelector("[role=menu]:not([hidden])")!;
  elsewhere({ order: 5 });
  await drawIfChanged(b);
  expect([open.isConnected, (open as HTMLElement).hidden, order(b).value]).toEqual([true, false, "5"]);
});

test("a reread while Content's own tools are in use leaves them, the rest shown anew in place", async () => {
  const { b, elsewhere } = book();
  drawEntry(b);
  const section = b.column.querySelector(".tb")!;
  section.classList.add("is-open");
  elsewhere({ order: 5 });
  await drawIfChanged(b);
  expect([section.isConnected, section.classList.contains("is-open"), order(b).value]).toEqual([true, true, "5"]);
});

test("a reread while the AI's change waits for Keep or Undo leaves them where they are", async () => {
  const { b, elsewhere } = book();
  b.redraw = () => drawEntry(b);
  b.proposed.set("lore.one", { said: "Grammar fixed", made: "edited", text: { reference: "lore.one", text: "Words.", keywords: [], secondary_keywords: ["old"] } });
  drawEntry(b);
  const keep = b.column.querySelector<HTMLButtonElement>(".lore-change .btn-primary")!;
  elsewhere({ order: 5 });
  await drawIfChanged(b);
  expect([keep.isConnected, order(b).value]).toEqual([true, "5"]);
});
