import type { APIRequestContext, Page } from "@playwright/test";
import { button, chatPanel, expect, linesOf, pickFrom, promptEntry, promptLine, test } from "../test";
import { chatWith, prompts } from "../stored";
import { cardFile } from "../card";

// The library's tab "Prompts" (milestone 229c): SillyTavern presets imported several at once with one refused,
// one looked through and edited in its editor (an entry switched off and moved, a text entry added, edited and
// deleted, each saved at once, its earlier text restored), "New prompt", Default duplicated, a prompt deleted and
// taken back by Undo, a card given its prompt on its page, the chat's side panel choosing one or Default,
// and Settings › Advanced without the old group.
//
// One database for the file, the tests in order: the import makes "Story", which the later tests use. What was
// saved is asked of the server (`prompts`), as the editor saves each change without a button; the switch of an
// entry is named by the entry's name. No test asks a model provider: no provider is stored.
test.describe.configure({ mode: "serial" });

/** A SillyTavern chat completion preset in shape: the chat's messages, three texts of its own, one off. */
const STORY = JSON.stringify({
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
        { identifier: "chatHistory", enabled: true },
        { identifier: "ccc", enabled: false },
      ],
    },
  ],
});

const named = async (request: APIRequestContext, name: string) => (await prompts(request)).find((one) => one.name === name);
/** The names of a prompt's text entries of its own, in order, and which are on. */
const texts = async (request: APIRequestContext, name: string) =>
  ((await named(request, name))?.entries ?? []).filter((entry) => ["Rules", "Ask", "Reply", "Weather"].includes(entry.name)).map((entry) => `${entry.name}${entry.on ? "" : " (off)"}`);

const editorOf = async (page: Page, name: string) => page.goto(`/#/library/prompts/${(await named(page.request, name))!.id ?? "default"}`);

test("several SillyTavern files import at once, and the one that is no preset is refused", async ({ page }) => {
  await page.goto("/#/library/prompts");
  await expect(page.getByText("Import SillyTavern presets, a JSON file each", { exact: false })).toBeVisible();
  await page.setInputFiles("input[type=file]", [
    { name: "Story.json", mimeType: "application/json", buffer: Buffer.from(STORY) },
    { name: "notes.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ temperature: 1 })) },
  ]);
  const importing = page.getByRole("status", { name: "Import" });
  await expect(importing.locator(".import-name")).toHaveText(["Story", "notes.json"]);
  await expect(importing.getByText("Not a SillyTavern preset")).toBeVisible();
  // Board PresetsImport's head, and each reason whole without "Why?".
  await expect(importing.getByText("2 prompts: 1 imported, 1 failed", { exact: true })).toBeVisible();
  await expect(importing.getByRole("button", { name: "Why?" })).toHaveCount(0);
  await expect(promptLine(page, "Story")).toContainText("entries on");
  expect((await prompts(page.request)).map((one) => one.name)).toEqual(["", "Story"]);
});

test("a prompt is looked through and edited: an entry off, one moved, a text entry added, edited and deleted", async ({ page }) => {
  await editorOf(page, "Story");
  await expect(promptEntry(page, "Rules")).toBeVisible();
  // Switched off.
  await page.getByRole("switch", { name: "Ask", exact: true }).click();
  await expect.poll(() => texts(page.request, "Story")).toEqual(["Rules", "Ask (off)", "Reply (off)"]);
  // Moved down by its menu, and back up by Alt+Up.
  await promptEntry(page, "Rules").click();
  await page.getByRole("button", { name: "Entry menu" }).click();
  await page.getByRole("menuitem", { name: "Move down" }).click();
  await expect.poll(() => texts(page.request, "Story")).toEqual(["Ask (off)", "Rules", "Reply (off)"]);
  await promptEntry(page, "Rules").focus();
  await page.keyboard.press("Alt+ArrowUp");
  await expect.poll(() => texts(page.request, "Story")).toEqual(["Rules", "Ask (off)", "Reply (off)"]);
  // A text entry of its own: added, named, its text written, then deleted.
  await button(page, "New entry").click();
  const name = page.getByLabel("Entry name", { exact: true });
  // The entry is added by the server and opens when its answer comes: until then the field is the open entry's.
  await expect(name).toHaveValue("New entry");
  await name.fill("Weather");
  await name.press("Enter");
  await expect(page.locator(".entry-form h2.entry-name").getByRole("textbox", { name: "Entry name" })).toHaveValue("Weather");
  // The text is written where it stands, as a card's.
  await page.getByRole("region", { name: "Text" }).locator(".tb-body").click();
  await page.getByRole("textbox", { name: "Text" }).fill("It rains all day.");
  await page.getByRole("textbox", { name: "Text" }).press("Escape");
  const weather = async () => (await named(page.request, "Story"))?.entries.find((one) => one.name === "Weather")?.text;
  await expect.poll(weather).toBe("It rains all day.");
  // Written anew, then its earlier version restored, as a card's text.
  await page.getByRole("region", { name: "Text" }).locator(".tb-body").click();
  await page.getByRole("textbox", { name: "Text" }).fill("It snows.");
  await page.getByRole("textbox", { name: "Text" }).press("Escape");
  await expect.poll(weather).toBe("It snows.");
  await expect(page.getByRole("button", { name: "AI tools for Text" })).toHaveCount(0);
  await page.getByRole("button", { name: "Earlier versions of Text" }).click();
  await page.getByRole("menuitem").nth(1).click();
  await button(page, "Restore this version").click();
  await expect.poll(weather).toBe("It rains all day.");
  await page.getByRole("button", { name: "Entry menu" }).click();
  await page.getByRole("menuitem", { name: "Delete entry" }).click();
  await expect.poll(() => texts(page.request, "Story")).toEqual(["Rules", "Ask (off)", "Reply (off)"]);
  await expect(promptEntry(page, "Weather")).toHaveCount(0);
});

test("at 600 px list and entry are two screens: a tap opens the entry, '‹ [name]' goes back to the list", async ({ page }) => {
  await page.setViewportSize({ width: 600, height: 900 });
  await editorOf(page, "Story");
  await promptEntry(page, "Rules").click();
  await expect(page.getByText("Said as", { exact: true })).toBeVisible();
  await expect(promptEntry(page, "Ask")).toBeHidden();
  await page.getByRole("link", { name: "‹ Story" }).click();
  await expect(promptEntry(page, "Ask")).toBeVisible();
  await expect(page.getByText("Said as", { exact: true })).toBeHidden();
});

test("New prompt makes one and opens it", async ({ page }) => {
  await page.goto("/#/library/prompts");
  await button(page, "New prompt").click();
  await expect(page).toHaveURL(/#\/library\/prompts\/\d+$/);
  expect((await named(page.request, "New prompt"))?.entries.length).toBeGreaterThan(0);
});

test("Default is duplicated into one of the user's own, and a prompt is deleted on its line", async ({ page }) => {
  await page.goto("/#/library/prompts");
  await promptLine(page, "Default").getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: "Duplicate" }).click();
  await expect(page).toHaveURL(/#\/library\/prompts\/\d+$/);
  await expect.poll(async () => (await named(page.request, "Default (copy)"))?.entries.length).toBeGreaterThan(0);

  await page.goto("/#/library/prompts");
  await promptLine(page, "New prompt").getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: "Delete" }).click();
  await expect(page.getByText("Delete “New prompt”?")).toBeVisible();
  await button(page, "Delete").click();
  await expect(promptLine(page, "New prompt")).toHaveCount(0);
  expect(await named(page.request, "New prompt")).toBeUndefined();
});

test("a card is given its prompt on its page, and a chat of it chooses another in its side panel", async ({ page, request }) => {
  const made = await request.post("/api/cards", { data: cardFile({ name: "Wren Hollow", first_mes: "Wren waves." }) });
  expect(made.status()).toBe(201);
  const { card_id } = await made.json();
  const story = (await named(request, "Story"))!.id!;
  const copy = (await named(request, "Default (copy)"))!.id!;

  await page.goto(`/#/library/${card_id}`);
  const field = page.getByLabel("Prompt", { exact: true });
  await pickFrom(field, "Story");
  await expect.poll(async () => (await (await request.get(`/api/cards/${card_id}/prompt-preset`)).json()).id).toBe(story);
  // Under a rule, the menu opens the prompt given.
  await field.click();
  await field.locator("xpath=..").getByRole("menuitemradio", { name: "Open “Story”" }).click();
  await expect(page).toHaveURL(new RegExp(`#/library/prompts/${story}$`));

  const chat = await chatWith(request, card_id);
  await page.goto(`/#/chats/${chat}`);
  const chosen = chatPanel(page).getByLabel("Prompt", { exact: true });
  await expect(chosen).toHaveText("Story (the card's)");
  await expect(linesOf(chosen)).toHaveText(["Story (the card's)", "Default", "Default (copy)"]);
  await pickFrom(chosen, "Default (copy)");
  const stored = async () => (await (await request.get(`/api/chats/${chat}`)).json()).chat;
  await expect.poll(async () => (await stored()).prompt).toEqual({ kind: "preset", id: copy });
  // Default chosen over the card's own prompt, and still shown after a reload.
  await pickFrom(chosen, "Default");
  await expect.poll(async () => (await stored()).prompt).toEqual({ kind: "default" });
  await page.reload();
  await expect(chosen).toHaveText("Default");
});

test("a deleted prompt comes back by Undo, given to its card again", async ({ page, request }) => {
  const story = (await named(request, "Story"))!.id!;
  const cardsOf = async () => (await named(request, "Story"))?.cards;
  expect(await cardsOf()).toBe(1);
  await page.goto("/#/library/prompts");
  await promptLine(page, "Story").getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: "Delete" }).click();
  await button(page, "Delete").click();
  await expect(promptLine(page, "Story")).toHaveCount(0);
  await button(page, "Undo").click();
  await expect(promptLine(page, "Story")).toBeVisible();
  expect((await named(request, "Story"))?.id).toBe(story);
  expect(await cardsOf()).toBe(1);
});

test("Settings › Advanced has no group of prompt presets left", async ({ page }) => {
  await page.goto("/#/settings/advanced");
  await expect(page.getByLabel("Temperature")).toBeVisible();
  await expect(page.getByText("Prompt presets")).toHaveCount(0);
  await expect(page.getByText("As in Settings")).toHaveCount(0);
});

test("a prompt's text entry is a box always written in: a click into it changes nothing on the page", async ({ page }) => {
  await editorOf(page, "Story");
  await button(page, "New entry").click();
  const name = page.getByLabel("Entry name", { exact: true });
  // The entry is added by the server and opens when its answer comes: until then the field is the open entry's.
  await expect(name).toHaveValue("New entry");
  await name.fill("Weather");
  await name.press("Enter");
  const box = page.getByRole("textbox", { name: "Text" });
  await expect(box).toBeVisible();
  const before = (await box.boundingBox())!;
  await page.getByRole("region", { name: "Text" }).locator(".tb-body").click();
  const after = (await box.boundingBox())!;
  expect([after.x, after.y, after.width, after.height]).toEqual([before.x, before.y, before.width, before.height]);
});
