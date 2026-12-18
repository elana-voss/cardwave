import type { APIRequestContext, Page } from "@playwright/test";
import { expect, promptEntry, test } from "../test";
import { prompts } from "../stored";

// A prompt open in two windows (milestone 247, piece D): each entry is saved by its ID, so two windows changing
// different entries keep each other's changes, and a move or a delete in one leaves the other's edit. The second
// window holds its text in the field (not yet saved) while the first one saves, which is when a save of the whole
// list would have written the first window's old entries over the other's change. The prompt is made by the file,
// by the import; what was saved is asked of the server (`prompts`), as 76-prompts does.

/** A SillyTavern preset with three texts of its own. */
const PRESET = JSON.stringify({
  prompts: [
    { identifier: "chatHistory", name: "Chat History", marker: true },
    { identifier: "aaa", name: "Rules", role: "system", content: "Stay in the scene." },
    { identifier: "bbb", name: "Ask", role: "user", content: "Go on." },
    { identifier: "ccc", name: "Reply", role: "assistant", content: "Understood." },
  ],
  prompt_order: [
    {
      character_id: 100000,
      order: [
        { identifier: "aaa", enabled: true },
        { identifier: "bbb", enabled: true },
        { identifier: "ccc", enabled: true },
        { identifier: "chatHistory", enabled: true },
      ],
    },
  ],
});

const OWN = ["Rules", "Ask", "Reply"];

/** Imports the preset as `name` and answers its number. */
async function made(request: APIRequestContext, name: string): Promise<number> {
  const sent = await request.post("/api/prompt-presets/import", { data: { files: [{ name: `${name}.json`, text: PRESET }] } });
  expect(sent.status(), await sent.text()).toBe(200);
  const one = (await prompts(request)).find((each) => each.name === name);
  expect(one?.id).toBeTruthy();
  return one!.id!;
}

/** The stored entries of the prompt `id` of the file's own three, as "name: text" or "name (off)", in order. */
async function stored(request: APIRequestContext, id: number): Promise<string[]> {
  const one = (await prompts(request)).find((each) => each.id === id)!;
  return one.entries.filter((entry) => OWN.includes(entry.name)).map((entry) => `${entry.name}${entry.on ? "" : " (off)"}: ${entry.text}`);
}

/** The text box of the entry open, once the entry `name` is open. */
async function open(page: Page, name: string) {
  await promptEntry(page, name).click();
  await expect(page.locator(".entry-form h2.entry-name").getByRole("textbox", { name: "Entry name" })).toHaveValue(name);
  const box = page.getByRole("textbox", { name: "Text" });
  await expect(box).toBeVisible();
  return box;
}

test("two windows writing the texts of two entries keep both, the second window holding its text while the first saves", async ({ page, context, request }) => {
  const id = await made(request, "Two texts");
  const other = await context.newPage();
  await page.goto(`/#/library/prompts/${id}`);
  await other.goto(`/#/library/prompts/${id}`);
  const first = await open(page, "Rules");
  const second = await open(other, "Ask");

  // The second window holds its text unsaved; the first saves its own.
  await second.fill("Go on, quickly.");
  await first.fill("Stay calm.");
  await first.press("Escape");
  await expect.poll(() => stored(request, id)).toEqual(["Rules: Stay calm.", "Ask: Go on.", "Reply: Understood."]);
  // The second window leaves its field, and its own change is saved with the first one's kept.
  await second.press("Escape");
  await expect.poll(() => stored(request, id)).toEqual(["Rules: Stay calm.", "Ask: Go on, quickly.", "Reply: Understood."]);

  // Each window shows both: the first reads the other's entry, the second its own after the reread.
  await expect(await open(page, "Ask")).toHaveValue("Go on, quickly.");
  await expect(await open(other, "Rules")).toHaveValue("Stay calm.");
  // A fresh window reads the same from the server.
  await page.reload();
  await expect(await open(page, "Rules")).toHaveValue("Stay calm.");
  await expect(await open(page, "Ask")).toHaveValue("Go on, quickly.");
  await other.close();
});

test("an entry moved or deleted in one window keeps the other window's change to another entry", async ({ page, context, request }) => {
  const id = await made(request, "Moved and deleted");
  const other = await context.newPage();
  await page.goto(`/#/library/prompts/${id}`);
  await other.goto(`/#/library/prompts/${id}`);
  await expect(promptEntry(other, "Reply")).toBeVisible();
  const second = await open(other, "Reply");

  // The other window holds a text of Reply while this one moves Rules down by Alt+Down.
  await second.fill("Understood, captain.");
  await promptEntry(page, "Rules").focus();
  await page.keyboard.press("Alt+ArrowDown");
  await expect.poll(() => stored(request, id)).toEqual(["Ask: Go on.", "Rules: Stay in the scene.", "Reply: Understood."]);
  await second.press("Escape");
  await expect.poll(() => stored(request, id)).toEqual(["Ask: Go on.", "Rules: Stay in the scene.", "Reply: Understood, captain."]);

  // An entry deleted in one window while the other switches another off.
  await expect(promptEntry(other, "Ask")).toBeVisible();
  await open(page, "Rules");
  await other.getByRole("switch", { name: "Ask", exact: true }).click();
  await expect.poll(() => stored(request, id)).toEqual(["Ask (off): Go on.", "Rules: Stay in the scene.", "Reply: Understood, captain."]);
  await page.getByRole("button", { name: "Entry menu" }).click();
  await page.getByRole("menuitem", { name: "Delete entry" }).click();
  await expect.poll(() => stored(request, id)).toEqual(["Ask (off): Go on.", "Reply: Understood, captain."]);
  await expect(promptEntry(other, "Rules")).toHaveCount(0);
  await expect(other.getByRole("switch", { name: "Ask", exact: true })).not.toBeChecked();
  await other.close();
});
