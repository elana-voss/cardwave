// "Excluded names" under "Names for new characters": the line shows while the switch is on, and its text is saved on
// leaving the field; another switch pressed right after and the settings read anew before the save is answered take
// nothing of it.
import { expect, test, vi } from "vitest";
import { changeSettings, getImages, getSettings, listWrittenTools } from "../api/client";
import type { Settings } from "../api/generated/Settings";
import { toolsGroup } from "./tools";

vi.mock("../api/client", () => ({ changeSettings: vi.fn(), getImages: vi.fn(), getSettings: vi.fn(), listWrittenTools: vi.fn() }));
vi.mock("../account", () => ({ account: () => Promise.resolve({ local: false }) }));

const held = (names: boolean, excluded_names: string, dice = false) =>
  ({ tools: { web: false, files: false, ask_writes: true, commands: false, ask_commands: true, pictures: false, ask_new_tools: true, app: false, dice, names, excluded_names, folder: null }, coding: { team: "quick", workers: 1, audit: "never" } }) as unknown as Settings;

async function page(names: boolean, excluded: string) {
  vi.mocked(getSettings).mockResolvedValue(held(names, excluded));
  vi.mocked(getImages).mockResolvedValue(null);
  vi.mocked(listWrittenTools).mockResolvedValue([]);
  const part = toolsGroup(() => document.body, "ai");
  document.body.replaceChildren(part.node);
  const field = () => part.node.querySelector("textarea");
  const toggle = (label: string) => [...part.node.querySelectorAll("input")].find(({ ariaLabel }) => ariaLabel === label)!;
  await vi.waitFor(() => expect(toggle("Dice")).toBeDefined());
  return { part, field, toggle };
}

test("the line of the excluded names shows only while names are given", async () => {
  const { field, toggle } = await page(false, "");
  expect(field()).toBeNull();
  vi.mocked(changeSettings).mockResolvedValueOnce(held(true, ""));
  toggle("Names for new characters").click();
  await vi.waitFor(() => expect(field()).not.toBeNull());
  vi.mocked(changeSettings).mockResolvedValueOnce(held(false, ""));
  await vi.waitFor(() => expect(toggle("Names for new characters").disabled).toBe(false));
  toggle("Names for new characters").click();
  await vi.waitFor(() => expect(field()).toBeNull());
});

test("typed names outlive a switch pressed right after and a reading, and are saved on leaving the field", async () => {
  vi.mocked(changeSettings).mockReset();
  const { part, field, toggle } = await page(true, "Leo");
  expect(field()!.value).toBe("Leo");
  const typedInto = field()!;
  typedInto.focus();
  typedInto.value = "Leo, Chloe";
  part.read();
  await new Promise((done) => setTimeout(done));
  expect(field()).toBe(typedInto);
  expect(document.activeElement).toBe(typedInto);
  expect(typedInto.value).toBe("Leo, Chloe");
  let answer: (settings: Settings) => void = () => {};
  vi.mocked(changeSettings).mockImplementation((to) =>
    to.tools?.excluded_names === undefined ? Promise.resolve(held(true, "Leo", true)) : new Promise((done) => (answer = done)),
  );
  typedInto.blur();
  toggle("Dice").click();
  part.read();
  await vi.waitFor(() => expect(toggle("Dice").disabled).toBe(false));
  expect(field()!.value).toBe("Leo, Chloe");
  answer(held(true, "Leo, Chloe", true));
  await new Promise((done) => setTimeout(done));
  expect(field()!.value).toBe("Leo, Chloe");
  expect(vi.mocked(changeSettings).mock.calls.filter(([to]) => to.tools?.excluded_names !== undefined)).toEqual([[{ tools: { excluded_names: "Leo, Chloe" } }]]);
});

test("a name typed is saved as the page is left", async () => {
  vi.mocked(changeSettings).mockReset();
  vi.mocked(changeSettings).mockResolvedValue(held(true, "Tiffany"));
  const { part, field } = await page(true, "");
  field()!.value = "Tiffany";
  part.left();
  await vi.waitFor(() => expect(changeSettings).toHaveBeenCalledWith({ tools: { excluded_names: "Tiffany" } }));
});
