// The lines under "Names for new characters" (milestone 231): "Send the name's tags to the AI" and "Names per reply"
// show while the switch is on, before "Excluded names"; each is saved with the account's change; a number outside
// 1 to 10, or none, is red with its range under it and not saved (design.md, A17).
import { beforeEach, expect, test, vi } from "vitest";
import { changeSettings, getImages, getSettings, listWrittenTools } from "../api/client";
import type { Settings } from "../api/generated/Settings";
import { toolsGroup } from "./tools";

vi.mock("../api/client", () => ({ changeSettings: vi.fn(), getImages: vi.fn(), getSettings: vi.fn(), listWrittenTools: vi.fn() }));
vi.mock("../account", () => ({ account: () => Promise.resolve({ local: false }) }));

const held = (names: boolean, names_per_reply = 3, send_tags = false) =>
  ({
    tools: { web: false, files: false, ask_writes: true, commands: false, ask_commands: true, pictures: false, ask_new_tools: true, app: false, dice: false, names, excluded_names: "", names_per_reply, send_tags, folder: null },
    coding: { team: "quick", workers: 1, audit: "never" },
  }) as unknown as Settings;

async function page(names: boolean) {
  vi.mocked(getSettings).mockResolvedValue(held(names));
  vi.mocked(getImages).mockResolvedValue(null);
  vi.mocked(listWrittenTools).mockResolvedValue([]);
  const part = toolsGroup(() => document.body, "ai");
  document.body.replaceChildren(part.node);
  const input = (label: string) => [...part.node.querySelectorAll("input")].find(({ ariaLabel }) => ariaLabel === label) ?? null;
  const labels = () => [...part.node.querySelectorAll(".item-label")].map(({ textContent }) => textContent);
  await vi.waitFor(() => expect(input("Dice")).not.toBeNull());
  return { part, input, labels };
}

beforeEach(() => void vi.mocked(changeSettings).mockReset());

test("the tags switch and the names per reply show only while names are given, in their order", async () => {
  const { input, labels } = await page(false);
  expect(input("Send the name's tags to the AI")).toBeNull();
  expect(input("Names per reply")).toBeNull();
  vi.mocked(changeSettings).mockResolvedValueOnce(held(true));
  input("Names for new characters")!.click();
  await vi.waitFor(() => expect(input("Names per reply")).not.toBeNull());
  const names = labels().indexOf("Names for new characters");
  expect(labels().slice(names, names + 4)).toEqual(["Names for new characters", "Send the name's tags to the AI", "Names per reply", "Excluded names"]);
  expect(input("Send the name's tags to the AI")!.checked).toBe(false);
  expect(input("Names per reply")!.value).toBe("3");
  vi.mocked(changeSettings).mockResolvedValueOnce(held(false));
  await vi.waitFor(() => expect(input("Names for new characters")!.disabled).toBe(false));
  input("Names for new characters")!.click();
  await vi.waitFor(() => expect(input("Names per reply")).toBeNull());
  expect(input("Send the name's tags to the AI")).toBeNull();
});

test("the tags switch and the names per reply are saved with the account's change", async () => {
  const { input } = await page(true);
  vi.mocked(changeSettings).mockResolvedValueOnce(held(true, 3, true));
  input("Send the name's tags to the AI")!.click();
  await vi.waitFor(() => expect(input("Send the name's tags to the AI")!.checked).toBe(true));
  expect(changeSettings).toHaveBeenLastCalledWith({ tools: { send_tags: true } });
  const field = input("Names per reply")!;
  vi.mocked(changeSettings).mockResolvedValueOnce(held(true, 5, true));
  field.focus();
  field.value = "5";
  field.blur();
  await vi.waitFor(() => expect(changeSettings).toHaveBeenLastCalledWith({ tools: { names_per_reply: "5" } }));
});

test("a number outside 1 to 10, or none, shows the range in red under the field and saves nothing", async () => {
  const { input } = await page(true);
  const field = input("Names per reply")!;
  const said = () => field.parentElement!.querySelector<HTMLElement>(":scope > p.hint");
  for (const typed of ["12", "0", ""]) {
    field.focus();
    field.value = typed;
    field.dispatchEvent(new Event("input"));
    field.dispatchEvent(new Event("change"));
    field.blur();
    await new Promise((done) => setTimeout(done, 0));
    expect([typed, field.classList.contains("wrong"), said()?.hidden, said()?.textContent, field.value]).toEqual([typed, true, false, "From 1 to 10", typed]);
  }
  expect(changeSettings).not.toHaveBeenCalled();
  field.value = "4";
  field.dispatchEvent(new Event("input"));
  field.dispatchEvent(new Event("change"));
  expect([field.classList.contains("wrong"), said()?.hidden]).toEqual([false, true]);
});
