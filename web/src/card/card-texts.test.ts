// What card-texts.ts decides alone: a text written where it stands, and what its tools, Translate from and mode tag
// act on, is the part it was drawn for, found by its block, though the card read anew meanwhile has the parts in
// other places. Saving is a stand-in that writes the change into the card held (`save` of card-page.ts).
import { expect, test, vi } from "vitest";
import type { CardEdit } from "../api/generated/CardEdit";
import type { EditText } from "../api/generated/EditText";
import { useLanguage } from "../language/language";
import type { Card } from "./card-page";
import type { Source } from "./card-block";
import { firstMessage, reading } from "./card-texts";
import { places } from "./card-tools";

const specs: { label: string; under?: unknown; read: () => string; at?: string; source?: () => Source | null; head?: unknown[]; write: (card: CardEdit, text: string) => void }[] = [];
vi.mock("./card-block", async (original) => ({
  ...(await original<typeof import("./card-block")>()),
  textBlock: (_page: unknown, spec: (typeof specs)[number]) => (specs.push(spec), document.createElement("section")),
}));
vi.mock("./card-page", async (original) => ({
  ...(await original<typeof import("./card-page")>()),
  save: async (c: Card, change: (card: CardEdit) => void) => (change(c.edit), true),
}));

const part = (reference: string, text: string): EditText => ({ reference, text, modes: [] });
const person = (greetings: EditText[], description: EditText[]) =>
  ({ greetings, group_greetings: [], depth_prompts: [], description, personality: [], scenario: [], example_dialogue: [], system_prompt: [], post_history: [], creator_notes: "", talkativeness: 0.5 }) as never;

test("a text left after another window took away a part before it is saved into its own part, not the one now in its place", () => {
  useLanguage("en");
  const one = person([part("greeting.a", "A"), part("greeting.b", "B"), part("greeting.c", "C")], [part("description.a", "D1"), part("description.b", "D2")]);
  const c = { edit: { characters: [one], modes: [] }, greetingAt: 1, adding: false, page: {}, typed: null, id: 1, given: 1, language: null, original: null, detail: null, mode: null, more: true } as unknown as Card;
  firstMessage(c, one);
  reading(c, one, false);
  const [greeting, , second] = specs;
  // Another window deleted the first greeting and the first description.
  const now = { characters: [person([part("greeting.b", "B"), part("greeting.c", "C")], [part("description.b", "D2")])] } as unknown as CardEdit;
  greeting.write(now, "typed");
  second.write(now, "written");
  expect(now.characters[0].greetings.map((one) => one.text)).toEqual(["typed", "C"]);
  expect(now.characters[0].description.map((one) => one.text)).toEqual(["written"]);
  // A part deleted elsewhere is saved as a new one.
  const gone = { characters: [person([part("greeting.c", "C")], [])] } as unknown as CardEdit;
  greeting.write(gone, "kept");
  expect(gone.characters[0].greetings).toEqual([part("greeting.c", "C"), { reference: null, text: "kept" }]);
});

test("First message written twice before the page is drawn anew saves into the greeting the first save made, not a second one", () => {
  useLanguage("en");
  specs.length = 0;
  const one: { greetings: EditText[] } = person([], []);
  const c = { edit: { characters: [one], modes: [] }, greetingAt: 0, adding: false, page: {}, typed: null, id: 1, given: 1, language: null, original: null, detail: null, mode: null, more: false } as unknown as Card;
  firstMessage(c, one as never);
  const [greeting] = specs;
  const first = { characters: [person([], [])] } as unknown as CardEdit;
  greeting.write(first, "hello");
  expect(first.characters[0].greetings).toEqual([{ reference: null, text: "hello" }]);
  // The save is read back into the card; the page, with a field in use, is not drawn anew.
  one.greetings.push(part("greeting.new", "hello"));
  const second = { characters: [person([part("greeting.new", "hello")], [])] } as unknown as CardEdit;
  greeting.write(second, "hello again");
  expect(second.characters[0].greetings.map((part) => part.text)).toEqual(["hello again"]);
  // One that another window made meanwhile at that place, unseen here, is not written over.
  const other = { characters: [person([part("greeting.other", "theirs")], [])] } as unknown as CardEdit;
  one.greetings.length = 0;
  greeting.write(other, "mine");
  expect(other.characters[0].greetings.map((part) => part.text)).toEqual(["theirs", "mine"]);
});

test("the whole card's tools, Translate from and the mode tag find a text by its block after another window took away a part before it", async () => {
  useLanguage("en");
  specs.length = 0;
  const modes = ["Chat", "Story"];
  /** A character's greetings, group greetings and descriptions; a part's reference is its kind, its letter of
   * `letters` and its language `of` ("" or "-de"). */
  const texts = (of: string, letters: string, [greetings, groups, descriptions]: string[][]) => {
    const parts = (kind: string, words: string[]) => words.map((text, at) => part(`${kind}.${letters[at]}${of}`, text));
    return { ...(person(parts("greeting", greetings!), parts("description", descriptions!)) as object), group_greetings: parts("group", groups!) } as never;
  };
  const translated = texts("-de", "ab", [["Hallo", "Tschüss"], ["GA", "GB"], ["D1", "D2"]]);
  const first = texts("", "ab", [["Hello", "Bye"], ["EA", "EB"], ["E1", "E2"]]);
  const languages = [{ code: "en", name: "English" }, { code: "de", name: "German" }];
  const c = { edit: { characters: [translated], modes, languages }, original: { characters: [first], modes }, greetingAt: 1, adding: false, page: {}, typed: null, id: 1, given: 1, language: "de", detail: null, mode: "Chat", more: true, queue: Promise.resolve(), render: () => undefined } as unknown as Card;
  firstMessage(c, translated);
  reading(c, translated, true);
  const drawn = ["Tschüss", "GB", "D2"].map((text) => specs.find((spec) => spec.read() === text)!);
  // Another window deleted the first greeting, group greeting and description; the card is read anew, the page
  // not drawn anew yet.
  c.edit = { characters: [texts("-de", "b", [["Tschüss"], ["GB"], ["D2"]])], modes, languages } as unknown as CardEdit;
  c.original = { characters: [texts("", "b", [["Bye"], ["EB"], ["E2"]])], modes } as unknown as CardEdit;
  expect(drawn.map((spec) => spec.source?.()?.text)).toEqual(["Bye", "EB", "E2"]);
  for (const [spec, kind, text] of [[drawn[0], "greetings", "Tschüss"], [drawn[1], "group_greetings", "GB"], [drawn[2], "description", "D2"]] as const) {
    const tool = places(c, true).find((one) => one.at === spec.at);
    expect(tool?.read(c.edit)).toBe(text);
    tool?.write(c.edit, "changed");
    expect(c.edit.characters[0][kind].map((one) => one.text)).toEqual(["changed"]);
  }
  // The description's mode tag sets the modes of its own part.
  const tag = drawn[2].head?.[0] as HTMLElement;
  [...tag.querySelectorAll<HTMLElement>("[role=menuitem], [role=menuitemradio], button")].find((one) => one.textContent?.includes("Story only"))!.click();
  await vi.waitFor(() => expect(c.edit.characters[0].description[0]?.modes).toEqual(["Story"]));
});

test("First message has the button that starts a chat with it, but not where the chat is already beside it", () => {
  useLanguage("en");
  const one = person([part("greeting.a", "Hello")], []);
  const c = { edit: { characters: [one], modes: [] }, greetingAt: 0, adding: false, page: {}, typed: null, id: 1, given: 1, language: null, original: null, detail: { characters: [one] }, mode: null, more: false } as unknown as Card;
  specs.length = 0;
  firstMessage(c, one);
  firstMessage(c, one, false);
  expect(specs.map((spec) => !!spec.under)).toEqual([true, false]);
});
