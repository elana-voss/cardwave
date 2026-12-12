import type { APIRequestContext, Page } from "@playwright/test";
import { expect, messages, test } from "../test";
import { ccv4File } from "../card";

// A chat whose character's card is in another language than the AI writes in (docs/design.md, Chat, "A character in
// another language"): the banner over the chat offers its translation; Not now hides it for that card for good;
// Translate translates the card by the pretend model, which answers every text with its one reply, and the chat's
// greeting shows in the new language. The AI writes in English here; the cards are in German.
// One database for the file, one card per test.
test.describe.configure({ mode: "serial" });

const GREETING = "Du kommst schon wieder zu spät, {{user}}. Die Königin wartet seit dem Morgen auf dich.";
const REPLY = /This is Cardwave's pretend model\./;
const OFFER = "This character is in German. Translate the card?";

/** A chat with a card in German, holding only its greeting. */
async function chat(request: APIRequestContext, title: string): Promise<number> {
  const file = ccv4File(`
spec = "ccv4:1.0.0"

[meta-info]
title = ${JSON.stringify(title)}

[name.guin]
text = "Guinivere"

[description.guin]
text = "Guinivere ist das geschworene Schwert der Königin, und sie bewacht die Burg seit vielen langen Jahren."
language = "de"

[greeting.one]
text = ${JSON.stringify(GREETING)}
language = "de"

[character.guin]
name-card = "Guinivere"
name-char = "name.guin"
greetings = ["greeting.one"]
prompt = ["name.guin", "description.guin", "CHAT-HISTORY"]
`);
  const imported = await request.post("/api/cards", { data: file });
  expect(imported.status(), await imported.text()).toBe(201);
  const started = await request.post("/api/chats", { data: { characters: [{ version_id: (await imported.json()).version_id, character: "guin" }] } });
  expect(started.status(), await started.text()).toBe(201);
  return (await started.json()).chat.id;
}

const banner = (page: Page) => page.locator(".banner", { hasText: /This character is in|Translating into/ });

test.beforeAll(async ({ request }) => {
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status()).toBe(200);
  expect((await request.patch("/api/settings", { data: { language: "en" } })).ok()).toBe(true);
});

test("Not now hides the offer for that card for good", async ({ page, request }) => {
  const id = await chat(request, "Protector: not now");
  await page.goto(`/#/chats/${id}`);
  await expect(banner(page)).toContainText(OFFER);
  await banner(page).getByRole("button", { name: "Not now" }).click();
  await expect(banner(page)).toBeHidden();
  await page.reload();
  await expect(messages(page).first()).toContainText("Die Königin wartet");
  await expect(banner(page)).toBeHidden();
});

test("Translate translates the card and the chat's greeting shows in the new language", async ({ page, request }) => {
  const id = await chat(request, "Protector: translated");
  await page.goto(`/#/chats/${id}`);
  await expect(messages(page).first()).toContainText("Die Königin wartet");
  await banner(page).getByRole("button", { name: "Translate", exact: true }).click();
  // The model is asked text by text: with four spec files at a time this can take longer than an expectation's 5 s.
  await expect(banner(page)).toBeHidden({ timeout: 15_000 });
  await expect(messages(page).first()).toContainText(REPLY);
  await page.reload();
  await expect(messages(page).first()).toContainText(REPLY);
  await expect(banner(page)).toBeHidden();
});
