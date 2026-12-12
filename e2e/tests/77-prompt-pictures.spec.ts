import type { APIRequestContext, Page } from "@playwright/test";
import { button, chatPanel, expect, promptEntry, promptLine, test } from "../test";
import { picture, railChats, stopClock } from "../pictures";
import { chatWith, prompts, type Prompt } from "../stored";
import { cardFile } from "../card";

// Pictures of the library's tab "Prompts" (milestone 229c), compared with their stored pictures at 1440 px in the
// light theme (../pictures.ts): only Default (board PresetsEmpty), importing several with failures (PresetsImport),
// the list with Delete asking on a line (PresetsList), the editor with an entry "In the chat" (PresetEditor), the
// special entry emptied (PresetSpecial), Default read-only (PresetDefault), the card page's part "Prompt" open
// (CardPreset) and the chat's field "Prompt" open (ChatPreset).
//
// The data is made once (`make`): two imported prompts and a new one, a card given "Story", a chat of it. Each
// picture holds alone (`-g`): "only Default" answers the list with Default alone (page.route), and the import's
// picture deletes again what it imported. The rail's chats read the real clock and are masked.

/** A SillyTavern chat completion preset: its own texts `[name, text, on, depth]` (a depth: "In the chat") and the slots. */
function preset(texts: [string, string, boolean, number?][]): string {
  const own = texts.map(([name, content, , depth], at) => ({
    identifier: `own${at}`,
    name,
    role: "system",
    content,
    ...(depth === undefined ? {} : { injection_position: 1, injection_depth: depth }),
  }));
  const slots = ["main", "charDescription", "charPersonality", "scenario", "personaDescription", "worldInfoBefore", "dialogueExamples", "chatHistory", "jailbreak"];
  const prompts = [
    { identifier: "main", name: "Main Prompt", content: "Write the next reply in this story." },
    { identifier: "jailbreak", name: "Post-History Instructions", content: "" },
    ...slots.filter((id) => id !== "main" && id !== "jailbreak").map((identifier) => ({ identifier, marker: true })),
    ...own,
  ];
  const order = [
    ...slots.slice(0, 7).map((identifier) => ({ identifier, enabled: identifier !== "dialogueExamples" })),
    ...own.map((one, at) => ({ identifier: one.identifier, enabled: texts[at][2] })),
    { identifier: "chatHistory", enabled: true },
    { identifier: "jailbreak", enabled: true },
  ];
  return JSON.stringify({ prompts, prompt_order: [{ character_id: 100001, order }] });
}

const STORY = preset([
  ["House rules", "Stay in the scene; never speak for the user.", true],
  ["Ask", "Go on.", false],
  ["Weather", "Remind the story that it rains all day: wet coats, grey light, the sound on the roof.", true, 4],
]);
const QUIET = preset([["Quiet hours", "Keep the replies short and calm.", true]]);

const idOf = async (request: APIRequestContext, name: string) => (await prompts(request)).find((one) => one.name === name)!.id!;

let card = 0;
let chat = 0;

test.describe.configure({ mode: "serial" });
test.beforeAll(async ({ request }) => {
  const files = [
    { name: "Story.json", text: STORY },
    { name: "Quiet.json", text: QUIET },
  ];
  const imported = await request.post("/api/prompt-presets/import", { data: { files } });
  expect(imported.status(), await imported.text()).toBe(200);
  const made = await request.post("/api/prompt-presets", { data: { name: "New prompt" } });
  expect(made.status(), await made.text()).toBe(201);
  const stored = await request.post("/api/cards", { data: cardFile({ name: "Wren Hollow", first_mes: "Wren waves from the porch." }) });
  expect(stored.status()).toBe(201);
  card = (await stored.json()).card_id;
  const given = await request.put(`/api/cards/${card}/prompt-preset`, { data: { id: await idOf(request, "Story") } });
  expect(given.ok(), await given.text()).toBe(true);
  chat = await chatWith(request, card);
});

test.use({ viewport: { width: 1440, height: 900 }, colorScheme: "light" });
test.beforeEach(({ page }) => stopClock(page));

const away = (page: Page) => page.mouse.move(1438, 898);

test("only Default: the line and the hint with Import and New prompt", async ({ page }) => {
  await page.route("**/api/prompt-presets", async (route) => {
    const all = await (await route.fetch()).json();
    await route.fulfill({ json: all.filter((one: Prompt) => one.id === null) });
  });
  await page.goto("/#/library/prompts");
  await expect(page.locator("li.item")).toHaveCount(1);
  await away(page);
  await picture(page, "prompts-only-default", railChats(page, "Wren Hollow"));
});

test("importing several: two come, one renamed, three refused", async ({ page, request }) => {
  await page.goto("/#/library/prompts");
  await expect(promptLine(page, "Story")).toBeVisible();
  await page.setInputFiles("input[type=file]", [
    { name: "Story.json", mimeType: "application/json", buffer: Buffer.from(STORY) },
    { name: "Evening.json", mimeType: "application/json", buffer: Buffer.from(QUIET) },
    { name: "sampling.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ temp: 1, rep_pen: 1.1 })) },
    { name: "notes.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ temperature: 1 })) },
    { name: "broken.json", mimeType: "application/json", buffer: Buffer.from("{ prompts: ") },
  ]);
  await expect(page.locator("#importing .import-name")).toHaveCount(5);
  await expect(promptLine(page, "Story 2")).toBeVisible();
  await away(page);
  await picture(page, "prompts-import", railChats(page, "Wren Hollow"));
  // Put back for the pictures after it.
  for (const name of ["Story 2", "Evening"]) expect((await request.delete(`/api/prompt-presets/${await idOf(request, name)}`)).ok()).toBe(true);
});

test("the list: the box of the two settings, the lines, Delete asking on a line", async ({ page }) => {
  await page.goto("/#/library/prompts");
  await expect(page.locator("li.item")).toHaveCount(4);
  await promptLine(page, "Story").hover();
  await promptLine(page, "Story").getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: "Delete" }).click();
  await expect(page.getByText("Delete “Story”?", { exact: false })).toBeVisible();
  await away(page);
  await picture(page, "prompts-list", railChats(page, "Wren Hollow"));
});

test("the editor: an entry in the chat, its role, where and how many messages back", async ({ page, request }) => {
  await page.goto(`/#/library/prompts/${await idOf(request, "Story")}`);
  await promptEntry(page, "Weather").click();
  await expect(page.getByLabel("Messages back")).toHaveValue("4");
  await away(page);
  await picture(page, "prompt-editor", railChats(page, "Wren Hollow"));
});

test("a new prompt's instructions for the AI, empty, with Card may replace this", async ({ page, request }) => {
  await page.goto(`/#/library/prompts/${await idOf(request, "New prompt")}`);
  await promptEntry(page, "Instructions for the AI").first().click();
  await expect(page.getByText("Card may replace this")).toBeVisible();
  await away(page);
  await picture(page, "prompt-special", railChats(page, "Wren Hollow"));
});

test("Default, read-only, with Duplicate", async ({ page }) => {
  await page.goto("/#/library/prompts/default");
  await promptEntry(page, "Description").click();
  await expect(button(page, "Duplicate")).toBeVisible();
  await away(page);
  await picture(page, "prompt-default", railChats(page, "Wren Hollow"));
});

test("the card page's part Prompt, its menu open", async ({ page }) => {
  await page.goto(`/#/library/${card}`);
  const field = page.getByLabel("Prompt", { exact: true });
  await expect(field).toHaveText("Story");
  await field.scrollIntoViewIfNeeded();
  await field.click();
  await expect(field.locator("xpath=..").getByRole("menuitemradio", { name: "Default", exact: true })).toBeVisible();
  await picture(page, "card-prompt", railChats(page, "Wren Hollow"));
});

test("the chat's field Prompt, its menu open", async ({ page }) => {
  await page.goto(`/#/chats/${chat}`);
  const field = chatPanel(page).getByLabel("Prompt", { exact: true });
  await expect(field).toHaveText("Story (the card's)");
  await field.click();
  await expect(field.locator("xpath=..").getByRole("menuitemradio", { name: "Quiet", exact: true })).toBeVisible();
  await picture(page, "chat-prompt", railChats(page, "Wren Hollow"));
});
