// "Lorebook settings" (./lorebook-dialog.ts): a scan depth or token limit below 0, or no number, is red with its
// range under its field in the app's words, never the browser's message, and nothing is saved (design.md, A17).
import { beforeEach, expect, test, vi } from "vitest";
import { useLanguage } from "../language/language";
import { aboutDialog } from "./lorebook-dialog";

beforeEach(() => {
  useLanguage("en");
  HTMLDialogElement.prototype.showModal = vi.fn();
  document.body.replaceChildren();
});

test("a scan depth or token limit below 0, or no number, shows its range in red and saves nothing; a right one saves", async () => {
  const save = vi.fn(async () => {});
  aboutDialog(document.body, "Lorebook settings", "Lore", "", save, { scan_depth: 4, token_budget: 300 });
  const send = document.querySelector<HTMLButtonElement>("button[type=submit]")!;
  for (const id of ["lorebook-scan-depth", "lorebook-token-budget"]) {
    const field = document.getElementById(id) as HTMLInputElement;
    const said = () => field.parentElement!.querySelector(":scope > p.meta")!;
    for (const typed of ["-1", "2.5"]) {
      field.value = typed;
      field.dispatchEvent(new Event("input"));
      send.click();
      await new Promise((done) => setTimeout(done, 0));
      expect([id, typed, field.classList.contains("wrong"), said().textContent]).toEqual([id, typed, true, "A whole number from 0"]);
    }
    field.value = "6";
    field.dispatchEvent(new Event("input"));
    field.dispatchEvent(new Event("change"));
    expect(field.classList.contains("wrong")).toBe(false);
  }
  expect(save).not.toHaveBeenCalled();
  send.click();
  await vi.waitFor(() => expect(save).toHaveBeenCalledWith("Lore", "", expect.anything(), { scan_depth: 6, token_budget: 6 }));
});
