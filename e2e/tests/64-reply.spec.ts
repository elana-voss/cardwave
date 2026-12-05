import type { APIRequestContext } from "@playwright/test";
import { expect, test } from "../test";
import { chatWith } from "../stored";
import { startFakeProvider, type FakeProvider } from "../fake-provider";

// How a chat's replies are written: the side panel's box with Reply length and Code mode (only in a chat for work), kept for the chat and
// used from the next reply (Code mode offers the model `make_tool`, and greys Reply length, not sent then), and
// the model's thinking, shown while it thinks as one grey line with its newest sentence, Send being Stop meanwhile, and gone with the reply's first
// word, never kept with the reply. The stand-in `api` thinks in a `<think>` part, held after its first piece.
// With "Tighten the prose of each new reply" on (FairCopy, milestone 214), a character's reply is edited before
// it shows: hidden behind the typing sign, Stop shown, until the edit (the stand-in's next scripted answer, a JSON
// `{"reply": …}`) replaces it, or the reply stays as written with its notice.

let api: FakeProvider;

test.beforeAll(async () => {
  api = await startFakeProvider();
});
test.afterAll(() => api.close());

/** A chat with Mira, and its number. */
async function chat(request: APIRequestContext): Promise<number> {
  await request.put("/api/provider", { data: { base_url: api.url, model: "tide-1" } });
  const data = { title: "North Light", tags: [], creator: "", name: "Mira", greetings: ["You came in the storm."], description: "A lighthouse keeper.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  const made = await request.post("/api/cards/new", { data });
  expect(made.status(), await made.text()).toBe(201);
  return chatWith(request, (await made.json()).card_id);
}

test("the side panel sets the chat's reply length and Let the AI write tools", async ({ page, request }) => {
  const id = await chat(request);
  await page.goto(`/#/chats/${id}`);
  // A slider of five named steps, a new chat at Medium; an arrow key moves one step.
  const length = page.getByRole("slider", { name: "Reply length" });
  const step = page.locator(".reply-steps .step-says");
  // The steps are named without their tokens (Claude, 2026-11-15).
  await expect(step).toHaveText("Medium");
  await expect(length).toHaveAttribute("aria-valuetext", "Medium");
  const kept = page.waitForResponse((answer) => answer.url().endsWith("/reply"));
  await length.press("ArrowRight");
  await kept;
  await expect(step).toHaveText("Long");
  await expect.poll(async () => (await (await request.get(`/api/chats/${id}`)).json()).chat.reply_length).toBe(750);
  // A roleplay offers no tools to write; a chat without a character does (Claude, 2026-11-15).
  const code = page.getByRole("switch", { name: "Let the AI write tools" });
  await expect(code).toBeHidden();
  await page.goto(`/#/chats/${await chatWith(request, [])}`);
  await length.press("ArrowRight");
  await expect(step).toHaveText("Long");

  const note = page.locator("label[for=chat-reply-length] .meta");
  await expect(note).toHaveText("");
  await expect(code).not.toBeChecked();
  await code.click();
  await expect(code).toBeChecked();
  // A tool is on: the length is not sent, and its slider is greyed with its step kept.
  await expect(note).toHaveText("Not used while the AI uses tools");
  await expect(length).toBeDisabled();
  await expect(step).toHaveText("Long");
  api.next(["Ready."]);
  await page.getByLabel("Message", { exact: true }).fill("Can you count words?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator("article.message").last()).toContainText("Ready.");
  // A chat without a character may ask the model for its title after the reply: the reply's call is the one with tools.
  const offered = api.asked.findLast((call) => call.body.tools)!.body.tools.map((tool: { function: { name: string } }) => tool.function.name);
  expect(offered).toContain("make_tool");
});

test("while the model thinks, its newest sentence shows under the name until the reply begins", async ({ page, request }) => {
  const id = await chat(request);
  await page.goto(`/#/chats/${id}`);
  const held = api.hold(["<think>She weighs the storm. The lamp is", " low.</think>", "The tide turns tonight."]);
  await page.getByLabel("Message", { exact: true }).fill("Why tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  const reply = page.locator("article.message").last();
  await expect(reply.locator(".think")).toHaveText("She weighs the storm.");
  await expect(reply.locator(".bubble")).toBeHidden();
  await expect(page.getByRole("button", { name: "Stop" })).toBeVisible();
  held.next();
  await expect(reply.locator(".think")).toHaveText("The lamp is low.");
  held.release();
  await expect(reply.locator(".text")).toHaveText("The tide turns tonight.");
  await expect(reply.locator(".think")).toHaveCount(0);
  const messages = (await (await request.get(`/api/chats/${id}`)).json()).messages;
  expect(messages.at(-1).content).toBe("The tide turns tonight.");
});

/** The edit's answer as the editing model gives it. */
const edited = (text: string) => JSON.stringify({ reply: text });

test("with Tighten the prose on, a reply shows only once edited, also on a page loaded meanwhile", async ({ page, request }) => {
  const id = await chat(request);
  expect((await request.patch("/api/settings", { data: { fair_copy: true } })).ok()).toBe(true);
  await page.goto(`/#/chats/${id}`);
  const before = api.asked.length;
  api.next(["The tide turns tonight, it turns."]);
  const held = api.hold(['{"reply": ', '"The tide turns tonight."}']);
  await page.getByLabel("Message", { exact: true }).fill("Why tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  const reply = page.locator("article.message").last();
  await expect(reply.locator(".typing")).toBeVisible();
  await expect(page.getByRole("button", { name: "Stop" })).toBeVisible();
  await expect.poll(() => api.asked.length).toBe(before + 2);
  await expect(reply).not.toContainText("it turns");
  await page.reload();
  await expect(reply.locator(".typing")).toBeVisible();
  await expect(page.getByRole("button", { name: "Stop" })).toBeVisible();
  held.release();
  await expect(reply.locator(".text")).toHaveText("The tide turns tonight.");
  await expect(page.getByRole("button", { name: "Send" })).toBeVisible();

  // Nothing to change: the reply as written, and an information at the window's foot.
  api.next(["The lamp is low."]);
  api.next([edited("The lamp is low.")]);
  await page.getByLabel("Message", { exact: true }).fill("And the lamp?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(reply.locator(".text")).toHaveText("The lamp is low.");
  await expect(page.locator("#toast")).toHaveText("The reply stays as written: the editing model found nothing to change.");

  // The edit failed: the reply as written, and the failure's warning over the message field.
  api.next(["The keeper sleeps."]);
  api.fail(429, "Rate limit");
  await page.getByLabel("Message", { exact: true }).fill("Who keeps it?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(reply.locator(".text")).toHaveText("The keeper sleeps.");
  await expect(page.getByText("The reply stays as written: the editing model could not tighten it.")).toBeVisible();
});

test("Stop while a reply is edited keeps it as written", async ({ page, request }) => {
  const id = await chat(request);
  expect((await request.patch("/api/settings", { data: { fair_copy: true } })).ok()).toBe(true);
  await page.goto(`/#/chats/${id}`);
  const before = api.asked.length;
  api.next(["The tide turns tonight, it turns."]);
  const held = api.hold(['{"reply": ', '"The tide turns tonight."}']);
  await page.getByLabel("Message", { exact: true }).fill("Why tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect.poll(() => api.asked.length).toBe(before + 2);
  await page.getByRole("button", { name: "Stop" }).click();
  const reply = page.locator("article.message").last();
  await expect(reply.locator(".text")).toHaveText("The tide turns tonight, it turns.");
  held.release();
  const messages = (await (await request.get(`/api/chats/${id}`)).json()).messages;
  expect(messages.at(-1).content).toBe("The tide turns tonight, it turns.");
});

test("a continued reply keeps its old text while its new words are edited, its thinking hidden", async ({ page, request }) => {
  const id = await chat(request);
  expect((await request.patch("/api/settings", { data: { fair_copy: false } })).ok()).toBe(true);
  await page.goto(`/#/chats/${id}`);
  api.next(["The tide."]);
  await page.getByLabel("Message", { exact: true }).fill("Why tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  const reply = page.locator("article.message").last();
  await expect(reply.locator(".text")).toHaveText("The tide.");
  expect((await request.patch("/api/settings", { data: { fair_copy: true } })).ok()).toBe(true);
  await page.reload();
  const before = api.asked.length;
  api.next(["<think>She weighs the storm.</think>", " It turns, it turns."]);
  const held = api.hold(['{"reply": ', '"The tide. It turns."}']);
  await page.getByRole("button", { name: "Continue this reply" }).click();
  await expect.poll(() => api.asked.length).toBe(before + 2);
  await expect(reply.locator(".text")).toHaveText("The tide.");
  await expect(reply.locator(".think")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Stop" })).toBeVisible();
  held.release();
  await expect(reply.locator(".text")).toHaveText("The tide. It turns.");
  await expect(page.getByRole("button", { name: "Send" })).toBeVisible();
});
