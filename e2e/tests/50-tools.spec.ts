import { mkdtempSync, readFileSync, existsSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { APIRequestContext, Page } from "@playwright/test";
import { expect, hintOf, messages, send, test } from "../test";
import { startFakeProvider, type FakeProvider } from "../fake-provider";
import { setSettings, chatWith } from "../stored";

// Tools: Settings › Advanced's group "Tools for the AI", whose Files waits for a folder chosen in its dialog, and a file the character
// writes in a chat, which waits over the message field until the user allows it, as a card Cardwave's own
// tools make in a chat without a character does. The folder is one of the test's
// own in the system's temporary folder; the stand-in `api` is the model, which calls the tool (`calls`).

let api: FakeProvider;
let folder: string;

test.beforeAll(async () => {
  api = await startFakeProvider();
  folder = mkdtempSync(join(tmpdir(), "cardwave-tools-"));
});
test.afterAll(async () => {
  await api.close();
  rmSync(folder, { recursive: true, force: true });
});

const line = (page: Page, name: string) => page.locator(".settings-group .item", { has: page.locator(".item-label", { hasText: new RegExp(`^${name}$`) }) });

/** A chat with Mira, and its number. */
async function chat(request: APIRequestContext): Promise<number> {
  const data = { title: "North Light", tags: [], creator: "", name: "Mira", greetings: ["You came in the storm."], description: "A lighthouse keeper.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  const made = await request.post("/api/cards/new", { data });
  expect(made.status(), await made.text()).toBe(201);
  return chatWith(request, (await made.json()).card_id);
}

test("files are switched on once a folder is chosen, and then ask before writing", async ({ page, request }) => {
  await page.goto("/#/settings/advanced");
  await expect(line(page, "Files").locator(".meta")).toHaveText("Choose a folder first");
  await expect(line(page, "Files").getByRole("switch")).toBeDisabled();
  await line(page, "Dice").getByRole("switch").check();
  await expect(line(page, "Dice").getByRole("switch")).toBeEnabled();

  await page.getByRole("button", { name: "Change folder" }).click();
  await page.getByRole("dialog", { name: "Folder" }).getByLabel("Folder on this computer").fill(folder);
  await page.getByRole("dialog", { name: "Folder" }).getByRole("button", { name: "Save" }).click();
  await expect(line(page, "Folder").locator(".meta")).toHaveText(folder);
  await expect(line(page, "Files").locator(".meta")).toHaveText(`${folder} only`);
  await expect(line(page, "Ask before writing")).toHaveCount(0);
  await line(page, "Files").getByRole("switch").check();
  await expect(line(page, "Ask before writing").getByRole("switch")).toBeChecked();

  const { tools } = await (await request.get("/api/settings")).json();
  expect(tools).toMatchObject({ dice: true, files: true, ask_writes: true, folder });
});

test("a file the character writes waits until the user allows it", async ({ page, request }) => {
  await request.put("/api/provider", { data: { base_url: api.url, model: "tide-1" } });
  await setSettings(request, { tools: { files: true, ask_writes: true, folder } });
  await page.goto(`/#/chats/${await chat(request)}`);

  api.calls("write_file", { path: "plan.txt", content: "Sail at dawn." });
  api.next(["It is written."]);
  await send(page, "Write down the plan.", "button");
  const asking = page.locator(".tool-ask");
  await expect(asking.locator(":scope > span")).toHaveText("Mira wants to write “plan.txt” in your folder:");
  await expect(asking.locator("pre")).toHaveText("Sail at dawn.");
  expect(existsSync(join(folder, "plan.txt"))).toBe(false);

  await asking.getByRole("button", { name: "Allow" }).click();
  await expect(messages(page).last()).toContainText("It is written.");
  await expect(asking).toHaveCount(0);
  expect(readFileSync(join(folder, "plan.txt"), "utf8")).toBe("Sail at dawn.");
});

test("Cardwave's own tools make a card in a chat without a character once the user allows it", async ({ page, request }) => {
  await request.put("/api/provider", { data: { base_url: api.url, model: "tide-1" } });
  await setSettings(request, { tools: { app: true } });
  await page.goto(`/#/chats/${await chatWith(request, [])}`);

  const body = { title: "Harbour Watch", tags: [], creator: "", name: "Ines", greetings: ["Ahoy."], description: "A harbour pilot.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  api.calls("cardwave", { tool: "post_cards_new", arguments: { body } });
  api.next(["Ines is in your library."]);
  await send(page, "Make me a harbour pilot.", "button");
  const asking = page.locator(".tool-ask");
  await expect(asking.locator(":scope > span")).toHaveText(/ wants to change Cardwave:$/);
  await expect(asking.locator("pre")).toContainText("POST /api/cards/new");
  await expect(asking.getByRole("switch")).toHaveCount(0);

  await asking.getByRole("button", { name: "Allow" }).click();
  await expect(messages(page).last()).toContainText("Ines is in your library.");
  const cards = await (await request.get("/api/cards")).json();
  expect(cards.map((card: { title: string }) => card.title)).toContain("Harbour Watch");
});

test("“Names per reply” out of 1 to 10, or empty, shows its range in red under the line and saves nothing", async ({ page, request }) => {
  await page.goto("/#/settings/advanced");
  await line(page, "Names for new characters").getByRole("switch").check();
  const field = page.getByRole("spinbutton", { name: "Names per reply" });
  // Every change of the number sent, counted over the whole test: saves go one after another, so one sent for a
  // wrong number would be sent before the right one's, which surely lands at the end.
  const sent: unknown[] = [];
  page.on("request", (request) => {
    if (request.method() === "PATCH" && request.url().endsWith("/api/settings") && request.postDataJSON()?.tools?.names_per_reply !== undefined) sent.push(request.postDataJSON().tools.names_per_reply);
  });
  for (const typed of ["12", "0", ""]) {
    await field.fill(typed);
    await field.blur();
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(hintOf(field)).toBeVisible();
    await expect(hintOf(field)).toHaveText("From 1 to 10");
  }
  await field.fill("4");
  await field.blur();
  await expect(field).toHaveAttribute("aria-invalid", "false");
  await expect(hintOf(field)).toBeHidden();
  await expect.poll(async () => (await (await request.get("/api/settings")).json()).tools.names_per_reply).toBe(4);
  expect(sent).toEqual(["4"]);
});
