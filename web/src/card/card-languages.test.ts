// The card menu's translation (./card-languages.ts): one that failed keeps its finished texts for the next Translate into the same language at the same version.
import { expect, test, vi } from "vitest";
import { rewrite } from "../api/client";
import type { CardEdit } from "../api/generated/CardEdit";
import { translate } from "./card-languages";
import type { Card } from "./card-page";

vi.mock("../api/client", () => ({ rewrite: vi.fn(), translateLore: vi.fn(async () => []), getSettings: vi.fn(), listLanguages: vi.fn(), keepTranslation: vi.fn() }));
vi.mock("./card-page", () => ({ textKinds: () => [], after: vi.fn(), languageKey: vi.fn(), load: vi.fn() }));
vi.mock("./modes", () => ({ groupGreetingName: () => "", noteName: () => "" }));

const edit = (version: number) =>
  ({ version, title: "", title_translates: false, languages: [], characters: [{ greetings: [{ text: "one", reference: "a" }, { text: "two", reference: "b" }], depth_prompts: [], group_greetings: [], creator_notes: "" }] }) as unknown as CardEdit;
const card = (version: number) => ({ id: 1, edit: edit(version), original: null, language: null, lorebooks: [], translating: null, render: () => {}, notice: document.createElement("div") }) as unknown as Card;
const german = { code: "de", name: "German" };

test("a translation that failed keeps its finished texts for the next one into the same language at the same version only", async () => {
  const c = card(4);
  vi.mocked(rewrite).mockReset().mockImplementation(async ({ text }) => {
    if (text === "two" && vi.mocked(rewrite).mock.calls.length === 2) throw new Error("down");
    return { text: `${text} (de)` } as Awaited<ReturnType<typeof rewrite>>;
  });
  await translate(c, german, false);
  expect(c.translating).toBeNull();
  await translate(c, german, false);
  expect(vi.mocked(rewrite).mock.calls.map(([asked]) => asked.text)).toEqual(["one", "two", "two"]);
  expect(c.translating?.done).toBe(true);
  // Another language, or another version, asks for every text, though one was translated before the failure.
  const failsOnTwo = () =>
    vi.mocked(rewrite).mockReset().mockImplementation(async ({ text }) => {
      if (text === "two" && vi.mocked(rewrite).mock.calls.length === 2) throw new Error("down");
      return { text: `${text} (x)` } as Awaited<ReturnType<typeof rewrite>>;
    });
  const asked = () => vi.mocked(rewrite).mock.calls.map(([call]) => call.text);
  const d = card(4);
  failsOnTwo();
  await translate(d, german, false);
  await translate(d, { code: "fr", name: "French" }, false);
  expect(asked()).toEqual(["one", "two", "one", "two"]);
  const e = card(4);
  failsOnTwo();
  await translate(e, german, false);
  e.edit = edit(5);
  await translate(e, german, false);
  expect(asked()).toEqual(["one", "two", "one", "two"]);
});
