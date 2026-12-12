// The card's translation loop: a run started again after a stop asks only for the texts not yet translated.
import { expect, test, vi } from "vitest";
import { rewrite, translateLore } from "../api/client";
import { startRun, translateAll, type Pair } from "./translate-texts";

vi.mock("../api/client", () => ({ rewrite: vi.fn(), translateLore: vi.fn(async () => []) }));
vi.mock("./card-page", () => ({ textKinds: () => [] }));
vi.mock("./modes", () => ({ groupGreetingName: () => "", noteName: () => "" }));

const pair = (text: string): Pair => ({ label: text, reference: text, text, translated: null });

test("a stopped translation started again asks only for the texts not yet translated", async () => {
  const language = { code: "de", name: "German" };
  const pairs = [pair("one"), pair("two")];
  const first = startRun(language, pairs, false);
  vi.mocked(rewrite).mockImplementation(async ({ text }) => {
    // Stop pressed while the second text is asked for.
    if (vi.mocked(rewrite).mock.calls.length === 2) {
      first.stop.abort();
      throw new DOMException("stopped", "AbortError");
    }
    return { text: `${text} (de)` } as Awaited<ReturnType<typeof rewrite>>;
  });
  await expect(translateAll(1, first, () => {})).rejects.toThrow("stopped");
  expect(pairs.map((one) => one.translated)).toEqual(["one (de)", null]);
  const again = startRun(language, pairs, true);
  await translateAll(1, again, () => {});
  expect(vi.mocked(rewrite).mock.calls.map(([asked]) => asked.text)).toEqual(["one", "two", "two"]);
  expect(pairs.map((one) => one.translated)).toEqual(["one (de)", "two (de)"]);
  expect(translateLore).toHaveBeenCalledOnce();
  expect(again.done).toBe(true);
});
