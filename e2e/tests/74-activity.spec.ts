import type { APIRequestContext } from "@playwright/test";
import { expect, test } from "../test";
import { chatWith } from "../stored";
import { startFakeProvider, type FakeProvider } from "../fake-provider";

// The activity marks (docs/design.md, Rail, "Activity marks"): a reply asked for in one chat while another is
// shown puts the writing dots on its line among the rail's latest chats, its end the unread dot, and opening
// the chat takes the mark away. The stand-in `api` holds the reply after its first piece.

let api: FakeProvider;

test.beforeAll(async () => {
  api = await startFakeProvider();
});
test.afterAll(() => api.close());

/** A chat with Mira, and its number. */
async function chat(request: APIRequestContext): Promise<number> {
  const data = { title: "North Light", tags: [], creator: "", name: "Mira", greetings: ["You came in the storm."], description: "A lighthouse keeper.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  const made = await request.post("/api/cards/new", { data });
  expect(made.status(), await made.text()).toBe(201);
  return chatWith(request, (await made.json()).card_id);
}

test("a reply written in a chat not shown: its line has the dots, then the dot, and none once the chat is opened", async ({ page, request }) => {
  await request.put("/api/provider", { data: { base_url: api.url, model: "tide-1" } });
  const asked = await chat(request);
  const other = await chat(request);
  await page.goto(`/#/chats/${asked}`);
  const held = api.hold(["The tide", " turns tonight."]);
  await page.getByLabel("Message", { exact: true }).fill("Why tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator("article.message").last()).toContainText("The tide");

  await page.locator(`.rail-chats a[href="#/chats/${other}"]`).click();
  const line = page.locator(`.rail-chats a[href="#/chats/${asked}"]`);
  await expect(line.locator(".activity.writing")).toBeVisible();
  await expect(line).toHaveAttribute("aria-label", /, writing a reply$/);
  await expect(page.locator(`.rail-chats a[href="#/chats/${other}"] .activity`)).toHaveCount(0);

  held.release();
  await expect(line.locator(".activity.unread")).toBeVisible();
  await expect(line).toHaveAttribute("aria-label", /, unread reply$/);

  await line.click();
  await expect(page.locator("article.message").last()).toContainText("turns tonight.");
  await expect(line.locator(".activity")).toBeHidden();
  await expect.poll(async () => (await (await request.get("/api/chats")).json()).find((one: { id: number }) => one.id === asked)?.unread).toBe(false);
});
